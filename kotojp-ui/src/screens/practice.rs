use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, KanjiCanvasConfig, koto_badge, koto_button, koto_card, koto_chip,
    koto_progress_bar, koto_soft_card, render_kanji_canvas_box, svg_icon, to_kanjivg_point,
};
use crate::state::{AppTab, PracticeSubMode};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, BoxShadow, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, hsla, point, px,
};
use gpui_component::input::Input;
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

    // Practice mode switcher
    let mut mode_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (pm, ico, label) in [
        (PracticeSubMode::Flashcard, icons::LAYERS, "Thẻ ghi nhớ"),
        (PracticeSubMode::Quiz, icons::CHECK, "Trắc nghiệm"),
        (PracticeSubMode::Typing, icons::KEYBOARD, "Gõ tiếng Nhật"),
        (PracticeSubMode::Writing, icons::PEN, "Tập viết Kanji"),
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
                cx.notify();
            })),
        );
    }
    root = root.child(mode_row);

    let body = match app.state.practice_mode {
        PracticeSubMode::Flashcard => render_flashcard(app, theme, content_w, cx),
        PracticeSubMode::Quiz => render_quiz(app, theme, content_w, cx),
        PracticeSubMode::Typing => render_typing(app, theme, window, cx),
        PracticeSubMode::Writing => render_writing(app, theme, content_w, window, cx),
    };

    root.child(body).into_any_element()
}

fn render_flashcard(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    if app.state.fc_index >= app.state.fc_queue.len() {
        return div()
            .w_full()
            .flex()
            .justify_center()
            .pt(px(28.0))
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
                        Some(theme.good),
                    ))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(20.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Tuyệt vời! Bạn đã ôn hết hàng đợi hiện tại"),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.0))
                            .text_color(theme.text_secondary)
                            .child(format!(
                                "Bạn vừa hoàn thành {} thẻ trong phiên này. Ôn đều mỗi ngày để nhớ cực lâu!",
                                app.state.fc_session_total
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(10.0))
                            .pt(px(6.0))
                            .child(
                                koto_button(
                                    "fc-reload",
                                    Some(icons::SYNC),
                                    "Tải thêm thẻ mới",
                                    ButtonVariant::Primary,
                                    38.0,
                                    theme,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let f = this.state.fc_lesson_filter;
                                    this.state.start_flashcard_session(f);
                                    cx.notify();
                                })),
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
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.active_tab = AppTab::Home;
                                    cx.notify();
                                })),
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

    let top_bar = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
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
            Some(theme.primary),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.0))
                .child(
                    koto_button(
                        "fc-speak-btn",
                        Some(icons::SPEAKER),
                        "Nghe (A)",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&speech, 1.0);
                    })),
                )
                .child(
                    koto_button(
                        "fc-shuffle-btn",
                        Some(icons::SHUFFLE),
                        "Trộn (R)",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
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
                Some(theme.border_strong),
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
                    .child("Nhấp vào thẻ hoặc nhấn Space để lật đáp án"),
            );
    } else {
        let sub = if app.state.show_romaji && !card.romaji.is_empty() {
            format!("{} · {}", card.romaji, card.hanviet)
        } else {
            card.hanviet.clone()
        };
        face_content = face_content
            .child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(30.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.primary)
                    .child(card.hiragana.clone()),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(sub),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(22.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(card.meaning.clone()),
            );
        if !card.example_jp.is_empty() {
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
                });
        }
    }

    let card_surface = div()
        .id("fc-flip-card")
        .w_full()
        .min_h(px(270.0))
        .rounded(px(22.0))
        .bg(theme.surface)
        .border_2()
        .border_color(if app.state.fc_flipped {
            theme.primary
        } else {
            theme.border_strong
        })
        .p(px(24.0))
        .flex()
        .flex_col()
        .cursor_pointer()
        .shadow(vec![BoxShadow {
            color: hsla(0.61_f32, 0.35_f32, 0.1_f32, 0.12_f32),
            offset: point(px(0.0), px(8.0)),
            blur_radius: px(22.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .hover(|s| s.border_color(theme.primary))
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.flip_flashcard(this.platform.as_ref());
            cx.notify();
        }))
        .child(face_content);

    // 4 FSRS rating buttons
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
                .unwrap_or_else(|| "12 giờ".into()),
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
                            .child(format!("{} · [{}]", interval, key_lbl)),
                    ),
            );
        }
        rating_grid = rating_grid.child(rating_row);
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .w_full()
                .max_w(px(720.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(top_bar)
                .child(koto_progress_bar(
                    frac,
                    7.0,
                    theme.surface_var,
                    theme.primary_button,
                ))
                .child(card_surface)
                .child(rating_grid),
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

    let mut top = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0));
    let mut modes = div().flex().flex_row().flex_wrap().gap(px(8.0));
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
                this.state.start_quiz_session(mode_str);
                cx.notify();
            })),
        );
    }
    top = top.child(modes).child(koto_badge(
        None,
        format!("Câu {}/{} · Điểm {}", cur, total, app.state.quiz_score),
        theme.primary_soft,
        theme.on_primary_soft,
        Some(theme.primary),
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
                            "Phát âm lại",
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
                        .justify_between()
                        .cursor_pointer()
                        .hover(|s| s.border_color(theme.primary))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.answer_quiz(idx);
                            cx.notify();
                        }))
                        .child(
                            div()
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
                            "Câu tiếp theo",
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.next_quiz_question();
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
                    .child("Làm thêm bộ câu hỏi mới để luyện phản xạ nhé!"),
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
                    this.state.start_quiz_session(&m);
                    cx.notify();
                })),
            )
            .into_any_element()
    };

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .w_full()
                .max_w(px(720.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(top)
                .child(body),
        )
        .into_any_element()
}

