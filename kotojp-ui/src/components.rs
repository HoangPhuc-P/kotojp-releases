use crate::fonts::{family_bold, family_jp, family_semibold};
use crate::icons::{paint_icon, UiIcon};
use crate::theme::KotoTheme;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, TextWrapMode, Ui,
};
use kotojp_core::kanji::parse_svg_path_points;
use kotojp_core::models::{DailyStat, PitchMora, RubySegment, StrokePoint};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Accent,
    Ghost,
    Danger,
}

/// Measure single-line text galley cleanly with optional custom font family.
pub fn layout_single_line(
    ui: &Ui,
    text: &str,
    size: f32,
    semibold: bool,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    let family = if semibold {
        family_semibold()
    } else {
        egui::FontFamily::Proportional
    };
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::TextFormat {
            font_id: FontId::new(size, family),
            color,
            ..Default::default()
        },
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = false;
    ui.fonts(|f| f.layout_job(job))
}

/// Pixel-aligned button where icon center and text vertical center share the exact `rect.center().y`.
pub fn koto_button(
    ui: &mut Ui,
    icon_opt: Option<UiIcon>,
    label: &str,
    variant: ButtonVariant,
    min_height: f32,
    theme: &KotoTheme,
) -> Response {
    koto_button_full(ui, icon_opt, label, None, variant, min_height, false, theme)
}

