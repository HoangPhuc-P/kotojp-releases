# Contributing to KotoJP (NihonGO)

Thank you for your interest in contributing to **KotoJP**!

---

## Development Environment

1. **Rust:** Install via [rustup.rs](https://rustup.rs/) (includes `cargo`, `rustfmt`, `clippy`).
2. **Android (optional if editing `appandroid-kt/`):**
   - Install JDK 21 and Android SDK (API 35, Build Tools 36.0.0).
   - Create `appandroid-kt/local.properties` with `sdk.dir=...` (never commit this file).
   - Use `cargo-ndk` + `uniffi-bindgen` when updating FFI interfaces between `nihongo-core` and Kotlin.
3. **Python (optional if updating icons/datasets):** Python 3.10+ with `Pillow`.

---

## Coding Standards & Quality Gates

Before opening a Pull Request, please run the checks relevant to the areas you changed:

### Rust (`nihongo-core/` & `apppc-rs/`)
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Android (`appandroid-kt/`)
```bash
./gradlew testDebugUnitTest lintDebug
```

### Design Tokens & Icons (`shared-design/`)
- Update `shared-design/tokens.json` or `shared-design/icons/` first rather than hardcoding colors or SVGs in platform code.
- Re-run `python shared-design/generate_icons.py` to synchronize generated assets across PC (`apppc-rs/src-tauri/icons/`, `apppc-rs/ui/icons.js`) and Android (`appandroid-kt/app/src/main/res/`).

---

## Security & Privacy Rules for PRs

- **Never commit** `.jks`, `.keystore`, `.pfx`, `.p12`, `keystore.properties`, `local.properties`, or personal `nihongo.db` / `user_progress.json` files.
- **Never commit** copyrighted textbook scans, raw PDFs, or proprietary third-party datasets without explicit license compatibility (see `THIRD_PARTY_NOTICES.md`).
- Keep the app **100% offline**: do not introduce telemetry, analytics SDKs, or external API dependencies.

---

## Pull Request Process

1. Fork the repository and create a branch from `main` (e.g., `feat/kanji-filter` or `fix/fsrs-interval`).
2. Keep commits focused and descriptive.
3. Fill out `.github/PULL_REQUEST_TEMPLATE.md` with test evidence.
