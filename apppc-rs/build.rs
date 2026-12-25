use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let config_path = manifest_dir.join("../release.config.json");
    println!("cargo:rerun-if-changed={}", config_path.display());
    println!("cargo:rerun-if-env-changed=KOTOJP_GITHUB_REPO");
    println!("cargo:rerun-if-env-changed=KOTOJP_UPDATE_PUBKEY");

    let raw = std::fs::read_to_string(&config_path).expect("Failed to read release.config.json");
    let cfg: serde_json::Value =
        serde_json::from_str(&raw).expect("Invalid JSON in release.config.json");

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

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon_path = manifest_dir.join("icons/icon.ico");
        println!("cargo:rerun-if-changed={}", icon_path.display());
        #[cfg(windows)]
        {
            let mut res = winres::WindowsResource::new();
            res.set_icon_with_id(&icon_path.to_string_lossy(), "1");
            res.set("ProductName", "KotoJP");
            res.set(
                "FileDescription",
                "KotoJP - Offline Japanese Learning Studio",
            );
            if let Err(err) = res.compile() {
                panic!("Failed to compile Windows icon/version resources: {err}");
            }
        }
    }
}
