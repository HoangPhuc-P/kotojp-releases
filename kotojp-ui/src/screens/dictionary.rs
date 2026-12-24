use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_button_truncated, koto_card, koto_chip,
    koto_furigana, koto_soft_card, svg_icon,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;

pub fn render_dictionary(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 260.0).max(320.0);
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .w_full()
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_row()
                .gap(px(14.0))
                .w_full()
                .child(render_vocab_list_pane(app, theme, content_w, cx))
                .child(render_vocab_detail_pane(app, theme, cx)),
        )
        .into_any_element()
}

fn render_vocab_list_pane(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let lesson_label = if app.state.lesson_filter <= 0 {
        "Tất cả bài ▾".to_string()
    } else {
        app.state
            .lessons
            .iter()
            .find(|l| l.lesson == app.state.lesson_filter)
            .map(|l| format!("Bài {} · {} ▾", l.lesson, l.title))
            .unwrap_or_else(|| format!("Bài {} ▾", app.state.lesson_filter))
    };

    let has_active_filter = !app.state.search_query.trim().is_empty()
        || app.state.lesson_filter != -1
        || app.state.status_filter != 0;

    let left_w = (content_w * 0.36).clamp(256.0, 368.0);
    let mut pane = koto_card(theme)
        .w(px(left_w))
        .flex_shrink_0()
        .h_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(Input::new(&app.dict_search_input).cleanable(true))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    koto_button_truncated(
                        "dict-lesson-toggle",
                        Some(icons::BOOK),
                        lesson_label,
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .flex_1()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.lesson_picker_open = !this.state.lesson_picker_open;
                        cx.notify();
                    })),
                )
                .child(
                    koto_chip(
                        "dict-toggle-romaji",
                        None,
                        "Romaji",
                        app.state.show_romaji,
                        theme,
                    )
                    .flex_shrink_0()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_show_romaji();
                        cx.notify();
                    })),
                ),
        );

    if app.state.lesson_picker_open {
        let mut picker_list = div()
            .w_full()
            .max_h(px(220.0))
            .overflow_y_scrollbar()
            .id("dict-lesson-picker-list")
            .bg(theme.surface_var)
            .border_1()
            .border_color(theme.border_strong)
            .rounded(px(12.0))
            .pl(px(6.0))
            .pr(px(14.0))
            .py(px(6.0))
            .flex()
            .flex_col()
            .gap(px(4.0));

        let is_all = app.state.lesson_filter == -1;
        picker_list = picker_list.child(
            div()
                .id("lesson-pick-all")
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(8.0))
                .bg(if is_all {
                    theme.primary_soft
                } else {
                    theme.surface
                })
                .border_1()
                .border_color(if is_all { theme.primary } else { theme.border })
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.lesson_filter = -1;
                    this.state.lesson_picker_open = false;
                    this.state.reload_vocab_search();
                    cx.notify();
                }))
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(if is_all {
                    theme.on_primary_soft
                } else {
                    theme.text_primary
                })
                .child(format!("Tất cả bài ({} từ)", app.state.stats.total_vocab)),
        );

        for l in app.state.lessons.clone() {
            let is_cur = app.state.lesson_filter == l.lesson;
            let lid = l.lesson;
            picker_list = picker_list.child(
                div()
                    .id(("lesson-pick", lid as usize))
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .bg(if is_cur {
                        theme.primary_soft
                    } else {
                        theme.surface
                    })
                    .border_1()
                    .border_color(if is_cur { theme.primary } else { theme.border })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.lesson_filter = lid;
                        this.state.lesson_picker_open = false;
                        this.state.reload_vocab_search();
                        cx.notify();
                    }))
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(if is_cur {
                        gpui::FontWeight::BOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .text_color(if is_cur {
                        theme.on_primary_soft
                    } else {
                        theme.text_primary
                    })
                    .child(format!("Bài {} · {} ({} từ)", l.lesson, l.title, l.total)),
            );
        }
        pane = pane.child(
            div()
                .flex_shrink_0()
                .w_full()
                .max_h(px(220.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(picker_list),
        );
    }

    // Status filter chips
    let mut status_row = div().flex().flex_row().flex_wrap().gap(px(6.0));
    for (sf, lbl) in [
        (0, "Tất cả"),
        (1, "Yêu thích"),
        (2, "Cần ôn"),
        (3, "Đã thuộc"),
    ] {
        status_row = status_row.child(
            koto_chip(
                ("dict-status", sf as usize),
                None,
                lbl,
                app.state.status_filter == sf,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.status_filter = sf;
                this.state.reload_vocab_search();
                cx.notify();
            })),
        );
    }
    pane = pane.child(status_row);

    // Result count indicator
    let count_label = if has_active_filter {
        format!("{} kết quả", app.state.vocab_results.len())
    } else {
        format!("{} từ vựng", app.state.vocab_results.len())
    };
    pane = pane.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(count_label),
            )
            .child(if has_active_filter {
                koto_button(
                    "dict-reset-inline",
                    None,
                    "Đặt lại",
                    ButtonVariant::Ghost,
                    24.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.state.reset_dict_filters();
                    this.sync_inputs_from_state(window, cx);
                    cx.notify();
                }))
                .into_any_element()
            } else {
                div().into_any_element()
            }),
    );

    // Scrollable word list (all 807 words!)
    let selected_id = app.state.selected_vocab.as_ref().map(|v| v.id.clone());
    let mut list_scroll = div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scrollbar()
        .id("dict-vocab-list-scroll")
        .flex()
        .flex_col()
        .gap(px(6.0))
        .pr(px(12.0));

    if app.state.vocab_results.is_empty() {
        list_scroll = list_scroll.child(
            div()
                .py(px(32.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .text_color(theme.text_muted)
                        .child("Không tìm thấy từ vựng phù hợp"),
                )
                .child(if has_active_filter {
                    koto_button(
                        "dict-reset-empty",
                        None,
                        "Đặt lại bộ lọc",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.reset_dict_filters();
                        this.sync_inputs_from_state(window, cx);
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    div().into_any_element()
                }),
        );
    } else {
        for (idx, v) in app.state.vocab_results.iter().enumerate() {
            let is_sel = selected_id.as_deref() == Some(v.id.as_str());
            let vc = v.clone();
            let mut item = div()
                .id(("dict-word-row", idx))
                .w_full()
                .min_w(px(0.0))
                .overflow_hidden()
                .p(px(10.0))
                .rounded(px(12.0))
                .bg(if is_sel {
                    theme.primary_soft
                } else {
                    theme.surface_var
                })
                .border_color(if is_sel { theme.primary } else { theme.border })
                .cursor_pointer()
                .hover(|s| s.border_color(theme.primary))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.select_vocab(vc.clone());
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(3.0));

            if is_sel {
                item = item.border_2();
            } else {
                item = item.border_1();
            }

            let top = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(17.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if is_sel {
                            theme.on_primary_soft
                        } else {
                            theme.text_primary
                        })
                        .child(v.kanji.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(12.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.primary
                                })
                                .child(v.hiragana.clone()),
                        )
                        .child(if v.is_favorite {
                            svg_icon(icons::STAR_FILLED, 13.0, theme.favorite).into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if v.is_mastered {
                            svg_icon(icons::CHECK, 13.0, theme.good).into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                );

            item = item.child(top).child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.5))
                    .text_color(if is_sel {
                        theme.on_primary_soft
                    } else {
                        theme.text_secondary
                    })
                    .child(v.meaning.clone()),
            );

            list_scroll = list_scroll.child(item);
        }
    }

    pane.child(
        div()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(list_scroll),
    )
    .into_any_element()
}

