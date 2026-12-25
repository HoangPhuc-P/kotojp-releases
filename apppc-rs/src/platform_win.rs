use crate::updater::{self, UpdaterState};
use kotojp_core::KotoJpCore;
use kotojp_ui::platform::{PlatformBridge, PlatformEvent, UpdateAvailableInfo, UpdateProgressInfo};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

fn is_dir_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".write_test_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Resolve the portable data directory (`kotojp_data/` next to the executable,
/// with LocalAppData and Temp fallbacks) and silently migrate any legacy v2 DB + WAL/SHM.
pub fn resolve_data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let target = parent.join("kotojp_data");
        if is_dir_writable(&target) {
            let legacy = parent.join("nihongo_data");
            migrate_legacy_dir(&legacy, &target);
            return target;
        }
    }

    if let Some(local_app) = std::env::var_os("LOCALAPPDATA") {
        let app_dir = PathBuf::from(local_app).join("KotoJP");
        if is_dir_writable(&app_dir) {
            return app_dir;
        }
    }

    let tmp = std::env::temp_dir().join("KotoJP_Data");
    let _ = std::fs::create_dir_all(&tmp);
    tmp
}

/// One-time non-destructive copy of legacy DB (`nihongo.db` + `-wal`/`-shm`) -> `kotojp.db`.
fn migrate_legacy_dir(legacy_dir: &Path, new_dir: &Path) {
    let legacy_db = legacy_dir.join("nihongo.db");
    let new_db = new_dir.join("kotojp.db");
    if legacy_db.exists() && !new_db.exists() && std::fs::create_dir_all(new_dir).is_ok() {
        for (src_name, dst_name) in [
            ("nihongo.db", "kotojp.db"),
            ("nihongo.db-wal", "kotojp.db-wal"),
            ("nihongo.db-shm", "kotojp.db-shm"),
        ] {
            let src = legacy_dir.join(src_name);
            if src.exists() {
                let _ = std::fs::copy(&src, new_dir.join(dst_name));
            }
        }
    }
}

struct TtsRequest {
    text: String,
    rate: f32,
}

#[derive(Default)]
struct TtsGuard {
    shutting_down: bool,
    active_child: Option<std::process::Child>,
    active_stdin: Option<std::process::ChildStdin>,
}

#[derive(Clone)]
pub struct WindowsShutdownHandle {
    tts_tx: Arc<Mutex<Option<mpsc::Sender<TtsRequest>>>>,
    tts_state: Arc<Mutex<TtsGuard>>,
}

impl WindowsShutdownHandle {
    /// Cleanly terminate the warm TTS worker thread and child `powershell.exe` process.
    pub fn shutdown(&self) {
        if let Ok(mut tx) = self.tts_tx.lock() {
            tx.take();
        }
        if let Ok(mut st) = self.tts_state.lock() {
            st.shutting_down = true;
            st.active_stdin.take();
            if let Some(mut ch) = st.active_child.take() {
                let _ = ch.kill();
                let _ = ch.wait();
            }
        }
    }
}

pub struct WindowsPlatformBridge {
    rt: OnceLock<tokio::runtime::Runtime>,
    updater: Arc<UpdaterState>,
    shutdown: WindowsShutdownHandle,
    ev_tx: mpsc::Sender<PlatformEvent>,
    ev_rx: Mutex<mpsc::Receiver<PlatformEvent>>,
    sig_tx: async_channel::Sender<()>,
    sig_rx: Mutex<Option<async_channel::Receiver<()>>>,
}

impl WindowsPlatformBridge {
    pub fn new(ev_tx: mpsc::Sender<PlatformEvent>, ev_rx: mpsc::Receiver<PlatformEvent>) -> Self {
        let (sig_tx, sig_rx) = async_channel::bounded(1);
        Self {
            rt: OnceLock::new(),
            updater: Arc::new(UpdaterState::default()),
            shutdown: WindowsShutdownHandle {
                tts_tx: Arc::new(Mutex::new(None)),
                tts_state: Arc::new(Mutex::new(TtsGuard::default())),
            },
            ev_tx,
            ev_rx: Mutex::new(ev_rx),
            sig_tx,
            sig_rx: Mutex::new(Some(sig_rx)),
        }
    }

    pub fn shutdown_handle(&self) -> WindowsShutdownHandle {
        self.shutdown.clone()
    }