fn render_typing(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    _window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let Some(v) = app.state.typing_queue.get(app.state.typing_index).cloned() else {
        return div().into_any_element();
    };

    let status_el = if app.state.typing_matched {
        div()
            .font_family(FONT_JP_FAMILY)
            .text_size(px(16.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.good)
            .child(format!("Chính xác: {}!", app.state.typing_kana_preview))
            .into_any_element()
    } else if !app.state.typing_kana_preview.is_empty() {
        div()
            .font_family(FONT_JP_FAMILY)
            .text_size(px(17.0))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.primary)
            .child(format!("Chữ Kana: {}", app.state.typing_kana_preview))
            .into_any_element()
    } else if app.state.typing_show_hint {
        div()
            .font_family(FONT_JP_FAMILY)
            .text_size(px(14.5))
            .text_color(theme.text_muted)
            .child(format!("Gợi ý: {} ({})", v.hiragana, v.romaji))
            .into_any_element()
    } else {
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(13.0))
            .text_color(theme.text_muted)
            .child("Gõ Romaji rồi đối chiếu kết quả Kana tức thì")
            .into_any_element()
    };

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            koto_card(theme)
                .w_full()
                .max_w(px(620.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(14.0))
                .child(koto_badge(
                    Some(icons::KEYBOARD),
                    format!(
                        "Gõ tiếng Nhật · {}/{}",
                        app.state.typing_index + 1,
                        app.state.typing_queue.len()
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    Some(theme.primary),
                ))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(48.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(v.kanji.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(17.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(v.meaning.clone()),
                )
                .child(
                    div()
                        .w_full()
                        .max_w(px(460.0))
                        .child(Input::new(&app.typing_input_state).cleanable(true)),
                )
                .child(status_el)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap(px(10.0))
                        .pt(px(4.0))
                        .child(
                            koto_button(
                                "typing-hint-btn",
                                Some(icons::HELP),
                                "Xem gợi ý",
                                ButtonVariant::Secondary,
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.typing_show_hint = true;
                                cx.notify();
                            })),
                        )
                        .child(
                            koto_button(
                                "typing-next-btn",
                                Some(icons::CHEVRON_RIGHT),
                                "Từ tiếp theo",
                                ButtonVariant::Primary,
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.state.next_typing_word();
                                    this.typing_input_state.update(cx, |inp, cx| {
                                        inp.set_value("", window, cx);
                                    });
                                    cx.notify();
                                },
                            )),
                        ),
                ),
        )
        .into_any_element()
}

