use crate::assets::FONT_UI_FAMILY;
use gpui::{App, Hsla, Window, px, rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct KotoTheme {
    pub mode: ThemeMode,
    pub background: Hsla,
    pub surface: Hsla,
    pub surface_var: Hsla,
    pub surface_elevated: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub primary: Hsla,
    pub primary_button: Hsla,
    pub primary_hover: Hsla,
    pub primary_soft: Hsla,
    pub on_primary: Hsla,
    pub on_primary_soft: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
    pub on_accent_soft: Hsla,
    pub again: Hsla,
    pub again_bg: Hsla,
    pub again_fg: Hsla,
    pub hard: Hsla,
    pub hard_bg: Hsla,
    pub hard_fg: Hsla,
    pub good: Hsla,
    pub good_bg: Hsla,
    pub good_fg: Hsla,
    pub easy: Hsla,
    pub easy_bg: Hsla,
    pub easy_fg: Hsla,
    pub favorite: Hsla,
    pub n5_bg: Hsla,
    pub n5_fg: Hsla,
    pub n4_bg: Hsla,
    pub n4_fg: Hsla,
    pub heatmap: [Hsla; 5],
}

#[inline]
fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

pub mod light_hex {
    pub const BACKGROUND: u32 = 0xEEF2F7;
    pub const SURFACE: u32 = 0xFFFFFF;
    pub const SURFACE_VARIANT: u32 = 0xE2E8F0;
    pub const SURFACE_ELEVATED: u32 = 0xFFFFFF;
    pub const BORDER: u32 = 0x94A3B8;
    pub const BORDER_STRONG: u32 = 0x64748B;
    pub const TEXT_PRIMARY: u32 = 0x090E1A;
    pub const TEXT_SECONDARY: u32 = 0x1E293B;
    pub const TEXT_MUTED: u32 = 0x3F4F66;
    pub const PRIMARY: u32 = 0x4338CA;
    pub const PRIMARY_BUTTON: u32 = 0x4338CA;
    pub const PRIMARY_HOVER: u32 = 0x3730A3;
    pub const PRIMARY_SOFT: u32 = 0xDCE4FF;
    pub const ON_PRIMARY: u32 = 0xFFFFFF;
    pub const ON_PRIMARY_SOFT: u32 = 0x1E1B4B;
    pub const ACCENT: u32 = 0xBE123C;
    pub const ACCENT_SOFT: u32 = 0xFFE4E6;
    pub const ON_ACCENT_SOFT: u32 = 0x881337;
    pub const AGAIN: u32 = 0xDC2626;
    pub const AGAIN_BG: u32 = 0xFEE2E2;
    pub const AGAIN_FG: u32 = 0x991B1B;
    pub const HARD: u32 = 0xB45309;
    pub const HARD_BG: u32 = 0xFEF3C7;
    pub const HARD_FG: u32 = 0x78350F;
    pub const GOOD: u32 = 0x047857;
    pub const GOOD_BG: u32 = 0xD1FAE5;
    pub const GOOD_FG: u32 = 0x064E3B;
    pub const EASY: u32 = 0x4338CA;
    pub const EASY_BG: u32 = 0xDCE4FF;
    pub const EASY_FG: u32 = 0x1E1B4B;
    pub const FAVORITE: u32 = 0xB45309;
    pub const N5_BG: u32 = 0xDCFCE7;
    pub const N5_FG: u32 = 0x14532D;
    pub const N4_BG: u32 = 0xE0F2FE;
    pub const N4_FG: u32 = 0x0C4A6E;
    pub const HEATMAP: [u32; 5] = [0xCBD5E1, 0xA5B4FC, 0x6366F1, 0x4338CA, 0x312E81];
}

pub mod dark_hex {
    pub const BACKGROUND: u32 = 0x060A14;
    pub const SURFACE: u32 = 0x111827;
    pub const SURFACE_VARIANT: u32 = 0x1B2538;
    pub const SURFACE_ELEVATED: u32 = 0x1E293B;
    pub const BORDER: u32 = 0x334155;
    pub const BORDER_STRONG: u32 = 0x64748B;
    pub const TEXT_PRIMARY: u32 = 0xFFFFFF;
    pub const TEXT_SECONDARY: u32 = 0xE2E8F0;
    pub const TEXT_MUTED: u32 = 0xCBD5E1;
    pub const PRIMARY: u32 = 0x818CF8;
    pub const PRIMARY_BUTTON: u32 = 0x4F46E5;
    pub const PRIMARY_HOVER: u32 = 0x6366F1;
    pub const PRIMARY_SOFT: u32 = 0x2E2A72;
    pub const ON_PRIMARY: u32 = 0xFFFFFF;
    pub const ON_PRIMARY_SOFT: u32 = 0xEEF2FF;
    pub const ACCENT: u32 = 0xFB7185;
    pub const ACCENT_SOFT: u32 = 0x6B122B;
    pub const ON_ACCENT_SOFT: u32 = 0xFFE4E6;
    pub const AGAIN: u32 = 0xF87171;
    pub const AGAIN_BG: u32 = 0x5C1414;
    pub const AGAIN_FG: u32 = 0xFECACA;
    pub const HARD: u32 = 0xFBBF24;
    pub const HARD_BG: u32 = 0x5C320A;
    pub const HARD_FG: u32 = 0xFDE68A;
    pub const GOOD: u32 = 0x34D399;
    pub const GOOD_BG: u32 = 0x064E3B;
    pub const GOOD_FG: u32 = 0xA7F3D0;
    pub const EASY: u32 = 0x818CF8;
    pub const EASY_BG: u32 = 0x2E2A72;
    pub const EASY_FG: u32 = 0xE0E7FF;
    pub const FAVORITE: u32 = 0xFBBF24;
    pub const N5_BG: u32 = 0x0D4A2E;
    pub const N5_FG: u32 = 0xBBF7D0;
    pub const N4_BG: u32 = 0x0A3E5E;
    pub const N4_FG: u32 = 0xBAE6FD;
    pub const HEATMAP: [u32; 5] = [0x1E293B, 0x312E81, 0x4F46E5, 0x818CF8, 0xC7D2FE];
}

impl KotoTheme {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            background: hex(light_hex::BACKGROUND),
            surface: hex(light_hex::SURFACE),
            surface_var: hex(light_hex::SURFACE_VARIANT),
            surface_elevated: hex(light_hex::SURFACE_ELEVATED),
            border: hex(light_hex::BORDER),
            border_strong: hex(light_hex::BORDER_STRONG),
            text_primary: hex(light_hex::TEXT_PRIMARY),
            text_secondary: hex(light_hex::TEXT_SECONDARY),
            text_muted: hex(light_hex::TEXT_MUTED),
            primary: hex(light_hex::PRIMARY),
            primary_button: hex(light_hex::PRIMARY_BUTTON),
            primary_hover: hex(light_hex::PRIMARY_HOVER),
            primary_soft: hex(light_hex::PRIMARY_SOFT),
            on_primary: hex(light_hex::ON_PRIMARY),
            on_primary_soft: hex(light_hex::ON_PRIMARY_SOFT),
            accent: hex(light_hex::ACCENT),
            accent_soft: hex(light_hex::ACCENT_SOFT),
            on_accent_soft: hex(light_hex::ON_ACCENT_SOFT),
            again: hex(light_hex::AGAIN),
            again_bg: hex(light_hex::AGAIN_BG),
            again_fg: hex(light_hex::AGAIN_FG),
            hard: hex(light_hex::HARD),
            hard_bg: hex(light_hex::HARD_BG),
            hard_fg: hex(light_hex::HARD_FG),
            good: hex(light_hex::GOOD),
            good_bg: hex(light_hex::GOOD_BG),
            good_fg: hex(light_hex::GOOD_FG),
            easy: hex(light_hex::EASY),
            easy_bg: hex(light_hex::EASY_BG),
            easy_fg: hex(light_hex::EASY_FG),
            favorite: hex(light_hex::FAVORITE),
            n5_bg: hex(light_hex::N5_BG),
            n5_fg: hex(light_hex::N5_FG),
            n4_bg: hex(light_hex::N4_BG),
            n4_fg: hex(light_hex::N4_FG),
            heatmap: light_hex::HEATMAP.map(hex),
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            background: hex(dark_hex::BACKGROUND),
            surface: hex(dark_hex::SURFACE),
            surface_var: hex(dark_hex::SURFACE_VARIANT),
            surface_elevated: hex(dark_hex::SURFACE_ELEVATED),
            border: hex(dark_hex::BORDER),
            border_strong: hex(dark_hex::BORDER_STRONG),
            text_primary: hex(dark_hex::TEXT_PRIMARY),
            text_secondary: hex(dark_hex::TEXT_SECONDARY),
            text_muted: hex(dark_hex::TEXT_MUTED),
            primary: hex(dark_hex::PRIMARY),
            primary_button: hex(dark_hex::PRIMARY_BUTTON),
            primary_hover: hex(dark_hex::PRIMARY_HOVER),
            primary_soft: hex(dark_hex::PRIMARY_SOFT),
            on_primary: hex(dark_hex::ON_PRIMARY),
            on_primary_soft: hex(dark_hex::ON_PRIMARY_SOFT),
            accent: hex(dark_hex::ACCENT),
            accent_soft: hex(dark_hex::ACCENT_SOFT),
            on_accent_soft: hex(dark_hex::ON_ACCENT_SOFT),
            again: hex(dark_hex::AGAIN),
            again_bg: hex(dark_hex::AGAIN_BG),
            again_fg: hex(dark_hex::AGAIN_FG),
            hard: hex(dark_hex::HARD),
            hard_bg: hex(dark_hex::HARD_BG),
            hard_fg: hex(dark_hex::HARD_FG),
            good: hex(dark_hex::GOOD),
            good_bg: hex(dark_hex::GOOD_BG),
            good_fg: hex(dark_hex::GOOD_FG),
            easy: hex(dark_hex::EASY),
            easy_bg: hex(dark_hex::EASY_BG),
            easy_fg: hex(dark_hex::EASY_FG),
            favorite: hex(dark_hex::FAVORITE),
            n5_bg: hex(dark_hex::N5_BG),
            n5_fg: hex(dark_hex::N5_FG),
            n4_bg: hex(dark_hex::N4_BG),
            n4_fg: hex(dark_hex::N4_FG),
            heatmap: dark_hex::HEATMAP.map(hex),
        }
    }

    pub fn level_colors(&self, level: &str) -> (Hsla, Hsla) {
        match level.to_uppercase().as_str() {
            "N5" => (self.n5_bg, self.n5_fg),
            "N4" => (self.n4_bg, self.n4_fg),
            _ => (self.primary_soft, self.on_primary_soft),
        }
    }

    pub fn hero_gradient_colors(&self) -> (Hsla, Hsla) {
        match self.mode {
            ThemeMode::Light => (hex(0x312E81), hex(0x4F46E5)),
            ThemeMode::Dark => (hex(0x1E1B4B), hex(0x4338CA)),
        }
    }
}