    fn runtime(&self) -> &tokio::runtime::Runtime {
        self.rt.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .worker_threads(2)
                .build()
                .expect("tokio runtime")
        })
    }

    fn ensure_tts_sender(&self) -> Option<mpsc::Sender<TtsRequest>> {
        let mut guard = self.shutdown.tts_tx.lock().ok()?;
        if let Ok(st) = self.shutdown.tts_state.lock()
            && st.shutting_down
        {
            return None;
        }
        if let Some(tx) = guard.as_ref() {
            return Some(tx.clone());
        }
        let (tts_tx, tts_rx) = mpsc::channel::<TtsRequest>();
        let tts_state = Arc::clone(&self.shutdown.tts_state);
        let ev_tx = self.ev_tx.clone();
        let sig_tx = self.sig_tx.clone();
        std::thread::spawn(move || tts_worker_loop(tts_rx, tts_state, ev_tx, sig_tx));
        *guard = Some(tts_tx.clone());
        Some(tts_tx)
    }
}

impl Drop for WindowsPlatformBridge {
    fn drop(&mut self) {
        self.shutdown.shutdown();
    }
}

#[cfg(target_os = "windows")]
fn spawn_warm_tts(
    tts_state: &Arc<Mutex<TtsGuard>>,
    ev_tx: &mpsc::Sender<PlatformEvent>,
    sig_tx: &async_channel::Sender<()>,
) -> bool {
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;

    let ps = "\
Add-Type -AssemblyName System.Speech; \
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
$jp = $s.GetInstalledVoices() | Where-Object { $_.VoiceInfo.Culture.Name -like 'ja*' } | Select-Object -First 1; \
if (-not $jp) { [Console]::Out.WriteLine('NO_JA'); [Console]::Out.Flush(); exit 0 }; \
$s.SelectVoice($jp.VoiceInfo.Name); \
[Console]::Out.WriteLine('READY'); [Console]::Out.Flush(); \
while (($line = [Console]::In.ReadLine()) -ne $null) { \
  $parts = $line.Split('|', 2); \
  if ($parts.Length -eq 2) { \
    try { \
      $s.Rate = [int]$parts[0]; \
      $bytes = [Convert]::FromBase64String($parts[1]); \
      $txt = [System.Text.Encoding]::UTF8.GetString($bytes); \
      $s.SpeakAsyncCancelAll(); \
      [void]$s.SpeakAsync($txt); \
    } catch {} \
  } \
}";

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-Command",
        ps,
    ])
    .stdin(std::process::Stdio::piped())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::null())
    .creation_flags(0x08000000);

    let Ok(mut child) = cmd.spawn() else {
        let _ = ev_tx.send(PlatformEvent::TtsNotice(
            "Không thể khởi động giọng đọc trên máy tính này.".into(),
        ));
        let _ = sig_tx.try_send(());
        return false;
    };

    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return false;
    };
    let mut reader = BufReader::new(stdout);
    let mut status_line = String::new();
    let _ = reader.read_line(&mut status_line);
    let status = status_line.trim();

    if status == "NO_JA" {
        let _ = child.wait();
        let _ = ev_tx.send(PlatformEvent::TtsNotice(
            "Máy tính chưa cài gói giọng đọc tiếng Nhật. Hãy vào Cài đặt Windows → Thời gian & ngôn ngữ → Giọng nói để thêm tiếng Nhật.".into(),
        ));
        let _ = sig_tx.try_send(());
        return false;
    }

    if status != "READY" {
        let _ = child.kill();
        let _ = child.wait();
        return false;
    }

    let stdin = child.stdin.take();
    if let Ok(mut st) = tts_state.lock() {
        if st.shutting_down {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
        st.active_stdin = stdin;
        st.active_child = Some(child);
        true
    } else {
        drop(stdin);
        let _ = child.kill();
        let _ = child.wait();
        false
    }
}

