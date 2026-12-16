use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_heatmap_30d, koto_progress_bar,
    koto_soft_card,
};
use crate::state::UpdatePhase;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, px,
};
use gpui_component::input::Input;

pub fn render_stats(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);
    // 1. Update Card
    let mut update_card = koto_card(theme).flex().flex_col().gap(px(10.0)).child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(16.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child("Cập nhật ứng dụng"),
            )
            .child(koto_badge(
                None,
                format!("v{}", app.state.update.current_version),
                theme.primary_soft,
                theme.on_primary_soft,
                Some(theme.primary),
            )),
    );

    update_card = match app.state.update.phase {
        UpdatePhase::Idle => update_card.child(
            div().flex().flex_row().child(
                koto_button(
                    "upd-check",
                    Some(icons::SYNC),
                    "Kiểm tra cập nhật",
                    ButtonVariant::Primary,
                    36.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.update.phase = UpdatePhase::Checking;
                    this.state.update.message = "Đang kiểm tra phiên bản mới trên GitHub...".into();
                    this.platform.trigger_check_update();
                    cx.notify();
                })),
            ),
        ),
        UpdatePhase::Checking => update_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_secondary)
                .child(app.state.update.message.clone()),
        ),
        UpdatePhase::UpToDate => update_card.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(koto_badge(
                    Some(icons::CHECK),
                    format!(
                        "Bạn đang dùng bản mới nhất (v{})",
                        app.state.update.current_version
                    ),
                    theme.good_bg,
                    theme.good_fg,
                    Some(theme.good),
                ))
                .child(
                    koto_button(
                        "upd-recheck",
                        Some(icons::SYNC),
                        "Kiểm tra lại",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Checking;
                        this.state.update.message = "Đang kiểm tra...".into();
                        this.platform.trigger_check_update();
                        cx.notify();
                    })),
                ),
        ),
        UpdatePhase::Available => {
            let mb = (app.state.update.size_bytes as f64) / (1024.0 * 1024.0);
            let ver = app.state.update.latest_version.clone();
            let mut blk = update_card.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child(format!("Có bản mới v{} · {:.1} MB", ver, mb)),
                    )
                    .child(if app.state.update.verified {
                        koto_badge(
                            Some(icons::CHECK),
                            "Đã xác thực chữ ký Ed25519",
                            theme.good_bg,
                            theme.good_fg,
                            Some(theme.good),
                        )
                    } else {
                        div()
                    }),
            );
            if !app.state.update.release_notes.is_empty() {
                blk = blk.child(
                    koto_soft_card(theme.surface_var, theme.border).child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(app.state.update.release_notes.clone()),
                    ),
                );
            }
            blk.child(
                div().flex().flex_row().child(
                    koto_button(
                        "upd-install",
                        Some(icons::DOWNLOAD),
                        "Cập nhật ngay",
                        ButtonVariant::Primary,
                        38.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Downloading;
                        this.state.update.percent = 0;
                        this.state.update.message = format!(
                            "Đang tải phiên bản v{}...",
                            this.state.update.latest_version
                        );
                        this.platform
                            .trigger_install_update(this.state.core.clone());
                        cx.notify();
                    })),
                ),
            )
        }
        UpdatePhase::Downloading
        | UpdatePhase::Verifying
        | UpdatePhase::Testing
        | UpdatePhase::Installing => {
            let frac = (app.state.update.percent as f32) / 100.0_f32;
            update_card
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(app.state.update.message.clone()),
                )
                .child(koto_progress_bar(
                    frac,
                    8.0,
                    theme.surface_var,
                    theme.primary_button,
                ))
        }
        UpdatePhase::Error => update_card
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.again)
                    .child(app.state.update.message.clone()),
            )
            .child(
                div().flex().flex_row().child(
                    koto_button(
                        "upd-retry",
                        Some(icons::SYNC),
                        "Thử lại",
                        ButtonVariant::Primary,
                        34.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Checking;
                        this.state.update.message = "Đang kiểm tra lại...".into();
                        this.platform.trigger_check_update();
                        cx.notify();
                    })),
                ),
            ),
    };

    // 2. LAN Wi-Fi Sync & Backup Card
    let server_lbl = if let Some(addr) = &app.state.sync_server_addr {
        format!("Đang bật: {}", addr)
    } else {
        "Bật kết nối Wi-Fi".to_string()
    };

    let mut lan_row = div().flex().flex_row().flex_wrap().gap(px(8.0)).child(
        koto_button(
            "lan-start-btn",
            Some(icons::SYNC),
            server_lbl,
            ButtonVariant::Primary,
            34.0,
            theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.start_lan_server();
            cx.notify();
        })),
    );
    if let Some(addr) = app.state.sync_server_addr.clone() {
        lan_row = lan_row
            .child(
                koto_button(
                    "lan-copy-ip",
                    Some(icons::COPY),
                    "Copy IP",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.copy_to_clipboard(&addr, cx);
                    this.state.sync_status = format!("Đã sao chép địa chỉ {}", addr);
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "lan-stop-btn",
                    None,
                    "Tắt kết nối",
                    ButtonVariant::Ghost,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.stop_lan_server();
                    cx.notify();
                })),
            );
    }

    let mut sync_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Đồng bộ PC ↔ Điện thoại (Wi-Fi)"),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .text_color(theme.text_secondary)
                .child("Bước 1: Bật Wi-Fi trên một máy để lấy địa chỉ IP. Bước 2: Nhập địa chỉ đó vào máy còn lại rồi bấm Đồng bộ ngay."),
        )
        .child(lan_row)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w(px(0.0)).child(Input::new(&app.peer_addr_input_state).cleanable(true)))
                .child(
                    koto_button(
                        "lan-sync-peer",
                        Some(icons::SYNC),
                        if app.state.sync_busy {
                            "Đang gửi..."
                        } else {
                            "Đồng bộ ngay"
                        },
                        ButtonVariant::Accent,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.state.sync_busy {
                            return;
                        }
                        let peer = this.state.peer_addr_input.trim().to_string();
                        if !peer.is_empty() {
                            let _ = this
                                .state
                                .core
                                .set_setting("last_peer_addr".into(), peer.clone());
                            this.state.sync_busy = true;
                            this.state.sync_status = "Đang đồng bộ dữ liệu học tập...".into();
                            this.platform
                                .trigger_lan_sync_peer(this.state.core.clone(), peer);
                            cx.notify();
                        }
                    })),
                ),
        );

    if !app.state.sync_status.is_empty() {
        sync_card = sync_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.primary)
                .child(app.state.sync_status.clone()),
        );
    }

    sync_card = sync_card
        .child(div().h(px(1.0)).w_full().bg(theme.border))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(14.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Sao lưu & Khôi phục tiến độ"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    koto_button(
                        "backup-export",
                        Some(icons::DOWNLOAD),
                        "Sao lưu tiến độ",
                        ButtonVariant::Secondary,
                        34.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.export_backup_via(this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "backup-import",
                        Some(icons::UPLOAD),
                        "Khôi phục dữ liệu",
                        ButtonVariant::Secondary,
                        34.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.import_backup_via(this.platform.as_ref());
                        cx.notify();
                    })),
                ),
        );

    if !app.state.backup_status.is_empty() {
        sync_card = sync_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.good)
                .child(app.state.backup_status.clone()),
        );
    }

    // 3. Right column: Activity Heatmap + Leech Words
    let mut leech_card = koto_card(theme).flex().flex_col().gap(px(10.0)).child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(16.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child("Từ hay quên"),
            )
            .child(if !app.state.leeches.is_empty() {
                koto_button(
                    "stats-leech-review",
                    Some(icons::PLAY),
                    "Ôn ngay nhóm này",
                    ButtonVariant::Primary,
                    32.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.start_leech_flashcard_session();
                    cx.notify();
                }))
                .into_any_element()
            } else {
                div().into_any_element()
            }),
    );

    if app.state.leeches.is_empty() {
        leech_card = leech_card.child(
            div()
                .py(px(24.0))
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_muted)
                .child("Tuyệt vời! Bạn chưa bị vấp từ nào quá 2 lần."),
        );
    } else {
        let mut list_col = div().flex().flex_col().gap(px(8.0)).w_full();
        for w in &app.state.leeches {
            list_col = list_col.child(
                div()
                    .p(px(10.0))
                    .rounded(px(10.0))
                    .bg(theme.surface_var)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_baseline()
                            .gap(px(8.0))
                            .flex_1()
                            .min_w(px(0.0))
                            .child(
                                div()
                                    .font_family(FONT_JP_FAMILY)
                                    .text_size(px(16.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(w.kanji.clone()),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.0))
                                    .text_color(theme.text_secondary)
                                    .child(format!("({}) — {}", w.hiragana, w.meaning)),
                            ),
                    )
                    .child(koto_badge(
                        None,
                        format!("{} lần quên", w.lapses),
                        theme.accent_soft,
                        theme.on_accent_soft,
                        Some(theme.accent),
                    )),
            );
        }
        leech_card = leech_card.child(list_col);
    }

    let right_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            koto_card(theme)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(16.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Hoạt động 30 ngày"),
                )
                .child(koto_heatmap_30d(&app.state.stats.heatmap_30d, theme)),
        )
        .child(leech_card);

    let left_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(update_card)
        .child(sync_card);

    if content_w >= 840.0 {
        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(16.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col.flex_1())
            .child(right_col.flex_1())
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col)
            .child(right_col)
            .into_any_element()
    }
}
