use crate::components::{
    koto_badge, koto_button, koto_card, koto_chip, koto_furigana, koto_pitch_chart,
    koto_search_input, koto_soft_card, ButtonVariant,
};
use crate::fonts::{family_bold, family_jp, family_semibold};
use crate::icons::UiIcon;
use crate::platform::PlatformBridge;
use crate::state::{DictSubMode, KotoUiState};
use crate::theme::KotoTheme;
use egui::{vec2, CornerRadius, FontId, Id, RichText, ScrollArea, Stroke, Ui};

pub fn render_dictionary(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    // Sub-mode switcher + Handwriting trigger
    ui.horizontal_wrapped(|ui| {
        if koto_chip(
            ui,
            Some(UiIcon::Search),
            "Từ điển",
            state.dict_mode == DictSubMode::Vocab,
            theme,
        )
        .clicked()
        {
            state.dict_mode = DictSubMode::Vocab;
        }
        if koto_chip(
            ui,
            Some(UiIcon::Compare),
            "Dễ nhầm (26+)",
            state.dict_mode == DictSubMode::Confusables,
            theme,
        )
        .clicked()
        {
            state.dict_mode = DictSubMode::Confusables;
        }
        if koto_chip(
            ui,
            Some(UiIcon::Sparkles),
            "Hỏi nhanh",
            state.dict_mode == DictSubMode::Assistant,
            theme,
        )
        .clicked()
        {
            state.dict_mode = DictSubMode::Assistant;
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if koto_button(
                ui,
                Some(UiIcon::Pen),
                "Vẽ tay Kanji",
                ButtonVariant::Secondary,
                34.0,
                theme,
            )
            .clicked()
            {
                state.hw_open = true;
                state.hw_strokes.clear();
                state.hw_candidates.clear();
            }
        });
    });

    ui.add_space(10.0);

    match state.dict_mode {
        DictSubMode::Vocab => render_vocab_split(ui, state, theme, platform, is_compact),
        DictSubMode::Confusables => render_confusables(ui, state, theme, platform, is_compact),
        DictSubMode::Assistant => render_assistant(ui, state, theme),
    }
}

fn render_vocab_split(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    if is_compact {
        if state.mobile_show_detail && state.selected_vocab.is_some() {
            if koto_button(
                ui,
                Some(UiIcon::ChevronLeft),
                "Quay lại danh sách",
                ButtonVariant::Ghost,
                32.0,
                theme,
            )
            .clicked()
            {
                state.mobile_show_detail = false;
            }
            ui.add_space(6.0);
            render_vocab_detail(ui, state, theme, platform);
            return;
        }
        render_vocab_list_pane(ui, state, theme, ui.available_height());
        return;
    }

    let avail_h = ui.available_height().max(320.0);
    let total_w = ui.available_width();
    let left_w = (total_w * 0.38).clamp(280.0, 390.0);
    let right_w = (total_w - left_w - 14.0).max(320.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.allocate_ui(vec2(left_w, avail_h), |ui| {
            render_vocab_list_pane(ui, state, theme, avail_h);
        });
        ui.allocate_ui(vec2(right_w, avail_h), |ui| {
            render_vocab_detail(ui, state, theme, platform);
        });
    });
}

