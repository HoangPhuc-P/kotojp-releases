pub mod app;
pub mod assets;
pub mod components;
pub mod overlays;
pub mod platform;
pub mod screens;
pub mod state;
pub mod theme;

pub use app::KotoAppView;
pub use assets::{KotoAssets, register_fonts, verify_glyph_coverage};
pub use platform::{
    MockPlatformBridge, MockPlatformState, NoopPlatformBridge, PlatformBridge, PlatformEvent,
};
pub use state::{AppTab, CourseSubTab, DictSubMode, KotoUiState, PracticeSubMode, UpdatePhase};
pub use theme::{KotoTheme, ThemeMode, contrast_ratio, sync_gpui_component_theme};
