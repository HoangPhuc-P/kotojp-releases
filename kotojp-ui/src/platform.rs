use kotojp_core::KotoJpCore;
use kotojp_core::models::SyncResult;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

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
    ActivateWindow,
    QuitApp,
    UpdateCheckDone(Result<UpdateAvailableInfo, String>),
    UpdateProgress(UpdateProgressInfo),
    UpdateInstallError(String),
    LanSyncDone(Result<SyncResult, String>),
    LanServerStarted(Result<String, String>),
}

/// Platform capabilities implemented natively by the host (Windows Desktop / Headless test).
pub trait PlatformBridge: Send + Sync {
    fn speak_japanese(&self, text: &str, rate: f32);
    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String>;
    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String>;
    fn app_version(&self) -> String;
    fn trigger_check_update(&self);
    fn trigger_install_update(&self, core: Arc<KotoJpCore>);
    fn trigger_lan_sync_peer(&self, core: Arc<KotoJpCore>, peer_addr: String);
    fn poll_events(&self) -> Vec<PlatformEvent>;
    /// Optional event-driven wakeup signal fired whenever a new `PlatformEvent` is queued.
    fn event_signal(&self) -> Option<async_channel::Receiver<()>> {
        None
    }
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

    fn app_version(&self) -> String {
        if self.version.is_empty() {
            "2.7.0".to_string()
        } else {
            self.version.clone()
        }
    }

    fn trigger_check_update(&self) {}
    fn trigger_install_update(&self, _core: Arc<KotoJpCore>) {}
    fn trigger_lan_sync_peer(&self, _core: Arc<KotoJpCore>, _peer_addr: String) {}

    fn poll_events(&self) -> Vec<PlatformEvent> {
        Vec::new()
    }
}

pub type MockImportResultSlot = Arc<Mutex<Result<Option<(String, String)>, String>>>;

/// Shared mock recorder & event injector for exhaustive UX/UI E2E tests.
#[derive(Clone)]
pub struct MockPlatformState {
    pub spoken: Arc<Mutex<Vec<(String, f32)>>>,
    pub exported_payloads: Arc<Mutex<Vec<(String, String)>>>,
    pub next_export_result: Arc<Mutex<Result<Option<String>, String>>>,
    pub next_import_result: MockImportResultSlot,
    pub check_update_calls: Arc<Mutex<usize>>,
    pub install_update_calls: Arc<Mutex<usize>>,
    pub lan_sync_calls: Arc<Mutex<Vec<String>>>,
    pub events: Arc<Mutex<VecDeque<PlatformEvent>>>,
}

impl Default for MockPlatformState {
    fn default() -> Self {
        Self::new()
    }
}

impl MockPlatformState {
    pub fn new() -> Self {
        Self {
            spoken: Arc::new(Mutex::new(Vec::new())),
            exported_payloads: Arc::new(Mutex::new(Vec::new())),
            next_export_result: Arc::new(Mutex::new(Ok(Some("mock_backup.kotojp".into())))),
            next_import_result: Arc::new(Mutex::new(Ok(None))),
            check_update_calls: Arc::new(Mutex::new(0)),
            install_update_calls: Arc::new(Mutex::new(0)),
            lan_sync_calls: Arc::new(Mutex::new(Vec::new())),
            events: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    pub fn push_event(&self, ev: PlatformEvent) {
        if let Ok(mut q) = self.events.lock() {
            q.push_back(ev);
        }
    }

    pub fn spoken_calls(&self) -> Vec<(String, f32)> {
        self.spoken.lock().map(|v| v.clone()).unwrap_or_default()
    }
}

pub struct MockPlatformBridge {
    pub version: String,
    pub state: MockPlatformState,
}

impl MockPlatformBridge {
    pub fn new(state: MockPlatformState) -> Self {
        Self {
            version: "2.7.0".into(),
            state,
        }
    }
}

impl PlatformBridge for MockPlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32) {
        if let Ok(mut s) = self.state.spoken.lock() {
            s.push((text.to_string(), rate));
        }
    }

    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        if let Ok(mut ex) = self.state.exported_payloads.lock() {
            ex.push((default_name.to_string(), content.to_string()));
        }
        self.state.next_export_result.lock().unwrap().clone()
    }

    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String> {
        self.state.next_import_result.lock().unwrap().clone()
    }

    fn app_version(&self) -> String {
        self.version.clone()
    }

    fn trigger_check_update(&self) {
        if let Ok(mut c) = self.state.check_update_calls.lock() {
            *c += 1;
        }
    }

    fn trigger_install_update(&self, _core: Arc<KotoJpCore>) {
        if let Ok(mut c) = self.state.install_update_calls.lock() {
            *c += 1;
        }
    }

    fn trigger_lan_sync_peer(&self, _core: Arc<KotoJpCore>, peer_addr: String) {
        if let Ok(mut calls) = self.state.lan_sync_calls.lock() {
            calls.push(peer_addr);
        }
    }

    fn poll_events(&self) -> Vec<PlatformEvent> {
        let mut out = Vec::new();
        if let Ok(mut q) = self.state.events.lock() {
            while let Some(ev) = q.pop_front() {
                out.push(ev);
            }
        }
        out
    }
}
