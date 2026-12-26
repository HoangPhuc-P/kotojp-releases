use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_badge, koto_button, svg_icon};
use crate::overlays::render_overlays;
use crate::platform::{PlatformBridge, PlatformEvent};
use crate::screens;
use crate::state::{AppTab, KotoUiState, PracticeSubMode};
use crate::theme::{KotoTheme, ThemeMode, sync_gpui_component_theme};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyBinding, ParentElement, Render, StatefulInteractiveElement, Styled,
    Subscription, Window, actions, div, px,
};
use gpui_component::TitleBar;
use gpui_component::input::{InputEvent, InputState};
use gpui_component::scroll::ScrollableElement;
use kotojp_core::KotoJpCore;
use kotojp_core::models::ReviewRating;
use std::sync::Arc;

actions!(kotojp, [ToggleSpotlight, CloseOverlay]);

const ACTION_CONTEXT: &str = "KotoApp";

pub fn register_keybindings(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-k", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("ctrl-shift-j", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("escape", CloseOverlay, Some(ACTION_CONTEXT)),
    ]);
}

pub struct KotoAppView {
    pub state: KotoUiState,
    pub platform: Box<dyn PlatformBridge>,
    pub focus_handle: FocusHandle,

    pub dict_search_input: Entity<InputState>,
    pub spotlight_search_input: Entity<InputState>,
    pub typing_answer_input: Entity<InputState>,
    pub user_note_input: Entity<InputState>,

    _subscriptions: Vec<Subscription>,
}

impl Focusable for KotoAppView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl KotoAppView {
    pub fn new(
        core: Arc<KotoJpCore>,
        platform: Box<dyn PlatformBridge>,
        start_event_poller: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        register_keybindings(cx);
        let version = platform.app_version();
        let state = KotoUiState::new(core, version);
        sync_gpui_component_theme(state.theme_mode, Some(window), cx);

        let focus_handle = cx.focus_handle();

        let dict_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Tìm Kanji, Hiragana, Romaji, Anh, Việt, Gairaigo...")
        });
        let spotlight_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Tra nhanh: Kanji, Kana, Romaji, Anh, Việt hoặc dạng chia...")
        });
        let typing_answer_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Gõ Romaji (vd: senkyo → せんきょ) hoặc Hiragana...")
        });
        let user_note_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Thêm ghi chú mẹo nhớ cá nhân (đồng bộ qua QR)...")
        });

        platform.set_global_hotkey_enabled(state.global_hotkey_enabled);

        let subscriptions = vec![
            cx.subscribe_in(&dict_search_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.state.search_query = input.read(cx).value().to_string();
                    this.state.dict_limit = 100;
                    this.state.reload_vocab_search();
                    this.state.reload_dict_lookup();
                    cx.notify();
                } else if matches!(ev, InputEvent::PressEnter { .. }) {
                    let q = input.read(cx).value().to_string();
                    if !q.trim().is_empty() {
                        this.state.record_search_term(&q);
                        cx.notify();
                    }
                }
            }),
            cx.subscribe_in(
                &spotlight_search_input,
                window,
                |this, input, ev, _, cx| match ev {
                    InputEvent::Change => {
                        this.state
                            .update_spotlight_query(input.read(cx).value().to_string());
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        let idx = this.state.spotlight_selected_idx;
                        if let Some(item) = this
                            .state
                            .spotlight_results
                            .get(idx)
                            .or_else(|| this.state.spotlight_results.first())
                            .cloned()
                        {
                            this.state.select_spotlight_entry(item);
                            cx.notify();
                        }
                    }
                    _ => {}
                },
            ),
            cx.subscribe_in(
                &typing_answer_input,
                window,
                |this, input, ev, _, cx| match ev {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        this.state.update_typing_input(raw);
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        if this.state.typing_submitted {
                            this.state.next_typing_card();
                        } else {
                            this.state.submit_typing_answer(this.platform.as_ref());
                        }
                        cx.notify();
                    }
                    _ => {}
                },
            ),
        ];

        if start_event_poller && let Some(sig_rx) = platform.event_signal() {
            let win_handle = window.window_handle();
            cx.spawn(async move |this, cx| {
                while sig_rx.recv().await.is_ok() {
                    let Ok(()) = cx.update_window(win_handle, |_, window, cx| {
                        let _ = this.update(cx, |view, cx| {
                            view.process_platform_events(window, cx);
                        });
                    }) else {
                        break;
                    };
                }
            })
            .detach();
        }

        Self {
            state,
            platform,
            focus_handle,
            dict_search_input,
            spotlight_search_input,
            typing_answer_input,
            user_note_input,
            _subscriptions: subscriptions,
        }
    }

    pub fn process_platform_events(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let events = self.platform.poll_events();
        if events.is_empty() {
            return;
        }
        for ev in events {
            match ev {
                PlatformEvent::OpenSpotlight => {
                    window.activate_window();
                    self.state.open_quick_lookup(None);
                }
                PlatformEvent::OpenQuickLookup(q) => {
                    window.activate_window();
                    self.state.open_quick_lookup(q);
                }
                other => self.state.apply_platform_event(other),
            }
        }
        cx.notify();
    }

    pub fn sync_inputs_from_state(&mut self, window: &mut Window, cx: &mut App) {
        let sq = self.state.search_query.clone();
        self.dict_search_input.update(cx, |inp, cx| {
            if inp.value().as_ref() != sq.as_str() {
                inp.set_value(sq, window, cx);
            }
        });
        let note = self.state.selected_user_note.clone();
        self.user_note_input.update(cx, |inp, cx| {
            if inp.value().as_ref() != note.as_str() {
                inp.set_value(note, window, cx);
            }
        });
    }

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.toggle_theme();
        sync_gpui_component_theme(self.state.theme_mode, Some(window), cx);
        cx.notify();
    }

    fn any_input_focused(&self, window: &Window, cx: &App) -> bool {
        self.dict_search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .spotlight_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .typing_answer_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .user_note_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
    }
}

