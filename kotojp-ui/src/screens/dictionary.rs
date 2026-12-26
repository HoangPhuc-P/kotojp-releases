use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_furigana, koto_pitch_accent,
    koto_soft_card, svg_icon,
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
    let has_active_filter = !app.state.search_query.trim().is_empty()
        || app.state.dict_source_filter != 0
        || app.state.lesson_filter != -1
        || app.state.status_filter != 0;

    let left_w = (content_w * 0.37).clamp(270.0, 388.0);
    let mut pane = koto_card(theme)
        .w(px(left_w))
        .flex_shrink_0()
        .h_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(9.0))
        .child(Input::new(&app.dict_search_input).cleanable(true));

    // Source filter chips (All / N3 Curriculum / Extended N5-N1 / My Mined Words)
    let mut src_row = div().flex().flex_row().flex_wrap().gap(px(5.0));
    for (sf, lbl) in [
        (0, "Tất cả"),
        (1, "Giáo trình N3"),
        (2, "N5–N1"),
        (3, "Từ của tôi"),
    ] {
        src_row = src_row.child(
            koto_chip(
                ("dict-src", sf as usize),
                None,
                lbl,
                app.state.dict_source_filter == sf,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.dict_source_filter = sf;
                this.state.dict_limit = 100;
                this.state.reload_dict_lookup();
                cx.notify();
            })),
        );
    }
    pane = pane.child(src_row);

    // Recent search history chips when input is empty
    if app.state.search_query.trim().is_empty() && !app.state.search_history.is_empty() {
        let mut hrow = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(5.0));
        for (hi, hq) in app
            .state
            .search_history
            .clone()
            .into_iter()
            .take(5)
            .enumerate()
        {
            let hqc = hq.clone();
            hrow = hrow.child(
                koto_chip(("dict-hist", hi), Some(icons::HISTORY), hq, false, theme).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.state.search_query = hqc.clone();
                        this.state.reload_dict_lookup();
                        this.state.reload_vocab_search();
                        this.sync_inputs_from_state(window, cx);
                        cx.notify();
                    }),
                ),
            );
        }
        hrow = hrow.child(
            koto_button(
                "dict-hist-clear",
                None,
                "Xóa lịch sử",
                ButtonVariant::Ghost,
                24.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.clear_search_history();
                cx.notify();
            })),
        );
        pane = pane.child(hrow);
    }

    // Deinflection hint banner
    if let Some(m) = app.state.dict_deinflections.first() {
        pane = pane.child(
            koto_soft_card(theme.primary_soft, theme.primary)
                .py(px(6.0))
                .px(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.on_primary_soft)
                        .child(format!(
                            "Tách thể: '{}' → {} ({})",
                            m.surface, m.base_form, m.reason
                        )),
                ),
        );
    }

    // Result count indicator
    let shown = app.state.dict_entries.len();
    let count_label = if has_active_filter {
        format!("{shown} kết quả")
    } else {
        format!("{shown} mục đang hiển thị (23.000+ từ)")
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
                    .text_size(px(11.5))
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

    // Scrollable paginated list
    let selected_id = app.state.selected_dict_entry.as_ref().map(|e| e.id.clone());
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

    if app.state.dict_entries.is_empty() {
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
        for (idx, e) in app.state.dict_entries.iter().enumerate() {
            let is_sel = selected_id.as_deref() == Some(e.id.as_str());
            let ec = e.clone();
            let short_meaning = if !e.meaning_vi.is_empty() {
                e.meaning_vi.clone()
            } else {
                e.meaning_en.clone()
            };
            let badge_txt = if e.vocab_id.is_some() {
                "N3".to_string()
            } else if e.level == "EXP" {
                "Mở rộng".to_string()
            } else {
                e.level.clone()
            };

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
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.state.select_dict_entry(ec.clone());
                    this.sync_inputs_from_state(window, cx);
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(3.0));
            item = if is_sel {
                item.border_2()
            } else {
                item.border_1()
            };

            let top = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_baseline()
                        .gap(px(6.0))
                        .min_w(px(0.0))
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(16.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.text_primary
                                })
                                .child(e.kanji.clone()),
                        )
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.primary
                                })
                                .child(e.hiragana.clone()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(if e.is_in_srs {
                            svg_icon(icons::CHECK, 12.5, theme.good).into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(koto_badge(
                            None,
                            badge_txt,
                            theme.surface,
                            theme.text_secondary,
                            None,
                        )),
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
                    .truncate()
                    .child(short_meaning),
            );
            list_scroll = list_scroll.child(item);
        }

        if app.state.dict_entries.len() as i32 >= app.state.dict_limit && app.state.dict_limit < 500
        {
            list_scroll = list_scroll.child(
                koto_button(
                    "dict-load-more",
                    None,
                    "Tải thêm kết quả",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.dict_limit = (this.state.dict_limit + 100).min(500);
                    this.state.reload_dict_lookup();
                    cx.notify();
                })),
            );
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
        .gap(px(13.0));

    let Some(e) = app.state.selected_dict_entry.clone() else {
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
                    .child(
                        "Chọn một từ vựng bên trái để xem cách đọc, trọng âm, Kanji & chia thể.",
                    ),
            )
            .into_any_element();
    };

    let matched_srs_vocab = e
        .vocab_id
        .as_ref()
        .and_then(|vid| {
            app.state
                .vocab_results
                .iter()
                .find(|v| &v.id == vid)
                .cloned()
        })
        .or_else(|| {
            if e.is_in_srs {
                app.state
                    .vocab_results
                    .iter()
                    .find(|v| v.id == e.id)
                    .cloned()
            } else {
                None
            }
        });

    // Badges row
    let (lbg, lfg) = theme.level_colors(&e.level);
    let mut badges = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.0))
        .child(koto_badge(
            None,
            if e.level == "EXP" {
                "Mở rộng".to_string()
            } else {
                e.level.clone()
            },
            lbg,
            lfg,
            None,
        ));
    if !e.word_type.is_empty() {
        badges = badges.child(koto_badge(
            None,
            e.word_type.clone(),
            theme.accent_soft,
            theme.on_accent_soft,
            None,
        ));
    }
    if !e.gairaigo_origin.is_empty() {
        badges = badges.child(koto_badge(
            None,
            format!("Gốc từ mượn: {}", e.gairaigo_origin),
            theme.primary_soft,
            theme.on_primary_soft,
            None,
        ));
    }
    scroll = scroll.child(badges);

    // Furigana
    if let Some(cache) = app.state.detail_cache.clone() {
        scroll = scroll.child(koto_furigana(&cache.rubies, 40.0, 14.0, theme));
    }

    // Visual Pitch Accent contour
    if e.pitch_accent >= 0 {
        scroll = scroll.child(koto_pitch_accent(&e.hiragana, e.pitch_accent, theme));
    }

    // Romaji + Hán Việt
    let sub_parts: Vec<&str> = [
        if app.state.show_romaji && !e.romaji.is_empty() {
            Some(e.romaji.as_str())
        } else {
            None
        },
        if !e.hanviet.is_empty() {
            Some(e.hanviet.as_str())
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
                .text_size(px(14.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_muted)
                .child(sub_parts.join("  ·  ")),
        );
    }

    // Actions row
    let speech = if e.hiragana.is_empty() {
        e.kanji.clone()
    } else {
        e.hiragana.clone()
    };
    let s1 = speech.clone();
    let s2 = speech;
    let eid_mine = e.id.clone();

    let mut actions_row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.0))
        .child(
            koto_button(
                "dict-speak-fast",
                Some(icons::SPEAKER),
                "Nghe",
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
                "Nghe chậm",
                ButtonVariant::Secondary,
                34.0,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, _| {
                this.platform.speak_japanese(&s2, 0.7);
            })),
        );

    if let Some(sv) = matched_srs_vocab {
        let is_fav = sv.is_favorite;
        let is_mast = sv.is_mastered;
        actions_row = actions_row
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
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.selected_vocab = Some(sv.clone());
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
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.toggle_selected_mastered();
                    cx.notify();
                })),
            );
    } else {
        actions_row = actions_row.child(
            koto_button(
                "dict-mine-srs",
                Some(icons::PLUS),
                "Thêm vào thẻ ôn (SRS)",
                ButtonVariant::Primary,
                34.0,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.mine_entry_to_srs(&eid_mine);
                cx.notify();
            })),
        );
    }
    scroll = scroll.child(actions_row);

    // Meanings (Vietnamese + English)
    if !e.meaning_vi.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(21.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(e.meaning_vi.clone()),
        );
    }
    if !e.meaning_en.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(if e.meaning_vi.is_empty() { 19.0 } else { 14.0 }))
                .font_weight(if e.meaning_vi.is_empty() {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if e.meaning_vi.is_empty() {
                    theme.text_primary
                } else {
                    theme.text_secondary
                })
                .child(format!("EN: {}", e.meaning_en)),
        );
    }

    // Example sentence
    if !e.example_jp.is_empty() {
        let ex_jp = e.example_jp.clone();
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
                    .text_size(px(16.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(e.example_jp.clone()),
            );
        if !e.example_vi.is_empty() {
            ex_card = ex_card.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .text_color(theme.text_secondary)
                    .child(e.example_vi.clone()),
            );
        }
        scroll = scroll.child(ex_card);
    }

    // Interactive Kanji Breakdown + Compounds
    if !app.state.selected_kanji_breakdown.is_empty() {
        let mut ktiles = div().flex().flex_row().flex_wrap().gap(px(8.0));
        let active_ch = app
            .state
            .active_kanji_detail
            .as_ref()
            .map(|k| k.character.clone());
        for (ki, k) in app
            .state
            .selected_kanji_breakdown
            .clone()
            .into_iter()
            .enumerate()
        {
            let is_active = active_ch.as_deref() == Some(k.character.as_str());
            let kc = k.clone();
            ktiles = ktiles.child(
                div()
                    .id(("dict-kanji-tile", ki))
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(if is_active {
                        theme.primary_soft
                    } else {
                        theme.surface_var
                    })
                    .border_1()
                    .border_color(if is_active {
                        theme.primary
                    } else {
                        theme.border
                    })
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.open_kanji_detail(kc.clone());
                        cx.notify();
                    }))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(24.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if is_active {
                                theme.on_primary_soft
                            } else {
                                theme.text_primary
                            })
                            .child(k.character),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if is_active {
                                theme.on_primary_soft
                            } else {
                                theme.primary
                            })
                            .child(if !k.hanviet.is_empty() {
                                k.hanviet.split(',').next().unwrap_or("").trim().to_string()
                            } else {
                                format!("{} nét", k.stroke_count)
                            }),
                    ),
            );
        }

        let mut kbox = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(svg_icon(icons::KANJI, 15.0, theme.primary))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Phân tích chữ Hán (bấm xem chi tiết & từ ghép)"),
                    ),
            )
            .child(ktiles);

        if let Some(kd) = app.state.active_kanji_detail.clone() {
            let mut kdet = koto_soft_card(theme.surface_var, theme.primary)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(format!(
                            "{} — {} · {} nét · Bộ: {}",
                            kd.character,
                            if kd.hanviet.is_empty() {
                                kd.meaning_en.clone()
                            } else {
                                kd.hanviet.clone()
                            },
                            kd.stroke_count,
                            if kd.radical.is_empty() {
                                "—"
                            } else {
                                &kd.radical
                            }
                        )),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_secondary)
                        .child(format!(
                            "Âm On: {}  |  Âm Kun: {}",
                            if kd.on_readings.is_empty() {
                                "—"
                            } else {
                                &kd.on_readings
                            },
                            if kd.kun_readings.is_empty() {
                                "—"
                            } else {
                                &kd.kun_readings
                            }
                        )),
                );
            if !kd.meaning_en.is_empty() {
                kdet = kdet.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_muted)
                        .child(format!("Nghĩa: {}", kd.meaning_en)),
                );
            }
            if !app.state.active_kanji_compounds.is_empty() {
                let mut crow = div().flex().flex_row().flex_wrap().gap(px(6.0));
                for (ci, comp) in app
                    .state
                    .active_kanji_compounds
                    .clone()
                    .into_iter()
                    .take(6)
                    .enumerate()
                {
                    let comp_c = comp.clone();
                    crow = crow.child(
                        koto_chip(
                            ("kanji-comp", ci),
                            None,
                            format!("{} ({})", comp.kanji, comp.hiragana),
                            false,
                            theme,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.state.select_dict_entry(comp_c.clone());
                                this.sync_inputs_from_state(window, cx);
                                cx.notify();
                            },
                        )),
                    );
                }
                kdet = kdet.child(crow);
            }
            kbox = kbox.child(kdet);
        }
        scroll = scroll.child(kbox);
    }

    // Collapsible 10-form Conjugation table
    if !app.state.selected_conjugations.is_empty() {
        let is_open = app.state.show_conjugations;
        let mut conj_box = div().flex().flex_col().gap(px(8.0)).child(
            koto_button(
                "dict-conj-toggle",
                Some(if is_open {
                    icons::CHEVRON_DOWN
                } else {
                    icons::CHEVRON_RIGHT
                }),
                format!(
                    "Bảng chia thể ({} dạng)",
                    app.state.selected_conjugations.len()
                ),
                ButtonVariant::Secondary,
                32.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.show_conjugations = !this.state.show_conjugations;
                cx.notify();
            })),
        );
        if is_open {
            let mut tbl = koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(5.0));
            for (ci, r) in app
                .state
                .selected_conjugations
                .clone()
                .into_iter()
                .enumerate()
            {
                let sp = r.reading.clone();
                tbl = tbl.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .py(px(3.0))
                        .child(
                            div()
                                .w(px(108.0))
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_muted)
                                .child(r.form_name),
                        )
                        .child(
                            div()
                                .flex_1()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(format!("{} ({})", r.japanese, r.romaji)),
                        )
                        .child(
                            koto_button(
                                ("conj-speak", ci),
                                Some(icons::SPEAKER),
                                "",
                                ButtonVariant::Ghost,
                                26.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    this.platform.speak_japanese(&sp, 1.0);
                                },
                            )),
                        ),
                );
            }
            conj_box = conj_box.child(tbl);
        }
        scroll = scroll.child(conj_box);
    }

    // Personal Note Editor (synced via QR LAN Sync)
    scroll = scroll.child(
        koto_soft_card(theme.surface_var, theme.border)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(svg_icon(icons::EDIT, 14.0, theme.primary))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Ghi chú cá nhân (tự đồng bộ qua QR)"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(div().flex_1().child(Input::new(&app.user_note_input)))
                    .child(
                        koto_button(
                            "dict-save-note",
                            Some(icons::CHECK),
                            "Lưu",
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let val = this.user_note_input.read(cx).value().to_string();
                            this.state.save_selected_user_note(val);
                            cx.notify();
                        })),
                    ),
            ),
    );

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