fn render_vocab_list_pane(ui: &mut Ui, state: &mut KotoUiState, theme: &KotoTheme, avail_h: f32) {
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_height((avail_h - 4.0).max(260.0));

            let mut query_changed = koto_search_input(
                ui,
                Id::new("dict_search_input"),
                &mut state.search_query,
                "Gõ tiếng Việt, Romaji, Kana hoặc Kanji...",
                theme,
            );

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let selected_label = if state.lesson_filter < 0 {
                    format!("Tất cả bài ({} từ)", state.stats.total_vocab)
                } else {
                    format!("Bài {}", state.lesson_filter)
                };
                egui::ComboBox::from_id_salt("dict_lesson_combo")
                    .selected_text(selected_label)
                    .width((ui.available_width() - 124.0).max(120.0))
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_value(
                                &mut state.lesson_filter,
                                -1,
                                format!("Tất cả bài ({} từ)", state.stats.total_vocab),
                            )
                            .changed()
                        {
                            query_changed = true;
                        }
                        for l in &state.lessons {
                            if ui
                                .selectable_value(
                                    &mut state.lesson_filter,
                                    l.lesson,
                                    format!("Bài {} ({} từ)", l.lesson, l.total),
                                )
                                .changed()
                            {
                                query_changed = true;
                            }
                        }
                    });

                if koto_chip(ui, None, "Romaji", state.show_romaji, theme)
                    .on_hover_text("Hiện hoặc ẩn phiên âm Romaji cho người mới")
                    .clicked()
                {
                    state.toggle_show_romaji();
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (sf, label) in [
                    (0, "Tất cả"),
                    (1, "Yêu thích"),
                    (2, "Cần ôn"),
                    (3, "Đã thuộc"),
                ] {
                    if koto_chip(ui, None, label, state.status_filter == sf, theme).clicked() {
                        state.status_filter = sf;
                        query_changed = true;
                    }
                }
            });

            if query_changed {
                state.reload_vocab_search();
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            ScrollArea::vertical()
                .id_salt("dict_vocab_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.vocab_results.is_empty() {
                        ui.add_space(32.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Không tìm thấy từ phù hợp")
                                    .size(14.0)
                                    .color(theme.text_muted),
                            );
                        });
                        return;
                    }

                    let mut clicked_vocab = None;
                    for v in &state.vocab_results {
                        let is_selected = state
                            .selected_vocab
                            .as_ref()
                            .map(|s| s.id == v.id)
                            .unwrap_or(false);

                        let bg = if is_selected {
                            theme.primary_soft
                        } else {
                            theme.surface
                        };
                        let border = if is_selected {
                            Stroke::new(1.5_f32, theme.primary)
                        } else {
                            Stroke::new(1.0_f32, theme.border)
                        };

                        let resp = egui::Frame::new()
                            .fill(bg)
                            .stroke(border)
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&v.kanji)
                                            .font(FontId::new(19.0, family_jp()))
                                            .color(if is_selected {
                                                theme.on_primary_soft
                                            } else {
                                                theme.text_primary
                                            }),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(&v.hiragana)
                                                    .font(FontId::new(13.0, family_jp()))
                                                    .color(theme.primary),
                                            );
                                        },
                                    );
                                });
                                ui.add_space(2.0);
                                let mut prefix = String::new();
                                if v.is_favorite {
                                    prefix.push_str("★ ");
                                }
                                if v.is_mastered {
                                    prefix.push_str("✓ ");
                                }
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("{}{}", prefix, v.meaning))
                                            .size(12.5)
                                            .color(theme.text_secondary),
                                    )
                                    .wrap_mode(egui::TextWrapMode::Truncate),
                                );
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);

                        if resp.clicked() {
                            clicked_vocab = Some(v.clone());
                        }
                        ui.add_space(6.0);
                    }

                    if let Some(v) = clicked_vocab {
                        state.select_vocab(v);
                    }
                });
        });
}

