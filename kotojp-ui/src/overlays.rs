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