fn render_vocab_detail_pane(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let mut scroll = div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scrollbar()
        .id("dict-vocab-detail-scroll")
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(14.0));

    let Some(v) = app.state.selected_vocab.clone() else {
        return koto_card(theme)
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.0))
                    .text_color(theme.text_muted)
                    .child("Chọn một từ vựng bên trái để xem cách đọc và ví dụ."),
            )
            .into_any_element();
    };

    // Level & Category Badges
    let (lbg, lfg) = theme.level_colors(&v.level);
    let mut badges = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.0))
        .child(koto_badge(
            None,
            format!("Bài {}", v.lesson),
            theme.primary_soft,
            theme.on_primary_soft,
            None,
        ))
        .child(koto_badge(None, v.level.clone(), lbg, lfg, None));
    if !v.word_type.is_empty() {
        badges = badges.child(koto_badge(
            None,
            v.word_type.clone(),
            theme.accent_soft,
            theme.on_accent_soft,
            None,
        ));
    }
    scroll = scroll.child(badges);

    // Purely presentational Furigana display (no fake click/underline!)
    if let Some(cache) = app.state.detail_cache.clone() {
        scroll = scroll.child(koto_furigana(&cache.rubies, 42.0, 14.0, theme));
    }

    // Romaji + Han-Viet line with zero dangling separator
    let sub_parts: Vec<&str> = [
        if app.state.show_romaji && !v.romaji.is_empty() {
            Some(v.romaji.as_str())
        } else {
            None
        },
        if !v.hanviet.is_empty() {
            Some(v.hanviet.as_str())
        } else {
            None
        },
    ]
    .into_iter()
    .flatten()
    .collect();
    if !sub_parts.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_muted)
                .child(sub_parts.join("  ·  ")),
        );
    }

    // Action bar: 1.0x, 0.7x, Favorite, Mastered
    let speech_text = if v.hiragana.is_empty() {
        v.kanji.clone()
    } else {
        v.hiragana.clone()
    };
    let s1 = speech_text.clone();
    let s2 = speech_text;
    let is_fav = v.is_favorite;
    let is_mast = v.is_mastered;

    scroll = scroll.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(8.0))
            .child(
                koto_button(
                    "dict-speak-fast",
                    Some(icons::SPEAKER),
                    "Nghe 1.0x",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, _| {
                    this.platform.speak_japanese(&s1, 1.0);
                })),
            )
            .child(
                koto_button(
                    "dict-speak-slow",
                    Some(icons::SPEAKER_SLOW),
                    "Đọc chậm 0.7x",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, _| {
                    this.platform.speak_japanese(&s2, 0.7);
                })),
            )
            .child(
                koto_button(
                    "dict-toggle-fav",
                    Some(if is_fav {
                        icons::STAR_FILLED
                    } else {
                        icons::STAR
                    }),
                    if is_fav { "Đã thích" } else { "Yêu thích" },
                    if is_fav {
                        ButtonVariant::Accent
                    } else {
                        ButtonVariant::Secondary
                    },
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.toggle_selected_favorite();
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "dict-toggle-mastered",
                    Some(icons::CHECK),
                    if is_mast {
                        "Đã thuộc"
                    } else {
                        "Đánh dấu thuộc"
                    },
                    if is_mast {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.toggle_selected_mastered();
                    cx.notify();
                })),
            ),
    );

    // Meaning
    scroll = scroll.child(
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(21.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.text_primary)
            .child(v.meaning.clone()),
    );

    // Example sentence
    if !v.example_jp.is_empty() {
        let ex_jp = v.example_jp.clone();
        let mut ex_card = koto_soft_card(theme.surface_var, theme.border)
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child("VÍ DỤ MINH HỌA"),
                    )
                    .child(
                        koto_button(
                            "dict-speak-ex",
                            Some(icons::SPEAKER),
                            "Đọc câu",
                            ButtonVariant::Secondary,
                            28.0,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.platform.speak_japanese(&ex_jp, 0.95);
                        })),
                    ),
            )
            .child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(17.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(v.example_jp.clone()),
            );
        if app.state.show_romaji && !v.example_romaji.is_empty() {
            ex_card = ex_card.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.5))
                    .text_color(theme.text_muted)
                    .child(v.example_romaji.clone()),
            );
        }
        if !v.example_vi.is_empty() {
            ex_card = ex_card.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.0))
                    .text_color(theme.text_secondary)
                    .child(v.example_vi.clone()),
            );
        }
        scroll = scroll.child(ex_card);
    }

    // Memory Note
    if !v.note.is_empty() {
        scroll = scroll.child(
            koto_soft_card(theme.primary_soft, theme.primary).child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(theme.on_primary_soft)
                    .child(format!("Mẹo ghi nhớ: {}", v.note)),
            ),
        );
    }

    koto_card(theme)
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(scroll)
        .into_any_element()
}
