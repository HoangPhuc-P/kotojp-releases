use crate::components::{
    koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar, koto_search_input,
    koto_soft_card, ButtonVariant,
};
use crate::fonts::{family_bold, family_jp, family_semibold};
use crate::icons::UiIcon;
use crate::state::{AppTab, CourseSubTab, DictSubMode, KotoUiState, PracticeSubMode};
use crate::theme::KotoTheme;
use egui::{vec2, CornerRadius, FontId, Id, RichText, ScrollArea, Stroke, StrokeKind, Ui};

pub fn render_courses(ui: &mut Ui, state: &mut KotoUiState, theme: &KotoTheme, is_compact: bool) {
    ui.horizontal_wrapped(|ui| {
        if koto_chip(
            ui,
            Some(UiIcon::Book),
            &format!(
                "{} Bài từ vựng ({} từ)",
                state.lessons.len(),
                state.stats.total_vocab
            ),
            state.course_subtab == CourseSubTab::Lessons,
            theme,
        )
        .clicked()
        {
            state.course_subtab = CourseSubTab::Lessons;
        }
        if koto_chip(
            ui,
            Some(UiIcon::Pen),
            &format!("Bảng Kanji N3 ({} chữ)", state.stats.total_kanji),
            state.course_subtab == CourseSubTab::Kanji,
            theme,
        )
        .clicked()
        {
            state.course_subtab = CourseSubTab::Kanji;
        }
    });

    ui.add_space(12.0);

    match state.course_subtab {
        CourseSubTab::Lessons => render_lessons_grid(ui, state, theme, is_compact),
        CourseSubTab::Kanji => render_kanji_hub(ui, state, theme, is_compact),
    }
}

fn render_lessons_grid(ui: &mut Ui, state: &mut KotoUiState, theme: &KotoTheme, is_compact: bool) {
    let cols = if is_compact {
        1
    } else if ui.available_width() > 960.0 {
        3
    } else {
        2
    };
    let gap = 12.0;
    let card_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(240.0);

    let lessons = state.lessons.clone();
    for row in lessons.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for l in row {
                ui.allocate_ui(vec2(card_w, 10.0), |ui| {
                    koto_card(ui, theme, |ui| {
                        ui.set_width(card_w - 34.0);
                        let pct = if l.total > 0 {
                            (l.mastered as f32 / l.total as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        ui.horizontal(|ui| {
                            koto_badge(
                                ui,
                                None,
                                &format!("Bài {}", l.lesson),
                                theme.primary_soft,
                                theme.on_primary_soft,
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}/{} ({:.0}%)",
                                            l.mastered,
                                            l.total,
                                            pct * 100.0
                                        ))
                                        .size(12.0)
                                        .color(theme.text_muted),
                                    );
                                },
                            );
                        });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(&l.title)
                                .font(FontId::new(15.0, family_bold()))
                                .color(theme.text_primary),
                        );
                        ui.add_space(8.0);
                        koto_progress_bar(ui, pct, 6.0, theme.surface_var, theme.primary);
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if koto_button(
                                ui,
                                Some(UiIcon::Search),
                                "Xem từ",
                                ButtonVariant::Secondary,
                                32.0,
                                theme,
                            )
                            .clicked()
                            {
                                state.lesson_filter = l.lesson;
                                state.dict_mode = DictSubMode::Vocab;
                                state.reload_vocab_search();
                                state.active_tab = AppTab::Dictionary;
                            }
                            let due_lbl = if l.due > 0 {
                                format!("Ôn thẻ ({})", l.due)
                            } else {
                                format!("Ôn thẻ ({})", l.total)
                            };
                            if koto_button(
                                ui,
                                Some(UiIcon::Play),
                                &due_lbl,
                                ButtonVariant::Primary,
                                32.0,
                                theme,
                            )
                            .clicked()
                            {
                                state.start_flashcard_session(l.lesson);
                                state.practice_mode = PracticeSubMode::Flashcard;
                                state.active_tab = AppTab::Practice;
                            }
                        });
                    });
                });
            }
        });
        ui.add_space(10.0);
    }
}