#[allow(clippy::too_many_arguments)]
pub fn koto_button_full(
    ui: &mut Ui,
    icon_opt: Option<UiIcon>,
    label: &str,
    right_hint: Option<&str>,
    variant: ButtonVariant,
    min_height: f32,
    fill_width: bool,
    theme: &KotoTheme,
) -> Response {
    let font_size = 13.5;
    let icon_size = 15.0;
    let pad_x = 14.0;
    let gap = 7.0;

    let (base_bg, hover_bg, fg, border_col) = match variant {
        ButtonVariant::Primary => (
            theme.primary,
            theme.primary_hover,
            theme.on_primary,
            theme.primary,
        ),
        ButtonVariant::Secondary => (
            theme.surface,
            theme.surface_var,
            theme.text_primary,
            theme.border_strong,
        ),
        ButtonVariant::Accent => (theme.accent, theme.accent, Color32::WHITE, theme.accent),
        ButtonVariant::Ghost => (
            Color32::TRANSPARENT,
            theme.surface_var,
            theme.text_secondary,
            Color32::TRANSPARENT,
        ),
        ButtonVariant::Danger => (theme.again_bg, theme.again_bg, theme.again_fg, theme.again),
    };

    let text_galley = layout_single_line(ui, label, font_size, true, fg);
    let hint_galley = right_hint.map(|h| layout_single_line(ui, h, 11.0, false, theme.text_muted));

    let mut content_w = text_galley.size().x;
    if icon_opt.is_some() && !label.is_empty() {
        content_w += icon_size + gap;
    } else if icon_opt.is_some() {
        content_w += icon_size;
    }
    if let Some(hg) = &hint_galley {
        content_w += hg.size().x + 14.0;
    }

    let desired_w = if fill_width {
        ui.available_width().max(content_w + pad_x * 2.0)
    } else {
        content_w + pad_x * 2.0
    };
    let desired_size = vec2(desired_w, min_height.max(32.0));
    let (rect, resp) = ui.allocate_exact_size(desired_size, Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() || resp.has_focus() {
            hover_bg
        } else {
            base_bg
        };
        let stroke = if border_col == Color32::TRANSPARENT {
            Stroke::NONE
        } else {
            Stroke::new(
                1.0_f32,
                if resp.hovered() {
                    theme.primary
                } else {
                    border_col
                },
            )
        };
        ui.painter()
            .rect(rect, CornerRadius::same(10), bg, stroke, StrokeKind::Inside);

        let cy = rect.center().y;
        if right_hint.is_some() {
            let mut x = rect.left() + pad_x;
            if let Some(ico) = icon_opt {
                let icon_rect = Rect::from_center_size(
                    pos2(x + icon_size * 0.5, cy),
                    vec2(icon_size, icon_size),
                );
                paint_icon(ui.painter(), icon_rect, ico, fg);
                x += icon_size + gap;
            }
            if !label.is_empty() {
                let ty = cy - text_galley.size().y * 0.5;
                ui.painter().galley(pos2(x, ty), text_galley, fg);
            }
            if let Some(hg) = hint_galley {
                let chip_w = hg.size().x + 10.0;
                let chip_h = 20.0;
                let chip_rect = Rect::from_min_size(
                    pos2(rect.right() - pad_x - chip_w, cy - chip_h * 0.5),
                    vec2(chip_w, chip_h),
                );
                ui.painter().rect(
                    chip_rect,
                    CornerRadius::same(6),
                    theme.surface_var,
                    Stroke::new(1.0_f32, theme.border),
                    StrokeKind::Inside,
                );
                let hy = chip_rect.center().y - hg.size().y * 0.5;
                let hx = chip_rect.center().x - hg.size().x * 0.5;
                ui.painter().galley(pos2(hx, hy), hg, theme.text_muted);
            }
        } else {
            let mut x = rect.center().x - content_w * 0.5;
            if let Some(ico) = icon_opt {
                let icon_rect = Rect::from_center_size(
                    pos2(x + icon_size * 0.5, cy),
                    vec2(icon_size, icon_size),
                );
                paint_icon(ui.painter(), icon_rect, ico, fg);
                x += icon_size + if label.is_empty() { 0.0 } else { gap };
            }
            if !label.is_empty() {
                let ty = cy - text_galley.size().y * 0.5;
                ui.painter().galley(pos2(x, ty), text_galley, fg);
            }
        }
    }

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Pill-shaped filter or mode chip with exact vertical alignment for icon + text.
pub fn koto_chip(
    ui: &mut Ui,
    icon_opt: Option<UiIcon>,
    label: &str,
    selected: bool,
    theme: &KotoTheme,
) -> Response {
    let font_size = 13.0;
    let icon_size = 14.0;
    let pad_x = 13.0;
    let gap = 6.0;
    let height = 34.0;

    let fg = if selected {
        theme.on_primary
    } else {
        theme.text_secondary
    };
    let text_galley = layout_single_line(ui, label, font_size, selected, fg);
    let mut content_w = text_galley.size().x;
    if icon_opt.is_some() {
        content_w += icon_size + gap;
    }

    let (rect, resp) =
        ui.allocate_exact_size(vec2(content_w + pad_x * 2.0, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if selected {
            theme.primary
        } else if resp.hovered() {
            theme.surface_var
        } else {
            theme.surface
        };
        let border = if selected {
            Stroke::new(1.0_f32, theme.primary)
        } else {
            Stroke::new(
                1.0_f32,
                if resp.hovered() {
                    theme.primary
                } else {
                    theme.border
                },
            )
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(255),
            bg,
            border,
            StrokeKind::Inside,
        );

        let cy = rect.center().y;
        let mut x = rect.center().x - content_w * 0.5;
        if let Some(ico) = icon_opt {
            let icon_rect =
                Rect::from_center_size(pos2(x + icon_size * 0.5, cy), vec2(icon_size, icon_size));
            paint_icon(ui.painter(), icon_rect, ico, fg);
            x += icon_size + gap;
        }
        let ty = cy - text_galley.size().y * 0.5;
        ui.painter().galley(pos2(x, ty), text_galley, fg);
    }

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Sidebar navigation button with active Indigo pill, aligned icon, label, and optional due badge.
pub fn koto_nav_item(
    ui: &mut Ui,
    icon: UiIcon,
    label: &str,
    active: bool,
    badge_count: i32,
    theme: &KotoTheme,
) -> Response {
    let w = ui.available_width();
    let h = 42.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if active {
            theme.primary
        } else if resp.hovered() {
            theme.surface_var
        } else {
            Color32::TRANSPARENT
        };
        let fg = if active {
            theme.on_primary
        } else if resp.hovered() {
            theme.text_primary
        } else {
            theme.text_secondary
        };

        ui.painter().rect(
            rect,
            CornerRadius::same(11),
            bg,
            Stroke::NONE,
            StrokeKind::Inside,
        );

        let cy = rect.center().y;
        let icon_rect = Rect::from_center_size(pos2(rect.left() + 22.0, cy), vec2(17.0, 17.0));
        paint_icon(ui.painter(), icon_rect, icon, fg);

        let text_galley = layout_single_line(ui, label, 14.0, true, fg);
        ui.painter().galley(
            pos2(rect.left() + 40.0, cy - text_galley.size().y * 0.5),
            text_galley,
            fg,
        );

        if badge_count > 0 {
            let badge_txt = badge_count.to_string();
            let badge_fg = if active {
                theme.primary
            } else {
                theme.on_primary
            };
            let badge_bg = if active { Color32::WHITE } else { theme.accent };
            let bg_galley = layout_single_line(ui, &badge_txt, 11.0, true, badge_fg);
            let bw = (bg_galley.size().x + 12.0).max(22.0);
            let bh = 20.0;
            let brect =
                Rect::from_min_size(pos2(rect.right() - 10.0 - bw, cy - bh * 0.5), vec2(bw, bh));
            ui.painter().rect(
                brect,
                CornerRadius::same(255),
                badge_bg,
                Stroke::NONE,
                StrokeKind::Inside,
            );
            ui.painter().galley(
                pos2(
                    brect.center().x - bg_galley.size().x * 0.5,
                    brect.center().y - bg_galley.size().y * 0.5,
                ),
                bg_galley,
                badge_fg,
            );
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Compact pill badge with centered text.
pub fn koto_badge(ui: &mut Ui, icon_opt: Option<UiIcon>, label: &str, bg: Color32, fg: Color32) {
    let galley = layout_single_line(ui, label, 11.5, true, fg);
    let icon_w = if icon_opt.is_some() { 13.0 + 5.0 } else { 0.0 };
    let w = galley.size().x + icon_w + 18.0;
    let h = 24.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            CornerRadius::same(255),
            bg,
            Stroke::NONE,
            StrokeKind::Inside,
        );
        let cy = rect.center().y;
        let mut x = rect.center().x - (galley.size().x + icon_w) * 0.5;
        if let Some(ico) = icon_opt {
            let irect = Rect::from_center_size(pos2(x + 6.5, cy), vec2(12.5, 12.5));
            paint_icon(ui.painter(), irect, ico, fg);
            x += 18.0;
        }
        ui.painter()
            .galley(pos2(x, cy - galley.size().y * 0.5), galley, fg);
    }
}

/// Elevated rounded card container with subtle 1px border.
pub fn koto_card(ui: &mut Ui, theme: &KotoTheme, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(16))
        .show(ui, add_contents);
}

pub fn koto_soft_card(
    ui: &mut Ui,
    bg: Color32,
    border: Color32,
    add_contents: impl FnOnce(&mut Ui),
) {
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(14))
        .show(ui, add_contents);
}

pub fn koto_progress_bar(ui: &mut Ui, fraction: f32, height: f32, track: Color32, fill: Color32) {
    let w = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    if ui.is_rect_visible(rect) {
        let r = CornerRadius::same(255);
        ui.painter().rect_filled(rect, r, track);
        let f = fraction.clamp(0.0, 1.0);
        if f > 0.005 {
            let fill_rect = Rect::from_min_size(
                rect.min,
                vec2((rect.width() * f).max(height), rect.height()),
            );
            ui.painter().rect_filled(fill_rect, r, fill);
        }
    }
}

/// Render Furigana ruby segments with exact horizontal centering over each Kanji group.
/// Clicking a Kanji segment returns its character so learners can inspect or write it immediately.
pub fn koto_furigana(
    ui: &mut Ui,
    segments: &[RubySegment],
    base_size: f32,
    ruby_size: f32,
    theme: &KotoTheme,
) -> Option<String> {
    let mut clicked_kanji = None;
    let jp_fam = family_jp();

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
        for seg in segments {
            let base_galley = ui.fonts(|f| {
                f.layout_no_wrap(
                    seg.base.clone(),
                    FontId::new(base_size, jp_fam.clone()),
                    theme.text_primary,
                )
            });
            let ruby_galley = seg.ruby.as_ref().map(|r| {
                ui.fonts(|f| {
                    f.layout_no_wrap(
                        r.clone(),
                        FontId::new(ruby_size, jp_fam.clone()),
                        theme.primary,
                    )
                })
            });

            let bw = base_galley.size().x;
            let rw = ruby_galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
            let col_w = bw.max(rw) + 2.0;
            let ruby_h = ruby_size * 1.25;
            let base_h = base_galley.size().y;
            let total_h = ruby_h + 2.0 + base_h;

            let sense = if seg.ruby.is_some() {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, resp) = ui.allocate_exact_size(vec2(col_w, total_h), sense);
            if ui.is_rect_visible(rect) {
                if let Some(rg) = ruby_galley {
                    let rx = rect.center().x - rg.size().x * 0.5;
                    let ry = rect.top() + (ruby_h - rg.size().y) * 0.5;
                    ui.painter().galley(pos2(rx, ry), rg, theme.primary);
                }
                let bx = rect.center().x - bw * 0.5;
                let by = rect.top() + ruby_h + 2.0;
                let base_color = if seg.ruby.is_some() && resp.hovered() {
                    theme.primary
                } else {
                    theme.text_primary
                };
                ui.painter().galley(pos2(bx, by), base_galley, base_color);
                if seg.ruby.is_some() && resp.hovered() {
                    let line_y = rect.bottom() - 1.0;
                    ui.painter().line_segment(
                        [
                            pos2(rect.left() + 2.0, line_y),
                            pos2(rect.right() - 2.0, line_y),
                        ],
                        Stroke::new(1.5_f32, theme.primary),
                    );
                }
            }
            if seg.ruby.is_some() {
                if resp.clicked() {
                    if let Some(ch) = seg.base.chars().next() {
                        clicked_kanji = Some(ch.to_string());
                    }
                }
                resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Bấm để xem hoặc tập viết chữ Kanji này");
            }
        }
    });

    clicked_kanji
}

