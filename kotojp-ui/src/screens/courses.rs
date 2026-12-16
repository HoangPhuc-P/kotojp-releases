use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar,
};
use crate::state::{AppTab, CourseSubTab, DictSubMode, PracticeSubMode};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::input::Input;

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

    // Top sub-tabs
    root = root.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(10.0))
            .child(
                koto_chip(
                    "course-tab-lessons",
                    Some(icons::BOOK),
                    format!(
                        "{} Bài từ vựng ({} từ)",
                        app.state.lessons.len(),
                        app.state.stats.total_vocab
                    ),
                    app.state.course_subtab == CourseSubTab::Lessons,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.course_subtab = CourseSubTab::Lessons;
                    cx.notify();
                })),
            )
            .child(
                koto_chip(
                    "course-tab-kanji",
                    Some(icons::PEN),
                    format!("Bảng Kanji N3 ({} chữ)", app.state.stats.total_kanji),
                    app.state.course_subtab == CourseSubTab::Kanji,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.course_subtab = CourseSubTab::Kanji;
                    cx.notify();
                })),
            ),
    );

    match app.state.course_subtab {
        CourseSubTab::Lessons => {
            let lessons = app.state.lessons.clone();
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
                        format!("Ôn thẻ ({})", l.total)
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
                                        Some(theme.primary),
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
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.state.lesson_filter = lid;
                                                this.state.dict_mode = DictSubMode::Vocab;
                                                this.state.reload_vocab_search();
                                                this.state.active_tab = AppTab::Dictionary;
                                                this.sync_inputs_from_state(window, cx);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        koto_button(
                                            ("lesson-review-cards", lid as usize),
                                            Some(icons::PLAY),
                                            due_lbl,
                                            ButtonVariant::Primary,
                                            32.0,
                                            theme,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.state.start_flashcard_session(lid);
                                                this.state.practice_mode =
                                                    PracticeSubMode::Flashcard;
                                                this.state.active_tab = AppTab::Practice;
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            ),
                    );
                }
                for _ in 0..(cols.saturating_sub(chunk.len())) {
                    row = row.child(div().flex_1().min_w(px(0.0)));
                }
                grid = grid.child(row);
            }
            root = root.child(grid);
        }
        CourseSubTab::Kanji => {
            root = root.child(
                div()
                    .w_full()
                    .child(Input::new(&app.kanji_search_input).cleanable(true)),
            );

            if let Some(k) = app.state.selected_kanji.clone() {
                let k_char = k.kanji.clone();
                let mut detail = div()
                    .bg(theme.surface)
                    .border_2()
                    .border_color(theme.primary)
                    .rounded(px(16.0))
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(14.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(14.0))
                                    .child(
                                        div()
                                            .font_family(FONT_JP_FAMILY)
                                            .text_size(px(44.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(theme.primary)
                                            .child(k.kanji.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(3.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .child(
                                                        div()
                                                            .font_family(FONT_UI_FAMILY)
                                                            .text_size(px(16.5))
                                                            .font_weight(gpui::FontWeight::BOLD)
                                                            .text_color(theme.text_primary)
                                                            .child(k.hanviet.clone()),
                                                    )
                                                    .child(koto_badge(
                                                        None,
                                                        format!(
                                                            "{} · {} nét",
                                                            k.level, k.stroke_count
                                                        ),
                                                        theme.primary_soft,
                                                        theme.on_primary_soft,
                                                        Some(theme.primary),
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .font_family(FONT_JP_FAMILY)
                                                    .text_size(px(13.0))
                                                    .text_color(theme.text_secondary)
                                                    .child(format!(
                                                        "Âm On: {} | Âm Kun: {}",
                                                        k.onyomi, k.kunyomi
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .font_family(FONT_UI_FAMILY)
                                                    .text_size(px(14.0))
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary)
                                                    .child(k.meaning_vi.clone()),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(8.0))
                                    .child(
                                        koto_button(
                                            "kanji-detail-search-vocab",
                                            Some(icons::SEARCH),
                                            "Tra từ chứa chữ này",
                                            ButtonVariant::Secondary,
                                            34.0,
                                            theme,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.state.search_query = k_char.clone();
                                                this.state.lesson_filter = -1;
                                                this.state.dict_mode = DictSubMode::Vocab;
                                                this.state.reload_vocab_search();
                                                this.state.active_tab = AppTab::Dictionary;
                                                this.sync_inputs_from_state(window, cx);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        koto_button(
                                            "kanji-detail-practice-write",
                                            Some(icons::PEN),
                                            "Tập viết chữ này",
                                            ButtonVariant::Primary,
                                            34.0,
                                            theme,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.state.jump_to_kanji_writing(&k.kanji);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        koto_button(
                                            "kanji-detail-close",
                                            Some(icons::CLOSE),
                                            "Đóng",
                                            ButtonVariant::Ghost,
                                            34.0,
                                            theme,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.state.selected_kanji = None;
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            ),
                    );

                if !app.state.selected_kanji_vocabs.is_empty() {
                    let mut rel_row = div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_muted)
                                .child("Từ liên quan:"),
                        );
                    for (vi, v) in app.state.selected_kanji_vocabs.iter().take(6).enumerate() {
                        let vc = v.clone();
                        rel_row = rel_row.child(
                            koto_chip(
                                ("kanji-rel-vocab", vi),
                                None,
                                format!("{} ({})", v.kanji, v.hiragana),
                                false,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.state.select_vocab(vc.clone());
                                    this.state.dict_mode = DictSubMode::Vocab;
                                    this.state.active_tab = AppTab::Dictionary;
                                    cx.notify();
                                },
                            )),
                        );
                    }
                    detail = detail.child(rel_row);
                }
                root = root.child(detail);
            }

            let list = app.state.kanji_list.clone();
            let sel_kanji_ch = app.state.selected_kanji.as_ref().map(|s| s.kanji.clone());
            let kanji_cols = ((content_w + 10.0) / 112.0).floor().clamp(3.0, 8.0) as usize;
            let mut grid = div().flex().flex_col().gap(px(10.0)).w_full();
            for (r_idx, row_items) in list.chunks(kanji_cols).enumerate() {
                let mut row = div().flex().flex_row().gap(px(10.0)).w_full();
                for (c_idx, k) in row_items.iter().enumerate() {
                    let is_sel = sel_kanji_ch.as_deref() == Some(k.kanji.as_str());
                    let kc = k.clone();
                    let sub_lbl = if k.hanviet.is_empty() {
                        k.level.clone()
                    } else {
                        k.hanviet.clone()
                    };
                    let idx_lbl = k
                        .soumatome_index
                        .map(|n| format!("#{}", n))
                        .unwrap_or_default();

                    row = row.child(
                        div()
                            .id(("kanji-tile", r_idx * kanji_cols + c_idx))
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .h(px(92.0))
                            .rounded(px(14.0))
                            .bg(if is_sel {
                                theme.primary_soft
                            } else {
                                theme.surface
                            })
                            .border_color(if is_sel {
                                theme.primary
                            } else {
                                theme.border_strong
                            })
                            .when(is_sel, |s| s.border_2())
                            .when(!is_sel, |s| s.border_1())
                            .p(px(8.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .hover(|s| s.border_color(theme.primary))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.open_kanji_detail(kc.clone());
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .justify_start()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(10.5))
                                    .text_color(theme.text_muted)
                                    .child(idx_lbl),
                            )
                            .child(
                                div()
                                    .font_family(FONT_JP_FAMILY)
                                    .text_size(px(30.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(k.kanji.clone()),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .min_w(px(0.0))
                                    .overflow_hidden()
                                    .truncate()
                                    .text_center()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(11.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(if is_sel {
                                        theme.on_primary_soft
                                    } else {
                                        theme.primary
                                    })
                                    .child(sub_lbl),
                            ),
                    );
                }
                for _ in 0..(kanji_cols.saturating_sub(row_items.len())) {
                    row = row.child(div().flex_1().min_w(px(0.0)));
                }
                grid = grid.child(row);
            }
            root = root.child(grid);
        }
    }

    root.into_any_element()
}

trait FluentHelper: Sized {
    fn when(self, cond: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if cond { f(self) } else { self }
    }
}
impl<T> FluentHelper for T {}
