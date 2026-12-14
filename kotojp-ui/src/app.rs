use crate::components::{koto_badge, koto_button, koto_button_full, koto_nav_item, ButtonVariant};
use crate::fonts::{family_bold, install_fonts};
use crate::icons::{paint_icon, UiIcon};
use crate::overlays::render_overlays;
use crate::platform::{PlatformBridge, PlatformEvent};
use crate::screens;
use crate::state::{AppTab, KotoUiState, UpdatePhase};
use crate::theme::{KotoTheme, ThemeMode};
use egui::{
    pos2, vec2, CornerRadius, FontId, Margin, RichText, ScrollArea, Sense, Stroke, StrokeKind,
};
use kotojp_core::KotoJpCore;
use std::sync::Arc;

pub struct KotoApp {
    pub state: KotoUiState,
    platform: Box<dyn PlatformBridge>,
    fonts_installed: bool,
    applied_theme: Option<ThemeMode>,
}

impl KotoApp {
    pub fn new(
        ctx: &egui::Context,
        core: Arc<KotoJpCore>,
        platform: Box<dyn PlatformBridge>,
    ) -> Self {
        install_fonts(ctx);
        let version = platform.app_version();
        let state = KotoUiState::new(core, version);
        let theme = KotoTheme::from_mode(state.theme_mode);
        theme.apply(ctx);
        Self {
            applied_theme: Some(state.theme_mode),
            state,
            platform,
            fonts_installed: true,
        }
    }

    /// Headless constructor for unit tests and `--self-test` rendering verification.
    pub fn new_headless(core: Arc<KotoJpCore>, platform: Box<dyn PlatformBridge>) -> Self {
        let version = platform.app_version();
        let state = KotoUiState::new(core, version);
        Self {
            state,
            platform,
            fonts_installed: false,
            applied_theme: None,
        }
    }

    pub fn ui_frame(&mut self, ctx: &egui::Context) {
        if !self.fonts_installed {
            install_fonts(ctx);
            self.fonts_installed = true;
        }
        if self.applied_theme != Some(self.state.theme_mode) {
            KotoTheme::from_mode(self.state.theme_mode).apply(ctx);
            self.applied_theme = Some(self.state.theme_mode);
        }

        let theme = KotoTheme::from_mode(self.state.theme_mode);
        self.process_platform_events();

        // Keyboard shortcut Ctrl+K or Ctrl+Shift+J inside app window opens Spotlight
        if ctx.input(|i| {
            (i.modifiers.ctrl && i.key_pressed(egui::Key::K))
                || (i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::J))
        }) {
            self.state.open_spotlight();
        }

        let screen_w = ctx.screen_rect().width();
        let is_compact = screen_w < 840.0;

        if !is_compact {
            self.render_desktop_sidebar(ctx, &theme);
        } else {
            self.render_mobile_bottom_bar(ctx, &theme);
        }

