use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_progress_bar, svg_icon,
};
use crate::state::{AppTab, PracticeSubMode};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px,
};

pub fn render_home(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .w_full()
        .min_w(px(0.0));

    // 1. Beginner onboarding banner
    if !app.state.onboarding_done {
        let cur_goal = app.state.daily_goal;
        root = root.child(
            div()
                .bg(theme.primary_soft)
                .border_1()
                .border_color(theme.primary)
                .rounded(px(16.0))
                .p(px(18.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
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
                                .text_color(theme.on_primary_soft)
                                .child("Chào mừng bạn đến với KotoJP!"),
                        )
                        .child(
                            koto_button(
                                "onboard-skip",
                                None,
                                "Để sau",
                                ButtonVariant::Ghost,
                                30.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.state.set_daily_goal(cur_goal);
                                    cx.notify();
                                },
                            )),
                        ),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .text_color(theme.on_primary_soft)
                        .child("Chọn nhịp học mỗi ngày (bạn có thể đổi lại bất cứ lúc nào trong Thống kê):"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(10.0))
                        .child(
                            koto_button(
                                "goal-10",
                                Some(icons::TARGET),
                                "10 thẻ · Nhẹ nhàng",
                                ButtonVariant::Secondary,
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.set_daily_goal(10);
                                cx.notify();
                            })),
                        )
                        .child(
                            koto_button(
                                "goal-20",
                                Some(icons::FLAME),
                                "20 thẻ · Đều đặn (Khuyên dùng)",
                                ButtonVariant::Primary,
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.set_daily_goal(20);
                                cx.notify();
                            })),
                        )
                        .child(
                            koto_button(
                                "goal-30",
                                Some(icons::SPARKLES),
                                "30 thẻ · Tăng tốc",
                                ButtonVariant::Secondary,
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.set_daily_goal(30);
                                cx.notify();
                            })),
                        ),
                ),
        );
    }

    // 2. Single Zen-Clean Gradient Hero Card (1 clear CTA)
    let due = app.state.stats.due_count;
    let headline = if due > 0 {
        format!("Còn {} thẻ đến giờ ôn", due)
    } else {
        "Hoàn thành mục tiêu hôm nay!".to_string()
    };
    let sub_copy = if due > 0 {
        "Thuật toán FSRS v5 nhắc đúng lúc bạn sắp quên. Bắt đầu phiên ôn ngắn 5 phút."
    } else {
        "Bạn có thể học thêm từ mới hoặc ôn lại các bài đã học bất cứ lúc nào."
    };
    let cta_label = if due > 0 { "Ôn ngay" } else { "Học thêm" };
    let goal = app.state.daily_goal.max(1);
    let prog = (app.state.stats.reviewed_today as f32 / goal as f32).clamp(0.0_f32, 1.0_f32);
    let (grad_a, grad_b) = theme.hero_gradient_colors();

    let hero = div()
        .w_full()
        .rounded(px(20.0))
        .p(px(26.0))
        .bg(linear_gradient(
            135.0,
            linear_color_stop(grad_a, 0.0),
            linear_color_stop(grad_b, 1.0),
        ))
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(20.0))
        .child(
            div()
                .flex_1()
                .min_w(px(240.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(24.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(gpui::white())
                        .child(headline),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(gpui::rgb(0xEEF2FF))
                        .child(sub_copy),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .max_w(px(360.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(gpui::white())
                                .child(format!(
                                    "Mục tiêu hôm nay: {}/{} thẻ",
                                    app.state.stats.reviewed_today, goal
                                )),
                        )
                        .child(koto_progress_bar(
                            prog,
                            8.0,
                            gpui::hsla(0.0, 0.0, 1.0, 0.28),
                            gpui::white(),
                        )),
                ),
        )
        .child(
            div()
                .id("hero-start-review")
                .h(px(48.0))
                .px(px(26.0))
                .rounded(px(14.0))
                .bg(gpui::white())
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .hover(|s| s.bg(gpui::rgb(0xEEF2FF)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.start_flashcard_session(-1);
                    this.state.practice_mode = PracticeSubMode::Flashcard;
                    this.state.active_tab = AppTab::Practice;
                    cx.notify();
                }))
                .child(svg_icon(icons::PLAY, 16.0, gpui::rgb(0x1E1B4B).into()))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(gpui::rgb(0x1E1B4B))
                        .whitespace_nowrap()
                        .child(cta_label),
                ),
        );
    root = root.child(hero);

    // 3. 3 Clean KPI Cards (removed duplicated "Cần ôn hôm nay" already shown on Hero)
    let cards = [
        (
            "CHUỖI NGÀY HỌC",
            format!("{} ngày", app.state.stats.streak_days),
            format!("Hôm nay: {} lượt ôn", app.state.stats.reviewed_today),
            theme.primary,
        ),
        (
            "TỪ ĐÃ THUỘC",
            format!(
                "{}/{}",
                app.state.stats.mastered_count, app.state.stats.total_vocab
            ),
            format!("{} từ mới sẵn sàng", app.state.stats.new_count),
            theme.text_primary,
        ),
        (
            "ĐỘ GHI NHỚ",
            if app.state.stats.retention_rate > 0.0 {
                format!("{:.1}%", app.state.stats.retention_rate)
            } else {
                "—".to_string()
            },
            if app.state.stats.retention_rate > 0.0 {
                "Mục tiêu chuẩn: 90%".to_string()
            } else {
                "Chưa có lượt ôn nào".to_string()
            },
            theme.good,
        ),
    ];

    let kpi_cols = if content_w >= 620.0 { 3 } else { 1 };
    let mut kpi_grid = div().flex().flex_col().gap(px(12.0)).w_full();
    for chunk in cards.chunks(kpi_cols) {
        let mut kpi_row = div().flex().flex_row().gap(px(14.0)).w_full();
        for (title, val, sub, col) in chunk {
            kpi_row = kpi_row.child(
                koto_card(theme)
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_muted)
                            .child(*title),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(26.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(*col)
                            .child(val.clone()),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(sub.clone()),
                    ),
            );
        }
        kpi_grid = kpi_grid.child(kpi_row);
    }
    root = root.child(kpi_grid);

    // 4. Compact Leech Nudge Banner (only shown when leech_count > 0)
    if app.state.stats.leech_count > 0 {
        root = root.child(
            div()
                .w_full()
                .rounded(px(14.0))
                .bg(theme.accent_soft)
                .border_1()
                .border_color(theme.accent)
                .px(px(16.0))
                .py(px(12.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(svg_icon(icons::SPARKLES, 16.0, theme.on_accent_soft))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.on_accent_soft)
                                .child(format!(
                                    "Bạn có {} từ hay quên — ôn lại ngay sẽ nhớ lâu hơn!",
                                    app.state.stats.leech_count
                                )),
                        ),
                )
                .child(
                    koto_button(
                        "home-leech-review",
                        Some(icons::PLAY),
                        "Ôn từ hay quên",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.start_leech_flashcard_session();
                        cx.notify();
                    })),
                ),
        );
    }

    // 5. Smart Suggested Lessons (prioritizes lessons with due cards / in-progress)
    let suggested = app.state.suggested_lessons(3);
    if !suggested.is_empty() {
        let lesson_cols = if content_w >= 820.0 {
            3
        } else if content_w >= 520.0 {
            2
        } else {
            1
        };
        let mut lesson_grid = div().flex().flex_col().gap(px(12.0)).w_full();
        for chunk in suggested.chunks(lesson_cols) {
            let mut lesson_row = div().flex().flex_row().gap(px(14.0)).w_full();
            for l in chunk {
                let pct = if l.total > 0 {
                    (l.mastered as f32 / l.total as f32).clamp(0.0_f32, 1.0_f32)
                } else {
                    0.0_f32
                };
                let lid = l.lesson;
                let btn_lbl = if l.due > 0 {
                    format!("Ôn {} thẻ", l.due)
                } else {
                    "Ôn lại bài".to_string()
                };
                lesson_row = lesson_row.child(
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
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_muted)
                                        .child(format!("{}/{} từ", l.mastered, l.total)),
                                ),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(l.title.clone()),
                        )
                        .child(koto_progress_bar(
                            pct,
                            6.0,
                            theme.surface_var,
                            theme.primary_button,
                        ))
                        .child(
                            div().flex().flex_row().child(
                                koto_button(
                                    ("home-lesson-go", lid as usize),
                                    Some(icons::PLAY),
                                    btn_lbl,
                                    ButtonVariant::Secondary,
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
            for _ in 0..(lesson_cols.saturating_sub(chunk.len())) {
                lesson_row = lesson_row.child(div().flex_1().min_w(px(0.0)));
            }
            lesson_grid = lesson_grid.child(lesson_row);
        }
        root = root.child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(15.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Bài học đề xuất"),
                )
                .child(lesson_grid),
        );
    }

    root.into_any_element()
}