/// Draw Pitch Accent mora line chart with aligned mora labels underneath.
pub fn koto_pitch_chart(ui: &mut Ui, morae: &[PitchMora], theme: &KotoTheme) {
    if morae.is_empty() {
        return;
    }
    let step = 32.0;
    let w = (morae.len() as f32 * step).max(step) + 12.0;
    let h = 48.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    if ui.is_rect_visible(rect) {
        let y_high = rect.top() + 10.0;
        let y_low = rect.top() + 26.0;
        let pts: Vec<Pos2> = morae
            .iter()
            .enumerate()
            .map(|(i, m)| {
                pos2(
                    rect.left() + step * (i as f32 + 0.5) + 6.0,
                    if m.high { y_high } else { y_low },
                )
            })
            .collect();

        if pts.len() >= 2 {
            ui.painter().add(egui::Shape::line(
                pts.clone(),
                Stroke::new(2.2_f32, theme.primary),
            ));
        }

        let jp_fam = family_jp();
        for (i, p) in pts.iter().enumerate() {
            let col = if morae[i].drop_after {
                theme.accent
            } else {
                theme.primary
            };
            ui.painter().circle_filled(*p, 4.2, col);
            ui.painter().text(
                pos2(p.x, rect.bottom() - 2.0),
                Align2::CENTER_BOTTOM,
                &morae[i].mora,
                FontId::new(11.5, jp_fam.clone()),
                theme.text_secondary,
            );
        }
    }
}

