use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_button_truncated, koto_card, koto_chip,
    koto_furigana, koto_pitch_chart, koto_soft_card, svg_icon,
};
use crate::state::DictSubMode;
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
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .w_full()
        .overflow_hidden();

    // Top sub-mode pills + Handwriting lookup trigger
    root = root.child(
        div()
            .flex_shrink_0()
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
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        koto_chip(
                            "dict-sub-vocab",
                            Some(icons::SEARCH),
                            "Từ điển",
                            app.state.dict_mode == DictSubMode::Vocab,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.dict_mode = DictSubMode::Vocab;
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_chip(
                            "dict-sub-pairs",
                            Some(icons::COMPARE),
                            format!("Cặp từ dễ nhầm ({} bộ)", app.state.pairs.len()),
                            app.state.dict_mode == DictSubMode::Confusables,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.dict_mode = DictSubMode::Confusables;
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_chip(
                            "dict-sub-assist",
                            Some(icons::SPARKLES),
                            "Hỏi nhanh ngữ pháp",
                            app.state.dict_mode == DictSubMode::Assistant,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.dict_mode = DictSubMode::Assistant;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                koto_button(
                    "dict-open-hw",
                    Some(icons::PEN),
                    "Vẽ tay Kanji",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.hw_open = true;
                    cx.notify();
                })),
            ),
    );

    match app.state.dict_mode {
        DictSubMode::Vocab => {
            let split = div()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_row()
                .gap(px(14.0))
                .w_full()
                .child(render_vocab_list_pane(app, theme, content_w, cx))
                .child(render_vocab_detail_pane(app, theme, cx));
            root = root.child(split);
        }
        DictSubMode::Confusables => {
            root = root.child(render_confusables(app, theme, content_w, cx));
        }
        DictSubMode::Assistant => {
            root = root.child(render_assistant(app, theme, cx));
        }
    }

    root.into_any_element()
}