fn render_vocab_detail(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
) {
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("dict_detail_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let Some(v) = state.selected_vocab.clone() else {
                        ui.add_space(80.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Chọn một từ vựng bên trái để xem cách đọc, trọng âm và ví dụ.")
                                    .size(14.0)
                                    .color(theme.text_muted),
                            );
                        });
                        return;
                    };

                    // Level & Category badges
                    ui.horizontal_wrapped(|ui| {
                        koto_badge(
                            ui,
                            None,
                            &format!("Bài {}", v.lesson),
                            theme.primary_soft,
                            theme.on_primary_soft,
                        );
                        let (lbg, lfg) = theme.level_colors(&v.level);
                        koto_badge(ui, None, &v.level, lbg, lfg);
                        if !v.word_type.is_empty() {
                            koto_badge(
                                ui,
                                None,
                                &v.word_type,
                                theme.accent_soft,
                                theme.on_accent_soft,
                            );
                        }
                    });

                    ui.add_space(10.0);

                    // Aligned Furigana + clickable Kanji
                    if let Some(cache) = &state.detail_cache {
                        if let Some(clicked_k) =
                            koto_furigana(ui, &cache.rubies, 42.0, 14.0, theme)
                        {
                            state.jump_to_kanji_writing(&clicked_k);
                            return;
                        }
                    }

                    ui.add_space(4.0);
                    let sub_line = if state.show_romaji && !v.romaji.is_empty() {
                        format!("{}  ·  {}", v.romaji, v.hanviet)
                    } else {
                        v.hanviet.clone()
                    };
                    if !sub_line.is_empty() {
                        ui.label(
                            RichText::new(sub_line)
                                .font(FontId::new(14.5, family_semibold()))
                                .color(theme.text_muted),
                        );
                    }

                    ui.add_space(12.0);
                    // Action buttons row (centered icons & text)
                    ui.horizontal_wrapped(|ui| {
                        if koto_button(ui, Some(UiIcon::Speaker), "Nghe", ButtonVariant::Secondary, 34.0, theme).clicked() {
                            let speech = if v.hiragana.is_empty() { &v.kanji } else { &v.hiragana };
                            platform.speak_japanese(speech, 1.0);
                        }
                        if koto_button(ui, Some(UiIcon::SpeakerSlow), "Đọc chậm", ButtonVariant::Secondary, 34.0, theme).clicked() {
                            let speech = if v.hiragana.is_empty() { &v.kanji } else { &v.hiragana };
                            platform.speak_japanese(speech, 0.7);
                        }
                        if koto_button(
                            ui,
                            Some(if v.is_favorite { UiIcon::StarFilled } else { UiIcon::Star }),
                            if v.is_favorite { "Đã thích" } else { "Yêu thích" },
                            if v.is_favorite { ButtonVariant::Accent } else { ButtonVariant::Secondary },
                            34.0,
                            theme,
                        )
                        .clicked()
                        {
                            let _ = state.core.toggle_favorite(v.id.clone());
                            state.reload_vocab_search();
                            state.refresh_stats();
                        }
                        if koto_button(
                            ui,
                            Some(UiIcon::Check),
                            if v.is_mastered { "Đã thuộc" } else { "Đánh dấu thuộc" },
                            if v.is_mastered { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                            34.0,
                            theme,
                        )
                        .clicked()
                        {
                            let _ = state.core.toggle_mastered(v.id.clone());
                            state.reload_vocab_search();
                            state.refresh_stats();
                        }
                    });

                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(&v.meaning)
                            .font(FontId::new(19.0, family_bold()))
                            .color(theme.text_primary),
                    );

                    // Pitch Accent box with beginner help toggle
                    if let Some(cache) = &state.detail_cache {
                        if !cache.pitch.is_empty() {
                            ui.add_space(12.0);
                            koto_soft_card(ui, theme.surface_var, theme.border, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("Trọng âm:")
                                            .font(FontId::new(13.0, family_semibold()))
                                            .color(theme.text_secondary),
                                    );
                                    koto_pitch_chart(ui, &cache.pitch, theme);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if koto_button(ui, Some(UiIcon::Help), "", ButtonVariant::Ghost, 26.0, theme)
                                                .on_hover_text("Điểm nằm trên là đọc cao giọng; chấm hồng báo hiệu hạ giọng ở âm tiếp theo.")
                                                .clicked()
                                            {
                                                state.show_pitch_help = !state.show_pitch_help;
                                            }
                                        },
                                    );
                                });
                                if state.show_pitch_help {
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new("Mẹo đọc tự nhiên: Chấm cao = lên giọng, chấm thấp = hạ giọng. Chấm màu hồng là vị trí xuống giọng.")
                                            .size(12.0)
                                            .color(theme.text_muted),
                                    );
                                }
                            });
                        }
                    }

                    // Example sentence card
                    if !v.example_jp.is_empty() {
                        ui.add_space(12.0);
                        koto_soft_card(ui, theme.surface_var, theme.border, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("VÍ DỤ MINH HỌA")
                                        .font(FontId::new(11.5, family_bold()))
                                        .color(theme.primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if koto_button(ui, Some(UiIcon::Speaker), "Đọc câu", ButtonVariant::Secondary, 28.0, theme).clicked() {
                                            platform.speak_japanese(&v.example_jp, 0.95);
                                        }
                                    },
                                );
                            });
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(&v.example_jp)
                                    .font(FontId::new(16.0, family_jp()))
                                    .color(theme.text_primary),
                            );
                            if state.show_romaji && !v.example_romaji.is_empty() {
                                ui.label(
                                    RichText::new(&v.example_romaji)
                                        .size(12.5)
                                        .color(theme.text_muted),
                                );
                            }
                            if !v.example_vi.is_empty() {
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(&v.example_vi)
                                        .size(13.5)
                                        .color(theme.text_secondary),
                                );
                            }
                        });
                    }

                    // Note box
                    if !v.note.is_empty() {
                        ui.add_space(12.0);
                        koto_soft_card(ui, theme.primary_soft, theme.primary, |ui| {
                            ui.label(
                                RichText::new(format!("Mẹo ghi nhớ: {}", v.note))
                                    .size(13.0)
                                    .color(theme.on_primary_soft),
                            );
                        });
                    }

                    // Collapsible conjugation table
                    if let Some(cache) = &state.detail_cache {
                        if !cache.conjugations.is_empty() {
                            ui.add_space(14.0);
                            let toggle_lbl = if state.show_conjugation_table {
                                format!("Thu gọn bảng chia {} thể ngữ pháp", cache.conjugations.len())
                            } else {
                                format!("Xem bảng chia {} thể ngữ pháp", cache.conjugations.len())
                            };
                            if koto_button(ui, Some(UiIcon::Book), &toggle_lbl, ButtonVariant::Secondary, 34.0, theme).clicked() {
                                state.show_conjugation_table = !state.show_conjugation_table;
                            }
                            if state.show_conjugation_table {
                                ui.add_space(8.0);
                                egui::Grid::new("conj_grid")
                                    .num_columns(4)
                                    .striped(true)
                                    .spacing(vec2(12.0, 8.0))
                                    .show(ui, |ui| {
                                        for h in ["Thể", "Tiếng Nhật", "Cách đọc", "Ghi chú"] {
                                            ui.label(
                                                RichText::new(h)
                                                    .font(FontId::new(12.0, family_bold()))
                                                    .color(theme.text_muted),
                                            );
                                        }
                                        ui.end_row();
                                        for c in &cache.conjugations {
                                            ui.label(
                                                RichText::new(format!("{} ({})", c.name, c.label_jp))
                                                    .font(FontId::new(12.5, family_semibold()))
                                                    .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(&c.form)
                                                    .font(FontId::new(14.0, family_jp()))
                                                    .color(theme.primary),
                                            );
                                            ui.label(
                                                RichText::new(&c.reading)
                                                    .font(FontId::new(13.0, family_jp()))
                                                    .color(theme.text_secondary),
                                            );
                                            ui.label(
                                                RichText::new(&c.note)
                                                    .size(12.0)
                                                    .color(theme.text_muted),
                                            );
                                            ui.end_row();
                                        }
                                    });
                            }
                        }
                    }
                });
        });
}