        self.render_topbar(ctx, &theme, is_compact);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme.background)
                    .inner_margin(Margin::symmetric(if is_compact { 14 } else { 24 }, 18)),
            )
            .show(ctx, |ui| {
                if self.state.active_tab == AppTab::Dictionary {
                    // Dictionary manages its own split scroll areas on desktop
                    if is_compact {
                        ScrollArea::vertical()
                            .id_salt("compact_dict_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                screens::dictionary::render_dictionary(
                                    ui,
                                    &mut self.state,
                                    &theme,
                                    self.platform.as_ref(),
                                    is_compact,
                                );
                            });
                    } else {
                        screens::dictionary::render_dictionary(
                            ui,
                            &mut self.state,
                            &theme,
                            self.platform.as_ref(),
                            is_compact,
                        );
                    }
                } else {
                    ScrollArea::vertical()
                        .id_salt(("main_tab_scroll", self.state.active_tab as u8))
                        .auto_shrink([false, false])
                        .show(ui, |ui| match self.state.active_tab {
                            AppTab::Home => screens::home::render_home(
                                ui,
                                &mut self.state,
                                &theme,
                                self.platform.as_ref(),
                                is_compact,
                            ),
                            AppTab::Practice => screens::practice::render_practice(
                                ui,
                                &mut self.state,
                                &theme,
                                self.platform.as_ref(),
                                is_compact,
                            ),
                            AppTab::Courses => screens::courses::render_courses(
                                ui,
                                &mut self.state,
                                &theme,
                                is_compact,
                            ),
                            AppTab::Stats => screens::stats::render_stats(
                                ui,
                                &mut self.state,
                                &theme,
                                self.platform.as_ref(),
                                is_compact,
                            ),
                            AppTab::Dictionary => {}
                        });
                }
            });

        render_overlays(ctx, &mut self.state, &theme);
    }

    fn process_platform_events(&mut self) {
        for ev in self.platform.poll_events() {
            match ev {
                PlatformEvent::OpenSpotlight => self.state.open_spotlight(),
                PlatformEvent::UpdateCheckDone(res) => match res {
                    Ok(info) => {
                        self.state.update.current_version = info.current_version;
                        self.state.update.latest_version = info.latest_version;
                        self.state.update.size_bytes = info.size_bytes;
                        self.state.update.release_notes = info.release_notes;
                        self.state.update.verified = info.verified;
                        if info.up_to_date {
                            self.state.update.phase = UpdatePhase::UpToDate;
                            self.state.update.message = format!(
                                "Bạn đang dùng bản mới nhất (v{}).",
                                self.state.update.current_version
                            );
                        } else {
                            self.state.update.phase = UpdatePhase::Available;
                            self.state.update.message.clear();
                        }
                    }
                    Err(err) => {
                        self.state.update.phase = UpdatePhase::Error;
                        self.state.update.message = err;
                    }
                },
                PlatformEvent::UpdateProgress(p) => {
                    self.state.update.downloaded = p.downloaded;
                    self.state.update.total = p.total;
                    self.state.update.percent = p.percent;
                    self.state.update.message = p.message;
                    self.state.update.phase = match p.stage.as_str() {
                        "verifying" => UpdatePhase::Verifying,
                        "testing" => UpdatePhase::Testing,
                        "installing" => UpdatePhase::Installing,
                        _ => UpdatePhase::Downloading,
                    };
                }
                PlatformEvent::UpdateInstallError(err) => {
                    self.state.update.phase = UpdatePhase::Error;
                    self.state.update.message = err;
                }
                PlatformEvent::LanSyncDone(res) => {
                    self.state.sync_busy = false;
                    match res {
                        Ok(r) => {
                            self.state.sync_status = format!(
                                "Đồng bộ thành công: cập nhật {} thẻ, thêm {} lượt ôn!",
                                r.cards_updated, r.logs_added
                            );
                            self.state.refresh_stats();
                        }
                        Err(e) => {
                            self.state.sync_status = format!("Lỗi đồng bộ: {}", e);
                        }
                    }
                }
                PlatformEvent::LanServerStarted(res) => match res {
                    Ok(addr) => self.state.sync_server_addr = Some(addr),
                    Err(e) => self.state.sync_status = e,
                },
            }
        }
    }

    fn render_desktop_sidebar(&mut self, ctx: &egui::Context, theme: &KotoTheme) {
        egui::SidePanel::left("koto_sidebar")
            .exact_width(216.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme.surface)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .inner_margin(Margin::symmetric(14, 16)),
            )
            .show(ctx, |ui| {
                // Deliberately NO duplicate brand/app-name block in top-left corner!
                // Window titlebar already displays "KotoJP". Start directly with clean nav items.
                for tab in AppTab::ALL {
                    let ico = tab_icon(tab);
                    let badge = if tab == AppTab::Home {
                        self.state.stats.due_count
                    } else {
                        0
                    };
                    if koto_nav_item(
                        ui,
                        ico,
                        tab.label(),
                        self.state.active_tab == tab,
                        badge,
                        theme,
                    )
                    .clicked()
                    {
                        self.state.active_tab = tab;
                    }
                    ui.add_space(4.0);
                }

                // Footer pinned to bottom
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        let is_dark = self.state.theme_mode == ThemeMode::Dark;
                        let theme_lbl = if is_dark { "Sáng" } else { "Tối" };
                        let theme_ico = if is_dark { UiIcon::Sun } else { UiIcon::Moon };
                        let btn_w = (ui.available_width() - 68.0).max(90.0);
                        ui.allocate_ui(vec2(btn_w, 34.0), |ui| {
                            if koto_button_full(
                                ui,
                                Some(theme_ico),
                                theme_lbl,
                                None,
                                ButtonVariant::Secondary,
                                34.0,
                                true,
                                theme,
                            )
                            .clicked()
                            {
                                self.state.toggle_theme();
                            }
                        });
                        if koto_button(
                            ui,
                            None,
                            &format!("v{}", self.state.update.current_version),
                            ButtonVariant::Ghost,
                            34.0,
                            theme,
                        )
                        .on_hover_text("Kiểm tra cập nhật phiên bản")
                        .clicked()
                        {
                            self.state.active_tab = AppTab::Stats;
                        }
                    });

                    ui.add_space(6.0);
                    if koto_button_full(
                        ui,
                        Some(UiIcon::Search),
                        "Tra nhanh",
                        Some("Ctrl+Shift+J"),
                        ButtonVariant::Secondary,
                        36.0,
                        true,
                        theme,
                    )
                    .clicked()
                    {
                        self.state.open_spotlight();
                    }
                    ui.add_space(8.0);
                    ui.separator();
                });
            });
    }

    fn render_topbar(&mut self, ctx: &egui::Context, theme: &KotoTheme, is_compact: bool) {
        egui::TopBottomPanel::top("koto_topbar")
            .exact_height(if is_compact { 54.0 } else { 58.0 })
            .frame(
                egui::Frame::new()
                    .fill(theme.surface)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .inner_margin(Margin::symmetric(if is_compact { 14 } else { 24 }, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new(self.state.active_tab.label())
                            .font(FontId::new(
                                if is_compact { 18.0 } else { 20.0 },
                                family_bold(),
                            ))
                            .color(theme.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if is_compact {
                            let is_dark = self.state.theme_mode == ThemeMode::Dark;
                            if koto_button(
                                ui,
                                Some(if is_dark { UiIcon::Sun } else { UiIcon::Moon }),
                                "",
                                ButtonVariant::Ghost,
                                32.0,
                                theme,
                            )
                            .clicked()
                            {
                                self.state.toggle_theme();
                            }
                            if koto_button(
                                ui,
                                Some(UiIcon::Pen),
                                "",
                                ButtonVariant::Ghost,
                                32.0,
                                theme,
                            )
                            .clicked()
                            {
                                self.state.hw_open = true;
                                self.state.hw_strokes.clear();
                                self.state.hw_candidates.clear();
                            }
                            koto_badge(
                                ui,
                                Some(UiIcon::Flame),
                                &format!(
                                    "{}d · {} thẻ",
                                    self.state.stats.streak_days, self.state.stats.due_count
                                ),
                                theme.primary_soft,
                                theme.on_primary_soft,
                            );
                        } else {
                            koto_badge(
                                ui,
                                Some(UiIcon::Check),
                                &format!(
                                    "{}/{} đã thuộc",
                                    self.state.stats.mastered_count, self.state.stats.total_vocab
                                ),
                                theme.primary_soft,
                                theme.on_primary_soft,
                            );
                            koto_badge(
                                ui,
                                Some(UiIcon::Target),
                                &format!(
                                    "{}/{} hôm nay",
                                    self.state.stats.reviewed_today, self.state.daily_goal
                                ),
                                theme.surface_var,
                                theme.text_secondary,
                            );
                            koto_badge(
                                ui,
                                Some(UiIcon::Flame),
                                &format!("{} ngày liên tiếp", self.state.stats.streak_days),
                                theme.accent_soft,
                                theme.on_accent_soft,
                            );
                        }
                    });
                });
            });
    }

    fn render_mobile_bottom_bar(&mut self, ctx: &egui::Context, theme: &KotoTheme) {
        egui::TopBottomPanel::bottom("koto_mobile_nav")
            .exact_height(62.0)
            .frame(
                egui::Frame::new()
                    .fill(theme.surface)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .inner_margin(Margin::symmetric(6, 6)),
            )
            .show(ctx, |ui| {
                let item_w = (ui.available_width() / 5.0).max(52.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for tab in AppTab::ALL {
                        let selected = self.state.active_tab == tab;
                        let (rect, resp) =
                            ui.allocate_exact_size(vec2(item_w, 50.0), Sense::click());
                        if ui.is_rect_visible(rect) {
                            let fg = if selected {
                                theme.primary
                            } else {
                                theme.text_muted
                            };
                            if selected {
                                let pill = egui::Rect::from_center_size(
                                    pos2(rect.center().x, rect.top() + 15.0),
                                    vec2(48.0, 26.0),
                                );
                                ui.painter().rect(
                                    pill,
                                    CornerRadius::same(255),
                                    theme.primary_soft,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                            }
                            let ico_r = egui::Rect::from_center_size(
                                pos2(rect.center().x, rect.top() + 15.0),
                                vec2(17.0, 17.0),
                            );
                            paint_icon(ui.painter(), ico_r, tab_icon(tab), fg);
                            ui.painter().text(
                                pos2(rect.center().x, rect.bottom() - 4.0),
                                egui::Align2::CENTER_BOTTOM,
                                tab.label(),
                                FontId::proportional(11.0),
                                fg,
                            );
                        }
                        if resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.state.active_tab = tab;
                        }
                    }
                });
            });
    }
}

fn tab_icon(tab: AppTab) -> UiIcon {
    match tab {
        AppTab::Home => UiIcon::Home,
        AppTab::Dictionary => UiIcon::Search,
        AppTab::Practice => UiIcon::Layers,
        AppTab::Courses => UiIcon::Book,
        AppTab::Stats => UiIcon::BarChart,
    }
}
