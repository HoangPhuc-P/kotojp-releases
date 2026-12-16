use crate::updater::{self, UpdaterState};
use kotojp_core::KotoJpCore;
use kotojp_ui::platform::{PlatformBridge, PlatformEvent, UpdateAvailableInfo, UpdateProgressInfo};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

fn is_dir_writable(dir: &PathBuf) -> bool {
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
/// with LocalAppData and Temp fallbacks) and silently migrate any legacy v2 DB.
pub fn resolve_data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let target = parent.join("kotojp_data");
        let legacy = parent.join("nihongo_data");
        migrate_legacy_dir(&legacy, &target);
        if is_dir_writable(&target) {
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

/// One-time non-destructive copy of legacy DB (`nihongo.db`) -> `kotojp.db` so existing learners never lose progress.
fn migrate_legacy_dir(legacy_dir: &Path, new_dir: &Path) {
    let legacy_db = legacy_dir.join("nihongo.db");
    let new_db = new_dir.join("kotojp.db");
    if legacy_db.exists() && !new_db.exists() && std::fs::create_dir_all(new_dir).is_ok() {
        let _ = std::fs::copy(&legacy_db, &new_db);
    }
}

struct TtsRequest {
    text: String,
    rate: f32,
}

#[derive(Clone)]
pub struct WindowsShutdownHandle {
    tts_tx: Arc<Mutex<Option<mpsc::Sender<TtsRequest>>>>,
    active_tts_child: Arc<Mutex<Option<std::process::Child>>>,
}

impl WindowsShutdownHandle {
    /// Cleanly terminate any active TTS worker thread or child `powershell.exe` process.
    pub fn shutdown(&self) {
        if let Ok(mut tx) = self.tts_tx.lock() {
            tx.take();
        }
        if let Ok(mut child_slot) = self.active_tts_child.lock()
            && let Some(mut ch) = child_slot.take()
        {
            let _ = ch.kill();
            let _ = ch.wait();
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
        let (sig_tx, sig_rx) = async_channel::unbounded();
        Self {
            rt: OnceLock::new(),
            updater: Arc::new(UpdaterState::default()),
            shutdown: WindowsShutdownHandle {
                tts_tx: Arc::new(Mutex::new(None)),
                active_tts_child: Arc::new(Mutex::new(None)),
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
        if let Some(tx) = guard.as_ref() {
            return Some(tx.clone());
        }
        let (tts_tx, tts_rx) = mpsc::channel::<TtsRequest>();
        let child_slot = Arc::clone(&self.shutdown.active_tts_child);
        std::thread::spawn(move || tts_worker_loop(tts_rx, child_slot));
        *guard = Some(tts_tx.clone());
        Some(tts_tx)
    }
}

impl Drop for WindowsPlatformBridge {
    fn drop(&mut self) {
        self.shutdown.shutdown();
    }
}

fn tts_worker_loop(
    rx: mpsc::Receiver<TtsRequest>,
    child_slot: Arc<Mutex<Option<std::process::Child>>>,
) {
    while let Ok(mut req) = rx.recv() {
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        if let Ok(mut slot) = child_slot.lock()
            && let Some(mut ch) = slot.take()
        {
            let _ = ch.kill();
            let _ = ch.wait();
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            let sapi_rate = if req.rate < 0.85 { -3 } else { 0 };
            let escaped = req.text.replace('\'', "''");
            let ps = format!(
                "Add-Type -AssemblyName System.Speech; \
                 $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
                 $jp = $s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Culture.Name -like 'ja*' }} | Select-Object -First 1; \
                 if ($jp) {{ $s.SelectVoice($jp.VoiceInfo.Name) }}; \
                 $s.Rate = {}; \
                 $s.Speak('{}');",
                sapi_rate, escaped
            );
            if let Ok(child) = std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
                .creation_flags(0x08000000)
                .spawn()
                && let Ok(mut slot) = child_slot.lock()
            {
                *slot = Some(child);
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = req;
    }
    if let Ok(mut slot) = child_slot.lock()
        && let Some(mut ch) = slot.take()
    {
        let _ = ch.kill();
        let _ = ch.wait();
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
            .map_err(|e| format!("Không thể ghi file sao lưu: {}", e))?;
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
            .map_err(|e| format!("Không thể đọc file sao lưu: {}", e))?;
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

    fn trigger_lan_sync_peer(&self, core: Arc<KotoJpCore>, peer_addr: String) {
        let tx = self.ev_tx.clone();
        let sig = self.sig_tx.clone();
        std::thread::spawn(move || {
            let res = core.sync_with_peer(peer_addr).map_err(|e| e.to_string());
            let _ = tx.send(PlatformEvent::LanSyncDone(res));
            let _ = sig.try_send(());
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