/// Interactive Kanji handwriting + stroke-guide canvas (`0..109` KanjiVG coordinate space).
/// Returns `true` when the user finishes drawing a new stroke.
#[allow(clippy::too_many_arguments)]
pub fn koto_kanji_canvas(
    ui: &mut Ui,
    id: Id,
    size: f32,
    user_strokes: &mut Vec<Vec<StrokePoint>>,
    guide_svgs: &[String],
    active_stroke_idx: Option<usize>,
    animate_t: Option<f32>,
    theme: &KotoTheme,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::drag());
    let mut completed_stroke = false;

    let mut active_pts: Vec<StrokePoint> =
        ui.data_mut(|d| d.get_temp::<Vec<StrokePoint>>(id).unwrap_or_default());

    if resp.drag_started() {
        active_pts.clear();
        if let Some(pos) = resp.interact_pointer_pos() {
            active_pts.push(to_kanjivg_point(pos, rect));
        }
    } else if resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let p = to_kanjivg_point(pos, rect);
            let push = active_pts
                .last()
                .map(|last| ((last.x - p.x).powi(2) + (last.y - p.y).powi(2)).sqrt() >= 1.5)
                .unwrap_or(true);
            if push {
                active_pts.push(p);
            }
        }
    } else if resp.drag_stopped() && active_pts.len() >= 2 {
        user_strokes.push(active_pts.clone());
        active_pts.clear();
        completed_stroke = true;
    }

    ui.data_mut(|d| d.insert_temp(id, active_pts.clone()));

    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            CornerRadius::same(16),
            theme.surface,
            Stroke::new(1.5_f32, theme.border_strong),
            StrokeKind::Inside,
        );

        // Calligraphy 2x2 crosshair guide lines
        let mid_x = rect.center().x;
        let mid_y = rect.center().y;
        let grid_stroke = Stroke::new(1.0_f32, theme.border);
        for seg_idx in 0..8 {
            let t0 = seg_idx as f32 / 8.0;
            let t1 = (seg_idx as f32 + 0.5) / 8.0;
            ui.painter().line_segment(
                [
                    pos2(egui::lerp(rect.left()..=rect.right(), t0), mid_y),
                    pos2(egui::lerp(rect.left()..=rect.right(), t1), mid_y),
                ],
                grid_stroke,
            );
            ui.painter().line_segment(
                [
                    pos2(mid_x, egui::lerp(rect.top()..=rect.bottom(), t0)),
                    pos2(mid_x, egui::lerp(rect.top()..=rect.bottom(), t1)),
                ],
                grid_stroke,
            );
        }

        // KanjiVG guide strokes
        for (idx, svg_d) in guide_svgs.iter().enumerate() {
            let pts = parse_svg_path_points(svg_d);
            if pts.len() < 2 {
                continue;
            }
            let is_active = active_stroke_idx == Some(idx);
            let mapped: Vec<Pos2> = pts.iter().map(|p| from_kanjivg_point(p, rect)).collect();

            if is_active {
                if let Some(anim) = animate_t {
                    // Ghost full stroke + bright animated drawing tip
                    ui.painter().add(egui::Shape::line(
                        mapped.clone(),
                        Stroke::new(3.5_f32, theme.accent.linear_multiply(0.30)),
                    ));
                    let take_n = ((mapped.len() as f32 * anim.clamp(0.0, 1.0)).ceil() as usize)
                        .max(2)
                        .min(mapped.len());
                    let partial = mapped[..take_n].to_vec();
                    if let Some(&tip) = partial.last() {
                        ui.painter().add(egui::Shape::line(
                            partial,
                            Stroke::new(5.0_f32, theme.accent),
                        ));
                        ui.painter().circle_filled(tip, 5.5, theme.accent);
                    }
                } else {
                    ui.painter().add(egui::Shape::line(
                        mapped.clone(),
                        Stroke::new(4.2_f32, theme.accent.linear_multiply(0.8)),
                    ));
                    if let Some(&start) = mapped.first() {
                        ui.painter().circle_filled(start, 4.5, theme.accent);
                    }
                }
            } else {
                let alpha_col = if active_stroke_idx.map(|a| idx < a).unwrap_or(false) {
                    theme.primary.linear_multiply(0.28)
                } else {
                    theme.border_strong.linear_multiply(0.7)
                };
                ui.painter()
                    .add(egui::Shape::line(mapped, Stroke::new(3.0_f32, alpha_col)));
            }
        }

        // User strokes
        for s in user_strokes.iter() {
            if s.len() >= 2 {
                let mapped: Vec<Pos2> = s.iter().map(|p| from_kanjivg_point(p, rect)).collect();
                ui.painter().add(egui::Shape::line(
                    mapped,
                    Stroke::new(5.5_f32, theme.primary),
                ));
            }
        }
        if active_pts.len() >= 2 {
            let mapped: Vec<Pos2> = active_pts
                .iter()
                .map(|p| from_kanjivg_point(p, rect))
                .collect();
            ui.painter().add(egui::Shape::line(
                mapped,
                Stroke::new(5.5_f32, theme.primary),
            ));
        }
    }

    completed_stroke
}