fn render_kanji_hub(ui: &mut Ui, state: &mut KotoUiState, theme: &KotoTheme, is_compact: bool) {
    if koto_search_input(
        ui,
        Id::new("kanji_hub_search"),
        &mut state.kanji_query,
        "Tìm Kanji, âm Hán Việt, On/Kun hoặc nghĩa tiếng Việt...",
        theme,
    ) {
        if let Ok(list) = state.core.list_kanji(state.kanji_query.clone(), -1, 400) {
            state.kanji_list = list;
        }
    }
    ui.add_space(10.0);

    // Selected Kanji inline detail card
    if let Some(k) = state.selected_kanji.clone() {
        koto_soft_card(ui, theme.surface, theme.primary, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(&k.kanji)
                        .font(FontId::new(42.0, family_jp()))
                        .color(theme.primary),
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&k.hanviet)
                                .font(FontId::new(16.0, family_bold()))
                                .color(theme.text_primary),
                        );
                        koto_badge(
                            ui,
                            None,
                            &format!("{} · {} nét", k.level, k.stroke_count),
                            theme.primary_soft,
                            theme.on_primary_soft,
                        );
                    });
                    ui.label(
                        RichText::new(format!("Âm On: {} | Âm Kun: {}", k.onyomi, k.kunyomi))
                            .size(12.5)
                            .color(theme.text_secondary),
                    );
                    ui.label(
                        RichText::new(&k.meaning_vi)
                            .font(FontId::new(13.5, family_semibold()))
                            .color(theme.text_primary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if koto_button(
                        ui,
                        Some(UiIcon::Close),
                        "Đóng",
                        ButtonVariant::Ghost,
                        30.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.selected_kanji = None;
                    }
                    if koto_button(
                        ui,
                        Some(UiIcon::Pen),
                        "Tập viết chữ này",
                        ButtonVariant::Primary,
                        32.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.jump_to_kanji_writing(&k.kanji);
                    }
                    if koto_button(
                        ui,
                        Some(UiIcon::Search),
                        "Tra từ chứa chữ này",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.search_query = k.kanji.clone();
                        state.lesson_filter = -1;
                        state.dict_mode = DictSubMode::Vocab;
                        state.reload_vocab_search();
                        state.active_tab = AppTab::Dictionary;
                    }
                });
            });

            if !state.selected_kanji_vocabs.is_empty() {
                ui.add_space(8.0);
                let related = state.selected_kanji_vocabs.clone();
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Từ liên quan:")
                            .size(12.0)
                            .color(theme.text_muted),
                    );
                    for v in related.iter().take(6) {
                        if koto_chip(
                            ui,
                            None,
                            &format!("{} ({})", v.kanji, v.hiragana),
                            false,
                            theme,
                        )
                        .clicked()
                        {
                            state.select_vocab(v.clone());
                            state.dict_mode = DictSubMode::Vocab;
                            state.active_tab = AppTab::Dictionary;
                        }
                    }
                });
            }
        });
        ui.add_space(10.0);
    }

    let tile_w = if is_compact { 84.0 } else { 96.0 };
    let gap = 10.0;
    let cols = ((ui.available_width() + gap) / (tile_w + gap))
        .floor()
        .max(3.0) as usize;
    let actual_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(76.0);

    let list = state.kanji_list.clone();
    ScrollArea::vertical()
        .id_salt("kanji_grid_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut clicked = None;
            for chunk in list.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for k in chunk {
                        let is_sel = state
                            .selected_kanji
                            .as_ref()
                            .map(|s| s.kanji == k.kanji)
                            .unwrap_or(false);
                        let (rect, resp) =
                            ui.allocate_exact_size(vec2(actual_w, 86.0), egui::Sense::click());
                        if ui.is_rect_visible(rect) {
                            ui.painter().rect(
                                rect,
                                CornerRadius::same(14),
                                if is_sel {
                                    theme.primary_soft
                                } else {
                                    theme.surface
                                },
                                Stroke::new(
                                    if is_sel || resp.hovered() {
                                        1.5_f32
                                    } else {
                                        1.0_f32
                                    },
                                    if is_sel || resp.hovered() {
                                        theme.primary
                                    } else {
                                        theme.border
                                    },
                                ),
                                StrokeKind::Inside,
                            );
                            if let Some(idx) = k.soumatome_index {
                                ui.painter().text(
                                    egui::pos2(rect.left() + 8.0, rect.top() + 6.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("#{}", idx),
                                    FontId::proportional(10.0),
                                    theme.text_muted,
                                );
                            }
                            ui.painter().text(
                                egui::pos2(rect.center().x, rect.center().y - 4.0),
                                egui::Align2::CENTER_CENTER,
                                &k.kanji,
                                FontId::new(30.0, family_jp()),
                                theme.text_primary,
                            );
                            let label = if k.hanviet.is_empty() {
                                &k.level
                            } else {
                                &k.hanviet
                            };
                            ui.painter().text(
                                egui::pos2(rect.center().x, rect.bottom() - 8.0),
                                egui::Align2::CENTER_BOTTOM,
                                label,
                                FontId::new(11.0, family_bold()),
                                theme.primary,
                            );
                        }
                        if resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            clicked = Some(k.clone());
                        }
                    }
                });
                ui.add_space(gap);
            }
            if let Some(k) = clicked {
                state.open_kanji_detail(k);
            }
        });
}
