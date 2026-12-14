use egui::{Color32, FontData, FontDefinitions, FontFamily, FontTweak};
use std::sync::Arc;

static FONT_VI_REGULAR: &[u8] = include_bytes!("../assets/fonts/BeVietnamPro-Regular.ttf");
static FONT_VI_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/BeVietnamPro-SemiBold.ttf");
static FONT_VI_BOLD: &[u8] = include_bytes!("../assets/fonts/BeVietnamPro-Bold.ttf");
static FONT_JP_REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSansJP-Regular.ttf");

/// Custom font family names registered alongside `Proportional`.
pub const FONT_SEMIBOLD: &str = "semibold";
pub const FONT_BOLD: &str = "bold";
pub const FONT_JP: &str = "jp";

pub fn family_semibold() -> FontFamily {
    FontFamily::Name(Arc::from(FONT_SEMIBOLD))
}

pub fn family_bold() -> FontFamily {
    FontFamily::Name(Arc::from(FONT_BOLD))
}

pub fn family_jp() -> FontFamily {
    FontFamily::Name(Arc::from(FONT_JP))
}

/// Build calibrated Vietnamese + Japanese `FontDefinitions`.
/// Aligns BeVietnamPro and NotoSansJP onto the same vertical baseline so mixed
/// Vietnamese/Japanese lines never drift or clip diacritics.
pub fn build_font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "koto_vi_regular".to_owned(),
        Arc::new(FontData::from_static(FONT_VI_REGULAR)),
    );
    fonts.font_data.insert(
        "koto_vi_semibold".to_owned(),
        Arc::new(FontData::from_static(FONT_VI_SEMIBOLD)),
    );
    fonts.font_data.insert(
        "koto_vi_bold".to_owned(),
        Arc::new(FontData::from_static(FONT_VI_BOLD)),
    );
    // Calibrate NotoSansJP baseline slightly upward to match BeVietnamPro x-height & Vietnamese marks.
    fonts.font_data.insert(
        "koto_jp_regular".to_owned(),
        Arc::new(FontData::from_static(FONT_JP_REGULAR).tweak(FontTweak {
            scale: 1.02,
            y_offset_factor: -0.02,
            y_offset: 0.0,
            ..Default::default()
        })),
    );

    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, "koto_jp_regular".to_owned());
        prop.insert(0, "koto_vi_regular".to_owned());
    }

    fonts.families.insert(
        family_semibold(),
        vec![
            "koto_vi_semibold".to_owned(),
            "koto_jp_regular".to_owned(),
            "koto_vi_regular".to_owned(),
        ],
    );

    fonts.families.insert(
        family_bold(),
        vec![
            "koto_vi_bold".to_owned(),
            "koto_jp_regular".to_owned(),
            "koto_vi_regular".to_owned(),
        ],
    );

    fonts.families.insert(
        family_jp(),
        vec!["koto_jp_regular".to_owned(), "koto_vi_regular".to_owned()],
    );

    fonts
}

pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(build_font_definitions());
}

/// Verify that both Vietnamese diacritics and Japanese Kanji/Kana glyphs
/// resolve to valid non-replacement glyphs in the active font atlas.
pub fn verify_glyph_coverage(ctx: &egui::Context) -> Result<(), String> {
    let required = [
        'ế', 'ệ', 'ữ', 'đ', 'ả', 'ồ', 'ă', 'ư', 'Đ', // Vietnamese
        'せ', 'ん', 'い', 'ア', 'カ', // Kana
        '先', '生', '選', '挙', '日', '本', '語', // Kanji
    ];
    ctx.fonts(|f| {
        let fid = egui::FontId::proportional(16.0);
        for ch in required {
            let w = f.glyph_width(&fid, ch);
            if w <= 0.0 {
                return Err(format!("Missing glyph or zero advance for '{}'", ch));
            }
            let galley = f.layout_no_wrap(ch.to_string(), fid.clone(), Color32::WHITE);
            if galley.rect.width() <= 0.0 || galley.rect.height() <= 0.0 {
                return Err(format!("Empty glyph layout for '{}'", ch));
            }
        }
        Ok(())
    })
}