fn render_confusables(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    if koto_search_input(
        ui,
        Id::new("pair_filter_input"),
        &mut state.pair_query,
        "Tìm cặp từ dễ nhầm (vd: 教師, 建設, tự động từ, đồng âm...)",
        theme,
    ) {
        if let Ok(filtered) = state.core.list_confusable_pairs(state.pair_query.clone()) {
            state.pairs = filtered;
        }
    }
    ui.add_space(10.0);

    ScrollArea::vertical()
        .id_salt("confusables_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let cols = if is_compact { 1 } else { 2 };
            let gap = 12.0;
            let card_w =
                ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(260.0);

            for chunk in state.pairs.chunks(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for p in chunk {
                        ui.allocate_ui(vec2(card_w, 10.0), |ui| {
                            koto_card(ui, theme, |ui| {
                                ui.set_width(card_w - 34.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&p.title)
                                            .font(FontId::new(15.0, family_bold()))
                                            .color(theme.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            koto_badge(
                                                ui,
                                                None,
                                                &p.category,
                                                theme.primary_soft,
                                                theme.on_primary_soft,
                                            );
                                        },
                                    );
                                });
                                ui.add_space(8.0);
                                let sub_w = ((card_w - 44.0) * 0.5).max(110.0);
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    for (kanji, reading, hanviet, summary, example, col) in [
                                        (
                                            &p.word_a_kanji,
                                            &p.word_a_reading,
                                            &p.word_a_hanviet,
                                            &p.word_a_summary,
                                            &p.word_a_example,
                                            theme.primary,
                                        ),
                                        (
                                            &p.word_b_kanji,
                                            &p.word_b_reading,
                                            &p.word_b_hanviet,
                                            &p.word_b_summary,
                                            &p.word_b_example,
                                            theme.accent,
                                        ),
                                    ] {
                                        ui.allocate_ui(vec2(sub_w, 10.0), |ui| {
                                            koto_soft_card(
                                                ui,
                                                theme.surface_var,
                                                theme.border,
                                                |ui| {
                                                    ui.set_width(sub_w - 28.0);
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(kanji)
                                                                .font(FontId::new(
                                                                    17.0,
                                                                    family_jp(),
                                                                ))
                                                                .color(col),
                                                        );
                                                        ui.with_layout(
                                                            egui::Layout::right_to_left(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                if koto_button(
                                                                    ui,
                                                                    Some(UiIcon::Speaker),
                                                                    "",
                                                                    ButtonVariant::Ghost,
                                                                    26.0,
                                                                    theme,
                                                                )
                                                                .clicked()
                                                                {
                                                                    platform.speak_japanese(
                                                                        reading, 1.0,
                                                                    );
                                                                }
                                                            },
                                                        );
                                                    });
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {}",
                                                            reading, hanviet
                                                        ))
                                                        .size(12.0)
                                                        .color(theme.text_muted),
                                                    );
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        RichText::new(summary)
                                                            .size(12.5)
                                                            .color(theme.text_primary),
                                                    );
                                                    ui.add_space(3.0);
                                                    ui.label(
                                                        RichText::new(example)
                                                            .size(12.0)
                                                            .color(theme.text_secondary),
                                                    );
                                                },
                                            );
                                        });
                                    }
                                });
                                ui.add_space(8.0);
                                koto_soft_card(ui, theme.primary_soft, theme.primary, |ui| {
                                    ui.set_width(card_w - 62.0);
                                    ui.label(
                                        RichText::new(format!("Mẹo phân biệt: {}", p.tip))
                                            .size(12.5)
                                            .color(theme.on_primary_soft),
                                    );
                                });
                            });
                        });
                    }
                });
                ui.add_space(10.0);
            }
        });
}

