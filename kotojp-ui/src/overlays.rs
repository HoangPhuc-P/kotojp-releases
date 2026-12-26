use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_chip, koto_furigana, koto_pitch_accent,
    koto_soft_card,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, BoxShadow, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, hsla, point, px,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;

pub fn render_overlays(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> Vec<AnyElement> {
    let mut out = Vec::new();
    if app.state.spotlight_open {
        out.push(render_quick_dictionary_modal(app, theme, window, cx));
    }
    out
}

fn render_quick_dictionary_modal(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    if app.state.spotlight_just_opened {
        app.state.spotlight_just_opened = false;
        let q = app.state.spotlight_query.clone();
        app.spotlight_search_input.update(cx, |inp, cx| {
            inp.set_value(q, window, cx);
            inp.focus(window, cx);
        });
    }

    let sel_idx = app.state.spotlight_selected_idx;

    // Deinflection banner (e.g. tabenakatta -> 食べる)
    let deinf_banner = app.state.spotlight_deinflections.first().map(|m| {
        koto_soft_card(theme.primary_soft, theme.primary)
            .py(px(6.0))
            .px(px(10.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.on_primary_soft)
                    .child(format!(
                        "Tách thể: '{}' → {} ({})",
                        m.surface, m.base_form, m.reason
                    )),
            )
    });

    // Recent search history chips when input is empty
    let history_row =
        if app.state.spotlight_query.trim().is_empty() && !app.state.search_history.is_empty() {
            let mut row = div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(6.0));
            for (hi, hq) in app
                .state
                .search_history
                .clone()
                .into_iter()
                .take(6)
                .enumerate()
            {
                let hq_c = hq.clone();
                row = row.child(
                    koto_chip(("sp-hist", hi), Some(icons::HISTORY), hq, false, theme).on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.state.update_spotlight_query(hq_c.clone());
                            this.spotlight_search_input.update(cx, |inp, cx| {
                                inp.set_value(hq_c.clone(), window, cx);
                            });
                            cx.notify();
                        }),
                    ),
                );
            }
            Some(row)
        } else {
            None
        };

    // Left pane: scrollable search result list
    let mut results_col = div()
        .w_full()
        .max_h(px(360.0))
        .overflow_y_scrollbar()
        .id("spotlight-results-scroll")
        .pr(px(10.0))
        .flex()
        .flex_col()
        .gap(px(6.0));

    if app.state.spotlight_results.is_empty() {
        results_col = results_col.child(
            div()
                .py(px(28.0))
                .flex()
                .justify_center()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_muted)
                .child("Không tìm thấy từ phù hợp"),
        );
    } else {
        for (idx, e) in app.state.spotlight_results.iter().enumerate() {
            let is_sel = idx == sel_idx;
            let short_meaning = if !e.meaning_vi.is_empty() {
                e.meaning_vi.clone()
            } else {
                e.meaning_en.clone()
            };
            let lvl_lbl = if e.vocab_id.is_some() {
                "N3".to_string()
            } else if e.level == "EXP" {
                "Mở rộng".to_string()
            } else {
                e.level.clone()
            };
            let mut row = div()
                .id(("spotlight-item", idx))
                .p(px(9.0))
                .rounded(px(12.0))
                .bg(if is_sel {
                    theme.primary_soft
                } else {
                    theme.surface_var
                })
                .border_color(if is_sel { theme.primary } else { theme.border })
                .cursor_pointer()
                .hover(|s| s.border_color(theme.primary).bg(theme.primary_soft))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.spotlight_selected_idx = idx;
                    this.state.refresh_spotlight_kanji();
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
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
                                .child(
                                    div()
                                        .font_family(FONT_JP_FAMILY)
                                        .text_size(px(16.0))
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
                                        .text_color(if is_sel {
                                            theme.on_primary_soft
                                        } else {
                                            theme.primary
                                        })
                                        .child(e.hiragana.clone()),
                                ),
                        )
                        .child(koto_badge(
                            None,
                            lvl_lbl,
                            theme.surface,
                            theme.text_secondary,
                            None,
                        )),
                )
                .child(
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
            row = if is_sel {
                row.border_2()
            } else {
                row.border_1()
            };
            results_col = results_col.child(row);
        }
    }

    // Right pane: rich live entry preview
    let preview_pane = if let Some(entry) = app.state.spotlight_results.get(sel_idx).cloned() {
        let rubies = kotojp_core::parse_furigana(entry.kanji.clone(), entry.hiragana.clone());
        let speech = if entry.hiragana.is_empty() {
            entry.kanji.clone()
        } else {
            entry.hiragana.clone()
        };
        let sp1 = speech.clone();
        let sp2 = speech;
        let eid = entry.id.clone();
        let entry_open = entry.clone();
        let is_in_srs = entry.is_in_srs;

        let mut p = div()
            .flex_1()
            .min_w(px(0.0))
            .max_h(px(400.0))
            .overflow_y_scrollbar()
            .id("spotlight-preview-scroll")
            .bg(theme.surface_var)
            .border_1()
            .border_color(theme.border)
            .rounded(px(14.0))
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(koto_furigana(&rubies, 30.0, 12.0, theme));

        if entry.pitch_accent >= 0 {
            p = p.child(koto_pitch_accent(
                &entry.hiragana,
                entry.pitch_accent,
                theme,
            ));
        }

        let meta_parts: Vec<&str> = [
            if !entry.romaji.is_empty() {
                Some(entry.romaji.as_str())
            } else {
                None
            },
            if !entry.hanviet.is_empty() {
                Some(entry.hanviet.as_str())
            } else {
                None
            },
        ]
        .into_iter()
        .flatten()
        .collect();
        if !meta_parts.is_empty() {
            p = p.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(meta_parts.join(" · ")),
            );
        }

        if !entry.meaning_vi.is_empty() {
            p = p.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(17.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(entry.meaning_vi.clone()),
            );
        }
        if !entry.meaning_en.is_empty() {
            p = p.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .text_color(theme.text_secondary)
                    .child(format!("EN: {}", entry.meaning_en)),
            );
        }
        if !entry.gairaigo_origin.is_empty() {
            p = p.child(koto_badge(
                None,
                format!("Gốc từ mượn: {}", entry.gairaigo_origin),
                theme.primary_soft,
                theme.on_primary_soft,
                None,
            ));
        }

        // Action row: Audio + Mine to SRS + Open in Dictionary
        p = p.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(6.0))
                .child(
                    koto_button(
                        "sp-speak-1",
                        Some(icons::SPEAKER),
                        "Nghe",
                        ButtonVariant::Secondary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&sp1, 1.0);
                    })),
                )
                .child(
                    koto_button(
                        "sp-speak-slow",
                        Some(icons::SPEAKER_SLOW),
                        "Chậm",
                        ButtonVariant::Secondary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&sp2, 0.7);
                    })),
                )
                .child(if is_in_srs {
                    koto_badge(
                        Some(icons::CHECK),
                        "Đã trong SRS",
                        theme.good_bg,
                        theme.good_fg,
                        None,
                    )
                    .into_any_element()
                } else {
                    koto_button(
                        "sp-mine-srs",
                        Some(icons::PLUS),
                        "Thêm vào SRS",
                        ButtonVariant::Primary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.mine_entry_to_srs(&eid);
                        cx.notify();
                    }))
                    .into_any_element()
                })
                .child(
                    koto_button(
                        "sp-open-full",
                        Some(icons::CHEVRON_RIGHT),
                        "Mở chi tiết",
                        ButtonVariant::Secondary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.state.select_spotlight_entry(entry_open.clone());
                        this.sync_inputs_from_state(window, cx);
                        cx.notify();
                    })),
                ),
        );

        if !app.state.spotlight_note_saved_toast.is_empty() {
            p = p.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.good)
                    .child(app.state.spotlight_note_saved_toast.clone()),
            );
        }

        // Kanji breakdown chips
        if !app.state.spotlight_selected_kanji.is_empty() {
            let mut krow = div().flex().flex_row().flex_wrap().gap(px(6.0));
            for k in &app.state.spotlight_selected_kanji {
                krow = krow.child(
                    koto_soft_card(theme.surface, theme.border)
                        .py(px(4.0))
                        .px(px(8.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(16.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.primary)
                                .child(k.character.clone()),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(11.0))
                                .text_color(theme.text_secondary)
                                .child(if !k.hanviet.is_empty() {
                                    format!("{} · {} nét", k.hanviet, k.stroke_count)
                                } else {
                                    format!("{} nét", k.stroke_count)
                                }),
                        ),
                );
            }
            p = p.child(krow);
        }

        p.into_any_element()
    } else {
        div()
            .flex_1()
            .min_w(px(0.0))
            .bg(theme.surface_var)
            .border_1()
            .border_color(theme.border)
            .rounded(px(14.0))
            .p(px(20.0))
            .flex()
            .items_center()
            .justify_center()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(13.0))
            .text_color(theme.text_muted)
            .child("Gõ Romaji, Tiếng Việt, Tiếng Anh hoặc tiếng Nhật để tra nhanh 23.000+ từ.")
            .into_any_element()
    };

    let mut modal = div()
        .id("spotlight-modal")
        .w_full()
        .max_w(px(880.0))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border_strong)
        .rounded(px(18.0))
        .p(px(18.0))
        .shadow(vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.34),
            offset: point(px(0.0), px(12.0)),
            blur_radius: px(28.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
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
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(16.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child("Từ điển nhanh"),
                        )
                        .child(koto_badge(
                            None,
                            "23k từ · 2.136 Kanji",
                            theme.primary_soft,
                            theme.on_primary_soft,
                            None,
                        )),
                )
                .child(
                    koto_button(
                        "spotlight-close",
                        Some(icons::CLOSE),
                        "",
                        ButtonVariant::Ghost,
                        28.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Đóng (Esc)").build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.spotlight_open = false;
                        cx.notify();
                    })),
                ),
        )
        .child(Input::new(&app.spotlight_search_input).cleanable(true));

    if let Some(banner) = deinf_banner {
        modal = modal.child(banner);
    }
    if let Some(hrow) = history_row {
        modal = modal.child(hrow);
    }

    modal = modal
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(330.0))
                        .flex_shrink_0()
                        .max_h(px(400.0))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(results_col),
                )
                .child(preview_pane),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(11.5))
                .text_color(theme.text_muted)
                .child("↑/↓ chọn · Enter mở chi tiết · Ctrl+Shift+J gọi nhanh từ mọi ứng dụng · Esc đóng"),
        );

    div()
        .id("spotlight-backdrop")
        .absolute()
        .inset_0()
        .bg(hsla(0.0, 0.0, 0.0, 0.52))
        .flex()
        .flex_col()
        .items_center()
        .px(px(16.0))
        .pt(px(48.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.state.spotlight_open = false;
                cx.notify();
            }),
        )
        .child(modal)
        .into_any_element()
}
