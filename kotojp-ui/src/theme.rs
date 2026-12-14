use egui::{style::ScrollStyle, Color32, CornerRadius, Shadow, Stroke, Visuals};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct KotoTheme {
    pub mode: ThemeMode,
    pub background: Color32,
    pub surface: Color32,
    pub surface_var: Color32,
    pub surface_elevated: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_soft: Color32,
    pub on_primary: Color32,
    pub on_primary_soft: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent_soft: Color32,
    pub again: Color32,
    pub again_bg: Color32,
    pub again_fg: Color32,
    pub hard: Color32,
    pub hard_bg: Color32,
    pub hard_fg: Color32,
    pub good: Color32,
    pub good_bg: Color32,
    pub good_fg: Color32,
    pub easy: Color32,
    pub easy_bg: Color32,
    pub easy_fg: Color32,
    pub favorite: Color32,
    pub n5_bg: Color32,
    pub n5_fg: Color32,
    pub n4_bg: Color32,
    pub n4_fg: Color32,
    pub heatmap: [Color32; 5],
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
            background: Color32::from_rgb(0xF8, 0xFA, 0xFC),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_var: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            surface_elevated: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            border: Color32::from_rgb(0xE2, 0xE8, 0xF0),
            border_strong: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            text_primary: Color32::from_rgb(0x0F, 0x17, 0x2A),
            text_secondary: Color32::from_rgb(0x47, 0x55, 0x69),
            text_muted: Color32::from_rgb(0x64, 0x74, 0x8B),
            primary: Color32::from_rgb(0x4F, 0x46, 0xE5),
            primary_hover: Color32::from_rgb(0x43, 0x38, 0xCA),
            primary_soft: Color32::from_rgb(0xE0, 0xE7, 0xFF),
            on_primary: Color32::WHITE,
            on_primary_soft: Color32::from_rgb(0x31, 0x2E, 0x81),
            accent: Color32::from_rgb(0xF4, 0x3F, 0x5E),
            accent_soft: Color32::from_rgb(0xFF, 0xE4, 0xE6),
            on_accent_soft: Color32::from_rgb(0x9F, 0x12, 0x39),
            again: Color32::from_rgb(0xEF, 0x44, 0x44),
            again_bg: Color32::from_rgb(0xFE, 0xE2, 0xE2),
            again_fg: Color32::from_rgb(0x99, 0x1B, 0x1B),
            hard: Color32::from_rgb(0xF5, 0x9E, 0x0B),
            hard_bg: Color32::from_rgb(0xFE, 0xF3, 0xC7),
            hard_fg: Color32::from_rgb(0x92, 0x40, 0x0E),
            good: Color32::from_rgb(0x10, 0xB9, 0x81),
            good_bg: Color32::from_rgb(0xD1, 0xFA, 0xE5),
            good_fg: Color32::from_rgb(0x06, 0x5F, 0x46),
            easy: Color32::from_rgb(0x4F, 0x46, 0xE5),
            easy_bg: Color32::from_rgb(0xE0, 0xE7, 0xFF),
            easy_fg: Color32::from_rgb(0x31, 0x2E, 0x81),
            favorite: Color32::from_rgb(0xF5, 0x9E, 0x0B),
            n5_bg: Color32::from_rgb(0xDC, 0xFC, 0xE7),
            n5_fg: Color32::from_rgb(0x16, 0x65, 0x34),
            n4_bg: Color32::from_rgb(0xE0, 0xF2, 0xFE),
            n4_fg: Color32::from_rgb(0x07, 0x59, 0x85),
            heatmap: [
                Color32::from_rgb(0xE2, 0xE8, 0xF0),
                Color32::from_rgb(0xC7, 0xD2, 0xFE),
                Color32::from_rgb(0x81, 0x8C, 0xF8),
                Color32::from_rgb(0x4F, 0x46, 0xE5),
                Color32::from_rgb(0x37, 0x30, 0xA3),
            ],
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            background: Color32::from_rgb(0x0B, 0x11, 0x20),
            surface: Color32::from_rgb(0x11, 0x18, 0x27),
            surface_var: Color32::from_rgb(0x1E, 0x29, 0x3B),
            surface_elevated: Color32::from_rgb(0x1F, 0x29, 0x37),
            border: Color32::from_rgb(0x1E, 0x29, 0x3B),
            border_strong: Color32::from_rgb(0x33, 0x41, 0x55),
            text_primary: Color32::from_rgb(0xF8, 0xFA, 0xFC),
            text_secondary: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            text_muted: Color32::from_rgb(0x94, 0xA3, 0xB8),
            primary: Color32::from_rgb(0x63, 0x66, 0xF1),
            primary_hover: Color32::from_rgb(0x81, 0x8C, 0xF8),
            primary_soft: Color32::from_rgb(0x31, 0x2E, 0x81),
            on_primary: Color32::WHITE,
            on_primary_soft: Color32::from_rgb(0xE0, 0xE7, 0xFF),
            accent: Color32::from_rgb(0xFB, 0x71, 0x85),
            accent_soft: Color32::from_rgb(0x88, 0x13, 0x37),
            on_accent_soft: Color32::from_rgb(0xFF, 0xE4, 0xE6),
            again: Color32::from_rgb(0xF8, 0x71, 0x71),
            again_bg: Color32::from_rgb(0x7F, 0x1D, 0x1D),
            again_fg: Color32::from_rgb(0xFE, 0xE2, 0xE2),
            hard: Color32::from_rgb(0xFB, 0xBF, 0x24),
            hard_bg: Color32::from_rgb(0x78, 0x35, 0x0F),
            hard_fg: Color32::from_rgb(0xFE, 0xF3, 0xC7),
            good: Color32::from_rgb(0x34, 0xD3, 0x99),
            good_bg: Color32::from_rgb(0x06, 0x4E, 0x3B),
            good_fg: Color32::from_rgb(0xD1, 0xFA, 0xE5),
            easy: Color32::from_rgb(0x81, 0x8C, 0xF8),
            easy_bg: Color32::from_rgb(0x31, 0x2E, 0x81),
            easy_fg: Color32::from_rgb(0xE0, 0xE7, 0xFF),
            favorite: Color32::from_rgb(0xFB, 0xBF, 0x24),
            n5_bg: Color32::from_rgb(0x06, 0x4E, 0x3B),
            n5_fg: Color32::from_rgb(0xA7, 0xF3, 0xD0),
            n4_bg: Color32::from_rgb(0x0C, 0x4A, 0x6E),
            n4_fg: Color32::from_rgb(0xBA, 0xE6, 0xFD),
            heatmap: [
                Color32::from_rgb(0x1E, 0x29, 0x3B),
                Color32::from_rgb(0x31, 0x2E, 0x81),
                Color32::from_rgb(0x43, 0x38, 0xCA),
                Color32::from_rgb(0x63, 0x66, 0xF1),
                Color32::from_rgb(0x81, 0x8C, 0xF8),
            ],
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        let mut visuals = match self.mode {
            ThemeMode::Light => Visuals::light(),
            ThemeMode::Dark => Visuals::dark(),
        };

        visuals.panel_fill = self.background;
        visuals.window_fill = self.surface_elevated;
        visuals.extreme_bg_color = self.surface_var;
        visuals.faint_bg_color = self.surface_var;
        visuals.override_text_color = Some(self.text_primary);
        visuals.selection.bg_fill = self.primary_soft;
        visuals.selection.stroke = Stroke::new(1.5_f32, self.primary);

        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.weak_bg_fill = self.surface_var;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

        visuals.widgets.inactive.bg_fill = self.surface_var;
        visuals.widgets.inactive.weak_bg_fill = self.surface_var;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

        visuals.widgets.hovered.bg_fill = self.primary_soft;
        visuals.widgets.hovered.weak_bg_fill = self.primary_soft;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, self.primary);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

        visuals.widgets.active.bg_fill = self.primary;
        visuals.widgets.active.weak_bg_fill = self.primary;
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, self.primary);
        visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, self.on_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(10);

        visuals.window_corner_radius = CornerRadius::same(16);
        visuals.window_shadow = Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(if self.mode == ThemeMode::Light {
                24
            } else {
                90
            }),
        };

        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.scroll = ScrollStyle::floating();
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.handle_min_length = 28.0;

        ctx.set_style(style);
    }

    pub fn level_colors(&self, level: &str) -> (Color32, Color32) {
        match level.trim().to_uppercase().as_str() {
            "N5" => (self.n5_bg, self.n5_fg),
            "N4" => (self.n4_bg, self.n4_fg),
            _ => (self.primary_soft, self.on_primary_soft),
        }
    }
}
