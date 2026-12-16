use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_badge, koto_button, svg_icon};
use crate::overlays::render_overlays;
use crate::platform::{PlatformBridge, PlatformEvent};
use crate::screens;
use crate::state::{AppTab, KotoUiState, PracticeSubMode};
use crate::theme::{KotoTheme, ThemeMode, sync_gpui_component_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, ClipboardItem, Context, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Pixels, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, actions, div, px,
};
use gpui_component::TitleBar;
use gpui_component::input::{InputEvent, InputState};
use gpui_component::scroll::ScrollableElement;
use kotojp_core::KotoJpCore;
use kotojp_core::models::{ReviewRating, StrokePoint};
use std::sync::Arc;
use std::time::Duration;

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
    pub pair_search_input: Entity<InputState>,
    pub assist_input: Entity<InputState>,
    pub typing_input_state: Entity<InputState>,
    pub kanji_search_input: Entity<InputState>,
    pub peer_addr_input_state: Entity<InputState>,
    pub spotlight_search_input: Entity<InputState>,

    pub writing_drawing: bool,
    pub writing_active_stroke: Vec<StrokePoint>,
    pub writing_canvas_bounds: std::rc::Rc<std::cell::RefCell<Bounds<Pixels>>>,
    pub hw_drawing: bool,
    pub hw_active_stroke: Vec<StrokePoint>,
    pub hw_canvas_bounds: std::rc::Rc<std::cell::RefCell<Bounds<Pixels>>>,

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
                .placeholder("Tìm Kanji, Hiragana, Romaji, Hán Việt, Nghĩa...")
        });
        let pair_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Lọc cặp từ dễ nhầm (vd: あげる, Tự động từ...)...")
        });
        let assist_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Nhập câu hỏi tiếng Nhật hoặc ngữ pháp...")
        });
        let typing_input_state = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Gõ Romaji (vd: senkyo -> せんきょ)...")
        });
        let kanji_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Tìm Kanji, âm Hán Việt, On/Kun hoặc nghĩa tiếng Việt...")
        });
        let initial_peer = state.peer_addr_input.clone();
        let peer_addr_input_state = cx.new(|cx| {
            let mut st =
                InputState::new(window, cx).placeholder("Địa chỉ máy kia (vd: 192.168.1.15:47890)");
            if !initial_peer.is_empty() {
                st.set_value(initial_peer, window, cx);
            }
            st
        });
        let spotlight_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Gõ Kanji, Hiragana, Romaji hoặc nghĩa tiếng Việt...")
        });

        let subscriptions = vec![
            cx.subscribe_in(&dict_search_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.state.search_query = input.read(cx).value().to_string();
                    this.state.reload_vocab_search();
                    cx.notify();
                }
            }),
            cx.subscribe_in(&pair_search_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.state
                        .set_pair_query(input.read(cx).value().to_string());
                    cx.notify();
                }
            }),
            cx.subscribe_in(&assist_input, window, |this, input, ev, _, cx| match ev {
                InputEvent::Change => {
                    this.state.assist_query = input.read(cx).value().to_string();
                }
                InputEvent::PressEnter { .. } => {
                    let q = input.read(cx).value().to_string();
                    this.state.run_assistant(&q);
                    cx.notify();
                }
                _ => {}
            }),
            cx.subscribe_in(&typing_input_state, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let txt = input.read(cx).value().to_string();
                    this.state.update_typing_input(txt, this.platform.as_ref());
                    cx.notify();
                }
            }),
            cx.subscribe_in(&kanji_search_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.state.filter_kanji(input.read(cx).value().to_string());
                    cx.notify();
                }
            }),
            cx.subscribe_in(&peer_addr_input_state, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.state.peer_addr_input = input.read(cx).value().to_string();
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
                        if let Some(first) = this.state.spotlight_results.first().cloned() {
                            this.state.select_spotlight_vocab(first);
                            cx.notify();
                        }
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
            pair_search_input,
            assist_input,
            typing_input_state,
            kanji_search_input,
            peer_addr_input_state,
            spotlight_search_input,
            writing_drawing: false,
            writing_active_stroke: Vec::new(),
            writing_canvas_bounds: std::rc::Rc::new(std::cell::RefCell::new(Bounds::default())),
            hw_drawing: false,
            hw_active_stroke: Vec::new(),
            hw_canvas_bounds: std::rc::Rc::new(std::cell::RefCell::new(Bounds::default())),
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
                PlatformEvent::ActivateWindow => {
                    window.activate_window();
                }
                PlatformEvent::OpenSpotlight => {
                    window.activate_window();
                    self.state.open_spotlight();
                }
                PlatformEvent::QuitApp => {
                    cx.quit();
                    return;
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
        let kq = self.state.kanji_query.clone();
        self.kanji_search_input.update(cx, |inp, cx| {
            if inp.value().as_ref() != kq.as_str() {
                inp.set_value(kq, window, cx);
            }
        });
    }

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.toggle_theme();
        sync_gpui_component_theme(self.state.theme_mode, Some(window), cx);
        cx.notify();
    }

    pub fn copy_to_clipboard(&self, text: &str, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    }

    pub fn start_writing_animation(&mut self, cx: &mut Context<Self>) {
        self.state.writing_anim_started = Some(std::time::Instant::now());
        cx.notify();
        cx.spawn(async move |this, cx| {
            for _ in 0..32 {
                cx.background_executor()
                    .timer(Duration::from_millis(30))
                    .await;
                let still_running = this
                    .update(cx, |view, cx| {
                        let active = view.state.writing_anim_started.is_some();
                        cx.notify();
                        active
                    })
                    .unwrap_or(false);
                if !still_running {
                    break;
                }
            }
        })
        .detach();
    }

    fn any_input_focused(&self, window: &Window, cx: &App) -> bool {
        self.dict_search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .pair_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .assist_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .typing_input_state
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .kanji_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .peer_addr_input_state
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .spotlight_search_input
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

        // 1. Clean Integrated Titlebar (displays "KotoJP" ONCE — never duplicated in sidebar!)
        let title_bar = TitleBar::new().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .pl(px(6.0))
                .child(svg_icon(icons::APP_MARK, 18.0, theme.primary))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("KotoJP"),
                ),
        );

        // 2. Left Sidebar (224px) — starts cleanly with 5 navigation tabs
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

        let viewport_w: f32 = window.viewport_size().width.into();
        let content_w = (viewport_w - 224.0).max(320.0);

        let sidebar = div()
            .w(px(224.0))
            .h_full()
            .min_h(px(0.0))
            .overflow_hidden()
            .flex_shrink_0()
            .bg(theme.surface)
            .border_r_1()
            .border_color(theme.border_strong)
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
                            "Tra nhanh (Ctrl+K)",
                            ButtonVariant::Secondary,
                            36.0,
                            &theme,
                        )
                        .w_full()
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
                    )
                    .child(
                        div()
                            .pt(px(2.0))
                            .flex()
                            .justify_center()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text_muted)
                            .child(format!("v{}", self.state.update.current_version)),
                    ),
            );

        // 3. Top Header Bar with active tab title + High-Contrast Metric Pills (responsive)
        let mut header_badges = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(koto_badge(
                Some(icons::FLAME),
                format!("{} ngày streak", self.state.stats.streak_days),
                theme.accent_soft,
                theme.on_accent_soft,
                Some(theme.accent),
            ))
            .child(koto_badge(
                None,
                format!(
                    "{}/{} đã thuộc",
                    self.state.stats.mastered_count, self.state.stats.total_vocab
                ),
                theme.primary_soft,
                theme.on_primary_soft,
                Some(theme.primary),
            ));
        if content_w >= 660.0 {
            header_badges = header_badges.child(koto_badge(
                None,
                format!("{} Kanji N3", self.state.stats.total_kanji),
                theme.surface_var,
                theme.text_primary,
                Some(theme.border_strong),
            ));
        }

        let header = div()
            .w_full()
            .min_h(px(58.0))
            .flex_shrink_0()
            .bg(theme.surface)
            .border_b_1()
            .border_color(theme.border_strong)
            .px(px(20.0))
            .py(px(8.0))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(20.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(self.state.active_tab.label()),
            )
            .child(header_badges);

        // 4. Main Active Content Area (strictly bounded flex container so inner scrollbars always engage)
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
                            .pl(px(20.0))
                            .pr(px(24.0))
                            .py(px(18.0))
                            .child(inner),
                    )
                    .into_any_element()
            }
        };

        let overlays = render_overlays(self, &theme, window, cx);

        // 5. Compose Root Shell with key bindings & Flashcard shortcuts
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
                if this.state.spotlight_open || this.state.hw_open || this.state.lesson_picker_open
                {
                    this.state.spotlight_open = false;
                    this.state.hw_open = false;
                    this.state.lesson_picker_open = false;
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                if this.state.spotlight_open
                    || this.state.hw_open
                    || this.any_input_focused(window, cx)
                    || this.state.active_tab != AppTab::Practice
                    || this.state.practice_mode != PracticeSubMode::Flashcard
                {
                    return;
                }
                match ev.keystroke.key.as_str() {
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
                    "1" => {
                        this.state.submit_flashcard_rating(ReviewRating::Again);
                        cx.notify();
                    }
                    "2" => {
                        this.state.submit_flashcard_rating(ReviewRating::Hard);
                        cx.notify();
                    }
                    "3" => {
                        this.state.submit_flashcard_rating(ReviewRating::Good);
                        cx.notify();
                    }
                    "4" => {
                        this.state.submit_flashcard_rating(ReviewRating::Easy);
                        cx.notify();
                    }
                    _ => {}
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
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(header)
                            .child(active_content),
                    ),
            );

        for ov in overlays {
            shell = shell.child(ov);
        }

        shell
    }
}