fn render_assistant(ui: &mut Ui, state: &mut KotoUiState, theme: &KotoTheme) {
    let suggestions = [
        "Phân biệt 教師 và 先生",
        "Phân biệt 建設 và 建築",
        "Phân biệt 原料 và 材料",
        "Phân biệt 郊外 và 公害",
        "Bài 18 có từ gì?",
        "Từ 選挙 nghĩa là gì?",
    ];

    koto_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Hỏi nhanh ngữ cảnh & phân biệt từ (không cần mạng)")
                .font(FontId::new(16.0, family_bold()))
                .color(theme.text_primary),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for s in suggestions {
                if koto_chip(ui, None, s, false, theme).clicked() {
                    state.assist_query = s.to_string();
                    state.assist_reply = state.core.ask_offline_assistant(s.to_string()).ok();
                }
            }
        });
        ui.add_space(10.0);
        let mut ask_now = false;
        ui.horizontal(|ui| {
            let input_w = (ui.available_width() - 120.0).max(160.0);
            let resp = ui.add_sized(
                vec2(input_w, 36.0),
                egui::TextEdit::singleline(&mut state.assist_query)
                    .hint_text("Nhập câu hỏi tra cứu (vd: Phân biệt 教師 và 先生)..."),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                ask_now = true;
            }
            if koto_button(
                ui,
                Some(UiIcon::Search),
                "Tra cứu",
                ButtonVariant::Primary,
                36.0,
                theme,
            )
            .clicked()
            {
                ask_now = true;
            }
        });
        if ask_now && !state.assist_query.trim().is_empty() {
            state.assist_reply = state
                .core
                .ask_offline_assistant(state.assist_query.clone())
                .ok();
        }

        ui.add_space(12.0);
        let answer_text = state
            .assist_reply
            .as_ref()
            .map(|r| r.answer.as_str())
            .unwrap_or("Chọn một gợi ý ở trên hoặc gõ câu hỏi của bạn để xem giải thích chi tiết.");
        koto_soft_card(ui, theme.surface_var, theme.border, |ui| {
            ui.set_min_height(140.0);
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(answer_text)
                    .size(13.5)
                    .color(theme.text_primary),
            );
        });
    });
}
