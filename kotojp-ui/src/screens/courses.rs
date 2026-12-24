use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_badge, koto_button, koto_card, koto_progress_bar};
use crate::state::AppTab;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, px,
};

pub fn render_courses(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .w_full()
        .min_w(px(0.0));

    root = root.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(koto_badge(
                Some(icons::BOOK),
                format!(
                    "{} Bài từ vựng ({} từ)",
                    app.state.lessons.len(),
                    app.state.stats.total_vocab
                ),
                theme.primary_soft,
                theme.on_primary_soft,
                None,
            )),
    );

    let lessons = app.state.lessons.clone();
    if lessons.is_empty() {
        return root
            .child(
                koto_card(theme).child(
                    div()
                        .py(px(28.0))
                        .flex()
                        .justify_center()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(theme.text_muted)
                        .child("Chưa có dữ liệu bài học."),
                ),
            )
            .into_any_element();
    }

    let cols = if content_w >= 860.0 {
        3
    } else if content_w >= 540.0 {
        2
    } else {
        1
    };
    let mut grid = div().flex().flex_col().gap(px(12.0)).w_full();

    for chunk in lessons.chunks(cols) {
        let mut row = div().flex().flex_row().gap(px(12.0)).w_full();
        for l in chunk {
            let pct = if l.total > 0 {
                (l.mastered as f32 / l.total as f32).clamp(0.0_f32, 1.0_f32)
            } else {
                0.0_f32
            };
            let due_lbl = if l.due > 0 {
                format!("Ôn thẻ ({})", l.due)
            } else {
                "Ôn lại bài".to_string()
            };
            let lid = l.lesson;

            row = row.child(
                koto_card(theme)
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(6.0))
                            .child(koto_badge(
                                None,
                                format!("Bài {}", l.lesson),
                                theme.primary_soft,
                                theme.on_primary_soft,
                                None,
                            ))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_muted)
                                    .child(format!(
                                        "{}/{} ({:.0}%)",
                                        l.mastered,
                                        l.total,
                                        pct * 100.0_f32
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(15.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(l.title.clone()),
                    )
                    .child(koto_progress_bar(
                        pct,
                        7.0,
                        theme.surface_var,
                        theme.primary_button,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                koto_button(
                                    ("lesson-view-words", lid as usize),
                                    Some(icons::SEARCH),
                                    "Xem từ",
                                    ButtonVariant::Secondary,
                                    32.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.state.lesson_filter = lid;
                                        this.state.search_query.clear();
                                        this.state.status_filter = 0;
                                        this.state.reload_vocab_search();
                                        this.state.active_tab = AppTab::Dictionary;
                                        this.sync_inputs_from_state(window, cx);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_button(
                                    ("lesson-review-cards", lid as usize),
                                    Some(icons::PLAY),
                                    due_lbl,
                                    if l.due > 0 {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    32.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.start_lesson_practice_session(lid);
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            );
        }
        for _ in 0..(cols.saturating_sub(chunk.len())) {
            row = row.child(div().flex_1().min_w(px(0.0)));
        }
        grid = grid.child(row);
    }

    root.child(grid).into_any_element()
}