/// Synchronize `gpui-component`'s global Theme (used by `Input`, `Scrollbar`, `TitleBar`, etc.)
/// with KotoJP's exact high-contrast Light/Dark tokens.
pub fn sync_gpui_component_theme(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    let comp_mode = match mode {
        ThemeMode::Light => gpui_component::ThemeMode::Light,
        ThemeMode::Dark => gpui_component::ThemeMode::Dark,
    };
    gpui_component::Theme::change(comp_mode, window, cx);
    let kt = KotoTheme::from_mode(mode);
    gpui_component::Theme::update(cx, |t| {
        t.font_family = FONT_UI_FAMILY.into();
        t.radius = px(10.0);
        t.radius_lg = px(16.0);
        t.scrollbar_mode = gpui_component::scroll::ScrollbarMode::Always;
        t.colors.background = kt.surface;
        t.colors.foreground = kt.text_primary;
        t.colors.border = kt.border_strong;
        t.colors.input = kt.border_strong;
        t.colors.ring = kt.primary;
        t.colors.primary = kt.primary_button;
        t.colors.primary_foreground = kt.on_primary;
        t.colors.primary_hover = kt.primary_hover;
        t.colors.secondary = kt.surface_var;
        t.colors.secondary_foreground = kt.text_primary;
        t.colors.secondary_hover = kt.border;
        t.colors.muted = kt.surface_var;
        t.colors.muted_foreground = kt.text_muted;
        t.colors.accent = kt.primary_soft;
        t.colors.accent_foreground = kt.on_primary_soft;
        t.colors.scrollbar = gpui::hsla(0.0, 0.0, 0.5, 0.08);
        t.colors.scrollbar_thumb = kt.border_strong;
        t.colors.scrollbar_thumb_hover = kt.primary;
        t.colors.title_bar = kt.surface;
        t.colors.title_bar_border = kt.border;
        t.colors.sidebar = kt.surface;
        t.colors.sidebar_border = kt.border;
        t.colors.sidebar_foreground = kt.text_primary;
    });
}