fn to_kanjivg_point(pos: Pos2, rect: Rect) -> StrokePoint {
    let nx = ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0) * 109.0;
    let ny = ((pos.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0) * 109.0;
    StrokePoint { x: nx, y: ny }
}

fn from_kanjivg_point(p: &StrokePoint, rect: Rect) -> Pos2 {
    pos2(
        rect.left() + (p.x / 109.0) * rect.width(),
        rect.top() + (p.y / 109.0) * rect.height(),
    )
}

/// 30-day learning activity heatmap with hover tooltips.
pub fn koto_heatmap_30d(ui: &mut Ui, days: &[DailyStat], theme: &KotoTheme) {
    if days.is_empty() {
        ui.label(
            egui::RichText::new("Chưa có dữ liệu hoạt động 30 ngày gần nhất.")
                .size(12.5)
                .color(theme.text_muted),
        );
        return;
    }

    let cols = 15usize;
    let gap = 5.0;
    let avail_w = ui.available_width().max(180.0);
    let cell_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).clamp(12.0, 28.0);

    for chunk in days.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for d in chunk {
                let lvl = if d.count == 0 {
                    0
                } else if d.count < 5 {
                    1
                } else if d.count < 15 {
                    2
                } else if d.count < 30 {
                    3
                } else {
                    4
                };
                let (rect, resp) = ui.allocate_exact_size(vec2(cell_w, 20.0), Sense::hover());
                if ui.is_rect_visible(rect) {
                    ui.painter().rect(
                        rect,
                        CornerRadius::same(5),
                        theme.heatmap[lvl],
                        if resp.hovered() {
                            Stroke::new(1.2_f32, theme.primary)
                        } else {
                            Stroke::NONE
                        },
                        StrokeKind::Inside,
                    );
                }
                resp.on_hover_text(format!("{}: {} lượt ôn", d.date, d.count));
            }
        });
    }

    ui.add_space(4.0);
    let active_days = days.iter().filter(|d| d.count > 0).count();
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Chăm chỉ {}/{} ngày", active_days, days.len()))
                .size(12.0)
                .color(theme.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Nhiều")
                    .size(11.0)
                    .color(theme.text_muted),
            );
            for col in theme.heatmap.iter().rev() {
                let (r, _) = ui.allocate_exact_size(vec2(11.0, 11.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(3), *col);
            }
            ui.label(egui::RichText::new("Ít").size(11.0).color(theme.text_muted));
        });
    });
}

