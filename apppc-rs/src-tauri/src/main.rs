#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        let out_file = args
            .windows(2)
            .find(|w| w[0] == "--self-test-out")
            .map(|w| w[1].clone());

        match nihongo_desktop_lib::run_self_test() {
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

    nihongo_desktop_lib::run();
}
