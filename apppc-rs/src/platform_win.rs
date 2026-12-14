use crate::updater::{self, UpdaterState};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};
use kotojp_core::KotoJpCore;
use kotojp_ui::platform::{PlatformBridge, PlatformEvent, UpdateAvailableInfo, UpdateProgressInfo};
use muda::{Menu, MenuEvent, MenuItem};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use tray_icon::{Icon as TrayIconImg, TrayIcon, TrayIconBuilder};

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
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let target = parent.join("kotojp_data");
            let legacy = parent.join("nihongo_data");
            migrate_legacy_dir(&legacy, &target);
            if is_dir_writable(&target) {
                return target;
            }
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

pub fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../icons/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

struct TtsRequest {
    text: String,
    rate: f32,
}

pub struct WindowsSystemHooks {
    _tray: Option<TrayIcon>,
    _hotkey_mgr: Option<GlobalHotKeyManager>,
    hotkey_id: Option<u32>,
}

impl WindowsSystemHooks {
    pub fn init() -> Self {
        let mut tray = None;
        let open_i = MenuItem::with_id("open", "Mở KotoJP", true, None);
        let spot_i = MenuItem::with_id("spotlight", "Tra nhanh (Ctrl+Shift+J)", true, None);
        let quit_i = MenuItem::with_id("quit", "Thoát", true, None);
        if let Ok(menu) = Menu::with_items(&[&open_i, &spot_i, &quit_i]) {
            if let Ok(img) = image::load_from_memory(include_bytes!("../icons/tray-icon.png")) {
                let rgba = img.into_rgba8();
                let (w, h) = rgba.dimensions();
                if let Ok(icon) = TrayIconImg::from_rgba(rgba.into_raw(), w, h) {
                    tray = TrayIconBuilder::new()
                        .with_menu(Box::new(menu))
                        .with_tooltip("KotoJP (Ctrl+Shift+J)")
                        .with_icon(icon)
                        .build()
                        .ok();
                }
            }
        }

        let mut hotkey_mgr = None;
        let mut hotkey_id = None;
        if let Ok(mgr) = GlobalHotKeyManager::new() {
            let hk = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyJ);
            if mgr.register(hk).is_ok() {
                hotkey_id = Some(hk.id());
                hotkey_mgr = Some(mgr);
            }
        }

        Self {
            _tray: tray,
            _hotkey_mgr: hotkey_mgr,
            hotkey_id,
        }
    }

    pub fn poll_actions(&self, ctx: &egui::Context, ev_tx: &mpsc::Sender<PlatformEvent>) {
        if let Some(hk_id) = self.hotkey_id {
            while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
                if ev.id == hk_id && ev.state == global_hotkey::HotKeyState::Pressed {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    let _ = ev_tx.send(PlatformEvent::OpenSpotlight);
                }
            }
        }

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            match ev.id.0.as_str() {
                "open" => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                "spotlight" => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    let _ = ev_tx.send(PlatformEvent::OpenSpotlight);
                }
                "quit" => {
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    }
}

pub struct WindowsPlatformBridge {
    rt: Arc<tokio::runtime::Runtime>,
    updater: Arc<UpdaterState>,
    tts_tx: mpsc::Sender<TtsRequest>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    ev_rx: Mutex<mpsc::Receiver<PlatformEvent>>,
}

impl WindowsPlatformBridge {
    pub fn new(ev_tx: mpsc::Sender<PlatformEvent>, ev_rx: mpsc::Receiver<PlatformEvent>) -> Self {
        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .worker_threads(2)
                .build()
                .expect("tokio runtime"),
        );

        let (tts_tx, tts_rx) = mpsc::channel::<TtsRequest>();
        std::thread::spawn(move || tts_worker_loop(tts_rx));

        Self {
            rt,
            updater: Arc::new(UpdaterState::default()),
            tts_tx,
            ev_tx,
            ev_rx: Mutex::new(ev_rx),
        }
    }
}

fn tts_worker_loop(rx: mpsc::Receiver<TtsRequest>) {
    let mut current_child: Option<std::process::Child> = None;
    while let Ok(mut req) = rx.recv() {
        // Coalesce rapid clicks so only the latest phrase speaks
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        if let Some(mut ch) = current_child.take() {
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
            {
                current_child = Some(child);
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = req;
    }
}

impl PlatformBridge for WindowsPlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32) {
        if text.trim().is_empty() {
            return;
        }
        let _ = self.tts_tx.send(TtsRequest {
            text: text.to_string(),
            rate,
        });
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

    fn copy_to_clipboard(&self, ctx: &egui::Context, text: &str) {
        ctx.copy_text(text.to_owned());
    }

    fn app_version(&self) -> String {
        updater::CURRENT_VERSION.to_string()
    }

    fn trigger_check_update(&self, ctx: &egui::Context) {
        let updater = Arc::clone(&self.updater);
        let tx = self.ev_tx.clone();
        let ctx_c = ctx.clone();
        self.rt.spawn(async move {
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
            ctx_c.request_repaint();
        });
    }

    fn trigger_install_update(&self, ctx: &egui::Context, core: Arc<KotoJpCore>) {
        let updater = Arc::clone(&self.updater);
        let tx = self.ev_tx.clone();
        let ctx_c = ctx.clone();
        self.rt.spawn(async move {
            let tx_p = tx.clone();
            let ctx_p = ctx_c.clone();
            let cb = Arc::new(move |ev: updater::UpdateProgressEvent| {
                let _ = tx_p.send(PlatformEvent::UpdateProgress(UpdateProgressInfo {
                    stage: ev.stage,
                    downloaded: ev.downloaded,
                    total: ev.total,
                    percent: ev.percent,
                    message: ev.message,
                }));
                ctx_p.request_repaint();
            });
            if let Err(err) = updater::download_and_apply_update(core, &updater, cb).await {
                let _ = tx.send(PlatformEvent::UpdateInstallError(err));
                ctx_c.request_repaint();
            }
        });
    }

    fn trigger_lan_sync_peer(&self, ctx: &egui::Context, core: Arc<KotoJpCore>, peer_addr: String) {
        let tx = self.ev_tx.clone();
        let ctx_c = ctx.clone();
        std::thread::spawn(move || {
            let res = core.sync_with_peer(peer_addr).map_err(|e| e.to_string());
            let _ = tx.send(PlatformEvent::LanSyncDone(res));
            ctx_c.request_repaint();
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
}
