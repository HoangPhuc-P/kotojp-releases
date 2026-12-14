use crate::components::{
    koto_badge, koto_button, koto_card, koto_chip, koto_kanji_canvas, koto_progress_bar,
    koto_soft_card, layout_single_line, ButtonVariant,
};
use crate::fonts::{family_bold, family_jp, family_semibold};
use crate::icons::UiIcon;
use crate::platform::PlatformBridge;
use crate::state::{AppTab, KotoUiState, PracticeSubMode};
use crate::theme::KotoTheme;
use egui::{pos2, vec2, CornerRadius, FontId, Id, RichText, Stroke, StrokeKind, Ui};
use kotojp_core::models::ReviewRating;
use rand::seq::SliceRandom;
use rand::thread_rng;

pub fn render_practice(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    ui.horizontal_wrapped(|ui| {
        for (pm, ico, label) in [
            (PracticeSubMode::Flashcard, UiIcon::Layers, "Thẻ ghi nhớ"),
            (PracticeSubMode::Quiz, UiIcon::Check, "Trắc nghiệm"),
            (PracticeSubMode::Typing, UiIcon::Keyboard, "Gõ tiếng Nhật"),
            (PracticeSubMode::Writing, UiIcon::Pen, "Tập viết Kanji"),
        ] {
            if koto_chip(ui, Some(ico), label, state.practice_mode == pm, theme).clicked() {
                state.practice_mode = pm;
            }
        }
    });

    ui.add_space(12.0);

    match state.practice_mode {
        PracticeSubMode::Flashcard => render_flashcard(ui, state, theme, platform),
        PracticeSubMode::Quiz => render_quiz(ui, state, theme, platform, is_compact),
        PracticeSubMode::Typing => render_typing(ui, state, theme, platform),
        PracticeSubMode::Writing => render_writing(ui, state, theme, is_compact),
    }
}

