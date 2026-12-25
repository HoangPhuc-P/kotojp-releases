use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY};
use crate::theme::KotoTheme;
use gpui::{
    BoxShadow, Div, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, hsla, point, px, svg,
};
use kotojp_core::models::{DailyStat, RubySegment};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Accent,
}

/// Render a bundled SVG icon from `KotoAssets` tinted to `color`.
pub fn svg_icon(path: &'static str, size_px: f32, color: Hsla) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}

/// Zen-Clean card container with soft border & subtle ambient shadow.
pub fn koto_card(theme: &KotoTheme) -> Div {
    let shadow_alpha = if matches!(theme.mode, crate::theme::ThemeMode::Light) {
        0.05_f32
    } else {
        0.26_f32
    };
    div()
        .min_w(px(0.0))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .rounded(px(16.0))
        .p(px(18.0))
        .shadow(vec![BoxShadow {
            color: hsla(0.61_f32, 0.30_f32, 0.08_f32, shadow_alpha),
            offset: point(px(0.0), px(3.0)),
            blur_radius: px(12.0),
            spread_radius: px(0.0),
            inset: false,
        }])
}

/// Soft tinted card container for sub-sections, examples, and callouts.
pub fn koto_soft_card(bg: Hsla, border: Hsla) -> Div {
    div()
        .min_w(px(0.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .rounded(px(12.0))
        .p(px(12.0))
}

/// High-contrast button with optional SVG icon, hover feedback, and pointer cursor.
pub fn koto_button(
    id: impl Into<ElementId>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    height_px: f32,
    theme: &KotoTheme,
) -> Stateful<Div> {
    koto_button_inner(id, icon, label, variant, height_px, false, theme)
}

/// Variant of `koto_button` whose label truncates gracefully inside narrow flex rows.
pub fn koto_button_truncated(
    id: impl Into<ElementId>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    height_px: f32,
    theme: &KotoTheme,
) -> Stateful<Div> {
    koto_button_inner(id, icon, label, variant, height_px, true, theme)
}

fn koto_button_inner(
    id: impl Into<ElementId>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    height_px: f32,
    truncate_label: bool,
    theme: &KotoTheme,
) -> Stateful<Div> {
    let (bg, fg, border, hover_bg) = match variant {
        ButtonVariant::Primary => (
            theme.primary_button,
            theme.on_primary,
            theme.primary_button,
            theme.primary_hover,
        ),
        ButtonVariant::Secondary => (
            theme.surface,
            theme.text_primary,
            theme.border_strong,
            theme.surface_var,
        ),
        ButtonVariant::Ghost => (
            hsla(0.0, 0.0, 0.0, 0.0),
            theme.text_secondary,
            hsla(0.0, 0.0, 0.0, 0.0),
            theme.surface_var,
        ),
        ButtonVariant::Accent => (
            theme.accent_soft,
            theme.on_accent_soft,
            theme.accent,
            theme.accent_soft,
        ),
    };

    let label_str: SharedString = label.into();
    let has_label = !label_str.is_empty();

    let mut el = div()
        .id(id)
        .h(px(height_px))
        .px(px(if has_label { 13.0 } else { 9.0 }))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .rounded(px(10.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg));

    if truncate_label {
        el = el.min_w(px(0.0)).overflow_hidden().justify_start();
    }

    if let Some(ico) = icon {
        el = el.child(svg_icon(ico, (height_px * 0.44).clamp(13.0, 17.0), fg));
    }
    if has_label {
        let mut lbl = div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(13.5))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(fg);
        if truncate_label {
            lbl = lbl.min_w(px(0.0)).overflow_hidden().truncate();
        } else {
            lbl = lbl.whitespace_nowrap();
        }
        el = el.child(lbl.child(label_str));
    }
    el
}

/// Dropdown trigger button with leading book icon, truncating label, and trailing vector chevron.
pub fn koto_dropdown_button(
    id: impl Into<ElementId>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    height_px: f32,
    theme: &KotoTheme,
) -> Stateful<Div> {
    let mut el = koto_button_inner(
        id,
        icon,
        label,
        ButtonVariant::Secondary,
        height_px,
        true,
        theme,
    );
    el = el.justify_between().child(svg_icon(
        crate::assets::icons::CHEVRON_DOWN,
        14.0,
        theme.text_secondary,
    ));
    el
}

/// Filter / mode selection chip with strong active distinction.
pub fn koto_chip(
    id: impl Into<ElementId>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    selected: bool,
    theme: &KotoTheme,
) -> Stateful<Div> {
    let (bg, fg, border, hover_bg) = if selected {
        (
            theme.primary_button,
            theme.on_primary,
            theme.primary_button,
            theme.primary_hover,
        )
    } else {
        (
            theme.surface,
            theme.text_primary,
            theme.border_strong,
            theme.surface_var,
        )
    };

    let mut el = div()
        .id(id)
        .h(px(33.0))
        .px(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .rounded(px(999.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg));

    if let Some(ico) = icon {
        el = el.child(svg_icon(ico, 14.0, fg));
    }

    el.child(
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(12.5))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(fg)
            .whitespace_nowrap()
            .child(label.into()),
    )
}

/// High-contrast pill badge (JLPT, Lesson, Status).
pub fn koto_badge(
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    bg: Hsla,
    fg: Hsla,
    border: Option<Hsla>,
) -> Div {
    let mut el = div()
        .h(px(25.0))
        .px(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .rounded(px(999.0))
        .bg(bg);

    if let Some(b) = border {
        el = el.border_1().border_color(b);
    }
    if let Some(ico) = icon {
        el = el.child(svg_icon(ico, 12.5, fg));
    }

    el.child(
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(12.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(fg)
            .whitespace_nowrap()
            .child(label.into()),
    )
}

/// Smooth rounded horizontal progress bar.
pub fn koto_progress_bar(progress: f32, height_px: f32, track: Hsla, fill_color: Hsla) -> Div {
    let pct = progress.clamp(0.0_f32, 1.0_f32);
    div()
        .w_full()
        .h(px(height_px))
        .rounded(px(999.0))
        .bg(track)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(pct))
                .rounded(px(999.0))
                .bg(fill_color),
        )
}

/// Purely presentational centered Furigana ruby + base Japanese text.
pub fn koto_furigana(
    segments: &[RubySegment],
    base_px: f32,
    ruby_px: f32,
    theme: &KotoTheme,
) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_end()
        .gap_x(px(3.0))
        .gap_y(px(4.0));

    for seg in segments {
        let ruby_txt = seg.ruby.clone().unwrap_or_default();
        let ruby_el = div()
            .h(px(ruby_px + 4.0))
            .flex()
            .items_center()
            .justify_center()
            .font_family(FONT_JP_FAMILY)
            .text_size(px(ruby_px))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.primary)
            .child(ruby_txt);

        let base_el = div()
            .font_family(FONT_JP_FAMILY)
            .text_size(px(base_px))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.text_primary)
            .child(seg.base.clone());

        row = row.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(ruby_el)
                .child(base_el),
        );
    }
    row
}

