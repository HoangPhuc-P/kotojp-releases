use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_button};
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

    let sel_idx = app.state.spotlight_selected_idx;

    let mut results_col = div()
        .w_full()
        .max_h(px(330.0))
        .overflow_y_scrollbar()
        .id("spotlight-results-scroll")
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(6.0));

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
            let is_sel = idx == sel_idx;
            let mut row = div()
                .id(("spotlight-item", idx))
                .p(px(10.0))
                .rounded(px(12.0))
                .bg(if is_sel {
                    theme.primary_soft
                } else {
                    theme.surface_var
                })
                .border_color(if is_sel { theme.primary } else { theme.border })
                .cursor_pointer()
                .hover(|s| s.border_color(theme.primary).bg(theme.primary_soft))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.select_spotlight_vocab(vc.clone());
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(17.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.text_primary
                                })
                                .child(v.kanji.clone()),
                        )
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.primary
                                })
                                .child(v.hiragana.clone()),
                        ),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .text_color(if is_sel {
                            theme.on_primary_soft
                        } else {
                            theme.text_secondary
                        })
                        .child(v.meaning.clone()),
                );

            if is_sel {
                row = row.border_2();
            } else {
                row = row.border_1();
            }
            results_col = results_col.child(row);
        }
    }

    div()
        .id("spotlight-backdrop")
        .absolute()
        .inset_0()
        .bg(hsla(0.0, 0.0, 0.0, 0.52))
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
                .max_w(px(580.0))
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border_strong)
                .rounded(px(18.0))
                .p(px(18.0))
                .shadow(vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.30),
                    offset: point(px(0.0), px(12.0)),
                    blur_radius: px(28.0),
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
                                .text_size(px(16.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child("Tra cứu nhanh"),
                        )
                        .child(
                            koto_button(
                                "spotlight-close",
                                Some(icons::CLOSE),
                                "",
                                ButtonVariant::Ghost,
                                28.0,
                                theme,
                            )
                            .tooltip(|window, cx| {
                                gpui_component::tooltip::Tooltip::new("Đóng (Esc)")
                                    .build(window, cx)
                            })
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
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme.text_muted)
                        .child("↑/↓ để chọn · Enter để mở từ · Esc để đóng"),
                ),
        )
        .into_any_element()
}