fn render_flashcard(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
) {
    if state.fc_index >= state.fc_queue.len() {
        ui.vertical_centered(|ui| {
            ui.add_space(28.0);
            ui.allocate_ui(vec2(ui.available_width().min(540.0), 10.0), |ui| {
                koto_card(ui, theme, |ui| {
                    ui.vertical_centered(|ui| {
                        koto_badge(ui, Some(UiIcon::Sparkles), "Hoàn thành phiên học!", theme.good_bg, theme.good_fg);
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Tuyệt vời! Bạn đã ôn hết hàng đợi hiện tại")
                                .font(FontId::new(20.0, family_bold()))
                                .color(theme.text_primary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "Bạn vừa hoàn thành {} thẻ trong phiên này. Duy trì đều đặn mỗi ngày sẽ nhớ cực lâu!",
                                state.fc_session_total
                            ))
                            .size(13.5)
                            .color(theme.text_secondary),
                        );
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            if koto_button(ui, Some(UiIcon::RefreshIcon()), "Tải thêm thẻ mới", ButtonVariant::Primary, 38.0, theme).clicked() {
                                state.start_flashcard_session(state.fc_lesson_filter);
                            }
                            if koto_button(ui, Some(UiIcon::Home), "Về Hôm nay", ButtonVariant::Secondary, 38.0, theme).clicked() {
                                state.active_tab = AppTab::Home;
                            }
                        });
                    });
                });
            });
        });
        return;
    }

    // Keyboard shortcuts when no modal/text input is focused
    if !state.spotlight_open && !state.hw_open && !ui.ctx().wants_keyboard_input() {
        if ui.input(|i| i.key_pressed(egui::Key::Space)) {
            state.fc_flipped = !state.fc_flipped;
            state.fc_flip_started_at = Some(ui.input(|i| i.time));
            if state.fc_flipped {
                if let Some(c) = state.fc_queue.get(state.fc_index) {
                    let s = if c.hiragana.is_empty() {
                        &c.kanji
                    } else {
                        &c.hiragana
                    };
                    platform.speak_japanese(s, 1.0);
                }
            }
        } else if ui.input(|i| i.key_pressed(egui::Key::R)) {
            state.fc_queue[state.fc_index..].shuffle(&mut thread_rng());
            state.fc_flipped = false;
            state.refresh_fc_preview();
        } else if ui.input(|i| i.key_pressed(egui::Key::A)) {
            if let Some(c) = state.fc_queue.get(state.fc_index) {
                let s = if c.hiragana.is_empty() {
                    &c.kanji
                } else {
                    &c.hiragana
                };
                platform.speak_japanese(s, 1.0);
            }
        } else if ui.input(|i| i.key_pressed(egui::Key::S)) {
            if let Some(c) = state.fc_queue.get_mut(state.fc_index) {
                if let Ok(fav) = state.core.toggle_favorite(c.id.clone()) {
                    c.is_favorite = fav;
                    state.refresh_stats();
                }
            }
        } else {
            for (key, rating) in [
                (egui::Key::Num1, ReviewRating::Again),
                (egui::Key::Num2, ReviewRating::Hard),
                (egui::Key::Num3, ReviewRating::Good),
                (egui::Key::Num4, ReviewRating::Easy),
            ] {
                if ui.input(|i| i.key_pressed(key)) {
                    submit_flashcard_rating(state, rating);
                    return;
                }
            }
        }
    }

    let card = state.fc_queue[state.fc_index].clone();
    let max_w = ui.available_width().min(680.0);

    ui.vertical_centered(|ui| {
        ui.allocate_ui(vec2(max_w, 10.0), |ui| {
            // Top bar: progress + actions
            ui.horizontal_wrapped(|ui| {
                koto_badge(
                    ui,
                    None,
                    &format!(
                        "Thẻ {}/{} · Bài {}",
                        state.fc_index + 1,
                        state.fc_queue.len(),
                        card.lesson
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let is_fav = card.is_favorite;
                    if koto_button(
                        ui,
                        Some(if is_fav {
                            UiIcon::StarFilled
                        } else {
                            UiIcon::Star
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
                    .on_hover_text("Yêu thích (Phím S)")
                    .clicked()
                    {
                        if let Ok(fav) = state.core.toggle_favorite(card.id.clone()) {
                            if let Some(c) = state.fc_queue.get_mut(state.fc_index) {
                                c.is_favorite = fav;
                            }
                            state.refresh_stats();
                        }
                    }
                    if koto_button(
                        ui,
                        Some(UiIcon::Shuffle),
                        "Trộn (R)",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.fc_queue[state.fc_index..].shuffle(&mut thread_rng());
                        state.fc_flipped = false;
                        state.refresh_fc_preview();
                    }
                    if koto_button(
                        ui,
                        Some(UiIcon::Speaker),
                        "Nghe (A)",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .clicked()
                    {
                        let s = if card.hiragana.is_empty() {
                            &card.kanji
                        } else {
                            &card.hiragana
                        };
                        platform.speak_japanese(s, 1.0);
                    }
                });
            });

            ui.add_space(6.0);
            let frac = (state.fc_index as f32) / (state.fc_queue.len().max(1) as f32);
            koto_progress_bar(ui, frac, 6.0, theme.surface_var, theme.primary);
            ui.add_space(16.0);

            // Flashcard Body (click anywhere to flip)
            let flip_anim = ui.ctx().animate_bool_with_time(
                Id::new(("fc_flip", state.fc_index)),
                state.fc_flipped,
                0.22,
            );
            let show_back = flip_anim >= 0.5;

            let card_h = 270.0;
            let (card_rect, card_resp) =
                ui.allocate_exact_size(vec2(max_w, card_h), egui::Sense::click());
            if card_resp.clicked() {
                state.fc_flipped = !state.fc_flipped;
                if state.fc_flipped {
                    let s = if card.hiragana.is_empty() {
                        &card.kanji
                    } else {
                        &card.hiragana
                    };
                    platform.speak_japanese(s, 1.0);
                }
            }
            card_resp
                .clone()
                .on_hover_cursor(egui::CursorIcon::PointingHand);

            // Animated horizontal scale for flip feel
            let scale_x = ((flip_anim - 0.5).abs() * 2.0).max(0.12);
            let vis_w = card_rect.width() * scale_x;
            let anim_rect =
                egui::Rect::from_center_size(card_rect.center(), vec2(vis_w, card_rect.height()));

            ui.painter().rect(
                anim_rect,
                CornerRadius::same(22),
                theme.surface,
                Stroke::new(
                    1.5_f32,
                    if card_resp.hovered() {
                        theme.primary
                    } else {
                        theme.border_strong
                    },
                ),
                StrokeKind::Inside,
            );

            if vis_w > 180.0 {
                let inner_rect = anim_rect.shrink(22.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
                    ui.vertical_centered(|ui| {
                        if !show_back {
                            koto_badge(
                                ui,
                                None,
                                &format!("{} · {}", card.word_type, card.level),
                                theme.surface_var,
                                theme.text_secondary,
                            );
                            ui.add_space(28.0);
                            ui.label(
                                RichText::new(&card.kanji)
                                    .font(FontId::new(54.0, family_jp()))
                                    .color(theme.text_primary),
                            );
                            ui.add_space(28.0);
                            ui.label(
                                RichText::new("Chạm vào thẻ hoặc nhấn Space để xem đáp án")
                                    .size(13.0)
                                    .color(theme.text_muted),
                            );
                        } else {
                            ui.label(
                                RichText::new(&card.hiragana)
                                    .font(FontId::new(28.0, family_jp()))
                                    .color(theme.primary),
                            );
                            ui.add_space(4.0);
                            let sub = if state.show_romaji && !card.romaji.is_empty() {
                                format!("{} · {}", card.romaji, card.hanviet)
                            } else {
                                card.hanviet.clone()
                            };
                            ui.label(
                                RichText::new(sub)
                                    .font(FontId::new(14.0, family_semibold()))
                                    .color(theme.text_muted),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(&card.meaning)
                                    .font(FontId::new(21.0, family_bold()))
                                    .color(theme.text_primary),
                            );
                            if !card.example_jp.is_empty() {
                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new(&card.example_jp)
                                        .font(FontId::new(14.0, family_jp()))
                                        .color(theme.text_secondary),
                                );
                                if !card.example_vi.is_empty() {
                                    ui.label(
                                        RichText::new(&card.example_vi)
                                            .size(12.5)
                                            .color(theme.text_muted),
                                    );
                                }
                            }
                        }
                    });
                });
            }

            ui.add_space(16.0);

            // 4 FSRS rating buttons (beginner-friendly labels + interval preview)
            let prev = state.fc_preview.clone();
            let btns = [
                (
                    ReviewRating::Again,
                    "Quên rồi",
                    "1",
                    prev.as_ref()
                        .map(|p| p.again_label.as_str())
                        .unwrap_or("1 phút"),
                    theme.again_bg,
                    theme.again_fg,
                    theme.again,
                ),
                (
                    ReviewRating::Hard,
                    "Hơi khó",
                    "2",
                    prev.as_ref()
                        .map(|p| p.hard_label.as_str())
                        .unwrap_or("12 giờ"),
                    theme.hard_bg,
                    theme.hard_fg,
                    theme.hard,
                ),
                (
                    ReviewRating::Good,
                    "Nhớ tốt",
                    "3",
                    prev.as_ref()
                        .map(|p| p.good_label.as_str())
                        .unwrap_or("1 ngày"),
                    theme.good_bg,
                    theme.good_fg,
                    theme.good,
                ),
                (
                    ReviewRating::Easy,
                    "Quá dễ",
                    "4",
                    prev.as_ref()
                        .map(|p| p.easy_label.as_str())
                        .unwrap_or("4 ngày"),
                    theme.easy_bg,
                    theme.easy_fg,
                    theme.easy,
                ),
            ];

            let gap = 10.0;
            let bw = ((max_w - gap * 3.0) / 4.0).max(74.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (rating, title, shortcut, interval, bg, fg, border_col) in btns {
                    let (rect, resp) = ui.allocate_exact_size(vec2(bw, 60.0), egui::Sense::click());
                    if ui.is_rect_visible(rect) {
                        ui.painter().rect(
                            rect,
                            CornerRadius::same(14),
                            bg,
                            Stroke::new(if resp.hovered() { 2.0_f32 } else { 1.0_f32 }, border_col),
                            StrokeKind::Inside,
                        );
                        let top_g = layout_single_line(ui, title, 14.0, true, fg);
                        let sub_g = layout_single_line(
                            ui,
                            &format!("{} · [{}]", interval, shortcut),
                            11.5,
                            false,
                            fg,
                        );
                        let cy = rect.center().y;
                        ui.painter().galley(
                            pos2(
                                rect.center().x - top_g.size().x * 0.5,
                                cy - top_g.size().y - 1.0,
                            ),
                            top_g,
                            fg,
                        );
                        ui.painter().galley(
                            pos2(rect.center().x - sub_g.size().x * 0.5, cy + 2.0),
                            sub_g,
                            fg,
                        );
                    }
                    if resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        submit_flashcard_rating(state, rating);
                    }
                }
            });
        });
    });
}