/// Clean GitHub-style 30-day activity heatmap (2 rows × 15 cells, tooltips on hover).
pub fn koto_heatmap_30d(days: &[DailyStat], theme: &KotoTheme) -> Div {
    if days.is_empty() {
        return div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(12.5))
            .text_color(theme.text_muted)
            .child("Chưa có dữ liệu hoạt động 30 ngày.");
    }

    let active_days = days.iter().filter(|d| d.count > 0).count();
    let mut rows_col = div().flex().flex_col().gap(px(6.0)).w_full();

    for (r_idx, chunk) in days.chunks(15).enumerate() {
        let mut row = div().flex().flex_row().gap(px(5.0)).w_full();
        for (c_idx, d) in chunk.iter().enumerate() {
            let lvl = match d.count {
                0 => 0,
                1..=4 => 1,
                5..=14 => 2,
                15..=29 => 3,
                _ => 4,
            };
            let cell_col = theme.heatmap[lvl];
            let border_col = if lvl == 0 {
                theme.border
            } else {
                theme.primary
            };
            let date = d.date.clone();
            let count = d.count;
            row = row.child(
                div()
                    .id(("hm-cell", r_idx * 15 + c_idx))
                    .flex_1()
                    .min_w(px(0.0))
                    .h(px(20.0))
                    .rounded(px(5.0))
                    .bg(cell_col)
                    .border_1()
                    .border_color(border_col)
                    .hover(|s| s.opacity(0.85))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(format!(
                            "{}: {} lượt ôn",
                            date, count
                        ))
                        .build(window, cx)
                    }),
            );
        }
        for _ in 0..(15usize.saturating_sub(chunk.len())) {
            row = row.child(div().flex_1().h(px(20.0)));
        }
        rows_col = rows_col.child(row);
    }

    let mut legend = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .pt(px(4.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(format!(
                    "Hoạt động {}/{} ngày gần nhất",
                    active_days,
                    days.len()
                )),
        );

    let mut scale = div().flex().flex_row().items_center().gap(px(4.0)).child(
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(11.0))
            .text_color(theme.text_muted)
            .child("Ít"),
    );
    for c in theme.heatmap {
        scale = scale.child(
            div()
                .size(px(11.0))
                .rounded(px(3.0))
                .bg(c)
                .border_1()
                .border_color(theme.border),
        );
    }
    scale = scale.child(
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(11.0))
            .text_color(theme.text_muted)
            .child("Nhiều"),
    );

    legend = legend.child(scale);
    rows_col.child(legend)
}
