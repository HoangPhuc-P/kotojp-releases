use crate::components::{koto_button, koto_kanji_canvas, koto_search_input, ButtonVariant};
use crate::fonts::{family_bold, family_jp};
use crate::icons::UiIcon;
use crate::state::{AppTab, DictSubMode, KotoUiState};
use crate::theme::KotoTheme;
use egui::{vec2, Align2, Color32, CornerRadius, FontId, Id, Margin, RichText, ScrollArea, Stroke};

pub fn render_overlays(ctx: &egui::Context, state: &mut KotoUiState, theme: &KotoTheme) {
    if state.spotlight_open {
        render_spotlight_modal(ctx, state, theme);
    }
    if state.hw_open {
        render_handwriting_modal(ctx, state, theme);
    }
}

fn render_spotlight_modal(ctx: &egui::Context, state: &mut KotoUiState, theme: &KotoTheme) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.spotlight_open = false;
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(Id::new("spotlight_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(120));
            if resp.clicked() {
                state.spotlight_open = false;
            }
        });

    let modal_w = (screen.width() - 32.0).min(580.0);
    egui::Window::new("Tra nhanh")
        .id(Id::new("spotlight_window"))
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .order(egui::Order::Tooltip)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 72.0))
        .fixed_size(vec2(modal_w, 420.0))
        .frame(
            egui::Frame::new()
                .fill(theme.surface)
                .stroke(Stroke::new(1.5_f32, theme.border_strong))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Tra nhanh")
                        .font(FontId::new(16.0, family_bold()))
                        .color(theme.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if koto_button(
                        ui,
                        Some(UiIcon::Close),
                        "Esc",
                        ButtonVariant::Ghost,
                        28.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.spotlight_open = false;
                    }
                });
            });
            ui.add_space(8.0);

            let input_id = Id::new("spotlight_search_input");
            if state.spotlight_just_opened {
                ui.memory_mut(|m| m.request_focus(input_id));
                state.spotlight_just_opened = false;
            }

            if koto_search_input(
                ui,
                input_id,
                &mut state.spotlight_query,
                "Gõ Kanji, Hiragana, Romaji hoặc nghĩa tiếng Việt...",
                theme,
            ) {
                state.spotlight_results = state
                    .core
                    .search_vocab(state.spotlight_query.clone(), -1, 0, 12)
                    .unwrap_or_default();
            }

            ui.add_space(10.0);

            ScrollArea::vertical()
                .id_salt("spotlight_results_scroll")
                .max_height(310.0)
                .show(ui, |ui| {
                    if state.spotlight_results.is_empty() {
                        ui.add_space(24.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Không tìm thấy từ phù hợp")
                                    .size(13.5)
                                    .color(theme.text_muted),
                            );
                        });
                        return;
                    }

                    let mut chosen = None;
                    for v in &state.spotlight_results {
                        let resp = egui::Frame::new()
                            .fill(theme.surface_var)
                            .stroke(Stroke::new(1.0_f32, theme.border))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&v.kanji)
                                            .font(FontId::new(18.0, family_jp()))
                                            .color(theme.text_primary),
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
                                ui.label(
                                    RichText::new(&v.meaning)
                                        .size(12.5)
                                        .color(theme.text_secondary),
                                );
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);

                        if resp.clicked() {
                            chosen = Some(v.clone());
                        }
                        ui.add_space(6.0);
                    }

                    if let Some(v) = chosen {
                        state.spotlight_open = false;
                        state.select_vocab(v);
                        state.dict_mode = DictSubMode::Vocab;
                        state.active_tab = AppTab::Dictionary;
                    }
                });
        });
}

fn render_handwriting_modal(ctx: &egui::Context, state: &mut KotoUiState, theme: &KotoTheme) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.hw_open = false;
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(Id::new("hw_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(120));
            if resp.clicked() {
                state.hw_open = false;
            }
        });

    let modal_w = (screen.width() - 32.0).min(540.0);
    egui::Window::new("Vẽ tay tra Kanji")
        .id(Id::new("hw_window"))
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .order(egui::Order::Tooltip)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(modal_w, 340.0))
        .frame(
            egui::Frame::new()
                .fill(theme.surface)
                .stroke(Stroke::new(1.5_f32, theme.border_strong))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(Margin::same(18)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Vẽ tay tra cứu Kanji")
                        .font(FontId::new(16.0, family_bold()))
                        .color(theme.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if koto_button(
                        ui,
                        Some(UiIcon::Close),
                        "Đóng",
                        ButtonVariant::Ghost,
                        28.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.hw_open = false;
                    }
                });
            });
            ui.add_space(10.0);

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.vertical(|ui| {
                    let completed = koto_kanji_canvas(
                        ui,
                        Id::new("hw_modal_canvas"),
                        230.0,
                        &mut state.hw_strokes,
                        &[],
                        None,
                        None,
                        theme,
                    );
                    if completed {
                        state.hw_candidates = state
                            .core
                            .recognize_handwriting(state.hw_strokes.clone(), 6)
                            .unwrap_or_default();
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if koto_button(
                            ui,
                            None,
                            "Hoàn tác nét",
                            ButtonVariant::Secondary,
                            30.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.hw_strokes.pop();
                            state.hw_candidates = if state.hw_strokes.is_empty() {
                                vec![]
                            } else {
                                state
                                    .core
                                    .recognize_handwriting(state.hw_strokes.clone(), 6)
                                    .unwrap_or_default()
                            };
                        }
                        if koto_button(
                            ui,
                            Some(UiIcon::Trash),
                            "Xóa bảng",
                            ButtonVariant::Secondary,
                            30.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.hw_strokes.clear();
                            state.hw_candidates.clear();
                        }
                    });
                });

                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Gợi ý chữ nhận diện:")
                            .size(12.5)
                            .color(theme.text_muted),
                    );
                    ui.add_space(6.0);
                    if state.hw_candidates.is_empty() {
                        ui.label(
                            RichText::new("Vẽ từng nét vào ô bên trái để tìm chữ Kanji.")
                                .size(13.0)
                                .color(theme.text_secondary),
                        );
                    } else {
                        for c in state.hw_candidates.clone() {
                            let resp = egui::Frame::new()
                                .fill(theme.surface_var)
                                .stroke(Stroke::new(1.0_f32, theme.border))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(&c.kanji)
                                                .font(FontId::new(22.0, family_jp()))
                                                .color(theme.primary),
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&c.hanviet)
                                                    .font(FontId::new(12.5, family_bold()))
                                                    .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(&c.meaning_vi)
                                                    .size(11.5)
                                                    .color(theme.text_muted),
                                            );
                                        });
                                    });
                                })
                                .response
                                .interact(egui::Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand);

                            if resp.clicked() {
                                state.search_query = c.kanji;
                                state.lesson_filter = -1;
                                state.dict_mode = DictSubMode::Vocab;
                                state.reload_vocab_search();
                                state.active_tab = AppTab::Dictionary;
                                state.hw_open = false;
                            }
                            ui.add_space(4.0);
                        }
                    }
                });
            });
        });
}