fn submit_flashcard_rating(state: &mut KotoUiState, rating: ReviewRating) {
    let Some(card) = state.fc_queue.get(state.fc_index).cloned() else {
        return;
    };
    let _ = state.core.submit_review(card.id, rating, 2500);
    state.fc_session_total += 1;
    if rating != ReviewRating::Again {
        state.fc_session_correct += 1;
    }
    state.fc_index += 1;
    state.fc_flipped = false;
    state.refresh_fc_preview();
    state.refresh_stats();
}

fn render_quiz(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    let max_w = ui.available_width().min(680.0);
    ui.vertical_centered(|ui| {
        ui.allocate_ui(vec2(max_w, 10.0), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (qm, label) in [
                    ("meaning", "Chọn nghĩa"),
                    ("reading", "Chọn cách đọc"),
                    ("listening", "Nghe hiểu"),
                    ("fill_blank", "Điền vào câu"),
                ] {
                    if koto_chip(ui, None, label, state.quiz_mode == qm, theme).clicked() {
                        state.start_quiz_session(qm);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let total = state.quiz_questions.len();
                    let cur = (state.quiz_index + 1).min(total.max(1));
                    koto_badge(
                        ui,
                        None,
                        &format!("Câu {}/{} · Điểm {}", cur, total, state.quiz_score),
                        theme.primary_soft,
                        theme.on_primary_soft,
                    );
                });
            });

            ui.add_space(12.0);

            let Some(q) = state.quiz_questions.get(state.quiz_index).cloned() else {
                koto_card(ui, theme, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Kết quả Trắc nghiệm: {}/{}",
                                state.quiz_score,
                                state.quiz_questions.len()
                            ))
                            .font(FontId::new(22.0, family_bold()))
                            .color(theme.primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Làm thêm bộ câu hỏi mới để luyện phản xạ nhé!")
                                .size(13.5)
                                .color(theme.text_secondary),
                        );
                        ui.add_space(16.0);
                        let m = state.quiz_mode.clone();
                        if koto_button(
                            ui,
                            Some(UiIcon::Shuffle),
                            "Làm bộ mới",
                            ButtonVariant::Primary,
                            38.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.start_quiz_session(&m);
                        }
                    });
                });
                return;
            };

            koto_card(ui, theme, |ui| {
                if state.quiz_mode == "listening" {
                    ui.label(
                        RichText::new("Nghe phát âm và chọn nghĩa đúng:")
                            .font(FontId::new(18.0, family_bold()))
                            .color(theme.text_primary),
                    );
                    ui.add_space(8.0);
                    if koto_button(
                        ui,
                        Some(UiIcon::Speaker),
                        "Phát âm lại",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .clicked()
                    {
                        platform.speak_japanese(&q.prompt, 1.0);
                    }
                } else {
                    ui.label(
                        RichText::new(&q.prompt)
                            .font(FontId::new(28.0, family_jp()))
                            .color(theme.text_primary),
                    );
                    if !q.sub_prompt.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&q.sub_prompt)
                                .size(13.5)
                                .color(theme.text_muted),
                        );
                    }
                }

                ui.add_space(16.0);

                let cols = if is_compact { 1 } else { 2 };
                let gap = 10.0;
                let opt_w = ((max_w - 34.0 - gap * (cols as f32 - 1.0)) / cols as f32).max(160.0);

                for row in q.options.chunks(cols).enumerate() {
                    let row_start = row.0 * cols;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (offset, opt_text) in row.1.iter().enumerate() {
                            let idx = row_start + offset;
                            let (bg, fg, border_col) = if let Some(chosen) = state.quiz_chosen_idx {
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

                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(opt_w, 48.0), egui::Sense::click());
                            if ui.is_rect_visible(rect) {
                                ui.painter().rect(
                                    rect,
                                    CornerRadius::same(12),
                                    bg,
                                    Stroke::new(
                                        if resp.hovered() && state.quiz_chosen_idx.is_none() {
                                            1.6_f32
                                        } else {
                                            1.0_f32
                                        },
                                        if resp.hovered() && state.quiz_chosen_idx.is_none() {
                                            theme.primary
                                        } else {
                                            border_col
                                        },
                                    ),
                                    StrokeKind::Inside,
                                );
                                let galley = layout_single_line(ui, opt_text, 14.0, true, fg);
                                ui.painter().galley(
                                    pos2(
                                        rect.left() + 14.0,
                                        rect.center().y - galley.size().y * 0.5,
                                    ),
                                    galley,
                                    fg,
                                );
                            }
                            if resp
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                                && state.quiz_chosen_idx.is_none()
                            {
                                state.quiz_chosen_idx = Some(idx);
                                if idx as i32 == q.correct_index {
                                    state.quiz_score += 1;
                                }
                            }
                        }
                    });
                    ui.add_space(8.0);
                }

                if let Some(chosen) = state.quiz_chosen_idx {
                    ui.add_space(8.0);
                    let ok = chosen as i32 == q.correct_index;
                    koto_soft_card(
                        ui,
                        if ok { theme.good_bg } else { theme.again_bg },
                        if ok { theme.good } else { theme.again },
                        |ui| {
                            ui.horizontal(|ui| {
                                let msg = if ok {
                                    "Chính xác!".to_string()
                                } else {
                                    format!("Đáp án đúng: {}", q.correct_answer)
                                };
                                ui.label(
                                    RichText::new(msg)
                                        .font(FontId::new(14.0, family_bold()))
                                        .color(if ok { theme.good_fg } else { theme.again_fg }),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if koto_button(
                                            ui,
                                            Some(UiIcon::ChevronRight),
                                            "Câu tiếp theo",
                                            ButtonVariant::Primary,
                                            32.0,
                                            theme,
                                        )
                                        .clicked()
                                        {
                                            state.quiz_index += 1;
                                            state.quiz_chosen_idx = None;
                                        }
                                    },
                                );
                            });
                        },
                    );
                }
            });
        });
    });
}