fn render_vocab_list_pane(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let lesson_label = if app.state.lesson_filter <= 0 {
        format!("Tất cả bài ({} từ)", app.state.stats.total_vocab)
    } else {
        app.state
            .lessons
            .iter()
            .find(|l| l.lesson == app.state.lesson_filter)
            .map(|l| format!("Bài {} · {}", l.lesson, l.title))
            .unwrap_or_else(|| format!("Bài {}", app.state.lesson_filter))
    };

    let left_w = (content_w * 0.36).clamp(248.0, 360.0);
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

    // Inline collapsible lesson picker menu (smoothly scrolls inside card)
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

    // Scrollable word list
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
                .justify_center()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_muted)
                .child("Không tìm thấy từ vựng phù hợp"),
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
                                .text_size(px(13.0))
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
        .gap(px(12.0));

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
                    .child("Chọn một từ vựng bên trái để xem cách đọc, trọng âm và ví dụ."),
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
            Some(theme.primary),
        ))
        .child(koto_badge(None, v.level.clone(), lbg, lfg, Some(lfg)));
    if !v.word_type.is_empty() {
        badges = badges.child(koto_badge(
            None,
            v.word_type.clone(),
            theme.accent_soft,
            theme.on_accent_soft,
            Some(theme.accent),
        ));
    }
    scroll = scroll.child(badges);

    // Furigana + clickable Kanji
    if let Some(cache) = app.state.detail_cache.clone() {
        let view_weak = cx.weak_entity();
        scroll = scroll.child(koto_furigana(
            &cache.rubies,
            42.0,
            14.0,
            theme,
            move |kanji, _, cx| {
                let _ = view_weak.update(cx, |this, cx| {
                    this.state.jump_to_kanji_writing(&kanji);
                    cx.notify();
                });
            },
        ));
    }

    let sub_line = if app.state.show_romaji && !v.romaji.is_empty() {
        format!("{}  ·  {}", v.romaji, v.hanviet)
    } else {
        v.hanviet.clone()
    };
    if !sub_line.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_muted)
                .child(sub_line),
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

    // Pitch Accent card + Help toggle
    if let Some(cache) = &app.state.detail_cache
        && !cache.pitch.is_empty()
    {
        let mut pitch_box = koto_soft_card(theme.surface_var, theme.border_strong)
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_secondary)
                                    .child("Trọng âm:"),
                            )
                            .child(koto_pitch_chart(&cache.pitch, theme)),
                    )
                    .child(
                        koto_button(
                            "dict-pitch-help",
                            Some(icons::HELP),
                            "",
                            ButtonVariant::Ghost,
                            28.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.show_pitch_help = !this.state.show_pitch_help;
                            cx.notify();
                        })),
                    ),
            );
        if app.state.show_pitch_help {
            pitch_box = pitch_box.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_secondary)
                        .child("Mẹo đọc tự nhiên: Chấm cao = lên giọng, chấm thấp = hạ giọng. Chấm màu nổi là vị trí xuống giọng."),
                );
        }
        scroll = scroll.child(pitch_box);
    }

    // Example sentence
    if !v.example_jp.is_empty() {
        let ex_jp = v.example_jp.clone();
        let mut ex_card = koto_soft_card(theme.surface_var, theme.border_strong)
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

    // Conjugation table toggle
    if let Some(cache) = &app.state.detail_cache
        && !cache.conjugations.is_empty()
    {
        let lbl = if app.state.show_conjugation_table {
            format!(
                "Thu gọn bảng chia {} thể ngữ pháp",
                cache.conjugations.len()
            )
        } else {
            format!("Xem bảng chia {} thể ngữ pháp", cache.conjugations.len())
        };
        scroll = scroll.child(
            div().flex().flex_row().child(
                koto_button(
                    "dict-toggle-conj",
                    Some(icons::BOOK),
                    lbl,
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.show_conjugation_table = !this.state.show_conjugation_table;
                    cx.notify();
                })),
            ),
        );

        if app.state.show_conjugation_table {
            let mut table = div()
                .rounded(px(12.0))
                .border_1()
                .border_color(theme.border_strong)
                .overflow_hidden()
                .flex()
                .flex_col();
            table = table.child(
                div()
                    .bg(theme.surface_var)
                    .px(px(12.0))
                    .py(px(8.0))
                    .flex()
                    .flex_row()
                    .gap(px(10.0))
                    .child(header_cell("Thể", theme))
                    .child(header_cell("Tiếng Nhật", theme))
                    .child(header_cell("Cách đọc", theme))
                    .child(header_cell("Ghi chú", theme)),
            );
            for (ci, c) in cache.conjugations.iter().enumerate() {
                let row_bg = if ci % 2 == 0 {
                    theme.surface
                } else {
                    theme.surface_var
                };
                table = table.child(
                    div()
                        .bg(row_bg)
                        .px(px(12.0))
                        .py(px(7.0))
                        .border_t_1()
                        .border_color(theme.border)
                        .flex()
                        .flex_row()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .child(format!("{} ({})", c.name, c.label_jp)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(14.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.primary)
                                .child(c.form.clone()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(13.0))
                                .text_color(theme.text_secondary)
                                .child(c.reading.clone()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .text_color(theme.text_muted)
                                .child(c.note.clone()),
                        ),
                );
            }
            scroll = scroll.child(table);
        }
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

fn header_cell(label: &'static str, theme: &KotoTheme) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .font_family(FONT_UI_FAMILY)
        .text_size(px(12.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(theme.text_primary)
        .child(label)
}

fn render_confusables(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let mut list = div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scrollbar()
        .id("dict-confusables-scroll")
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0));

    for (idx, p) in app.state.pairs.iter().enumerate() {
        let a_kanji = p.word_a_kanji.clone();
        let a_reading = p.word_a_reading.clone();
        let b_kanji = p.word_b_kanji.clone();
        let b_reading = p.word_b_reading.clone();
        let tip = p.tip.clone();
        let card = koto_card(theme)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(15.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(p.title.clone()),
                    )
                    .child(koto_badge(
                        None,
                        format!("{} · #{}", p.category, idx + 1),
                        theme.primary_soft,
                        theme.on_primary_soft,
                        Some(theme.primary),
                    )),
            )
            .child(
                div()
                    .flex()
                    .when_else(content_w >= 760.0, |d| d.flex_row(), |d| d.flex_col())
                    .gap(px(12.0))
                    .child(
                        koto_soft_card(theme.surface_var, theme.primary)
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .font_family(FONT_JP_FAMILY)
                                            .text_size(px(20.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(theme.primary)
                                            .child(format!("{} ({})", a_kanji, a_reading)),
                                    )
                                    .child(
                                        koto_button(
                                            ("pair-speak-a", idx),
                                            Some(icons::SPEAKER),
                                            "Nghe",
                                            ButtonVariant::Secondary,
                                            28.0,
                                            theme,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, _| {
                                                this.platform.speak_japanese(&a_reading, 1.0);
                                            }),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.5))
                                    .text_color(theme.text_primary)
                                    .child(p.word_a_summary.clone()),
                            ),
                    )
                    .child(
                        koto_soft_card(theme.surface_var, theme.accent)
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .font_family(FONT_JP_FAMILY)
                                            .text_size(px(20.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(theme.accent)
                                            .child(format!("{} ({})", b_kanji, b_reading)),
                                    )
                                    .child(
                                        koto_button(
                                            ("pair-speak-b", idx),
                                            Some(icons::SPEAKER),
                                            "Nghe",
                                            ButtonVariant::Secondary,
                                            28.0,
                                            theme,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, _| {
                                                this.platform.speak_japanese(&b_reading, 1.0);
                                            }),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.5))
                                    .text_color(theme.text_primary)
                                    .child(p.word_b_summary.clone()),
                            ),
                    ),
            )
            .child(
                if !p.word_a_example.is_empty() || !p.word_b_example.is_empty() {
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(13.0))
                        .text_color(theme.text_secondary)
                        .child(format!("{}  |  {}", p.word_a_example, p.word_b_example))
                } else {
                    div()
                },
            )
            .child(if !tip.is_empty() {
                koto_soft_card(theme.primary_soft, theme.primary).child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.on_primary_soft)
                        .child(format!("Mẹo nhớ: {}", tip)),
                )
            } else {
                div()
            });
        list = list.child(card);
    }

    div()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(Input::new(&app.pair_search_input).cleanable(true))
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(list),
        )
        .into_any_element()
}

