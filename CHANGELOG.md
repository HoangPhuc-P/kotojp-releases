# Changelog

All notable changes to **KotoJP** are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

---

## [Unreleased]

---

## [2.6.0] - 2026-12-15

### Added
- **GPUI 0.3 Native Desktop UI (`kotojp-ui` + `apppc-rs`):**
  - Migrated PC Desktop UI from `egui` (`eframe` + `glow`) to **`gpui 0.3.0`** + **`gpui_platform 0.3.0`** + **`gpui-component 1.0.0`**, rendered natively with Windows Direct3D 11 shaders and DirectWrite text shaping.
  - Added integrated `TitleBar` + `Root` window chrome (eliminating duplicate app title in the sidebar corner), 224px sidebar across 5 unified tabs (`Hôm nay`, `Tra cứu`, `Luyện tập`, `Khóa học`, `Thống kê`), IME-aware `InputState` controls, `KotoAssets` (`AssetSource`) serving all 28+ SVG icons, and GPU `canvas` + `PathBuilder` rendering for Pitch Accent contours and 60fps KanjiVG stroke playback/drawing.
- **Full 16-Scenario E2E GPUI UX/UI Test Suite (`kotojp-ui/tests/e2e_ux_flows.rs`):**
  - Automated `#[gpui::test]` coverage from basic to detailed user flows: first-run daily goal onboarding, 5-tab rendering + DirectWrite VN/JP glyphs + SVG loading, Light/Dark theme persistence, FTS5 multi-mode search, filters/toggles/TTS `1.0x`/`0.7x`, confusable pairs & offline assistant, handwriting lookup modal, Kanji click-to-write cross-navigation, full FSRS Flashcard cycle + shortcuts, all 4 Quiz modes, live Romaji->Kana IME typing, KanjiVG stroke scoring + animation, Courses & Kanji N3 cross-navigation, Leech review + LAN Wi-Fi sync events, `.kotojp` Backup/Restore + Ed25519 Auto-Updater state machine, and Spotlight (`Ctrl+Shift+J` / `Ctrl+K` / `Esc`).

### Changed
- **WCAG 2.1 AA+/AAA High-Contrast Design System (PC ↔ Android 1:1):**
  - Upgraded [shared-design/tokens.json](shared-design/tokens.json) (`schemaVersion: 2`) for sharp Light/Dark surface separation, `>= 7.0:1` primary/secondary text contrast, `>= 5.5:1` interactive semantic pills/buttons, and `>= 3.5:1`–`4.5:1` crisp borders.
  - Synchronized PC ([theme.rs](kotojp-ui/src/theme.rs)) and Android Jetpack Compose ([Theme.kt](appandroid-kt/app/src/main/java/vn/kotojp/app/ui/theme/Theme.kt), `LocalKotoColors`, full-opacity `kotoCardBorder()`, high-contrast FSRS `OutlinedButton`s, and updated screens), enforced by automated WCAG contrast tests in both Rust and Kotlin (`KotoJpUnitTest`).

---

## [2.5.0] - 2026-12-14

### Added
- **Pure Rust `egui` (`eframe` + `glow`) Desktop UI (`kotojp-ui` + `apppc-rs`):**
  - Replaced Tauri v2, WebView2, and HTML/CSS/JS frontend with a native Rust `egui` UI rendered via `eframe` (`Renderer::Glow`, 4x multisampling).
  - Embedded SIL OFL fonts (**Be Vietnam Pro** + **Noto Sans JP**) with calibrated `FontTweak` baseline alignment, 30 native vector icons painted directly on `egui::Painter`, floating scrollbars, centered Furigana ruby rendering, Pitch Accent charts with beginner explanations, and interactive KanjiVG stroke playback animation.
  - Added `--self-test` verification for embedded Vietnamese/Japanese glyph coverage and headless rendering across all 5 tabs at both Desktop (`1280x800`) and Mobile (`390x844`) viewports.
- **Beginner-Friendly UX & 1:1 PC ↔ Android Unification:**
  - Removed the duplicate corner brand/app title block in the Desktop sidebar and Android `Hôm nay` TopAppBar.
  - Unified all 5 tabs (`Hôm nay`, `Tra cứu`, `Luyện tập`, `Khóa học`, `Thống kê`) and simplified technical jargon into learner-friendly Vietnamese copy (`Từ điển`, `Dễ nhầm`, `Hỏi nhanh`, `Thẻ ghi nhớ`, `Trắc nghiệm`, `Gõ tiếng Nhật`, `Tập viết Kanji`, `Quên rồi / Hơi khó / Nhớ tốt / Quá dễ`, `Từ hay quên` with 1-click practice, `Sao lưu tiến độ`).
  - Added first-run daily goal onboarding (`10 / 20 / 30` cards/day), `Romaji` visibility toggle, and clickable Furigana Kanji jump-to-write.

