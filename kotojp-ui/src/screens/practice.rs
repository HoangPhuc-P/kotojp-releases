use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_dropdown_button,
    koto_progress_bar, koto_soft_card, svg_icon,
};
use crate::state::{AppTab, PracticeSubMode};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, BoxShadow, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, hsla, point, px,
};
use gpui_component::scroll::ScrollableElement;
use kotojp_core::models::ReviewRating;

pub fn render_practice(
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

    // Mode switcher: Thẻ ghi nhớ / Trắc nghiệm / Gõ đáp án
    let mut mode_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (pm, ico, label) in [
        (PracticeSubMode::Flashcard, icons::LAYERS, "Thẻ ghi nhớ"),
        (PracticeSubMode::Quiz, icons::QUIZ, "Trắc nghiệm"),
        (PracticeSubMode::Typing, icons::KEYBOARD, "Gõ đáp án"),
    ] {
        mode_row = mode_row.child(
            koto_chip(
                ("practice-mode", pm as usize),
                Some(ico),
                label,
                app.state.practice_mode == pm,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.practice_mode = pm;
                if pm == PracticeSubMode::Quiz
                    && this.state.quiz_mode == "listening"
                    && let Some(q) = this.state.quiz_questions.get(this.state.quiz_index)
                {
                    this.platform.speak_japanese(&q.prompt, 1.0);
                }
                cx.notify();
            })),
        );
    }
    root = root.child(mode_row);

    let body = match app.state.practice_mode {
        PracticeSubMode::Quiz => render_quiz(app, theme, content_w, cx),
        PracticeSubMode::Typing => render_typing(app, theme, cx),
        PracticeSubMode::Flashcard => render_flashcard(app, theme, content_w, cx),
    };

    root.child(body).into_any_element()
}

fn render_lesson_dropdown(
    id_prefix: &'static str,
    selected_lesson: i32,
    app: &KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
    on_select: impl Fn(&mut KotoAppView, i32) + 'static + Copy,
) -> AnyElement {
    let mut list = div()
        .w_full()
        .max_h(px(200.0))
        .overflow_y_scrollbar()
        .id((id_prefix, 0usize))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border_strong)
        .rounded(px(12.0))
        .p(px(8.0))
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.0));

    list = list.child(
        koto_chip(
            (id_prefix, 9999usize),
            None,
            "Tất cả bài",
            selected_lesson == -1,
            theme,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            on_select(this, -1);
            cx.notify();
        })),
    );
    if app.state.custom_vocab_count > 0 {
        list = list.child(
            koto_chip(
                (id_prefix, 9998usize),
                None,
                format!("Từ của tôi ({})", app.state.custom_vocab_count),
                selected_lesson == 0,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                on_select(this, 0);
                cx.notify();
            })),
        );
    }
    for l in app.state.lessons.clone() {
        let lid = l.lesson;
        list = list.child(
            koto_chip(
                (id_prefix, lid as usize),
                None,
                format!("Bài {}", lid),
                selected_lesson == lid,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                on_select(this, lid);
                cx.notify();
            })),
        );
    }
    list.into_any_element()
}

