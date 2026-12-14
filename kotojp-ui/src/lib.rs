pub mod app;
pub mod components;
pub mod fonts;
pub mod icons;
pub mod overlays;
pub mod platform;
pub mod screens;
pub mod state;
pub mod theme;

pub use app::KotoApp;
pub use fonts::{install_fonts, verify_glyph_coverage};
pub use platform::{NoopPlatformBridge, PlatformBridge, PlatformEvent};
pub use state::{AppTab, KotoUiState};
pub use theme::{KotoTheme, ThemeMode};

/// Run a deterministic headless `egui::Context` smoke test across all 5 tabs
/// at both Desktop (`1280x800`) and Mobile (`390x844`) viewport sizes.
pub fn run_headless_smoke_test(
    core: std::sync::Arc<kotojp_core::KotoJpCore>,
) -> Result<(), String> {
    let ctx = egui::Context::default();
    install_fonts(&ctx);

    let mut app = KotoApp::new_headless(core, Box::new(NoopPlatformBridge::default()));

    for (label, size) in [("desktop", [1280.0, 800.0]), ("mobile", [390.0, 844.0])] {
        for tab in AppTab::ALL {
            app.state.active_tab = tab;
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(size[0], size[1]),
                )),
                ..Default::default()
            };
            let out = ctx.run(raw, |ctx| {
                app.ui_frame(ctx);
            });
            if out.shapes.is_empty() {
                return Err(format!(
                    "Headless render produced 0 shapes on {} tab {:?}",
                    label, tab
                ));
            }
        }
    }

    verify_glyph_coverage(&ctx)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kotojp_core::KotoJpCore;
    use std::sync::Arc;

    #[test]
    fn test_headless_ui_all_tabs_desktop_and_mobile() {
        let core = Arc::new(KotoJpCore::open(":memory:".into()).expect("open mem db"));
        let vocab_json = include_str!("../../vocab_data.json");
        let kanji_json = include_str!("../../kotojp-core/data/kanji_n3_soumatome.json");
        core.import_vocab_json(vocab_json.to_string()).unwrap();
        core.import_kanji_json(kanji_json.to_string()).unwrap();

        run_headless_smoke_test(core).expect("headless smoke test");
    }
}
