use std::path::PathBuf;

fn main() {
    let config_path = PathBuf::from("../release.config.json");
    println!("cargo:rerun-if-changed={}", config_path.display());
    println!("cargo:rerun-if-env-changed=KOTOJP_GITHUB_REPO");
    println!("cargo:rerun-if-env-changed=KOTOJP_UPDATE_PUBKEY");

    let raw = std::fs::read_to_string(&config_path).expect("Failed to read ../release.config.json");
    let cfg: serde_json::Value =
        serde_json::from_str(&raw).expect("Invalid JSON in ../release.config.json");

    let repo = std::env::var("KOTOJP_GITHUB_REPO")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            cfg.get("github_repo")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
        })
        .expect("Missing github_repo in release.config.json or KOTOJP_GITHUB_REPO");

    let pubkey = std::env::var("KOTOJP_UPDATE_PUBKEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            cfg.get("update_public_key_ed25519")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
        })
        .expect("Missing update_public_key_ed25519 in release.config.json or KOTOJP_UPDATE_PUBKEY");

    println!("cargo:rustc-env=KOTOJP_GITHUB_REPO={}", repo);
    println!("cargo:rustc-env=KOTOJP_UPDATE_PUBKEY={}", pubkey);

    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=icons/icon.ico");
        let mut res = winres::WindowsResource::new();
        res.set_icon("icons/icon.ico");
        res.set("ProductName", "KotoJP");
        res.set("FileDescription", "KotoJP - Ứng dụng học tiếng Nhật");
        let _ = res.compile();
    }
}
