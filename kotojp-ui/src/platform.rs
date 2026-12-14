use kotojp_core::models::SyncResult;
use kotojp_core::KotoJpCore;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct UpdateProgressInfo {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct UpdateAvailableInfo {
    pub current_version: String,
    pub latest_version: String,
    pub size_bytes: u64,
    pub release_notes: String,
    pub verified: bool,
    pub up_to_date: bool,
}

#[derive(Clone, Debug)]
pub enum PlatformEvent {
    OpenSpotlight,
    UpdateCheckDone(Result<UpdateAvailableInfo, String>),
    UpdateProgress(UpdateProgressInfo),
    UpdateInstallError(String),
    LanSyncDone(Result<SyncResult, String>),
    LanServerStarted(Result<String, String>),
}

/// Platform capabilities implemented natively by the host (Windows Desktop / Android / Headless test).
pub trait PlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32);
    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String>;
    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String>;
    fn copy_to_clipboard(&self, ctx: &egui::Context, text: &str);
    fn app_version(&self) -> String;
    fn trigger_check_update(&self, ctx: &egui::Context);
    fn trigger_install_update(&self, ctx: &egui::Context, core: Arc<KotoJpCore>);
    fn trigger_lan_sync_peer(&self, ctx: &egui::Context, core: Arc<KotoJpCore>, peer_addr: String);
    fn poll_events(&self) -> Vec<PlatformEvent>;
}

/// Headless / default no-op bridge for unit tests and `--self-test`.
#[derive(Default)]
pub struct NoopPlatformBridge {
    pub version: String,
}

impl PlatformBridge for NoopPlatformBridge {
    fn speak_japanese(&self, _text: &str, _rate: f32) {}

    fn export_backup_dialog(
        &self,
        _default_name: &str,
        _content: &str,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String> {
        Ok(None)
    }

    fn copy_to_clipboard(&self, ctx: &egui::Context, text: &str) {
        ctx.copy_text(text.to_owned());
    }

    fn app_version(&self) -> String {
        if self.version.is_empty() {
            "2.5.0".to_string()
        } else {
            self.version.clone()
        }
    }

    fn trigger_check_update(&self, _ctx: &egui::Context) {}
    fn trigger_install_update(&self, _ctx: &egui::Context, _core: Arc<KotoJpCore>) {}
    fn trigger_lan_sync_peer(
        &self,
        _ctx: &egui::Context,
        _core: Arc<KotoJpCore>,
        _peer_addr: String,
    ) {
    }

    fn poll_events(&self) -> Vec<PlatformEvent> {
        Vec::new()
    }
}