fn render_assistant(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let presets = [
        ("phân biệt あげる và くれる", "Cho & nhận (あげる/くれる)"),
        ("khi nào dùng に và で", "Trợ từ に vs で"),
        ("chia thể て động từ", "Cách chia thể て"),
        (
            "giải thích tự động từ tha động từ",
            "Tự động từ & Tha động từ",
        ),
    ];

    let mut presets_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (idx, (q, lbl)) in presets.iter().enumerate() {
        let q_str = (*q).to_string();
        presets_row = presets_row.child(
            koto_chip(
                ("assist-preset", idx),
                Some(icons::SPARKLES),
                *lbl,
                false,
                theme,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.run_assistant(&q_str);
                this.assist_input.update(cx, |inp, cx| {
                    inp.set_value(q_str.clone(), window, cx);
                });
                cx.notify();
            })),
        );
    }

    let mut container = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Hỏi nhanh ngữ pháp & từ vựng Offline"),
        )
        .child(presets_row)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&app.assist_input).cleanable(true)),
                )
                .child(
                    koto_button(
                        "assist-ask-btn",
                        Some(icons::SEARCH),
                        "Tra lời ngay",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let q = this.state.assist_query.clone();
                        this.state.run_assistant(&q);
                        cx.notify();
                    })),
                ),
        );

    if let Some(reply) = &app.state.assist_reply {
        let mut ans = koto_soft_card(theme.surface_var, theme.primary)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(16.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.primary)
                    .child("Giải đáp nhanh"),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.0))
                    .text_color(theme.text_primary)
                    .child(reply.answer.clone()),
            );
        if !reply.matched_vocab_ids.is_empty() {
            let mut rel = div().flex().flex_row().flex_wrap().gap(px(6.0));
            for (vi, vid) in reply.matched_vocab_ids.iter().take(6).enumerate() {
                if let Ok(Some(mv)) = app.state.core.get_vocab_by_id(vid.clone()) {
                    let mvc = mv.clone();
                    rel = rel.child(
                        koto_chip(
                            ("assist-rel", vi),
                            None,
                            format!("{} ({})", mv.kanji, mv.hiragana),
                            false,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.select_vocab(mvc.clone());
                            this.state.dict_mode = DictSubMode::Vocab;
                            cx.notify();
                        })),
                    );
                }
            }
            ans = ans.child(rel);
        }
        container = container.child(ans);
    }

    div()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_y_scrollbar()
                .id("dict-assistant-scroll")
                .pr(px(14.0))
                .child(container),
        )
        .into_any_element()
}

trait DictLayoutExt: Sized {
    fn when_else(
        self,
        cond: bool,
        on_true: impl FnOnce(Self) -> Self,
        on_false: impl FnOnce(Self) -> Self,
    ) -> Self {
        if cond { on_true(self) } else { on_false(self) }
    }
}
impl<T> DictLayoutExt for T {}
