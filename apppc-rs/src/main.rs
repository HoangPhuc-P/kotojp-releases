#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kotojp_desktop_lib::platform_win::{
    load_window_icon, resolve_data_dir, WindowsPlatformBridge, WindowsSystemHooks,
};
use kotojp_desktop_lib::{init_core, run_self_test, updater};
use kotojp_ui::platform::PlatformEvent;
use kotojp_ui::KotoApp;
use std::sync::mpsc;

struct DesktopApp {
    inner: KotoApp,
    hooks: WindowsSystemHooks,
    ev_tx: mpsc::Sender<PlatformEvent>,
}

impl eframe::App for DesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.hooks.poll_actions(ctx, &self.ev_tx);
        self.inner.ui_frame(ctx);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        let out_file = args
            .windows(2)
            .find(|w| w[0] == "--self-test-out")
            .map(|w| w[1].clone());

        match run_self_test() {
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

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("KotoJP")
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([720.0, 560.0]);
    if let Some(ico) = load_window_icon() {
        viewport = viewport.with_icon(ico);
    }

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport,
        multisampling: 4,
        ..Default::default()
    };

    let _ = eframe::run_native(
        "KotoJP",
        options,
        Box::new(move |cc| {
            let (ev_tx, ev_rx) = mpsc::channel();
            let bridge = WindowsPlatformBridge::new(ev_tx.clone(), ev_rx);
            let hooks = WindowsSystemHooks::init();
            let inner = KotoApp::new(&cc.egui_ctx, core, Box::new(bridge));
            Ok(Box::new(DesktopApp {
                inner,
                hooks,
                ev_tx,
            }))
        }),
    );
}
