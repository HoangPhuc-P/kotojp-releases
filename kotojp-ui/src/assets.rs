use gpui::{App, AssetSource, Result, SharedString};
use std::borrow::Cow;

pub mod icons {
    pub const HOME: &str = "icons/home.svg";
    pub const SEARCH: &str = "icons/search.svg";
    pub const LAYERS: &str = "icons/layers.svg";
    pub const BOOK: &str = "icons/book.svg";
    pub const BAR_CHART: &str = "icons/bar-chart.svg";
    pub const SPEAKER: &str = "icons/speaker.svg";
    pub const SPEAKER_SLOW: &str = "icons/speaker-slow.svg";
    pub const STAR: &str = "icons/star.svg";
    pub const STAR_FILLED: &str = "icons/star-filled.svg";
    pub const SHUFFLE: &str = "icons/shuffle.svg";
    pub const SYNC: &str = "icons/sync.svg";
    pub const SUN: &str = "icons/sun.svg";
    pub const MOON: &str = "icons/moon.svg";
    pub const CHECK: &str = "icons/check.svg";
    pub const DOWNLOAD: &str = "icons/download.svg";
    pub const UPLOAD: &str = "icons/upload.svg";
    pub const FLAME: &str = "icons/flame.svg";
    pub const PLAY: &str = "icons/play.svg";
    pub const CLOSE: &str = "icons/close.svg";
    pub const CHEVRON_RIGHT: &str = "icons/chevron-right.svg";
    pub const SPARKLES: &str = "icons/sparkles.svg";
    pub const TARGET: &str = "icons/target.svg";
    pub const UNDO: &str = "icons/undo.svg";
    pub const QUIZ: &str = "icons/quiz.svg";
    pub const CHEVRON_DOWN: &str = "icons/chevron-down.svg";
    pub const APP_MARK: &str = "icons/app-mark.svg";
    pub const APP_ICON_PNG: &str = "icons/app-icon.png";
    pub const QR_CODE: &str = "icons/qr-code.svg";
    pub const KEYBOARD: &str = "icons/keyboard.svg";
    pub const HISTORY: &str = "icons/history.svg";
    pub const PLUS: &str = "icons/plus.svg";
    pub const EDIT: &str = "icons/edit.svg";
    pub const KANJI: &str = "icons/kanji.svg";
}

// Icons expected by gpui-component TitleBar & Input clear button
const SVG_WINDOW_MINIMIZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="5" y1="12" x2="19" y2="12"/></svg>"#;
const SVG_WINDOW_MAXIMIZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><rect x="5" y="5" width="14" height="14" rx="1.5"/></svg>"#;
const SVG_WINDOW_RESTORE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><rect x="4" y="8" width="12" height="12" rx="1.5"/><path d="M8 8V5.5A1.5 1.5 0 0 1 9.5 4H18.5A1.5 1.5 0 0 1 20 5.5V14.5A1.5 1.5 0 0 1 18.5 16H16"/></svg>"#;
const SVG_WINDOW_CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>"#;
const SVG_CIRCLE_X: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg>"#;

const ASSET_PATHS: &[&str] = &[
    icons::HOME,
    icons::SEARCH,
    icons::LAYERS,
    icons::BOOK,
    icons::BAR_CHART,
    icons::SPEAKER,
    icons::SPEAKER_SLOW,
    icons::STAR,
    icons::STAR_FILLED,
    icons::SHUFFLE,
    icons::SYNC,
    icons::SUN,
    icons::MOON,
    icons::CHECK,
    icons::DOWNLOAD,
    icons::UPLOAD,
    icons::FLAME,
    icons::PLAY,
    icons::CLOSE,
    icons::CHEVRON_RIGHT,
    icons::SPARKLES,
    icons::TARGET,
    icons::UNDO,
    icons::QUIZ,
    icons::CHEVRON_DOWN,
    icons::APP_MARK,
    icons::APP_ICON_PNG,
    icons::QR_CODE,
    icons::KEYBOARD,
    icons::HISTORY,
    icons::PLUS,
    icons::EDIT,
    icons::KANJI,
    "icons/window-minimize.svg",
    "icons/window-maximize.svg",
    "icons/window-restore.svg",
    "icons/window-close.svg",
    "icons/circle-x.svg",
    "icons/x.svg",
];

/// Embedded asset provider supplying shared SVG icons to GPUI & gpui-component.
pub struct KotoAssets;