/// Relative luminance per WCAG 2.1 (sRGB linearization).
pub fn relative_luminance(rgb_hex: u32) -> f64 {
    let r = ((rgb_hex >> 16) & 0xFF) as f64 / 255.0;
    let g = ((rgb_hex >> 8) & 0xFF) as f64 / 255.0;
    let b = (rgb_hex & 0xFF) as f64 / 255.0;
    let linearize = |c: f64| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b)
}

/// Contrast ratio in `[1.0, 21.0]` per WCAG 2.1.
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_hex(s: &str) -> u32 {
        u32::from_str_radix(s.trim_start_matches('#'), 16).expect("valid hex")
    }

    #[test]
    fn wcag_high_contrast_light_and_dark_audit() {
        let primary_pairs = [
            (
                "L primary on surface",
                light_hex::TEXT_PRIMARY,
                light_hex::SURFACE,
            ),
            (
                "L primary on bg",
                light_hex::TEXT_PRIMARY,
                light_hex::BACKGROUND,
            ),
            (
                "L secondary on surface",
                light_hex::TEXT_SECONDARY,
                light_hex::SURFACE,
            ),
            (
                "L secondary on var",
                light_hex::TEXT_SECONDARY,
                light_hex::SURFACE_VARIANT,
            ),
            (
                "L muted on surface",
                light_hex::TEXT_MUTED,
                light_hex::SURFACE,
            ),
            (
                "L muted on bg",
                light_hex::TEXT_MUTED,
                light_hex::BACKGROUND,
            ),
            (
                "D primary on surface",
                dark_hex::TEXT_PRIMARY,
                dark_hex::SURFACE,
            ),
            (
                "D primary on bg",
                dark_hex::TEXT_PRIMARY,
                dark_hex::BACKGROUND,
            ),
            (
                "D secondary on surface",
                dark_hex::TEXT_SECONDARY,
                dark_hex::SURFACE,
            ),
            (
                "D secondary on var",
                dark_hex::TEXT_SECONDARY,
                dark_hex::SURFACE_VARIANT,
            ),
            (
                "D muted on surface",
                dark_hex::TEXT_MUTED,
                dark_hex::SURFACE,
            ),
            (
                "D muted on var",
                dark_hex::TEXT_MUTED,
                dark_hex::SURFACE_VARIANT,
            ),
        ];
        for (name, fg, bg) in primary_pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 7.0,
                "{name} expected WCAG AAA >= 7.0:1, got {ratio:.2}:1"
            );
        }

        let interactive_text_pairs = [
            ("L primary link", light_hex::PRIMARY, light_hex::SURFACE),
            (
                "L primary btn",
                light_hex::ON_PRIMARY,
                light_hex::PRIMARY_BUTTON,
            ),
            (
                "L primary soft",
                light_hex::ON_PRIMARY_SOFT,
                light_hex::PRIMARY_SOFT,
            ),
            ("L accent on surface", light_hex::ACCENT, light_hex::SURFACE),
            (
                "L accent soft",
                light_hex::ON_ACCENT_SOFT,
                light_hex::ACCENT_SOFT,
            ),
            ("L again pill", light_hex::AGAIN_FG, light_hex::AGAIN_BG),
            ("L hard pill", light_hex::HARD_FG, light_hex::HARD_BG),
            ("L good pill", light_hex::GOOD_FG, light_hex::GOOD_BG),
            ("L easy pill", light_hex::EASY_FG, light_hex::EASY_BG),
            ("L n5 pill", light_hex::N5_FG, light_hex::N5_BG),
            ("L n4 pill", light_hex::N4_FG, light_hex::N4_BG),
            ("D primary link", dark_hex::PRIMARY, dark_hex::SURFACE),
            (
                "D primary btn",
                dark_hex::ON_PRIMARY,
                dark_hex::PRIMARY_BUTTON,
            ),
            (
                "D primary soft",
                dark_hex::ON_PRIMARY_SOFT,
                dark_hex::PRIMARY_SOFT,
            ),
            ("D accent on surface", dark_hex::ACCENT, dark_hex::SURFACE),
            (
                "D accent soft",
                dark_hex::ON_ACCENT_SOFT,
                dark_hex::ACCENT_SOFT,
            ),
            ("D again pill", dark_hex::AGAIN_FG, dark_hex::AGAIN_BG),
            ("D hard pill", dark_hex::HARD_FG, dark_hex::HARD_BG),
            ("D good pill", dark_hex::GOOD_FG, dark_hex::GOOD_BG),
            ("D easy pill", dark_hex::EASY_FG, dark_hex::EASY_BG),
            ("D n5 pill", dark_hex::N5_FG, dark_hex::N5_BG),
            ("D n4 pill", dark_hex::N4_FG, dark_hex::N4_BG),
        ];
        for (name, fg, bg) in interactive_text_pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 5.5,
                "{name} expected WCAG AA+ >= 5.5:1, got {ratio:.2}:1"
            );
        }

        // UI strong borders must meet >= 3.0:1 against surface
        assert!(contrast_ratio(light_hex::BORDER_STRONG, light_hex::SURFACE) >= 4.5);
        assert!(contrast_ratio(dark_hex::BORDER_STRONG, dark_hex::SURFACE) >= 3.5);
    }

    #[test]
    fn tokens_json_parity_with_rust_theme() {
        let raw = include_str!("../../shared-design/tokens.json");
        let v: serde_json::Value = serde_json::from_str(raw).expect("valid tokens.json");
        let l = &v["themes"]["light"];
        let d = &v["themes"]["dark"];

        assert_eq!(
            parse_hex(l["background"].as_str().unwrap()),
            light_hex::BACKGROUND
        );
        assert_eq!(
            parse_hex(l["surface"].as_str().unwrap()),
            light_hex::SURFACE
        );
        assert_eq!(
            parse_hex(l["textPrimary"].as_str().unwrap()),
            light_hex::TEXT_PRIMARY
        );
        assert_eq!(
            parse_hex(l["textMuted"].as_str().unwrap()),
            light_hex::TEXT_MUTED
        );
        assert_eq!(
            parse_hex(l["primary"].as_str().unwrap()),
            light_hex::PRIMARY
        );
        assert_eq!(
            parse_hex(l["borderStrong"].as_str().unwrap()),
            light_hex::BORDER_STRONG
        );

        assert_eq!(
            parse_hex(d["background"].as_str().unwrap()),
            dark_hex::BACKGROUND
        );
        assert_eq!(parse_hex(d["surface"].as_str().unwrap()), dark_hex::SURFACE);
        assert_eq!(
            parse_hex(d["textPrimary"].as_str().unwrap()),
            dark_hex::TEXT_PRIMARY
        );
        assert_eq!(
            parse_hex(d["textMuted"].as_str().unwrap()),
            dark_hex::TEXT_MUTED
        );
        assert_eq!(parse_hex(d["primary"].as_str().unwrap()), dark_hex::PRIMARY);
        assert_eq!(
            parse_hex(d["primaryButton"].as_str().unwrap()),
            dark_hex::PRIMARY_BUTTON
        );
    }
}
