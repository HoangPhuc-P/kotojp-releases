use crate::lan_sync::LanSyncHandle;
use crate::updater::{self, UpdaterState};
use kotojp_core::KotoJpCore;
use kotojp_ui::platform::{PlatformBridge, PlatformEvent, UpdateAvailableInfo, UpdateProgressInfo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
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
    hotkey_thread_id: Arc<AtomicU32>,
    lan_sync: Arc<LanSyncHandle>,
}

impl WindowsShutdownHandle {
    /// Cleanly terminate the warm TTS worker thread, global hotkey thread, and LAN sync server.
    pub fn shutdown(&self) {
        self.lan_sync.stop();
        stop_global_hotkey_thread(&self.hotkey_thread_id);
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
    hotkey_enabled: Arc<AtomicBool>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    ev_rx: Mutex<mpsc::Receiver<PlatformEvent>>,
    sig_tx: async_channel::Sender<()>,
    sig_rx: Mutex<Option<async_channel::Receiver<()>>>,
}

impl WindowsPlatformBridge {
    pub fn new(ev_tx: mpsc::Sender<PlatformEvent>, ev_rx: mpsc::Receiver<PlatformEvent>) -> Self {
        let (sig_tx, sig_rx) = async_channel::bounded(1);
        let hotkey_enabled = Arc::new(AtomicBool::new(true));
        let hotkey_thread_id = Arc::new(AtomicU32::new(0));
        let lan_sync = Arc::new(LanSyncHandle::default());
        spawn_global_hotkey_thread(
            ev_tx.clone(),
            sig_tx.clone(),
            Arc::clone(&hotkey_enabled),
            Arc::clone(&hotkey_thread_id),
        );
        Self {
            rt: OnceLock::new(),
            updater: Arc::new(UpdaterState::default()),
            shutdown: WindowsShutdownHandle {
                tts_tx: Arc::new(Mutex::new(None)),
                tts_state: Arc::new(Mutex::new(TtsGuard::default())),
                hotkey_thread_id,
                lan_sync,
            },
            hotkey_enabled,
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

    fn set_global_hotkey_enabled(&self, enabled: bool) {
        self.hotkey_enabled.store(enabled, Ordering::Relaxed);
    }

    fn start_lan_sync(&self, core: Arc<KotoJpCore>) {
        self.shutdown.lan_sync.start(
            self.runtime(),
            core,
            self.ev_tx.clone(),
            self.sig_tx.clone(),
        );
    }

    fn stop_lan_sync(&self) {
        self.shutdown.lan_sync.stop();
    }
}

#[cfg(target_os = "windows")]
fn read_short_clipboard_text() -> Option<String> {
    use std::ffi::c_void;
    const CF_UNICODETEXT: u32 = 13;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(hwnd: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(uformat: u32) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(hmem: *mut c_void) -> *mut u16;
        fn GlobalUnlock(hmem: *mut c_void) -> i32;
    }

    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        let result = if handle.is_null() {
            None
        } else {
            let ptr = GlobalLock(handle);
            if ptr.is_null() {
                None
            } else {
                let mut len = 0usize;
                while len < 128 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                let text = String::from_utf16_lossy(slice);
                GlobalUnlock(handle);
                let trimmed = text.trim();
                if !trimmed.is_empty()
                    && trimmed.chars().count() <= 64
                    && !trimmed.contains('\n')
                    && !trimmed.contains('\r')
                {
                    Some(trimmed.to_string())
                } else {
                    None
                }
            }
        };
        CloseClipboard();
        result
    }
}

#[cfg(target_os = "windows")]
fn bring_process_window_to_front() {
    use std::ffi::c_void;
    const SW_RESTORE: i32 = 9;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(
            cb: unsafe extern "system" fn(*mut c_void, isize) -> i32,
            lparam: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }

    unsafe extern "system" fn enum_cb(hwnd: *mut c_void, lparam: isize) -> i32 {
        let target_pid = lparam as u32;
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == target_pid && IsWindowVisible(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
                return 0;
            }
        }
        1
    }

    unsafe {
        let pid = GetCurrentProcessId();
        EnumWindows(enum_cb, pid as isize);
    }
}

#[cfg(target_os = "windows")]
fn spawn_global_hotkey_thread(
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
    enabled: Arc<AtomicBool>,
    thread_id_slot: Arc<AtomicU32>,
) {
    #[repr(C)]
    struct Msg {
        hwnd: *mut std::ffi::c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    const MOD_CONTROL: u32 = 0x0002;
    const MOD_SHIFT: u32 = 0x0004;
    const MOD_NOREPEAT: u32 = 0x4000;
    const VK_J: u32 = 0x4A;
    const WM_HOTKEY: u32 = 0x0312;
    const HOTKEY_ID: i32 = 0x4B54;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterHotKey(hwnd: *mut std::ffi::c_void, id: i32, fs_modifiers: u32, vk: u32) -> i32;
        fn UnregisterHotKey(hwnd: *mut std::ffi::c_void, id: i32) -> i32;
        fn GetMessageW(
            lp_msg: *mut Msg,
            hwnd: *mut std::ffi::c_void,
            wmsg_filter_min: u32,
            wmsg_filter_max: u32,
        ) -> i32;
    }

    std::thread::spawn(move || unsafe {
        let tid = GetCurrentThreadId();
        thread_id_slot.store(tid, Ordering::Relaxed);
        if RegisterHotKey(
            std::ptr::null_mut(),
            HOTKEY_ID,
            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
            VK_J,
        ) == 0
        {
            thread_id_slot.store(0, Ordering::Relaxed);
            return;
        }
        let mut msg = Msg {
            hwnd: std::ptr::null_mut(),
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            pt_x: 0,
            pt_y: 0,
        };
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY
                && msg.wparam == HOTKEY_ID as usize
                && enabled.load(Ordering::Relaxed)
            {
                let clip = read_short_clipboard_text();
                bring_process_window_to_front();
                let _ = ev_tx.send(PlatformEvent::OpenQuickLookup(clip));
                let _ = sig_tx.try_send(());
            }
        }
        UnregisterHotKey(std::ptr::null_mut(), HOTKEY_ID);
        thread_id_slot.store(0, Ordering::Relaxed);
    });
}

#[cfg(target_os = "windows")]
fn stop_global_hotkey_thread(thread_id_slot: &AtomicU32) {
    const WM_QUIT: u32 = 0x0012;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn PostThreadMessageW(id_thread: u32, msg: u32, wparam: usize, lparam: isize) -> i32;
    }
    let tid = thread_id_slot.swap(0, Ordering::Relaxed);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn spawn_global_hotkey_thread(
    _ev_tx: mpsc::Sender<PlatformEvent>,
    _sig_tx: async_channel::Sender<()>,
    _enabled: Arc<AtomicBool>,
    _thread_id_slot: Arc<AtomicU32>,
) {
}

#[cfg(not(target_os = "windows"))]
fn stop_global_hotkey_thread(_thread_id_slot: &AtomicU32) {}