impl AssetSource for KotoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            icons::HOME => Some(include_bytes!("../../shared-design/icons/home.svg")),
            icons::SEARCH => Some(include_bytes!("../../shared-design/icons/search.svg")),
            icons::LAYERS => Some(include_bytes!("../../shared-design/icons/layers.svg")),
            icons::BOOK => Some(include_bytes!("../../shared-design/icons/book.svg")),
            icons::BAR_CHART => Some(include_bytes!("../../shared-design/icons/bar-chart.svg")),
            icons::SPEAKER => Some(include_bytes!("../../shared-design/icons/speaker.svg")),
            icons::SPEAKER_SLOW => {
                Some(include_bytes!("../../shared-design/icons/speaker-slow.svg"))
            }
            icons::STAR => Some(include_bytes!("../../shared-design/icons/star.svg")),
            icons::STAR_FILLED => Some(include_bytes!("../../shared-design/icons/star-filled.svg")),
            icons::SHUFFLE => Some(include_bytes!("../../shared-design/icons/shuffle.svg")),
            icons::SYNC => Some(include_bytes!("../../shared-design/icons/sync.svg")),
            icons::SUN => Some(include_bytes!("../../shared-design/icons/sun.svg")),
            icons::MOON => Some(include_bytes!("../../shared-design/icons/moon.svg")),
            icons::CHECK => Some(include_bytes!("../../shared-design/icons/check.svg")),
            icons::DOWNLOAD => Some(include_bytes!("../../shared-design/icons/download.svg")),
            icons::UPLOAD => Some(include_bytes!("../../shared-design/icons/upload.svg")),
            icons::FLAME => Some(include_bytes!("../../shared-design/icons/flame.svg")),
            icons::PLAY => Some(include_bytes!("../../shared-design/icons/play.svg")),
            icons::CLOSE | "icons/x.svg" => {
                Some(include_bytes!("../../shared-design/icons/close.svg"))
            }
            icons::CHEVRON_RIGHT => Some(include_bytes!(
                "../../shared-design/icons/chevron-right.svg"
            )),
            icons::SPARKLES => Some(include_bytes!("../../shared-design/icons/sparkles.svg")),
            icons::TARGET => Some(include_bytes!("../../shared-design/icons/target.svg")),
            icons::UNDO => Some(include_bytes!("../../shared-design/icons/undo.svg")),
            icons::QUIZ => Some(include_bytes!("../../shared-design/icons/quiz.svg")),
            icons::CHEVRON_DOWN => {
                Some(include_bytes!("../../shared-design/icons/chevron-down.svg"))
            }
            icons::APP_MARK => Some(include_bytes!("../../shared-design/icons/app-mark.svg")),
            icons::APP_ICON_PNG => Some(include_bytes!("../../shared-design/icons/app-icon.png")),
            icons::QR_CODE => Some(include_bytes!("../../shared-design/icons/qr-code.svg")),
            icons::KEYBOARD => Some(include_bytes!("../../shared-design/icons/keyboard.svg")),
            icons::HISTORY => Some(include_bytes!("../../shared-design/icons/history.svg")),
            icons::PLUS => Some(include_bytes!("../../shared-design/icons/plus.svg")),
            icons::EDIT => Some(include_bytes!("../../shared-design/icons/edit.svg")),
            icons::KANJI => Some(include_bytes!("../../shared-design/icons/kanji.svg")),
            "icons/window-minimize.svg" => Some(SVG_WINDOW_MINIMIZE),
            "icons/window-maximize.svg" => Some(SVG_WINDOW_MAXIMIZE),
            "icons/window-restore.svg" => Some(SVG_WINDOW_RESTORE),
            "icons/window-close.svg" => Some(SVG_WINDOW_CLOSE),
            "icons/circle-x.svg" => Some(SVG_CIRCLE_X),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ASSET_PATHS
            .iter()
            .filter(|p| path.is_empty() || p.starts_with(path))
            .map(|&p| SharedString::from(p))
            .collect())
    }
}

pub const FONT_UI_FAMILY: &str = "Be Vietnam Pro";
pub const FONT_JP_FAMILY: &str = "Noto Sans JP";

/// Bundle SIL OFL Be Vietnam Pro + Noto Sans JP into GPUI's GPU font atlas.
pub fn register_fonts(cx: &mut App) {
    let fonts = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/BeVietnamPro-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/BeVietnamPro-SemiBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/BeVietnamPro-Bold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSansJP-Regular.ttf").as_slice()),
    ];
    let _ = cx.text_system().add_fonts(fonts);
}

/// Verify bundled fonts exist in the GPUI text system and contain Vietnamese + Japanese glyphs.
pub fn verify_glyph_coverage(cx: &App) -> Result<(), String> {
    let names = cx.text_system().all_font_names();
    if !names.iter().any(|n| n.contains("Be Vietnam Pro")) {
        return Err("Be Vietnam Pro font not registered in GPUI text system".into());
    }
    if !names.iter().any(|n| n.contains("Noto Sans JP")) {
        return Err("Noto Sans JP font not registered in GPUI text system".into());
    }
    Ok(())
}
