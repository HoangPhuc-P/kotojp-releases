use crate::components::{
    koto_badge, koto_button, koto_card, koto_heatmap_30d, koto_progress_bar, ButtonVariant,
};
use crate::fonts::family_bold;
use crate::icons::UiIcon;
use crate::platform::PlatformBridge;
use crate::state::{AppTab, KotoUiState, PracticeSubMode};
use crate::theme::KotoTheme;
use egui::{vec2, Color32, CornerRadius, FontId, Margin, RichText, Stroke, Ui};

pub fn render_home(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    _platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    // Beginner onboarding banner (dismissible after choosing daily pace)
    if !state.onboarding_done {
        egui::Frame::new()
            .fill(theme.primary_soft)
            .stroke(Stroke::new(1.2_f32, theme.primary))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Chào mừng bạn đến với KotoJP!")
                            .font(FontId::new(16.5, family_bold()))
                            .color(theme.on_primary_soft),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if koto_button(ui, None, "Để sau", ButtonVariant::Ghost, 28.0, theme)
                            .clicked()
                        {
                            state.set_daily_goal(state.daily_goal);
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Chọn nhịp học mỗi ngày để app tự nhắc bạn ôn đúng lúc sắp quên:",
                    )
                    .size(13.0)
                    .color(theme.on_primary_soft),
                );
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if koto_button(
                        ui,
                        Some(UiIcon::Target),
                        "10 thẻ · Nhẹ nhàng",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.set_daily_goal(10);
                    }
                    if koto_button(
                        ui,
                        Some(UiIcon::Flame),
                        "20 thẻ · Đều đặn (Khuyên dùng)",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.set_daily_goal(20);
                    }
                    if koto_button(
                        ui,
                        Some(UiIcon::Sparkles),
                        "30 thẻ · Tăng tốc",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.set_daily_goal(30);
                    }
                });
            });
        ui.add_space(12.0);
    }

    // Hero Card
    let hero_bg = Color32::from_rgb(0x43, 0x38, 0xCA);
    let hero_border = Color32::from_rgb(0x63, 0x66, 0xF1);
    egui::Frame::new()
        .fill(hero_bg)
        .stroke(Stroke::new(1.0_f32, hero_border))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::same(22))
        .show(ui, |ui| {
            let due = state.stats.due_count;
            let headline = if due > 0 {
                format!("Còn {} thẻ đến giờ ôn rồi!", due)
            } else {
                "Tuyệt vời! Bạn đã hoàn thành thẻ hôm nay".to_string()
            };

            let goal = state.daily_goal.max(1);
            let prog = (state.stats.reviewed_today as f32 / goal as f32).clamp(0.0, 1.0);

            if is_compact {
                ui.label(
                    RichText::new(&headline)
                        .font(FontId::new(20.0, family_bold()))
                        .color(Color32::WHITE),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Mục tiêu hôm nay: {}/{} thẻ · Học 5 phút mỗi ngày để giữ chuỗi nhé!",
                        state.stats.reviewed_today, goal
                    ))
                    .size(13.0)
                    .color(Color32::from_rgb(0xE0, 0xE7, 0xFF)),
                );
                ui.add_space(10.0);
                koto_progress_bar(
                    ui,
                    prog,
                    7.0,
                    Color32::from_white_alpha(60),
                    Color32::WHITE,
                );
                ui.add_space(14.0);
                if hero_cta_button(ui, "Bắt đầu ôn nhanh (5 phút)", true).clicked() {
                    state.start_flashcard_session(-1);
                    state.practice_mode = PracticeSubMode::Flashcard;
                    state.active_tab = AppTab::Practice;
                }
            } else {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 250.0).max(260.0));
                        ui.label(
                            RichText::new(&headline)
                                .font(FontId::new(22.0, family_bold()))
                                .color(Color32::WHITE),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Ôn tập thông minh nhắc đúng lúc sắp quên. Chỉ cần 5 phút mỗi ngày để giữ vững chuỗi ngày học!",
                            )
                            .size(13.5)
                            .color(Color32::from_rgb(0xE0, 0xE7, 0xFF)),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Mục tiêu hôm nay: {}/{} thẻ",
                                    state.stats.reviewed_today, goal
                                ))
                                .size(12.5)
                                .color(Color32::WHITE),
                            );
                        });
                        ui.add_space(4.0);
                        ui.allocate_ui(vec2(320.0, 8.0), |ui| {
                            koto_progress_bar(
                                ui,
                                prog,
                                7.0,
                                Color32::from_white_alpha(65),
                                Color32::WHITE,
                            );
                        });
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if hero_cta_button(ui, "Ôn nhanh 5 phút", false).clicked() {
                            state.start_flashcard_session(-1);
                            state.practice_mode = PracticeSubMode::Flashcard;
                            state.active_tab = AppTab::Practice;
                        }
                    });
                });
            }
        });

    ui.add_space(14.0);

    // 4 Stat cards (2x2 on compact, 4-col on desktop)
    let cols = if is_compact { 2 } else { 4 };
    let gap = 12.0;
    let card_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(130.0);

    let cards = [
        (
            "CẦN ÔN HÔM NAY",
            format!("{}", state.stats.due_count),
            format!("+{} từ mới sẵn sàng", state.stats.new_count),
            theme.accent,
        ),
        (
            "CHUỖI NGÀY HỌC",
            format!("{} ngày", state.stats.streak_days),
            format!("Hôm nay: {} lượt", state.stats.reviewed_today),
            theme.primary,
        ),
        (
            "ĐỘ GHI NHỚ",
            format!("{:.1}%", state.stats.retention_rate),
            "Mục tiêu tốt: 90%".to_string(),
            theme.good,
        ),
        (
            "TỪ ĐÃ THUỘC",
            format!("{}/{}", state.stats.mastered_count, state.stats.total_vocab),
            format!(
                "{} yêu thích · {} hay quên",
                state.stats.favorite_count, state.stats.leech_count
            ),
            theme.text_primary,
        ),
    ];

    for row in cards.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (title, val, sub, accent_col) in row {
                ui.allocate_ui(vec2(card_w, 108.0), |ui| {
                    koto_card(ui, theme, |ui| {
                        ui.set_min_width(card_w - 34.0);
                        ui.label(
                            RichText::new(*title)
                                .font(FontId::new(11.0, family_bold()))
                                .color(theme.text_muted),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(val)
                                .font(FontId::new(24.0, family_bold()))
                                .color(*accent_col),
                        );
                        ui.add_space(2.0);
                        ui.label(RichText::new(sub).size(12.0).color(theme.text_secondary));
                    });
                });
            }
        });
        ui.add_space(8.0);
    }

    // Quick beginner shortcuts + 30-day heatmap
    koto_card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Biểu đồ chuyên cần 30 ngày")
                        .font(FontId::new(15.5, family_bold()))
                        .color(theme.text_primary),
                );
                ui.label(
                    RichText::new("Mỗi ô là 1 ngày học — chạm hoặc di chuột để xem chi tiết")
                        .size(12.5)
                        .color(theme.text_muted),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if koto_button(
                    ui,
                    Some(UiIcon::Pen),
                    "Tập viết Kanji",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    state.practice_mode = PracticeSubMode::Writing;
                    state.active_tab = AppTab::Practice;
                }
                if koto_button(
                    ui,
                    Some(UiIcon::Keyboard),
                    "Gõ tiếng Nhật",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    state.practice_mode = PracticeSubMode::Typing;
                    state.active_tab = AppTab::Practice;
                }
                if koto_button(
                    ui,
                    Some(UiIcon::Check),
                    "Trắc nghiệm",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    state.start_quiz_session("meaning");
                    state.practice_mode = PracticeSubMode::Quiz;
                    state.active_tab = AppTab::Practice;
                }
                if koto_button(
                    ui,
                    Some(UiIcon::Search),
                    "Tra từ mới",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    state.active_tab = AppTab::Dictionary;
                }
            });
        });

        ui.add_space(12.0);
        koto_heatmap_30d(ui, &state.stats.heatmap_30d, theme);

        if state.stats.leech_count > 0 {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                koto_badge(
                    ui,
                    Some(UiIcon::Sparkles),
                    &format!(
                        "Mẹo nhỏ: Bạn có {} từ hay quên — ôn lại ngay sẽ nhớ rất lâu!",
                        state.stats.leech_count
                    ),
                    theme.accent_soft,
                    theme.on_accent_soft,
                );
                if koto_button(
                    ui,
                    Some(UiIcon::Play),
                    "Ôn từ hay quên",
                    ButtonVariant::Ghost,
                    28.0,
                    theme,
                )
                .clicked()
                {
                    state.start_leech_flashcard_session();
                }
            });
        }
    });
}

fn hero_cta_button(ui: &mut Ui, label: &str, fill_width: bool) -> egui::Response {
    let fg = Color32::from_rgb(0x31, 0x2E, 0x81);
    let galley = crate::components::layout_single_line(ui, label, 14.0, true, fg);
    let content_w = galley.size().x + 22.0;
    let w = if fill_width {
        ui.available_width().max(content_w + 32.0)
    } else {
        content_w + 36.0
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 44.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() {
            Color32::from_rgb(0xEE, 0xF2, 0xFF)
        } else {
            Color32::WHITE
        };
        ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
        let cy = rect.center().y;
        let mut x = rect.center().x - content_w * 0.5;
        let irect = egui::Rect::from_center_size(egui::pos2(x + 8.0, cy), vec2(15.0, 15.0));
        crate::icons::paint_icon(ui.painter(), irect, UiIcon::Play, fg);
        x += 22.0;
        ui.painter()
            .galley(egui::pos2(x, cy - galley.size().y * 0.5), galley, fg);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
