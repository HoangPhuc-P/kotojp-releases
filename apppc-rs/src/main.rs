#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{AppContext, Bounds, QuitMode, WindowBounds, WindowOptions, px, size};
use gpui_component::{Root, TitleBar};
use gpui_platform::application;
use kotojp_desktop_lib::platform_win::{WindowsPlatformBridge, resolve_data_dir};
use kotojp_desktop_lib::{init_core, updater};
use kotojp_ui::KotoAppView;
use kotojp_ui::platform::PlatformEvent;
use kotojp_ui::{KotoAssets, register_fonts};
use std::sync::mpsc;

#[cfg(target_os = "windows")]
fn show_startup_error(title: &str, message: &str) {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
    let wide_t: Vec<u16> = std::ffi::OsStr::new(title)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let wide_m: Vec<u16> = std::ffi::OsStr::new(message)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), wide_m.as_ptr(), wide_t.as_ptr(), 0x10);
    }
}

#[cfg(not(target_os = "windows"))]
fn show_startup_error(title: &str, message: &str) {
    eprintln!("{title}: {message}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        let out_file = args
            .windows(2)
            .find(|w| w[0] == "--self-test-out")
            .map(|w| w[1].clone());

        match kotojp_desktop_lib::run_self_test() {
            Ok(report) => {
                if let Some(p) = out_file {
                    let _ = std::fs::write(p, &report);
                }
                println!("{}", report);
                std::process::exit(0);
            }
            Err(err) => {
                let msg = format!("SELF-TEST FAILED: {}", err);
                if let Some(p) = out_file {
                    let _ = std::fs::write(p, &msg);
                }
                eprintln!("{}", msg);
                std::process::exit(1);
            }
        }
    }

    updater::cleanup_old_update_artifacts();
    let data_dir = resolve_data_dir();
    let core = match init_core(&data_dir) {
        Ok(c) => c,
        Err(err) => {
            show_startup_error(
                "KotoJP — Lỗi khởi động",
                &format!(
                    "Không thể khởi tạo dữ liệu học tập tại:\n{}\n\nChi tiết: {}",
                    data_dir.display(),
                    err
                ),
            );
            std::process::exit(1);
        }
    };

    application()
        .with_assets(KotoAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            gpui_component::init(cx);
            register_fonts(cx);

            let (ev_tx, ev_rx) = mpsc::channel::<PlatformEvent>();
            let bridge = WindowsPlatformBridge::new(ev_tx, ev_rx);
            let shutdown_handle = bridge.shutdown_handle();
            updater::register_shutdown_hook(shutdown_handle.clone());

            cx.on_app_quit(move |_| {
                shutdown_handle.shutdown();
                async {}
            })
            .detach();

            let bounds = Bounds::centered(None, size(px(1240.0), px(800.0)), cx);
            let mut titlebar = TitleBar::title_bar_options();
            titlebar.title = Some("KotoJP".into());

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(titlebar),
                window_min_size: Some(size(px(780.0), px(580.0))),
                ..TitleBar::window_options()
            };

            let core_c = core.clone();
            cx.open_window(options, move |window, cx| {
                let view =
                    cx.new(|cx| KotoAppView::new(core_c, Box::new(bridge), true, window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            })
            .detach();

            cx.activate(true);
        });
}
