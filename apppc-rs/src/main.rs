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
    let core = init_core(&data_dir).expect("Failed to initialize KotoJP Core");

    application()
        .with_assets(KotoAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            gpui_component::init(cx);
            register_fonts(cx);

            let (ev_tx, ev_rx) = mpsc::channel::<PlatformEvent>();
            let bridge = WindowsPlatformBridge::new(ev_tx, ev_rx);
            let shutdown_handle = bridge.shutdown_handle();
            let core_quit = core.clone();

            cx.on_app_quit(move |_| {
                let _ = core_quit.stop_lan_sync_server();
                shutdown_handle.shutdown();
                async {}
            })
            .detach();

            let bounds = Bounds::centered(None, size(px(1260.0), px(820.0)), cx);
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
