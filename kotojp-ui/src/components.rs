use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY};
use crate::theme::KotoTheme;
use gpui::{
    BoxShadow, Div, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, hsla, point, px, svg,
};
use kotojp_core::models::{DailyStat, MaturityStats, RubySegment};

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

/// Split Japanese kana into morae (combining small ゃゅょぁぃぅぇぉ with previous kana).
fn split_morae(kana: &str) -> Vec<String> {
    let mut morae: Vec<String> = Vec::new();
    for ch in kana.chars() {
        let is_small = matches!(
            ch,
            'ゃ' | 'ゅ'
                | 'ょ'
                | 'ぁ'
                | 'ぃ'
                | 'ぅ'
                | 'ぇ'
                | 'ぉ'
                | 'ャ'
                | 'ュ'
                | 'ョ'
                | 'ァ'
                | 'ィ'
                | 'ゥ'
                | 'ェ'
                | 'ォ'
        );
        if is_small && let Some(last) = morae.last_mut() {
            last.push(ch);
        } else {
            morae.push(ch.to_string());
        }
    }
    morae
}

/// Visual Pitch Accent contour bar over Japanese reading with Japanese/Vietnamese label.
pub fn koto_pitch_accent(reading: &str, downstep: i32, theme: &KotoTheme) -> Div {
    if downstep < 0 || reading.trim().is_empty() {
        return div();
    }
    let morae = split_morae(reading.trim());
    if morae.is_empty() {
        return div();
    }
    let n = morae.len() as i32;
    let label = if downstep == 0 {
        "Bằng (Heiban) [0]".to_string()
    } else if downstep == 1 {
        "Đầu cao (Atamadaka) [1]".to_string()
    } else if downstep >= n {
        format!("Cuối cao (Odaka) [{downstep}]")
    } else {
        format!("Giữa cao (Nakadaka) [{downstep}]")
    };

    let mut contour = div().flex().flex_row().items_end().gap(px(0.0));
    for (i, m) in morae.iter().enumerate() {
        let idx = (i as i32) + 1;
        let is_high = if downstep == 0 {
            idx >= 2
        } else if downstep == 1 {
            idx == 1
        } else {
            idx >= 2 && idx <= downstep
        };
        let has_drop = downstep > 0 && idx == downstep;
        let line_color = if is_high { theme.accent } else { theme.border };
        contour = contour.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .w_full()
                        .h(px(10.0))
                        .flex()
                        .flex_row()
                        .items_end()
                        .child(
                            div()
                                .flex_1()
                                .h(px(if is_high { 3.0 } else { 1.5 }))
                                .bg(line_color)
                                .mb(px(if is_high { 6.0 } else { 0.0 })),
                        )
                        .child(if has_drop {
                            div().w(px(2.5)).h(px(9.0)).bg(theme.accent)
                        } else {
                            div()
                        }),
                )
                .child(
                    div()
                        .px(px(2.0))
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(if is_high {
                            theme.accent
                        } else {
                            theme.text_primary
                        })
                        .child(m.clone()),
                ),
        );
    }

    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(contour)
        .child(koto_badge(
            None,
            label,
            theme.accent_soft,
            theme.on_accent_soft,
            None,
        ))
}

/// Crisp native GPUI QR code matrix with mandatory white quiet zone for instant phone scanning.
pub fn koto_qr_matrix(modules: &[bool], size: usize, cell_px: f32) -> Div {
    if size == 0 || modules.len() < size * size {
        return div();
    }
    let mut rows = div()
        .bg(gpui::white())
        .p(px(12.0))
        .rounded(px(14.0))
        .flex()
        .flex_col()
        .flex_shrink_0();

    for y in 0..size {
        let mut row = div().flex().flex_row();
        for x in 0..size {
            let dark = modules[y * size + x];
            row = row.child(div().w(px(cell_px)).h(px(cell_px)).bg(if dark {
                gpui::rgb(0x090E1A).into()
            } else {
                gpui::white()
            }));
        }
        rows = rows.child(row);
    }
    rows
}

/// 14-day SRS Review Forecast vertical bar chart with hover tooltips.
pub fn koto_forecast_14d(days: &[DailyStat], theme: &KotoTheme) -> Div {
    if days.is_empty() {
        return div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(12.5))
            .text_color(theme.text_muted)
            .child("Chưa có lịch ôn tập sắp tới.");
    }
    let max_c = days.iter().map(|d| d.count).max().unwrap_or(1).max(1) as f32;
    let total: i32 = days.iter().map(|d| d.count).sum();

    let mut bars = div()
        .w_full()
        .h(px(96.0))
        .flex()
        .flex_row()
        .items_end()
        .gap(px(5.0));

    for (i, d) in days.iter().enumerate() {
        let h_px = if d.count == 0 {
            4.0
        } else {
            ((d.count as f32 / max_c) * 76.0).max(8.0)
        };
        let label = if i == 0 {
            "Nay".to_string()
        } else if d.date.len() >= 10 {
            d.date[8..10].to_string()
        } else {
            format!("+{i}")
        };
        let tip = format!("{}: {} thẻ đến hạn", d.date, d.count);
        let fill = if d.count == 0 {
            theme.surface_var
        } else if i == 0 {
            theme.accent
        } else {
            theme.primary_button
        };
        bars = bars.child(
            div()
                .id(("fc-bar", i))
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_end()
                .gap(px(4.0))
                .tooltip(move |w, cx| {
                    gpui_component::tooltip::Tooltip::new(tip.clone()).build(w, cx)
                })
                .child(div().w_full().h(px(h_px)).rounded(px(4.0)).bg(fill))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(10.0))
                        .text_color(theme.text_muted)
                        .child(label),
                ),
        );
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(bars)
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.0))
                .text_color(theme.text_muted)
                .child(format!(
                    "Tổng {} thẻ dự kiến ôn trong {} ngày tới",
                    total,
                    days.len()
                )),
        )
}

/// Proportional stacked bar showing card maturity across New / Learning / Young / Mature.
pub fn koto_maturity_bar(m: &MaturityStats, theme: &KotoTheme) -> Div {
    let total = (m.new_count + m.learning_count + m.young_count + m.mature_count).max(1) as f32;
    let items = [
        ("Mới", m.new_count, theme.border_strong),
        ("Đang học", m.learning_count, theme.hard),
        ("Đang ôn", m.young_count, theme.primary_button),
        ("Thành thạo", m.mature_count, theme.good),
    ];

    let mut bar = div()
        .w_full()
        .h(px(12.0))
        .rounded(px(999.0))
        .overflow_hidden()
        .bg(theme.surface_var)
        .flex()
        .flex_row();
    for (_, count, col) in items {
        if count > 0 {
            bar = bar.child(
                div()
                    .h_full()
                    .w(gpui::relative(count as f32 / total))
                    .bg(col),
            );
        }
    }

    let mut legend = div().flex().flex_row().flex_wrap().gap(px(12.0));
    for (lbl, count, col) in items {
        legend = legend.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(div().size(px(9.0)).rounded(px(999.0)).bg(col))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child(format!("{lbl}: {count}")),
                ),
        );
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(bar)
        .child(legend)
}
