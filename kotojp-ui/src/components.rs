use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, App, Bounds, BoxShadow, Div, ElementId, Hsla, InteractiveElement, IntoElement,
    LineCap, LineJoin, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    PathBuilder, PathStyle, Pixels, Point, SharedString, Stateful, StatefulInteractiveElement,
    StrokeOptions, Styled, Window, canvas, div, fill, hsla, point, px, size, svg,
};
use kotojp_core::models::{DailyStat, PitchMora, RubySegment, StrokePoint};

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

/// Elevated high-contrast card container with crisp 1px border & subtle shadow.
pub fn koto_card(theme: &KotoTheme) -> Div {
    let shadow_alpha = if matches!(theme.mode, crate::theme::ThemeMode::Light) {
        0.07_f32
    } else {
        0.32_f32
    };
    div()
        .min_w(px(0.0))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border_strong)
        .rounded(px(16.0))
        .p(px(18.0))
        .shadow(vec![BoxShadow {
            color: hsla(0.61_f32, 0.35_f32, 0.08_f32, shadow_alpha),
            offset: point(px(0.0), px(4.0)),
            blur_radius: px(14.0),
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
        .h(px(34.0))
        .px(px(13.0))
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
            .text_size(px(13.0))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(fg)
            .whitespace_nowrap()
            .child(label.into()),
    )
}

/// High-contrast pill badge (JLPT, Lesson, Status, Streak).
pub fn koto_badge(
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    bg: Hsla,
    fg: Hsla,
    border: Option<Hsla>,
) -> Div {
    let mut el = div()
        .h(px(26.0))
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
        el = el.child(svg_icon(ico, 13.0, fg));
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

/// Centered Furigana ruby + base Japanese text where every Kanji segment is clickable
/// to jump straight to the stroke writing canvas.
pub fn koto_furigana(
    segments: &[RubySegment],
    base_px: f32,
    ruby_px: f32,
    theme: &KotoTheme,
    on_kanji_click: impl Fn(String, &mut Window, &mut App) + 'static,
) -> Div {
    use std::rc::Rc;
    let cb = Rc::new(on_kanji_click);

    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_end()
        .gap_x(px(3.0))
        .gap_y(px(4.0));

    for (idx, seg) in segments.iter().enumerate() {
        let ruby_txt = seg.ruby.clone().unwrap_or_default();
        let has_kanji = seg
            .base
            .chars()
            .any(|c| ('\u{4E00}'..='\u{9FAF}').contains(&c));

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

        let base_el = if has_kanji {
            let first_kanji = seg
                .base
                .chars()
                .find(|c| ('\u{4E00}'..='\u{9FAF}').contains(c))
                .map(|c| c.to_string())
                .unwrap_or_default();
            let cb_c = cb.clone();
            let hover_col = theme.primary;
            div()
                .id(("furigana-kanji", idx))
                .font_family(FONT_JP_FAMILY)
                .text_size(px(base_px))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .cursor_pointer()
                .rounded(px(6.0))
                .px(px(2.0))
                .hover(move |s| s.text_color(hover_col).underline())
                .on_click(move |_, window, cx| {
                    if !first_kanji.is_empty() {
                        cb_c(first_kanji.clone(), window, cx);
                    }
                })
                .child(seg.base.clone())
                .into_any_element()
        } else {
            div()
                .font_family(FONT_JP_FAMILY)
                .text_size(px(base_px))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(seg.base.clone())
                .into_any_element()
        };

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

/// GPU-accelerated pitch accent step/line diagram with aligned mora labels underneath.
pub fn koto_pitch_chart(morae: &[PitchMora], theme: &KotoTheme) -> Div {
    if morae.is_empty() {
        return div();
    }
    let cell_w = 32.0_f32;
    let total_w = (morae.len() as f32) * cell_w;
    let morae_owned: Vec<PitchMora> = morae.to_vec();
    let line_col = theme.primary;
    let drop_col = theme.accent;
    let dot_border = theme.surface;

    let graph = canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
            let n = morae_owned.len().max(1) as f32;
            let step = bounds.size.width / n;
            let hi_y = bounds.origin.y + px(8.0);
            let lo_y = bounds.origin.y + bounds.size.height - px(8.0);

            let pts: Vec<Point<Pixels>> = morae_owned
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    let x = bounds.origin.x + step * (i as f32 + 0.5_f32);
                    let y = if m.high { hi_y } else { lo_y };
                    point(x, y)
                })
                .collect();

            if pts.len() >= 2 {
                let mut pb =
                    PathBuilder::stroke(px(2.6)).with_style(PathStyle::Stroke(StrokeOptions {
                        line_width: 2.6,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    }));
                pb.move_to(pts[0]);
                for p in &pts[1..] {
                    pb.line_to(*p);
                }
                if let Ok(path) = pb.build() {
                    window.paint_path(path, line_col);
                }
            }

            for (i, m) in morae_owned.iter().enumerate() {
                let p = pts[i];
                let r = if m.drop_after { 5.5_f32 } else { 4.2_f32 };
                let c = if m.drop_after { drop_col } else { line_col };
                let circle_bounds = Bounds::centered_at(p, size(px(r * 2.0), px(r * 2.0)));
                window.paint_quad(
                    fill(circle_bounds, c)
                        .corner_radii(px(r))
                        .border_widths(px(1.5))
                        .border_color(dot_border),
                );
            }
        },
    )
    .w(px(total_w))
    .h(px(30.0));

    let mut labels = div().flex().flex_row().w(px(total_w));
    for m in morae {
        labels = labels.child(
            div()
                .w(px(cell_w))
                .flex()
                .justify_center()
                .font_family(FONT_JP_FAMILY)
                .text_size(px(12.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(if m.drop_after {
                    theme.accent
                } else {
                    theme.text_secondary
                })
                .child(m.mora.clone()),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(graph)
        .child(labels)
}

/// Map local canvas coordinates inside a square box of size `canvas_px` into KanjiVG 0..109 coordinates.
#[inline]
pub fn to_kanjivg_point(
    local_pos: Point<Pixels>,
    canvas_origin: Point<Pixels>,
    size_px: f32,
) -> StrokePoint {
    let nx =
        ((f32::from(local_pos.x - canvas_origin.x)) / size_px).clamp(0.0_f32, 1.0_f32) * 109.0_f32;
    let ny =
        ((f32::from(local_pos.y - canvas_origin.y)) / size_px).clamp(0.0_f32, 1.0_f32) * 109.0_f32;
    StrokePoint { x: nx, y: ny }
}

/// Interactive GPUI Canvas for Kanji handwriting lookup & KanjiVG stroke guided practice.
pub struct KanjiCanvasConfig {
    pub id: SharedString,
    pub size_px: f32,
    pub ref_strokes_svg: Vec<String>,
    pub highlight_stroke_idx: Option<usize>,
    pub anim_progress: Option<f32>,
    pub user_strokes: Vec<Vec<StrokePoint>>,
    pub active_stroke: Vec<StrokePoint>,
    pub bounds_out: std::rc::Rc<std::cell::RefCell<Bounds<Pixels>>>,
}

pub fn render_kanji_canvas_box(
    cfg: KanjiCanvasConfig,
    theme: &KotoTheme,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_move: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    on_up: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let size_px = cfg.size_px;
    let ref_svgs = cfg.ref_strokes_svg;
    let highlight_idx = cfg.highlight_stroke_idx;
    let anim_t = cfg.anim_progress;
    let user_strokes = cfg.user_strokes;
    let active_stroke = cfg.active_stroke;

    let grid_col = theme.border;
    let ghost_col = theme.border_strong.opacity(0.5);
    let hl_col = theme.accent;
    let user_col = theme.primary;
    let live_col = theme.primary_hover;
    let bounds_paint = cfg.bounds_out;

    let painter = canvas(
        move |bounds, _, _| {
            *bounds_paint.borrow_mut() = bounds;
            bounds
        },
        move |bounds, _, window: &mut Window, _| {
            let map_pt = |p: &StrokePoint| {
                point(
                    bounds.origin.x + px((p.x / 109.0_f32) * size_px),
                    bounds.origin.y + px((p.y / 109.0_f32) * size_px),
                )
            };

            // 1. Dashed Genkouyoushi center crosshairs
            let cx_mid = bounds.origin.x + px(size_px * 0.5_f32);
            let cy_mid = bounds.origin.y + px(size_px * 0.5_f32);
            let mut dash_v = PathBuilder::stroke(px(1.2))
                .with_style(PathStyle::Stroke(StrokeOptions {
                    line_width: 1.2,
                    ..Default::default()
                }))
                .dash_array(&[px(5.0), px(5.0)]);
            dash_v.move_to(point(cx_mid, bounds.origin.y + px(8.0)));
            dash_v.line_to(point(cx_mid, bounds.origin.y + px(size_px - 8.0)));
            if let Ok(path) = dash_v.build() {
                window.paint_path(path, grid_col);
            }

            let mut dash_h = PathBuilder::stroke(px(1.2))
                .with_style(PathStyle::Stroke(StrokeOptions {
                    line_width: 1.2,
                    ..Default::default()
                }))
                .dash_array(&[px(5.0), px(5.0)]);
            dash_h.move_to(point(bounds.origin.x + px(8.0), cy_mid));
            dash_h.line_to(point(bounds.origin.x + px(size_px - 8.0), cy_mid));
            if let Ok(path) = dash_h.build() {
                window.paint_path(path, grid_col);
            }

            // Helper to stroke a polyline
            let draw_poly = |window: &mut Window, pts: &[StrokePoint], width: f32, color: Hsla| {
                if pts.len() < 2 {
                    return;
                }
                let mut pb =
                    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
                        line_width: width,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    }));
                pb.move_to(map_pt(&pts[0]));
                for p in &pts[1..] {
                    pb.line_to(map_pt(p));
                }
                if let Ok(path) = pb.build() {
                    window.paint_path(path, color);
                }
            };

            // 2. KanjiVG faint template + active highlighted guide stroke
            for (idx, svg_d) in ref_svgs.iter().enumerate() {
                let pts = kotojp_core::kanji::parse_svg_path_points(svg_d);
                if pts.len() < 2 {
                    continue;
                }
                let is_hl = highlight_idx == Some(idx);
                draw_poly(
                    window,
                    &pts,
                    if is_hl { 4.2_f32 } else { 3.0_f32 },
                    if is_hl { hl_col } else { ghost_col },
                );

                if is_hl && let Some(t) = anim_t {
                    let max_i = ((t * (pts.len() as f32 - 1.0_f32)).round() as usize)
                        .clamp(1, pts.len() - 1);
                    draw_poly(window, &pts[..=max_i], 5.5_f32, hl_col);
                    let tip = map_pt(&pts[max_i]);
                    window.paint_quad(
                        fill(Bounds::centered_at(tip, size(px(12.0), px(12.0))), hl_col)
                            .corner_radii(px(6.0)),
                    );
                }
            }

            // 3. Committed user strokes
            for stroke in &user_strokes {
                draw_poly(window, stroke, 5.2_f32, user_col);
            }

            // 4. Live in-progress stroke
            if active_stroke.len() >= 2 {
                draw_poly(window, &active_stroke, 5.4_f32, live_col);
            }
        },
    )
    .size_full();

    div()
        .id(ElementId::Name(cfg.id))
        .size(px(size_px))
        .rounded(px(18.0))
        .bg(theme.surface_var)
        .border_2()
        .border_color(theme.border_strong)
        .overflow_hidden()
        .cursor_crosshair()
        .on_mouse_down(MouseButton::Left, on_down)
        .on_mouse_move(on_move)
        .on_mouse_up(MouseButton::Left, on_up)
        .child(painter)
        .into_any_element()
}

/// 30-Day Activity Heatmap (2 rows x 15 cells, crisp contrast borders & tooltips).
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
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if lvl >= 3 {
                                theme.on_primary
                            } else {
                                theme.text_primary
                            })
                            .child(if count > 0 {
                                format!("{}", count)
                            } else {
                                String::new()
                            }),
                    )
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
                .size(px(12.0))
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