### Changed
- **Complete Rebrand (`nihongo` → `kotojp`):**
  - Renamed Rust core crate `nihongo-core` → `kotojp-core` (`KotoJpCore`, `KotoJpError`), desktop binary `kotojp-desktop`, Android package `com.nihongo.app` → `vn.kotojp.app` (`KotoJpViewModel`, `KotoJpWidget`, regenerated `uniffi.kotojp_core`), and backup format `.kotojp`.
  - Added automatic zero-data-loss database migration (`nihongo_data/nihongo.db` → `kotojp_data/kotojp.db` on Windows; `nihongo.db` → `kotojp.db` on Android).

---

## [2.4.0] - 2026-12-14

### Added
- **Zero-Input 1-Click Signed Auto-Updater (PC & Android):**
  - Centralized `release.config.json` injecting repository (`HoangPhuc-P/kotojp-releases`) and Ed25519 public key at build time for both desktop and Android.
  - PC (`apppc-rs`): Added `src-tauri/src/updater.rs` with `reqwest` (rustls), ETag caching, HTTPS GitHub host allowlist, Ed25519 manifest signature verification, SemVer anti-downgrade, disk space check, SHA-256 + PE validation, `--self-test` preflight on the downloaded executable, and atomic PowerShell swap with `.bak` automatic rollback.
  - Android (`appandroid-kt`): Added `UpdateVerifier.kt`, `ApkInstaller.kt`, and rewrote `GithubAppUpdater.kt` with Ed25519 signature verification, streaming SHA-256 check, anti-downgrade, `StatFs` free space check, ABI/minSdk check, and installed signing-certificate pinning.
  - Minimal 1-click **Cập nhật ứng dụng** UI card on both platforms (no manual repo/token fields).
- **Signing & Release Tooling (`scripts/`):**
  - Added `scripts/generate-update-keypair.py`, `scripts/sign-release-manifest.py`, `scripts/bump-version.py`, and `scripts/open-lan-sync-firewall.ps1`.
- **Production CI/CD & Repository Standards:**
  - Upgraded `.github/workflows/ci.yml` (`repo-hygiene`, `python-scripts`, `rust-core`, `desktop-windows`, `android-kt`), `.github/workflows/release.yml` (fail-fast secret & tag validation, `apksigner verify`, Authenticode signing, Ed25519 signed `manifest.json` & `SHA256SUMS.txt`), and added `.github/workflows/security.yml`, `.github/dependabot.yml`, and `.github/CODEOWNERS`.

### Removed
- Removed developer GitHub PAT / APK build / Wi-Fi APK OTA UI and commands from the end-user PC and Android apps (`WifiAppUpdater.kt`, `appandroid-kt/cap_nhat_wifi.bat`, `apppc-rs/mo_cong_firewall_wifi.bat`).

---

## [2.3.0] - 2026-04-01

### Added
- Repository-wide licensing (`MIT` + `THIRD_PARTY_NOTICES.md` covering KanjiVG CC BY-SA 3.0, kanji-data MIT, FSRS v5 MIT, and vendored dependencies).
- Android release signing configuration in `appandroid-kt/app/build.gradle.kts`, `proguard-rules.pro`, `keystore.properties.example`, Gradle Wrapper (`8.11.1`), and keystore generation scripts (`scripts/generate-android-keystore.*`).
- Windows Authenticode signing helper (`scripts/sign-windows.ps1`) and Tauri bundle metadata in `apppc-rs/src-tauri/tauri.conf.json`.
- GitHub Actions CI & Release workflows, issue/PR templates, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, and `docs/`.

### Changed
- Archived v1 prototypes (`apppc/` and `appandroid/`) under `legacy/` and updated legacy progress auto-import paths in `apppc-rs/src-tauri/src/lib.rs`.
- Resolved `cargo clippy --all-targets -- -D warnings` lints and applied `cargo fmt` across `nihongo-core` and `apppc-rs`.

---

## [2.1.0] - 2026-04-01

### Added
- **Shared Rust Core (`nihongo-core`):** SQLite FTS5 instant search, FSRS v5 scheduler, Romaji IME, Furigana parser, Pitch Accent analyzer, 12-form verb/adjective conjugation, 741 Kanji dataset with KanjiVG stroke paths, handwriting recognizer, 20+ confusable pairs, and LAN Wi-Fi two-way sync.
- **KotoJP Studio (`apppc-rs`):** Tauri v2 desktop app with 5 synchronized views, system tray, `Ctrl+Shift+J` global spotlight shortcut, offline Windows SAPI TTS, and standalone vendored `WebView2Loader.dll` (`--self-test` verified).
- **KotoJP Android (`appandroid-kt`):** Native Kotlin + Jetpack Compose Material 3 app with UniFFI `.so` (`arm64-v8a`, `x86_64`), Glance Home Widget, WorkManager SRS reminders, and Android TTS.
- **Unified Design System (`shared-design`):** Single source of truth for Aizome Indigo & Sakura Coral tokens and cross-platform vector/adaptive icons.

---

## [1.0.0] - Legacy Prototypes

- Initial standalone C# WPF prototype (`legacy/apppc/`) and Java `WebView` Android prototype (`legacy/appandroid/`).