/// Rounded search input field with optional placeholder and clear `×` button.
pub fn koto_search_input(
    ui: &mut Ui,
    id: Id,
    text: &mut String,
    placeholder: &str,
    theme: &KotoTheme,
) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.2_f32, theme.border_strong))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (ico_r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                paint_icon(ui.painter(), ico_r, UiIcon::Search, theme.text_muted);

                let avail =
                    (ui.available_width() - if text.is_empty() { 4.0 } else { 26.0 }).max(80.0);
                let resp = ui.add_sized(
                    vec2(avail, 24.0),
                    egui::TextEdit::singleline(text)
                        .id(id)
                        .hint_text(placeholder)
                        .frame(false),
                );
                if resp.changed() {
                    changed = true;
                }
                if !text.is_empty() {
                    let (clr_r, clr_resp) =
                        ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                    paint_icon(
                        ui.painter(),
                        clr_r.shrink(3.0),
                        UiIcon::Close,
                        if clr_resp.hovered() {
                            theme.text_primary
                        } else {
                            theme.text_muted
                        },
                    );
                    if clr_resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        text.clear();
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Clean rounded label that truncates cleanly without wrapping.
pub fn koto_single_line_label(ui: &mut Ui, text: &str, size: f32, bold: bool, color: Color32) {
    let family = if bold {
        family_bold()
    } else {
        egui::FontFamily::Proportional
    };
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(FontId::new(size, family))
                .color(color),
        )
        .wrap_mode(TextWrapMode::Truncate),
    );
}