fn render_typing(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
) {
    let max_w = ui.available_width().min(600.0);
    let Some(v) = state.typing_queue.get(state.typing_index).cloned() else {
        return;
    };

    ui.vertical_centered(|ui| {
        ui.allocate_ui(vec2(max_w, 10.0), |ui| {
            koto_card(ui, theme, |ui| {
                ui.vertical_centered(|ui| {
                    koto_badge(
                        ui,
                        Some(UiIcon::Keyboard),
                        &format!(
                            "Gõ tiếng Nhật · {}/{}",
                            state.typing_index + 1,
                            state.typing_queue.len()
                        ),
                        theme.primary_soft,
                        theme.on_primary_soft,
                    );
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(&v.kanji)
                            .font(FontId::new(46.0, family_jp()))
                            .color(theme.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&v.meaning)
                            .font(FontId::new(17.0, family_semibold()))
                            .color(theme.text_secondary),
                    );
                    ui.add_space(18.0);

                    let resp = ui.add_sized(
                        vec2((max_w - 64.0).max(200.0), 42.0),
                        egui::TextEdit::singleline(&mut state.typing_input)
                            .font(FontId::new(20.0, family_jp()))
                            .horizontal_align(egui::Align::Center)
                            .hint_text("Gõ Romaji (vd: senkyo -> せんきょ)..."),
                    );
                    if resp.changed() {
                        let kana = kotojp_core::romaji_to_kana(state.typing_input.clone(), false);
                        state.typing_kana_preview = kana.clone();
                        let expected = v.hiragana.split('/').next().unwrap_or("").trim();
                        if !expected.is_empty() && kana == expected && !state.typing_matched {
                            state.typing_matched = true;
                            platform.speak_japanese(expected, 1.0);
                        }
                    }

                    ui.add_space(10.0);
                    if state.typing_matched {
                        ui.label(
                            RichText::new(format!("Chính xác: {}!", state.typing_kana_preview))
                                .font(FontId::new(15.0, family_bold()))
                                .color(theme.good),
                        );
                    } else if !state.typing_kana_preview.is_empty() {
                        ui.label(
                            RichText::new(format!("Chữ Kana: {}", state.typing_kana_preview))
                                .font(FontId::new(16.0, family_jp()))
                                .color(theme.primary),
                        );
                    } else if state.typing_show_hint {
                        ui.label(
                            RichText::new(format!("Gợi ý: {} ({})", v.hiragana, v.romaji))
                                .size(14.0)
                                .color(theme.text_muted),
                        );
                    }

                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if koto_button(
                            ui,
                            Some(UiIcon::Help),
                            "Xem gợi ý",
                            ButtonVariant::Secondary,
                            36.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.typing_show_hint = true;
                        }
                        if koto_button(
                            ui,
                            Some(UiIcon::ChevronRight),
                            "Từ tiếp theo",
                            ButtonVariant::Primary,
                            36.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.typing_index =
                                (state.typing_index + 1) % state.typing_queue.len().max(1);
                            state.typing_input.clear();
                            state.typing_kana_preview.clear();
                            state.typing_matched = false;
                            state.typing_show_hint = false;
                        }
                    });
                });
            });
        });
    });
}

