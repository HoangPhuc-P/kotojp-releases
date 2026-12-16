use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, KanjiCanvasConfig, koto_button, render_kanji_canvas_box, to_kanjivg_point,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, BoxShadow, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, hsla, point, px,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;

pub fn render_overlays(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> Vec<AnyElement> {
    let mut out = Vec::new();
    if app.state.spotlight_open {
        out.push(render_spotlight_modal(app, theme, window, cx));
    }
    if app.state.hw_open {
        out.push(render_handwriting_modal(app, theme, cx));
    }
    out
}

fn render_spotlight_modal(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    if app.state.spotlight_just_opened {
        app.state.spotlight_just_opened = false;
        let q = app.state.spotlight_query.clone();
        app.spotlight_search_input.update(cx, |inp, cx| {
            inp.set_value(q, window, cx);
            inp.focus(window, cx);
        });
    }

    let mut results_col = div()
        .w_full()
        .max_h(px(330.0))
        .overflow_y_scrollbar()
        .id("spotlight-results-scroll")
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(8.0));

    if app.state.spotlight_results.is_empty() {
        results_col = results_col.child(
            div()
                .py(px(28.0))
                .flex()
                .justify_center()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(14.0))
                .text_color(theme.text_muted)
                .child("Không tìm thấy từ phù hợp"),
        );
    } else {
        for (idx, v) in app.state.spotlight_results.iter().enumerate() {
            let vc = v.clone();
            results_col = results_col.child(
                div()
                    .id(("spotlight-item", idx))
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(theme.surface_var)
                    .border_1()
                    .border_color(theme.border_strong)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary).bg(theme.primary_soft))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.select_spotlight_vocab(vc.clone());
                        cx.notify();
                    }))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_family(FONT_JP_FAMILY)
                                    .text_size(px(18.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(v.kanji.clone()),
                            )
                            .child(
                                div()
                                    .font_family(FONT_JP_FAMILY)
                                    .text_size(px(13.5))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.primary)
                                    .child(v.hiragana.clone()),
                            ),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.0))
                            .text_color(theme.text_secondary)
                            .child(v.meaning.clone()),
                    ),
            );
        }
    }

    div()
        .id("spotlight-backdrop")
        .absolute()
        .inset_0()
        .bg(hsla(0.0, 0.0, 0.0, 0.56))
        .flex()
        .flex_col()
        .items_center()
        .px(px(16.0))
        .pt(px(72.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.state.spotlight_open = false;
                cx.notify();
            }),
        )
        .child(
            div()
                .id("spotlight-modal")
                .w_full()
                .max_w(px(590.0))
                .bg(theme.surface)
                .border_2()
                .border_color(theme.border_strong)
                .rounded(px(18.0))
                .p(px(18.0))
                .shadow(vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.35),
                    offset: point(px(0.0), px(12.0)),
                    blur_radius: px(32.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(16.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child("Tra nhanh (Ctrl+Shift+J / Ctrl+K)"),
                        )
                        .child(
                            koto_button(
                                "spotlight-close",
                                Some(icons::CLOSE),
                                "Esc",
                                ButtonVariant::Ghost,
                                28.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.spotlight_open = false;
                                cx.notify();
                            })),
                        ),
                )
                .child(Input::new(&app.spotlight_search_input).cleanable(true))
                .child(
                    div()
                        .w_full()
                        .max_h(px(330.0))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(results_col),
                ),
        )
        .into_any_element()
}

fn render_handwriting_modal(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let canvas_size = 240.0_f32;
    let canvas_el = render_kanji_canvas_box(
        KanjiCanvasConfig {
            id: "hw-modal-canvas".into(),
            size_px: canvas_size,
            ref_strokes_svg: vec![],
            highlight_stroke_idx: None,
            anim_progress: None,
            user_strokes: app.state.hw_strokes.clone(),
            active_stroke: app.hw_active_stroke.clone(),
            bounds_out: app.hw_canvas_bounds.clone(),
        },
        theme,
        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
            let bounds = *this.hw_canvas_bounds.borrow();
            this.hw_drawing = true;
            this.hw_active_stroke.clear();
            this.hw_active_stroke
                .push(to_kanjivg_point(ev.position, bounds.origin, canvas_size));
            cx.notify();
        }),
        cx.listener(move |this, ev: &gpui::MouseMoveEvent, _, cx| {
            if this.hw_drawing {
                let bounds = *this.hw_canvas_bounds.borrow();
                this.hw_active_stroke.push(to_kanjivg_point(
                    ev.position,
                    bounds.origin,
                    canvas_size,
                ));
                cx.notify();
            }
        }),
        cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
            if this.hw_drawing {
                this.hw_drawing = false;
                let stroke = std::mem::take(&mut this.hw_active_stroke);
                this.state.add_hw_stroke(stroke);
                cx.notify();
            }
        }),
    );

    let mut cand_list = div().flex().flex_col().gap(px(8.0)).flex_1();
    if app.state.hw_candidates.is_empty() {
        cand_list = cand_list.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_muted)
                .child("Hãy vẽ từng nét chữ Kanji vào ô bên trái."),
        );
    } else {
        for (ci, c) in app.state.hw_candidates.iter().enumerate() {
            let k_str = c.kanji.clone();
            cand_list = cand_list.child(
                koto_button(
                    ("hw-cand", ci),
                    None,
                    format!("{} · {} ({:.0}%)", c.kanji, c.hanviet, c.score * 100.0_f32),
                    ButtonVariant::Secondary,
                    36.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.state.pick_hw_candidate(k_str.clone());
                    this.sync_inputs_from_state(window, cx);
                    cx.notify();
                })),
            );
        }
    }

    div()
        .id("hw-backdrop")
        .absolute()
        .inset_0()
        .bg(hsla(0.0, 0.0, 0.0, 0.56))
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.state.hw_open = false;
                cx.notify();
            }),
        )
        .child(
            div()
                .id("hw-modal")
                .w_full()
                .max_w(px(560.0))
                .max_h(px(540.0))
                .overflow_hidden()
                .bg(theme.surface)
                .border_2()
                .border_color(theme.border_strong)
                .rounded(px(18.0))
                .p(px(20.0))
                .shadow(vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.35),
                    offset: point(px(0.0), px(12.0)),
                    blur_radius: px(32.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(16.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child("Vẽ tay tra cứu Kanji"),
                        )
                        .child(
                            koto_button(
                                "hw-close-btn",
                                Some(icons::CLOSE),
                                "Đóng",
                                ButtonVariant::Ghost,
                                28.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.hw_open = false;
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_start()
                        .gap(px(18.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(canvas_el)
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(8.0))
                                        .child(
                                            koto_button(
                                                "hw-undo-btn",
                                                None,
                                                "Hoàn tác nét",
                                                ButtonVariant::Secondary,
                                                32.0,
                                                theme,
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.state.undo_hw_stroke();
                                                    cx.notify();
                                                }),
                                            ),
                                        )
                                        .child(
                                            koto_button(
                                                "hw-clear-btn",
                                                Some(icons::TRASH),
                                                "Xóa hết",
                                                ButtonVariant::Secondary,
                                                32.0,
                                                theme,
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.state.clear_hw();
                                                    cx.notify();
                                                }),
                                            ),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(180.0))
                                .max_h(px(300.0))
                                .overflow_y_scrollbar()
                                .id("hw-candidates-scroll")
                                .pr(px(10.0))
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(theme.text_secondary)
                                        .child("Gợi ý nhận diện:"),
                                )
                                .child(cand_list),
                        ),
                ),
        )
        .into_any_element()
}