fn render_flashcard(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    if app.state.fc_index >= app.state.fc_queue.len() {
        let acc = if app.state.fc_session_total > 0 {
            format!(
                "Bạn đã ôn {} thẻ · Ghi nhớ tốt {}/{} ({:.0}%)",
                app.state.fc_session_total,
                app.state.fc_session_correct,
                app.state.fc_session_total,
                (app.state.fc_session_correct as f32 / app.state.fc_session_total as f32) * 100.0
            )
        } else {
            "Bạn đã hoàn thành toàn bộ thẻ đến hạn trong hàng đợi này.".to_string()
        };

        return div()
            .w_full()
            .flex()
            .justify_center()
            .pt(px(24.0))
            .child(
                koto_card(theme)
                    .w_full()
                    .max_w(px(560.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(koto_badge(
                        Some(icons::SPARKLES),
                        "Hoàn thành phiên học!",
                        theme.good_bg,
                        theme.good_fg,
                        None,
                    ))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(20.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Tuyệt vời! Đã ôn hết hàng đợi"),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.0))
                            .text_color(theme.text_secondary)
                            .child(acc),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(10.0))
                            .pt(px(6.0))
                            .child(if app.state.can_undo_fc && app.state.fc_index > 0 {
                                koto_button(
                                    "fc-done-undo",
                                    Some(icons::UNDO),
                                    "Hoàn tác thẻ cuối",
                                    ButtonVariant::Secondary,
                                    38.0,
                                    theme,
                                )
                                .tooltip(|window, cx| {
                                    gpui_component::tooltip::Tooltip::new(
                                        "Quay lại thẻ vừa chấm (Phím Z)",
                                    )
                                    .build(window, cx)
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.undo_flashcard();
                                    cx.notify();
                                }))
                                .into_any_element()
                            } else {
                                div().into_any_element()
                            })
                            .child(
                                koto_button(
                                    "fc-reload",
                                    Some(icons::SYNC),
                                    if app.state.fc_lesson_filter > 0 {
                                        "Ôn lại bài này"
                                    } else {
                                        "Tải thêm thẻ"
                                    },
                                    ButtonVariant::Primary,
                                    38.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        let f = this.state.fc_lesson_filter;
                                        if f > 0 {
                                            this.state.start_lesson_practice_session(f);
                                        } else {
                                            this.state.start_flashcard_session(-1);
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_button(
                                    "fc-back-home",
                                    Some(icons::HOME),
                                    "Về Hôm nay",
                                    ButtonVariant::Secondary,
                                    38.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.state.active_tab = AppTab::Home;
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .into_any_element();
    }

    let card = app.state.fc_queue[app.state.fc_index].clone();
    let is_fav = card.is_favorite;
    let frac = (app.state.fc_index as f32) / (app.state.fc_queue.len().max(1) as f32);
    let speech = if card.hiragana.is_empty() {
        card.kanji.clone()
    } else {
        card.hiragana.clone()
    };
    let lesson_btn_lbl = if app.state.fc_lesson_filter <= 0 {
        "Tất cả bài".to_string()
    } else {
        format!("Bài {}", app.state.fc_lesson_filter)
    };

    let top_bar = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(koto_badge(
                    None,
                    format!(
                        "Thẻ {}/{} · Bài {}",
                        app.state.fc_index + 1,
                        app.state.fc_queue.len(),
                        card.lesson
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                ))
                .child(
                    koto_dropdown_button(
                        "fc-lesson-toggle",
                        Some(icons::BOOK),
                        lesson_btn_lbl,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.fc_lesson_picker_open = !this.state.fc_lesson_picker_open;
                        cx.notify();
                    })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.0))
                .child(if app.state.can_undo_fc && app.state.fc_index > 0 {
                    koto_button(
                        "fc-undo-btn",
                        Some(icons::UNDO),
                        "Hoàn tác",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Quay lại thẻ trước (Phím Z)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.undo_flashcard();
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(
                    koto_button(
                        "fc-speak-btn",
                        Some(icons::SPEAKER),
                        "Nghe",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Nghe phát âm (Phím A)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&speech, 1.0);
                    })),
                )
                .child(
                    koto_button(
                        "fc-shuffle-btn",
                        Some(icons::SHUFFLE),
                        "Trộn thẻ",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Trộn ngẫu nhiên (Phím R)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.shuffle_flashcards();
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "fc-fav-btn",
                        Some(if is_fav {
                            icons::STAR_FILLED
                        } else {
                            icons::STAR
                        }),
                        "",
                        if is_fav {
                            ButtonVariant::Accent
                        } else {
                            ButtonVariant::Secondary
                        },
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Đánh dấu yêu thích (Phím S)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_current_fc_favorite();
                        cx.notify();
                    })),
                ),
        );

    let mut face_content = div()
        .w_full()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0));

    if !app.state.fc_flipped {
        face_content = face_content
            .child(koto_badge(
                None,
                format!("{} · {}", card.word_type, card.level),
                theme.surface_var,
                theme.text_secondary,
                None,
            ))
            .child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(56.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(card.kanji.clone()),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .text_color(theme.text_muted)
                    .child("Chạm hoặc nhấp vào thẻ để xem đáp án"),
            );
    } else {
        let sub_parts: Vec<&str> = [
            if app.state.show_romaji && !card.romaji.is_empty() {
                Some(card.romaji.as_str())
            } else {
                None
            },
            if !card.hanviet.is_empty() {
                Some(card.hanviet.as_str())
            } else {
                None
            },
        ]
        .into_iter()
        .flatten()
        .collect();

        face_content = face_content.child(
            div()
                .font_family(FONT_JP_FAMILY)
                .text_size(px(30.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.primary)
                .child(card.hiragana.clone()),
        );
        if !sub_parts.is_empty() {
            face_content = face_content.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(sub_parts.join(" · ")),
            );
        }
        face_content = face_content.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(22.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(card.meaning.clone()),
        );
        if !app.state.fc_current_note.is_empty() {
            face_content = face_content.child(
                koto_soft_card(theme.primary_soft, theme.primary)
                    .px(px(12.0))
                    .py(px(6.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.on_primary_soft)
                            .child(format!("Ghi chú của bạn: {}", app.state.fc_current_note)),
                    ),
            );
        }
        if !card.example_jp.is_empty() {
            let ex_jp = card.example_jp.clone();
            face_content = face_content
                .child(
                    div()
                        .pt(px(8.0))
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(14.5))
                        .text_color(theme.text_secondary)
                        .child(card.example_jp.clone()),
                )
                .child(if !card.example_vi.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .text_color(theme.text_muted)
                        .child(card.example_vi.clone())
                } else {
                    div()
                })
                .child(
                    div().pt(px(4.0)).child(
                        koto_button(
                            "fc-speak-ex",
                            Some(icons::SPEAKER),
                            "Đọc ví dụ",
                            ButtonVariant::Secondary,
                            30.0,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.platform.speak_japanese(&ex_jp, 0.95);
                        })),
                    ),
                );
        }
    }

    let card_surface = div()
        .id("fc-flip-card")
        .w_full()
        .min_h(px(280.0))
        .rounded(px(22.0))
        .bg(theme.surface)
        .border_color(if app.state.fc_flipped {
            theme.primary
        } else {
            theme.border
        })
        .border_1()
        .p(px(24.0))
        .flex()
        .flex_col()
        .cursor_pointer()
        .shadow(vec![BoxShadow {
            color: hsla(0.61_f32, 0.30_f32, 0.1_f32, 0.08_f32),
            offset: point(px(0.0), px(6.0)),
            blur_radius: px(18.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .hover(|s| s.border_color(theme.primary))
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.flip_flashcard(this.platform.as_ref());
            cx.notify();
        }))
        .child(face_content);

    // Zen-Clean: Hide 4 FSRS rating buttons until card is flipped!
    let action_area: AnyElement = if !app.state.fc_flipped {
        koto_button(
            "fc-reveal-btn",
            None,
            "Hiện đáp án",
            ButtonVariant::Primary,
            48.0,
            theme,
        )
        .w_full()
        .tooltip(|window, cx| {
            gpui_component::tooltip::Tooltip::new("Phím tắt: Space").build(window, cx)
        })
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.flip_flashcard(this.platform.as_ref());
            cx.notify();
        }))
        .into_any_element()
    } else {
        let prev = app.state.fc_preview.clone();
        let ratings = [
            (
                ReviewRating::Again,
                "Quên rồi",
                "1",
                prev.as_ref()
                    .map(|p| p.again_label.clone())
                    .unwrap_or_else(|| "1 phút".into()),
                theme.again_bg,
                theme.again_fg,
                theme.again,
            ),
            (
                ReviewRating::Hard,
                "Hơi khó",
                "2",
                prev.as_ref()
                    .map(|p| p.hard_label.clone())
                    .unwrap_or_else(|| "10 phút".into()),
                theme.hard_bg,
                theme.hard_fg,
                theme.hard,
            ),
            (
                ReviewRating::Good,
                "Nhớ tốt",
                "3",
                prev.as_ref()
                    .map(|p| p.good_label.clone())
                    .unwrap_or_else(|| "1 ngày".into()),
                theme.good_bg,
                theme.good_fg,
                theme.good,
            ),
            (
                ReviewRating::Easy,
                "Quá dễ",
                "4",
                prev.as_ref()
                    .map(|p| p.easy_label.clone())
                    .unwrap_or_else(|| "4 ngày".into()),
                theme.easy_bg,
                theme.easy_fg,
                theme.easy,
            ),
        ];

        let rate_cols = if content_w >= 620.0 { 4 } else { 2 };
        let mut rating_grid = div().flex().flex_col().gap(px(10.0)).w_full();
        for (r_chunk_idx, chunk) in ratings.chunks(rate_cols).enumerate() {
            let mut rating_row = div().flex().flex_row().gap(px(10.0)).w_full();
            for (c_idx, (rating, title, key_lbl, interval, bg, fg, b_col)) in
                chunk.iter().cloned().enumerate()
            {
                let ri = r_chunk_idx * rate_cols + c_idx;
                rating_row = rating_row.child(
                    div()
                        .id(("fc-rate", ri))
                        .flex_1()
                        .min_w(px(0.0))
                        .h(px(64.0))
                        .rounded(px(14.0))
                        .bg(bg)
                        .border_2()
                        .border_color(b_col)
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(2.0))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .tooltip(move |window, cx| {
                            gpui_component::tooltip::Tooltip::new(format!("Phím tắt: {}", key_lbl))
                                .build(window, cx)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.submit_flashcard_rating(rating);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(title),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(interval),
                        ),
                );
            }
            rating_grid = rating_grid.child(rating_row);
        }
        rating_grid.into_any_element()
    };

    let mut inner = div()
        .w_full()
        .max_w(px(720.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(top_bar);

    if app.state.fc_lesson_picker_open {
        inner = inner.child(render_lesson_dropdown(
            "fc-lesson-pick",
            app.state.fc_lesson_filter,
            app,
            theme,
            cx,
            |this, lid| {
                if lid > 0 {
                    this.state.start_lesson_practice_session(lid);
                } else {
                    this.state.start_flashcard_session(-1);
                }
            },
        ));
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            inner
                .child(koto_progress_bar(
                    frac,
                    7.0,
                    theme.surface_var,
                    theme.primary_button,
                ))
                .child(card_surface)
                .child(action_area),
        )
        .into_any_element()
}

fn render_quiz(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let total = app.state.quiz_questions.len();
    let cur = (app.state.quiz_index + 1).min(total.max(1));
    let is_last = total > 0 && app.state.quiz_index + 1 == total;

    let mut modes = div().flex().flex_row().flex_wrap().gap(px(8.0));
    let lesson_btn_lbl = if app.state.quiz_lesson_filter <= 0 {
        "Tất cả bài".to_string()
    } else {
        format!("Bài {}", app.state.quiz_lesson_filter)
    };
    modes = modes.child(
        koto_dropdown_button(
            "quiz-lesson-toggle",
            Some(icons::BOOK),
            lesson_btn_lbl,
            33.0,
            theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.quiz_lesson_picker_open = !this.state.quiz_lesson_picker_open;
            cx.notify();
        })),
    );
    for (qi, (qm, label)) in [
        ("meaning", "Chọn nghĩa"),
        ("reading", "Chọn cách đọc"),
        ("listening", "Nghe hiểu"),
        ("fill_blank", "Điền vào câu"),
    ]
    .iter()
    .enumerate()
    {
        let mode_str = *qm;
        modes = modes.child(
            koto_chip(
                ("quiz-mode", qi),
                None,
                *label,
                app.state.quiz_mode == mode_str,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state
                    .start_quiz_session(mode_str, Some(this.platform.as_ref()));
                cx.notify();
            })),
        );
    }

    let top = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(modes)
        .child(koto_badge(
            None,
            format!("Câu {}/{} · Điểm {}", cur, total, app.state.quiz_score),
            theme.primary_soft,
            theme.on_primary_soft,
            None,
        ));

    let body = if let Some(q) = app.state.quiz_questions.get(app.state.quiz_index).cloned() {
        let prompt_block = if app.state.quiz_mode == "listening" {
            let p_txt = q.prompt.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(18.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Nghe phát âm và chọn nghĩa đúng:"),
                )
                .child(
                    div().flex().flex_row().child(
                        koto_button(
                            "quiz-listen-play",
                            Some(icons::SPEAKER),
                            "Nghe lại",
                            ButtonVariant::Primary,
                            36.0,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.platform.speak_japanese(&p_txt, 1.0);
                        })),
                    ),
                )
        } else {
            let mut d = div().flex().flex_col().gap(px(4.0)).child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(30.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(q.prompt.clone()),
            );
            if !q.sub_prompt.is_empty() {
                d = d.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(theme.text_muted)
                        .child(q.sub_prompt.clone()),
                );
            }
            d
        };

        let opt_cols = if content_w >= 580.0 { 2 } else { 1 };
        let mut opts_grid = div().flex().flex_col().gap(px(10.0)).w_full();
        for (ri, pair) in q.options.chunks(opt_cols).enumerate() {
            let mut row = div().flex().flex_row().gap(px(10.0)).w_full();
            for (oi, opt_text) in pair.iter().enumerate() {
                let idx = ri * opt_cols + oi;
                let (bg, fg, b_col) = if let Some(chosen) = app.state.quiz_chosen_idx {
                    if idx as i32 == q.correct_index {
                        (theme.good_bg, theme.good_fg, theme.good)
                    } else if idx == chosen {
                        (theme.again_bg, theme.again_fg, theme.again)
                    } else {
                        (theme.surface_var, theme.text_muted, theme.border)
                    }
                } else {
                    (theme.surface_var, theme.text_primary, theme.border_strong)
                };

                row = row.child(
                    div()
                        .id(("quiz-opt", idx))
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(52.0))
                        .px(px(14.0))
                        .py(px(10.0))
                        .rounded(px(12.0))
                        .bg(bg)
                        .border_2()
                        .border_color(b_col)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .hover(|s| s.border_color(theme.primary))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.answer_quiz(idx);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(6.0))
                                .bg(theme.surface)
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_muted)
                                .child(format!("{}", idx + 1)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(opt_text.clone()),
                        ),
                );
            }
            opts_grid = opts_grid.child(row);
        }

        let mut card = koto_card(theme)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(prompt_block)
            .child(opts_grid);

        if let Some(chosen) = app.state.quiz_chosen_idx {
            let ok = chosen as i32 == q.correct_index;
            let (bg, fg, b_col) = if ok {
                (theme.good_bg, theme.good_fg, theme.good)
            } else {
                (theme.again_bg, theme.again_fg, theme.again)
            };
            let msg = if ok {
                "Chính xác!".to_string()
            } else {
                format!("Chưa đúng — Đáp án đúng: {}", q.correct_answer)
            };
            card = card.child(
                koto_soft_card(bg, b_col)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg_icon(
                                if ok { icons::CHECK } else { icons::CLOSE },
                                16.0,
                                fg,
                            ))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(14.5))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(fg)
                                    .child(msg),
                            ),
                    )
                    .child(
                        koto_button(
                            "quiz-next-btn",
                            Some(icons::CHEVRON_RIGHT),
                            if is_last {
                                "Xem kết quả"
                            } else {
                                "Câu tiếp theo"
                            },
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .tooltip(|window, cx| {
                            gpui_component::tooltip::Tooltip::new("Phím tắt: Enter")
                                .build(window, cx)
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.next_quiz_question(Some(this.platform.as_ref()));
                            cx.notify();
                        })),
                    ),
            );
        }

        card.into_any_element()
    } else {
        koto_card(theme)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .py(px(28.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(24.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.primary)
                    .child(format!(
                        "Kết quả Trắc nghiệm: {}/{}",
                        app.state.quiz_score, total
                    )),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.0))
                    .text_color(theme.text_secondary)
                    .child(if total == 0 {
                        "Chưa đủ câu hỏi cho bài học này ở chế độ hiện tại."
                    } else {
                        "Làm thêm bộ câu hỏi mới để luyện phản xạ nhé!"
                    }),
            )
            .child(
                koto_button(
                    "quiz-restart",
                    Some(icons::SHUFFLE),
                    "Làm bộ mới",
                    ButtonVariant::Primary,
                    38.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    let m = this.state.quiz_mode.clone();
                    this.state
                        .start_quiz_session(&m, Some(this.platform.as_ref()));
                    cx.notify();
                })),
            )
            .into_any_element()
    };

    let mut inner = div()
        .w_full()
        .max_w(px(720.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(top);

    if app.state.quiz_lesson_picker_open {
        inner = inner.child(render_lesson_dropdown(
            "quiz-lesson-pick",
            app.state.quiz_lesson_filter,
            app,
            theme,
            cx,
            |this, lid| {
                this.state.quiz_lesson_filter = lid;
                let m = this.state.quiz_mode.clone();
                this.state
                    .start_quiz_session(&m, Some(this.platform.as_ref()));
            },
        ));
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(inner.child(body))
        .into_any_element()
}

fn render_typing(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    use gpui_component::input::Input;

    if app.state.fc_index >= app.state.fc_queue.len() {
        return div()
            .w_full()
            .flex()
            .justify_center()
            .pt(px(24.0))
            .child(
                koto_card(theme)
                    .w_full()
                    .max_w(px(560.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(koto_badge(
                        Some(icons::SPARKLES),
                        "Hoàn thành luyện gõ!",
                        theme.good_bg,
                        theme.good_fg,
                        None,
                    ))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(format!(
                                "Bạn vừa gõ {} thẻ · Đúng {}/{}",
                                app.state.fc_session_total,
                                app.state.fc_session_correct,
                                app.state.fc_session_total
                            )),
                    )
                    .child(
                        koto_button(
                            "typing-reload",
                            Some(icons::SYNC),
                            "Tải thêm thẻ",
                            ButtonVariant::Primary,
                            38.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state
                                .start_flashcard_session(this.state.fc_lesson_filter);
                            this.typing_answer_input.update(cx, |inp, cx| {
                                inp.set_value(String::new(), window, cx);
                            });
                            cx.notify();
                        })),
                    ),
            )
            .into_any_element();
    }

    let card = app.state.fc_queue[app.state.fc_index].clone();
    let frac = (app.state.fc_index as f32) / (app.state.fc_queue.len().max(1) as f32);
    let submitted = app.state.typing_submitted;
    let is_ok = app.state.typing_is_correct;
    let speech = if card.hiragana.is_empty() {
        card.kanji.clone()
    } else {
        card.hiragana.clone()
    };

    let mut body = koto_card(theme)
        .w_full()
        .max_w(px(640.0))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(koto_badge(
                    None,
                    format!(
                        "Thẻ {}/{} · {}",
                        app.state.fc_index + 1,
                        app.state.fc_queue.len(),
                        if card.lesson == 0 {
                            "Từ của tôi".to_string()
                        } else {
                            format!("Bài {}", card.lesson)
                        }
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                ))
                .child(
                    koto_button(
                        "typing-speak",
                        Some(icons::SPEAKER),
                        "Nghe gợi ý",
                        ButtonVariant::Secondary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&speech, 1.0);
                    })),
                ),
        )
        .child(koto_progress_bar(
            frac,
            6.0,
            theme.surface_var,
            theme.primary_button,
        ))
        .child(
            div()
                .py(px(14.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(46.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(card.kanji.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(card.meaning.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(Input::new(&app.typing_answer_input).cleanable(true))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.primary)
                        .child(if app.state.typing_input_kana.is_empty() {
                            "Gõ Romaji để tự chuyển sang Hiragana (Active Recall)".to_string()
                        } else {
                            format!("Hiragana: {}", app.state.typing_input_kana)
                        }),
                ),
        );

    if submitted {
        body = body
            .child(
                koto_soft_card(
                    if is_ok { theme.good_bg } else { theme.again_bg },
                    if is_ok { theme.good } else { theme.again },
                )
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if is_ok { theme.good_fg } else { theme.again_fg })
                        .child(if is_ok {
                            format!("Chính xác! {} ({})", card.hiragana, card.romaji)
                        } else {
                            format!(
                                "Chưa đúng — Đáp án đúng: {} ({})",
                                card.hiragana, card.romaji
                            )
                        }),
                )
                .child(if !app.state.fc_current_note.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(if is_ok { theme.good_fg } else { theme.again_fg })
                        .child(format!("Ghi chú: {}", app.state.fc_current_note))
                } else if !card.note.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(if is_ok { theme.good_fg } else { theme.again_fg })
                        .child(format!("Mẹo: {}", card.note))
                } else {
                    div()
                }),
            )
            .child(
                koto_button(
                    "typing-next",
                    Some(icons::CHEVRON_RIGHT),
                    "Thẻ tiếp theo (Enter)",
                    ButtonVariant::Primary,
                    44.0,
                    theme,
                )
                .w_full()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.state.next_typing_card();
                    this.typing_answer_input.update(cx, |inp, cx| {
                        inp.set_value(String::new(), window, cx);
                        inp.focus(window, cx);
                    });
                    cx.notify();
                })),
            );
    } else {
        body = body.child(
            koto_button(
                "typing-check",
                Some(icons::CHECK),
                "Kiểm tra đáp án (Enter)",
                ButtonVariant::Primary,
                44.0,
                theme,
            )
            .w_full()
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.submit_typing_answer(this.platform.as_ref());
                cx.notify();
            })),
        );
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .pt(px(8.0))
        .child(body)
        .into_any_element()
}