fn render_writing(ui: &mut Ui, state: &mut KotoUiState, theme: &KotoTheme, is_compact: bool) {
    let Some(k) = state.writing_kanji_list.get(state.writing_index).cloned() else {
        return;
    };

    // Animated stroke playback timer
    let anim_t = if let Some(t0) = state.writing_anim_started_at {
        let elapsed = (ui.input(|i| i.time) - t0) as f32;
        if elapsed >= 0.85 {
            state.writing_anim_started_at = None;
            None
        } else {
            ui.ctx().request_repaint();
            Some((elapsed / 0.85).clamp(0.0, 1.0))
        }
    } else {
        None
    };

    let max_w = ui.available_width().min(700.0);
    ui.vertical_centered(|ui| {
        ui.allocate_ui(vec2(max_w, 10.0), |ui| {
            koto_card(ui, theme, |ui| {
                let draw_canvas = |ui: &mut Ui, state: &mut KotoUiState| {
                    let completed = koto_kanji_canvas(
                        ui,
                        Id::new("practice_kanji_canvas"),
                        252.0,
                        &mut state.writing_strokes,
                        &k.strokes_svg,
                        Some(state.writing_stroke_idx),
                        anim_t,
                        theme,
                    );
                    if completed {
                        if let Some(ref_svg) = k.strokes_svg.get(state.writing_stroke_idx) {
                            if let Some(last_s) = state.writing_strokes.last() {
                                let sc = kotojp_core::score_kanji_stroke(
                                    last_s.clone(),
                                    ref_svg.clone(),
                                    109.0,
                                );
                                state.writing_last_score = Some(sc);
                            }
                        }
                        if state.writing_stroke_idx + 1 < k.strokes_svg.len() {
                            state.writing_stroke_idx += 1;
                        }
                    }
                };

                let draw_info = |ui: &mut Ui, state: &mut KotoUiState| {
                    koto_badge(
                        ui,
                        None,
                        &format!("Kanji {} · {} nét", k.level, k.stroke_count),
                        theme.primary_soft,
                        theme.on_primary_soft,
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&k.kanji)
                                .font(FontId::new(48.0, family_jp()))
                                .color(theme.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(&k.hanviet)
                                .font(FontId::new(18.0, family_bold()))
                                .color(theme.primary),
                        );
                    });
                    ui.label(
                        RichText::new(format!("Âm On: {}  |  Âm Kun: {}", k.onyomi, k.kunyomi))
                            .size(13.0)
                            .color(theme.text_secondary),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&k.meaning_vi)
                            .font(FontId::new(14.0, family_semibold()))
                            .color(theme.text_primary),
                    );

                    ui.add_space(10.0);
                    let total_strokes = k.strokes_svg.len().max(1);
                    ui.label(
                        RichText::new(format!(
                            "Nét hiện tại: {} / {}",
                            (state.writing_stroke_idx + 1).min(total_strokes),
                            total_strokes
                        ))
                        .font(FontId::new(13.5, family_bold()))
                        .color(theme.primary),
                    );

                    if let Some(sc) = state.writing_last_score {
                        let pct = (sc * 100.0).round() as i32;
                        let praise = if pct >= 70 {
                            format!("Rất đẹp! Độ khớp nét: {}%", pct)
                        } else {
                            format!("Cố lên! Độ khớp nét: {}%", pct)
                        };
                        ui.label(RichText::new(praise).size(12.5).color(if pct >= 70 {
                            theme.good
                        } else {
                            theme.hard
                        }));
                    }

                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        if koto_button(
                            ui,
                            Some(UiIcon::Play),
                            "Xem mẫu nét",
                            ButtonVariant::Secondary,
                            34.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.writing_anim_started_at = Some(ui.input(|i| i.time));
                        }
                        if koto_button(
                            ui,
                            Some(UiIcon::Trash),
                            "Xóa nét",
                            ButtonVariant::Secondary,
                            34.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.writing_strokes.clear();
                            state.writing_stroke_idx = 0;
                            state.writing_last_score = None;
                        }
                        if koto_button(ui, None, "Nét kế", ButtonVariant::Secondary, 34.0, theme)
                            .clicked()
                        {
                            state.writing_stroke_idx =
                                (state.writing_stroke_idx + 1) % total_strokes;
                        }
                        if koto_button(
                            ui,
                            Some(UiIcon::ChevronRight),
                            "Chữ tiếp theo",
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.writing_index =
                                (state.writing_index + 1) % state.writing_kanji_list.len().max(1);
                            state.writing_stroke_idx = 0;
                            state.writing_strokes.clear();
                            state.writing_last_score = None;
                            state.writing_anim_started_at = None;
                        }
                    });
                };

                if is_compact {
                    ui.vertical_centered(|ui| {
                        draw_canvas(ui, state);
                    });
                    ui.add_space(12.0);
                    draw_info(ui, state);
                } else {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 22.0;
                        draw_canvas(ui, state);
                        ui.vertical(|ui| {
                            draw_info(ui, state);
                        });
                    });
                }
            });
        });
    });
}

impl UiIcon {
    #[allow(non_snake_case)]
    pub const fn RefreshIcon() -> Self {
        UiIcon::Sync
    }
}