fn tts_worker_loop(
    rx: mpsc::Receiver<TtsRequest>,
    tts_state: Arc<Mutex<TtsGuard>>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
) {
    #[cfg(target_os = "windows")]
    let mut no_ja_notified = false;

    while let Ok(mut req) = rx.recv() {
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        if let Ok(st) = tts_state.lock()
            && st.shutting_down
        {
            break;
        }

        #[cfg(target_os = "windows")]
        {
            use base64::Engine as _;
            use std::io::Write;

            let has_alive = if let Ok(mut st) = tts_state.lock() {
                if let Some(ch) = st.active_child.as_mut() {
                    ch.try_wait().ok().flatten().is_none() && st.active_stdin.is_some()
                } else {
                    false
                }
            } else {
                false
            };

            if !has_alive {
                if no_ja_notified {
                    continue;
                }
                if !spawn_warm_tts(&tts_state, &ev_tx, &sig_tx) {
                    no_ja_notified = true;
                    continue;
                }
            }

            let sapi_rate = if req.rate < 0.85 { "-3" } else { "0" };
            let encoded = base64::engine::general_purpose::STANDARD.encode(req.text.as_bytes());
            let payload = format!("{sapi_rate}|{encoded}\n");

            if let Ok(mut st) = tts_state.lock()
                && let Some(stdin) = st.active_stdin.as_mut()
                && stdin.write_all(payload.as_bytes()).is_ok()
            {
                let _ = stdin.flush();
            } else if let Ok(mut st) = tts_state.lock() {
                st.active_stdin.take();
                if let Some(mut ch) = st.active_child.take() {
                    let _ = ch.kill();
                    let _ = ch.wait();
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = (&req, &ev_tx, &sig_tx);
    }

    if let Ok(mut st) = tts_state.lock() {
        st.active_stdin.take();
        if let Some(mut ch) = st.active_child.take() {
            let _ = ch.kill();
            let _ = ch.wait();
        }
    }
}

impl PlatformBridge for WindowsPlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32) {
        if text.trim().is_empty() {
            return;
        }
        if let Some(tx) = self.ensure_tts_sender() {
            let _ = tx.send(TtsRequest {
                text: text.to_string(),
                rate,
            });
        }
    }

    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("KotoJP Backup", &["kotojp", "json"])
            .save_file()
        else {
            return Ok(None);
        };
        std::fs::write(&path, content.as_bytes())
            .map_err(|e| format!("Không thể ghi tệp sao lưu: {}", e))?;
        Ok(Some(path.display().to_string()))
    }

    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Dữ liệu KotoJP", &["kotojp", "json"])
            .pick_file()
        else {
            return Ok(None);
        };
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Không thể đọc tệp sao lưu: {}", e))?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("backup.kotojp")
            .to_string();
        Ok(Some((name, content)))
    }

    fn app_version(&self) -> String {
        updater::CURRENT_VERSION.to_string()
    }

    fn trigger_check_update(&self) {
        let updater = Arc::clone(&self.updater);
        let tx = self.ev_tx.clone();
        let sig = self.sig_tx.clone();
        self.runtime().spawn(async move {
            let res = updater::check_for_update(&updater)
                .await
                .map(|r| UpdateAvailableInfo {
                    current_version: r.current_version,
                    latest_version: r.latest_version,
                    size_bytes: r.size_bytes,
                    release_notes: r.release_notes,
                    verified: r.verified,
                    up_to_date: r.up_to_date,
                });
            let _ = tx.send(PlatformEvent::UpdateCheckDone(res));
            let _ = sig.try_send(());
        });
    }

    fn trigger_install_update(&self, core: Arc<KotoJpCore>) {
        let updater = Arc::clone(&self.updater);
        let tx = self.ev_tx.clone();
        let sig = self.sig_tx.clone();
        self.runtime().spawn(async move {
            let tx_p = tx.clone();
            let sig_p = sig.clone();
            let cb = Arc::new(move |ev: updater::UpdateProgressEvent| {
                let _ = tx_p.send(PlatformEvent::UpdateProgress(UpdateProgressInfo {
                    stage: ev.stage,
                    downloaded: ev.downloaded,
                    total: ev.total,
                    percent: ev.percent,
                    message: ev.message,
                }));
                let _ = sig_p.try_send(());
            });
            if let Err(err) = updater::download_and_apply_update(core, &updater, cb).await {
                let _ = tx.send(PlatformEvent::UpdateInstallError(err));
                let _ = sig.try_send(());
            }
        });
    }

    fn poll_events(&self) -> Vec<PlatformEvent> {
        let mut out = Vec::new();
        if let Ok(rx) = self.ev_rx.lock() {
            while let Ok(ev) = rx.try_recv() {
                out.push(ev);
            }
        }
        out
    }

    fn event_signal(&self) -> Option<async_channel::Receiver<()>> {
        self.sig_rx.lock().ok().and_then(|mut g| g.take())
    }
}