fn render_writing(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    _window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let Some(k) = app
        .state
        .writing_kanji_list
        .get(app.state.writing_index)
        .cloned()
    else {
        return div().into_any_element();
    };

    let anim_t = app.state.writing_anim_progress();
    let total_strokes = k.strokes_svg.len().max(1);
    let canvas_size = 264.0_f32;

    let canvas_el = render_kanji_canvas_box(
        KanjiCanvasConfig {
            id: "practice-kanji-canvas".into(),
            size_px: canvas_size,
            ref_strokes_svg: k.strokes_svg.clone(),
            highlight_stroke_idx: Some(app.state.writing_stroke_idx),
            anim_progress: anim_t,
            user_strokes: app.state.writing_strokes.clone(),
            active_stroke: app.writing_active_stroke.clone(),
            bounds_out: app.writing_canvas_bounds.clone(),
        },
        theme,
        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
            let bounds = *this.writing_canvas_bounds.borrow();
            this.writing_drawing = true;
            this.writing_active_stroke.clear();
            this.writing_active_stroke.push(to_kanjivg_point(
                ev.position,
                bounds.origin,
                canvas_size,
            ));
            cx.notify();
        }),
        cx.listener(move |this, ev: &gpui::MouseMoveEvent, _, cx| {
            if this.writing_drawing {
                let bounds = *this.writing_canvas_bounds.borrow();
                this.writing_active_stroke.push(to_kanjivg_point(
                    ev.position,
                    bounds.origin,
                    canvas_size,
                ));
                cx.notify();
            }
        }),
        cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
            if this.writing_drawing {
                this.writing_drawing = false;
                let stroke = std::mem::take(&mut this.writing_active_stroke);
                this.state.submit_writing_stroke(stroke);
                cx.notify();
            }
        }),
    );

    let mut info_col = div()
        .flex_1()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(koto_badge(
            None,
            format!("Kanji {} · {} nét", k.level, k.stroke_count),
            theme.primary_soft,
            theme.on_primary_soft,
            Some(theme.primary),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .gap(px(12.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(50.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(k.kanji.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(20.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.primary)
                        .child(k.hanviet.clone()),
                ),
        )
        .child(
            div()
                .font_family(FONT_JP_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_secondary)
                .child(format!("Âm On: {}  |  Âm Kun: {}", k.onyomi, k.kunyomi)),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(k.meaning_vi.clone()),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.primary)
                .child(format!(
                    "Nét hiện tại: {} / {}",
                    (app.state.writing_stroke_idx + 1).min(total_strokes),
                    total_strokes
                )),
        );

    if let Some(sc) = app.state.writing_last_score {
        let pct = (sc * 100.0).round() as i32;
        let praise = if pct >= 70 {
            format!("Rất đẹp! Độ khớp nét: {}%", pct)
        } else {
            format!("Cố lên! Độ khớp nét: {}%", pct)
        };
        info_col = info_col.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(if pct >= 70 { theme.good } else { theme.hard })
                .child(praise),
        );
    }

    info_col = info_col.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(8.0))
            .pt(px(4.0))
            .child(
                koto_button(
                    "write-play-anim",
                    Some(icons::PLAY),
                    "Xem mẫu nét",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.start_writing_animation(cx);
                })),
            )
            .child(
                koto_button(
                    "write-clear",
                    Some(icons::TRASH),
                    "Xóa nét",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.clear_writing();
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "write-next-stroke",
                    None,
                    "Nét kế",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.next_writing_stroke();
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "write-next-kanji",
                    Some(icons::CHEVRON_RIGHT),
                    "Chữ tiếp theo",
                    ButtonVariant::Primary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.next_writing_kanji();
                    cx.notify();
                })),
            ),
    );

    let mut card = koto_card(theme)
        .w_full()
        .max_w(px(760.0))
        .flex()
        .gap(px(24.0));
    card = if content_w >= 680.0 {
        card.flex_row().items_start()
    } else {
        card.flex_col().items_center()
    };

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(card.child(canvas_el).child(info_col))
        .into_any_element()
}