fn tab_icon(tab: AppTab) -> &'static str {
    match tab {
        AppTab::Home => icons::HOME,
        AppTab::Dictionary => icons::SEARCH,
        AppTab::Practice => icons::LAYERS,
        AppTab::Courses => icons::BOOK,
        AppTab::Stats => icons::BAR_CHART,
    }
}

impl Render for KotoAppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = KotoTheme::from_mode(self.state.theme_mode);

        // 1. Clean Integrated Titlebar
        let title_bar = TitleBar::new().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .pl(px(6.0))
                .child(
                    gpui::img(icons::APP_ICON_PNG)
                        .size(px(20.0))
                        .rounded(px(5.0))
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("KotoJP"),
                ),
        );

        // 2. Left Sidebar (220px) — 5 clean navigation tabs
        let mut nav_list = div().flex().flex_col().gap(px(6.0)).w_full();
        for tab in AppTab::ALL {
            let active = self.state.active_tab == tab;
            let badge = if tab == AppTab::Home {
                self.state.stats.due_count
            } else {
                0
            };
            let bg = if active {
                theme.primary_button
            } else {
                theme.surface
            };
            let fg = if active {
                theme.on_primary
            } else {
                theme.text_primary
            };
            let border = if active {
                theme.primary_button
            } else {
                theme.border
            };

            let mut item = div()
                .id(("nav-tab", tab as usize))
                .w_full()
                .h(px(42.0))
                .px(px(12.0))
                .rounded(px(12.0))
                .bg(bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| {
                    if active {
                        s.bg(theme.primary_hover)
                    } else {
                        s.bg(theme.surface_var).border_color(theme.border_strong)
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.active_tab = tab;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(svg_icon(tab_icon(tab), 17.0, fg))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(tab.label()),
                        ),
                );

            if badge > 0 {
                item = item.child(koto_badge(
                    None,
                    format!("{}", badge),
                    if active {
                        theme.surface
                    } else {
                        theme.accent_soft
                    },
                    if active {
                        theme.primary_button
                    } else {
                        theme.on_accent_soft
                    },
                    None,
                ));
            }
            nav_list = nav_list.child(item);
        }

        let (theme_ico, theme_lbl) = if self.state.theme_mode == ThemeMode::Light {
            (icons::MOON, "Chế độ tối")
        } else {
            (icons::SUN, "Chế độ sáng")
        };

        let sidebar = div()
            .w(px(220.0))
            .h_full()
            .min_h(px(0.0))
            .overflow_hidden()
            .flex_shrink_0()
            .bg(theme.surface)
            .border_r_1()
            .border_color(theme.border)
            .px(px(14.0))
            .py(px(14.0))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_y_scrollbar()
                    .id("sidebar-nav-scroll")
                    .child(nav_list),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(div().h(px(1.0)).w_full().bg(theme.border))
                    .child(
                        koto_button(
                            "sidebar-spotlight",
                            Some(icons::SEARCH),
                            "Tra cứu nhanh",
                            ButtonVariant::Secondary,
                            36.0,
                            &theme,
                        )
                        .w_full()
                        .tooltip(|window, cx| {
                            gpui_component::tooltip::Tooltip::new("Phím tắt: Ctrl + K")
                                .build(window, cx)
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.open_spotlight();
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_button(
                            "sidebar-theme-toggle",
                            Some(theme_ico),
                            theme_lbl,
                            ButtonVariant::Secondary,
                            36.0,
                            &theme,
                        )
                        .w_full()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_theme(window, cx);
                        })),
                    ),
            );

        // 3. Zen-Clean Top Header Bar (active tab title ONLY — zero duplicated badges!)
        let header = div()
            .w_full()
            .h(px(54.0))
            .flex_shrink_0()
            .bg(theme.surface)
            .border_b_1()
            .border_color(theme.border)
            .px(px(22.0))
            .flex()
            .flex_row()
            .items_center()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(19.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(self.state.active_tab.label()),
            );

        // Optional dismissible notice banner when Japanese voice pack is missing
        let tts_banner = self.state.tts_notice.clone().map(|msg| {
            div()
                .w_full()
                .flex_shrink_0()
                .bg(theme.accent_soft)
                .border_b_1()
                .border_color(theme.accent)
                .px(px(22.0))
                .py(px(8.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.on_accent_soft)
                        .child(msg),
                )
                .child(
                    koto_button(
                        "tts-notice-close",
                        Some(icons::CLOSE),
                        "",
                        ButtonVariant::Ghost,
                        26.0,
                        &theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.tts_notice = None;
                        cx.notify();
                    })),
                )
        });

        // 4. Main Active Content Area
        let active_content: AnyElement = match self.state.active_tab {
            AppTab::Dictionary => div()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .p(px(18.0))
                .child(screens::dictionary::render_dictionary(
                    self, &theme, window, cx,
                ))
                .into_any_element(),
            tab => {
                let inner = match tab {
                    AppTab::Home => screens::home::render_home(self, &theme, window, cx),
                    AppTab::Practice => {
                        screens::practice::render_practice(self, &theme, window, cx)
                    }
                    AppTab::Courses => screens::courses::render_courses(self, &theme, window, cx),
                    AppTab::Stats => screens::stats::render_stats(self, &theme, window, cx),
                    AppTab::Dictionary => unreachable!(),
                };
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
                            .id(("main-tab-scroll", tab as usize))
                            .pl(px(22.0))
                            .pr(px(24.0))
                            .py(px(18.0))
                            .child(inner),
                    )
                    .into_any_element()
            }
        };

        let overlays = render_overlays(self, &theme, window, cx);

        // 5. Root Shell with keyboard shortcuts
        let mut main_col = div()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(header);
        if let Some(banner) = tts_banner {
            main_col = main_col.child(banner);
        }
        main_col = main_col.child(active_content);

        let mut shell = div()
            .key_context(ACTION_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &ToggleSpotlight, _, cx| {
                if this.state.spotlight_open {
                    this.state.spotlight_open = false;
                } else {
                    this.state.open_spotlight();
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, _, cx| {
                if this.state.spotlight_open
                    || this.state.lesson_picker_open
                    || this.state.fc_lesson_picker_open
                    || this.state.quiz_lesson_picker_open
                {
                    this.state.spotlight_open = false;
                    this.state.lesson_picker_open = false;
                    this.state.fc_lesson_picker_open = false;
                    this.state.quiz_lesson_picker_open = false;
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                let key = ev.keystroke.key.as_str();

                // Spotlight arrow navigation (works even while Spotlight input is focused)
                if this.state.spotlight_open {
                    match key {
                        "up" => {
                            this.state.move_spotlight_selection(-1);
                            cx.notify();
                        }
                        "down" => {
                            this.state.move_spotlight_selection(1);
                            cx.notify();
                        }
                        _ => {}
                    }
                    return;
                }

                if this.any_input_focused(window, cx) || this.state.active_tab != AppTab::Practice {
                    return;
                }

                match this.state.practice_mode {
                    PracticeSubMode::Flashcard => match key {
                        "space" => {
                            this.state.flip_flashcard(this.platform.as_ref());
                            cx.notify();
                        }
                        "r" => {
                            this.state.shuffle_flashcards();
                            cx.notify();
                        }
                        "a" => {
                            if let Some(c) = this.state.fc_queue.get(this.state.fc_index) {
                                let s = if c.hiragana.is_empty() {
                                    &c.kanji
                                } else {
                                    &c.hiragana
                                };
                                this.platform.speak_japanese(s, 1.0);
                            }
                        }
                        "s" => {
                            this.state.toggle_current_fc_favorite();
                            cx.notify();
                        }
                        "z" | "backspace" if this.state.can_undo_fc => {
                            this.state.undo_flashcard();
                            cx.notify();
                        }
                        // Lock FSRS rating keys 1-4 until the card is flipped!
                        "1" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Again);
                            cx.notify();
                        }
                        "2" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Hard);
                            cx.notify();
                        }
                        "3" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Good);
                            cx.notify();
                        }
                        "4" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Easy);
                            cx.notify();
                        }
                        _ => {}
                    },
                    PracticeSubMode::Quiz => {
                        if this.state.quiz_chosen_idx.is_none() {
                            let chosen = match key {
                                "1" => Some(0),
                                "2" => Some(1),
                                "3" => Some(2),
                                "4" => Some(3),
                                _ => None,
                            };
                            if let Some(idx) = chosen {
                                this.state.answer_quiz(idx);
                                cx.notify();
                            }
                        } else if matches!(key, "enter" | "space") {
                            this.state.next_quiz_question(Some(this.platform.as_ref()));
                            cx.notify();
                        }
                    }
                    PracticeSubMode::Typing => {}
                }
            }))
            .relative()
            .size_full()
            .bg(theme.background)
            .flex()
            .flex_col()
            .child(title_bar)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    .child(sidebar)
                    .child(main_col),
            );

        for ov in overlays {
            shell = shell.child(ov);
        }

        shell
    }
}
