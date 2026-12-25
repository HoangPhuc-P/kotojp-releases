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

#[cfg(target_os = "windows")]
fn apply_exe_icon_to_active_window() {
    use std::ffi::c_void;
    const IMAGE_ICON: u32 = 1;
    const LR_SHARED: u32 = 0x8000;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> *mut c_void;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> *mut c_void;
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn LoadImageW(
            hinst: *mut c_void,
            name: *const u16,
            utype: u32,
            cx: i32,
            cy: i32,
            fuload: u32,
        ) -> *mut c_void;
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    }

    unsafe {
        let hwnd = GetActiveWindow();
        if hwnd.is_null() {
            return;
        }
        let hinst = GetModuleHandleW(std::ptr::null());
        if hinst.is_null() {
            return;
        }
        let sm_cx = GetSystemMetrics(SM_CXSMICON).max(16);
        let sm_cy = GetSystemMetrics(SM_CYSMICON).max(16);
        let bg_cx = GetSystemMetrics(SM_CXICON).max(32);
        let bg_cy = GetSystemMetrics(SM_CYICON).max(32);
        let res_id = std::ptr::without_provenance::<u16>(1);
        let h_small = LoadImageW(hinst, res_id, IMAGE_ICON, sm_cx, sm_cy, LR_SHARED);
        if !h_small.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL, h_small as isize);
        }
        let h_big = LoadImageW(hinst, res_id, IMAGE_ICON, bg_cx, bg_cy, LR_SHARED);
        if !h_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, h_big as isize);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn apply_exe_icon_to_active_window() {}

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
                apply_exe_icon_to_active_window();
                let view =
                    cx.new(|cx| KotoAppView::new(core_c, Box::new(bridge), true, window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            })
            .detach();

            cx.activate(true);
            apply_exe_icon_to_active_window();
        });
}
