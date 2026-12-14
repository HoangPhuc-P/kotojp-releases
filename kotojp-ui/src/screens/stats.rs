use crate::components::{
    koto_badge, koto_button, koto_card, koto_progress_bar, koto_soft_card, ButtonVariant,
};
use crate::fonts::{family_bold, family_jp, family_semibold};
use crate::icons::UiIcon;
use crate::platform::PlatformBridge;
use crate::state::{KotoUiState, UpdatePhase};
use crate::theme::KotoTheme;
use egui::{vec2, FontId, RichText, ScrollArea, Ui};

pub fn render_stats(
    ui: &mut Ui,
    state: &mut KotoUiState,
    theme: &KotoTheme,
    platform: &dyn PlatformBridge,
    is_compact: bool,
) {
    let ctx = ui.ctx().clone();
    let cols = if is_compact { 1 } else { 2 };
    let gap = 14.0;
    let col_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(280.0);

    let render_left_col = |ui: &mut Ui, state: &mut KotoUiState| {
        // App Update Card
        koto_card(ui, theme, |ui| {
            ui.set_width(col_w - 34.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Cập nhật ứng dụng")
                        .font(FontId::new(16.0, family_bold()))
                        .color(theme.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    koto_badge(
                        ui,
                        None,
                        &format!("v{}", state.update.current_version),
                        theme.primary_soft,
                        theme.on_primary_soft,
                    );
                });
            });
            ui.add_space(10.0);

            match state.update.phase {
                UpdatePhase::Idle => {
                    if koto_button(
                        ui,
                        Some(UiIcon::Sync),
                        "Kiểm tra cập nhật",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.update.phase = UpdatePhase::Checking;
                        state.update.message = "Đang kiểm tra phiên bản mới trên GitHub...".into();
                        platform.trigger_check_update(&ctx);
                    }
                }
                UpdatePhase::Checking => {
                    ui.label(
                        RichText::new(&state.update.message)
                            .size(13.0)
                            .color(theme.text_secondary),
                    );
                }
                UpdatePhase::UpToDate => {
                    ui.horizontal_wrapped(|ui| {
                        koto_badge(
                            ui,
                            Some(UiIcon::Check),
                            &format!(
                                "Bạn đang dùng bản mới nhất (v{})",
                                state.update.current_version
                            ),
                            theme.good_bg,
                            theme.good_fg,
                        );
                        if koto_button(
                            ui,
                            Some(UiIcon::Sync),
                            "Kiểm tra lại",
                            ButtonVariant::Secondary,
                            30.0,
                            theme,
                        )
                        .clicked()
                        {
                            state.update.phase = UpdatePhase::Checking;
                            state.update.message = "Đang kiểm tra...".into();
                            platform.trigger_check_update(&ctx);
                        }
                    });
                }
                UpdatePhase::Available => {
                    let mb = (state.update.size_bytes as f64) / (1024.0 * 1024.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Có bản mới v{} · {:.1} MB",
                                state.update.latest_version, mb
                            ))
                            .font(FontId::new(14.0, family_bold()))
                            .color(theme.primary),
                        );
                        if state.update.verified {
                            koto_badge(
                                ui,
                                Some(UiIcon::Check),
                                "Đã xác thực chữ ký",
                                theme.good_bg,
                                theme.good_fg,
                            );
                        }
                    });
                    if !state.update.release_notes.is_empty() {
                        ui.add_space(6.0);
                        koto_soft_card(ui, theme.surface_var, theme.border, |ui| {
                            ui.label(
                                RichText::new(&state.update.release_notes)
                                    .size(12.5)
                                    .color(theme.text_secondary),
                            );
                        });
                    }
                    ui.add_space(10.0);
                    if koto_button(
                        ui,
                        Some(UiIcon::Download),
                        "Cập nhật ngay",
                        ButtonVariant::Primary,
                        38.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.update.phase = UpdatePhase::Downloading;
                        state.update.percent = 0;
                        state.update.message =
                            format!("Đang tải phiên bản v{}...", state.update.latest_version);
                        platform.trigger_install_update(&ctx, state.core.clone());
                    }
                }
                UpdatePhase::Downloading
                | UpdatePhase::Verifying
                | UpdatePhase::Testing
                | UpdatePhase::Installing => {
                    ui.label(
                        RichText::new(&state.update.message)
                            .font(FontId::new(13.0, family_semibold()))
                            .color(theme.text_secondary),
                    );
                    ui.add_space(6.0);
                    let frac = (state.update.percent as f32) / 100.0;
                    koto_progress_bar(ui, frac, 8.0, theme.surface_var, theme.primary);
                }
                UpdatePhase::Error => {
                    ui.label(
                        RichText::new(&state.update.message)
                            .size(13.0)
                            .color(theme.again),
                    );
                    ui.add_space(8.0);
                    if koto_button(
                        ui,
                        Some(UiIcon::Sync),
                        "Thử lại",
                        ButtonVariant::Primary,
                        34.0,
                        theme,
                    )
                    .clicked()
                    {
                        state.update.phase = UpdatePhase::Checking;
                        state.update.message = "Đang kiểm tra lại...".into();
                        platform.trigger_check_update(&ctx);
                    }
                }
            }
        });

        ui.add_space(12.0);

        // LAN Wi-Fi Sync & Backup Card
        koto_card(ui, theme, |ui| {
            ui.set_width(col_w - 34.0);
            ui.label(
                RichText::new("Đồng bộ PC ↔ Điện thoại (Wi-Fi)")
                    .font(FontId::new(16.0, family_bold()))
                    .color(theme.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Bước 1: Bật Wi-Fi trên một máy để lấy địa chỉ. Bước 2: Nhập địa chỉ đó vào máy còn lại và bấm Đồng bộ ngay.")
                    .size(12.5)
                    .color(theme.text_secondary),
            );
            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                let server_lbl = if let Some(addr) = &state.sync_server_addr {
                    format!("Đang bật: {}", addr)
                } else {
                    "Bật kết nối Wi-Fi".to_string()
                };
                if koto_button(
                    ui,
                    Some(UiIcon::Sync),
                    &server_lbl,
                    ButtonVariant::Primary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    match state.core.start_lan_sync_server(47890) {
                        Ok(addr) => {
                            state.sync_server_addr = Some(addr.clone());
                            state.sync_status = format!("Đang mở cổng nhận đồng bộ tại {}", addr);
                        }
                        Err(e) => state.sync_status = format!("Không mở được cổng: {}", e),
                    }
                }
                if let Some(addr) = state.sync_server_addr.clone() {
                    if koto_button(
                        ui,
                        Some(UiIcon::Copy),
                        "Copy IP",
                        ButtonVariant::Secondary,
                        34.0,
                        theme,
                    )
                    .clicked()
                    {
                        platform.copy_to_clipboard(&ctx, &addr);
                        state.sync_status = format!("Đã sao chép địa chỉ {}", addr);
                    }
                    if koto_button(ui, None, "Tắt kết nối", ButtonVariant::Ghost, 34.0, theme)
                        .clicked()
                    {
                        let _ = state.core.stop_lan_sync_server();
                        state.sync_server_addr = None;
                        state.sync_status = "Đã tắt kết nối Wi-Fi.".into();
                    }
                }
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let iw = (ui.available_width() - 135.0).max(140.0);
                ui.add_sized(
                    vec2(iw, 34.0),
                    egui::TextEdit::singleline(&mut state.peer_addr_input)
                        .hint_text("Địa chỉ máy kia (vd: 192.168.1.15:47890)"),
                );
                if koto_button(
                    ui,
                    Some(UiIcon::Sync),
                    if state.sync_busy {
                        "Đang gửi..."
                    } else {
                        "Đồng bộ ngay"
                    },
                    ButtonVariant::Accent,
                    34.0,
                    theme,
                )
                .clicked()
                    && !state.sync_busy
                {
                    let peer = state.peer_addr_input.trim().to_string();
                    if !peer.is_empty() {
                        let _ = state
                            .core
                            .set_setting("last_peer_addr".into(), peer.clone());
                        state.sync_busy = true;
                        state.sync_status = "Đang đồng bộ dữ liệu học tập...".into();
                        platform.trigger_lan_sync_peer(&ctx, state.core.clone(), peer);
                    }
                }
            });

            if !state.sync_status.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(&state.sync_status)
                        .font(FontId::new(12.5, family_semibold()))
                        .color(theme.primary),
                );
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            ui.label(
                RichText::new("Sao lưu & Khôi phục tiến độ")
                    .font(FontId::new(14.0, family_bold()))
                    .color(theme.text_primary),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if koto_button(
                    ui,
                    Some(UiIcon::Download),
                    "Sao lưu tiến độ",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    match state.core.export_backup_json() {
                        Ok(json) => match platform
                            .export_backup_dialog("kotojp_backup.kotojp", &json)
                        {
                            Ok(Some(path)) => {
                                state.backup_status = format!("Đã lưu bản sao lưu tại: {}", path)
                            }
                            Ok(None) => {}
                            Err(e) => state.backup_status = format!("Lỗi lưu file: {}", e),
                        },
                        Err(e) => state.backup_status = format!("Lỗi xuất dữ liệu: {}", e),
                    }
                }
                if koto_button(
                    ui,
                    Some(UiIcon::Upload),
                    "Khôi phục dữ liệu",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .clicked()
                {
                    match platform.import_backup_dialog() {
                        Ok(Some((name, txt))) => {
                            let res = if name.ends_with(".kotojp") || txt.contains("\"cards\"") {
                                state.core.import_backup_json(txt).map(|r| {
                                    format!(
                                        "Đã khôi phục {} thẻ và {} lượt ôn!",
                                        r.cards_updated, r.logs_added
                                    )
                                })
                            } else {
                                state
                                    .core
                                    .import_legacy_progress_json(txt)
                                    .map(|n| format!("Đã nhập tiến độ cũ ({} mục)!", n))
                            };
                            match res {
                                Ok(msg) => {
                                    state.backup_status = msg;
                                    state.refresh_stats();
                                }
                                Err(e) => state.backup_status = format!("Lỗi khôi phục: {}", e),
                            }
                        }
                        Ok(None) => {}
                        Err(e) => state.backup_status = format!("Lỗi mở file: {}", e),
                    }
                }
            });

            if !state.backup_status.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(&state.backup_status)
                        .size(12.5)
                        .color(theme.good),
                );
            }
        });
    };

    let render_right_col = |ui: &mut Ui, state: &mut KotoUiState| {
        koto_card(ui, theme, |ui| {
            ui.set_width(col_w - 34.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Từ hay quên")
                        .font(FontId::new(16.0, family_bold()))
                        .color(theme.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !state.leeches.is_empty()
                        && koto_button(
                            ui,
                            Some(UiIcon::Play),
                            "Ôn ngay nhóm này",
                            ButtonVariant::Primary,
                            30.0,
                            theme,
                        )
                        .clicked()
                    {
                        state.start_leech_flashcard_session();
                    }
                });
            });
            ui.add_space(6.0);

            if state.leeches.is_empty() {
                ui.add_space(20.0);
                ui.label(
                    RichText::new("Tuyệt vời! Bạn chưa bị vấp từ nào quá 2 lần.")
                        .size(13.5)
                        .color(theme.text_muted),
                );
                ui.add_space(20.0);
            } else {
                ScrollArea::vertical()
                    .id_salt("leech_scroll")
                    .max_height(460.0)
                    .show(ui, |ui| {
                        for w in &state.leeches {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&w.kanji)
                                        .font(FontId::new(16.0, family_jp()))
                                        .color(theme.text_primary),
                                );
                                ui.label(
                                    RichText::new(format!("({}) — {}", w.hiragana, w.meaning))
                                        .size(13.0)
                                        .color(theme.text_secondary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        koto_badge(
                                            ui,
                                            None,
                                            &format!("{} lần quên", w.lapses),
                                            theme.accent_soft,
                                            theme.on_accent_soft,
                                        );
                                    },
                                );
                            });
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                        }
                    });
            }
        });
    };

    if is_compact {
        render_left_col(ui, state);
        ui.add_space(12.0);
        render_right_col(ui, state);
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.allocate_ui(vec2(col_w, 10.0), |ui| render_left_col(ui, state));
            ui.allocate_ui(vec2(col_w, 10.0), |ui| render_right_col(ui, state));
        });
    }
}
