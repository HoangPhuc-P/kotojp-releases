# Changelog

All notable changes to **KotoJP** are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

---

## [Unreleased]

---

## [4.0.0] - 2026-12-26

### Added
- **Unified Full-Color Brand Icon (PC Inside/Outside ↔ Android):** Removed mismatched translucent sheen and aligned Torii + Sakura geometry (`1.35x` optical zoom matching Android Adaptive Icon crop) across `shared-design/app-icon.svg`, `apppc-rs/icons/icon.ico`, `shared-design/icons/app-icon.png` (rendered natively via `gpui::img` in PC TitleBar), and `appandroid-kt/.../drawable/ic_brand_badge.xml` (TopAppBar). Added Win32 `SetCurrentProcessExplicitAppUserModelID("vn.kotojp.desktop")`, `EnumThreadWindows`, `WM_SETICON` (`ICON_SMALL`/`ICON_BIG`/`ICON_SMALL2`), and `SetClassLongPtrW` (`GCLP_HICON`/`GCLP_HICONSM`) with delayed post-frame binding.
- **1-Tap Offline QR Code LAN Sync (2-Way, AES-256-GCM):** Added `kotojp-core/src/sync.rs` (gzip + AES-256-GCM with AAD), `apppc-rs/src/lan_sync.rs` (ephemeral Tokio HTTP LAN host + `qrcode` matrix + 3-minute timeout), native GPUI QR renderer (`koto_qr_matrix`), Android CameraX + ZXing pure-offline QR scanner (`QrScannerSheet.kt`), and `LanSyncClient.kt` (RFC1918 private-IP enforcement + multi-IP fallback + manual entry tab). Syncs FSRS cards, review logs, favorites, settings, mined custom words, and personal notes in `<1s`.
- **Extended 100% Offline Dictionary (23,000 Words + 2,136 Jōyō Kanji):** Added reproducible `scripts/build-dictionary-pack.py` generating `data/dict_core.json.gz` (1.23 MB: 807 curated N3 + 22,193 JMdict Common words with 17,182 Kanjium pitch accents & 577 Gairaigo origins) and `data/kanji_joyo.json.gz` (91 KB: 2,136 Jōyō Kanji with 1,900 Hán Việt readings, On/Kun, radicals, strokes, JLPT).
- **Latin Lookup, Live Romaji IME, Deinflection & Conjugation Engine:** Added `romaji.rs`, `deinflect.rs`, and `conjugate.rs` supporting Romaji, accent-stripped Vietnamese, English, Gairaigo loanword origin, recursive verb/adjective deinflection (e.g. `tabenakatta` → `食べる`), and 10-form conjugation tables with per-row TTS.
- **Quick Dictionary 2.0 (PC & Android):** Upgraded PC Spotlight into a 2-pane live dictionary popup (deinflection banner, history, Pitch Accent contour, Kanji breakdown, `+ Thêm vào SRS`) plus zero-polling Win32 global hotkey `Ctrl+Shift+J` reading short clipboard text. Added Android `QuickLookupActivity` (`ACTION_PROCESS_TEXT` "Tra KotoJP" & `ACTION_SEND`) and TopAppBar quick-search button.
- **Active Recall Typing Mode, Mine-to-SRS, Personal Notes & SRS Forecast:** Added 3rd Practice mode (**Gõ đáp án** with live Romaji→Hiragana conversion into FSRS v5), `lesson = 0` ("Từ của tôi") mining, QR-synced personal notes, 14-day SRS Review Forecast chart, Card Maturity stacked bar, FSRS retention target (`85% / 90% / 95%`), new cards/day cap, and auto-speak toggle.
- **6 New Unified UI Icons:** Added `qr-code`, `keyboard`, `history`, `plus`, `edit`, and `kanji` across `shared-design/icons/*.svg` and Android VectorDrawables (`32` total).

---

## [3.1.0] - 2026-12-25

### Added
- **Flashcard Undo (`Hoàn tác`):** Added session `undo_stack` in `kotojp-core` (`can_undo_review`, `clear_review_undo`, `undo_last_review`) preserving favorite toggles, wired to UI buttons on both PC & Android plus `Z` / `Backspace` shortcuts on Windows.
- **Quiz Integrated With Progress & SRS:** Added `submit_quiz_answer` in `kotojp-core` so every **Trắc nghiệm** answer (correct → `Good`, wrong → `Again`) counts toward daily goal, streak, 30-day heatmap, and review scheduling without interfering with the flashcard undo stack.
- **Cross-Device Favorite Timestamp Sync:** Added `favorite_updated_at` column migration and timestamp-based conflict resolution in `import_backup_json` so both favorites and unfavorites propagate cleanly between PC and Android.
- **Unified 26-Icon System & Brand Emblem Sync:** Added 7 new vector icons (`app-mark`, `speaker-slow`, `sparkles`, `target`, `undo`, `quiz`, `chevron-down`) in `shared-design/generate_icons.py` with a pure-Python stdlib PNG/ICO renderer fallback (no Pillow required). Synced `ic_ui_app_mark` across Android TopAppBar, Glance Widget, and notifications.
- **Warm Persistent Windows TTS Worker:** Replaced cold per-click `powershell.exe` spawning with a single persistent hidden `System.Speech` worker receiving `rate|base64(utf8)` payloads over stdin (`<20ms` repeat latency, instant cancel-on-reclick) and emitting a friendly dismissible notice when no Japanese voice pack is installed.
- **Exported `VOCAB_DATASET_VERSION`:** Single source of truth dataset version (`2026-12-25-v3.1.0`) exported from `kotojp-core` via UniFFI for both PC and Android.

### Changed
- **Curated Pure JLPT N3 Dataset (`data/vocab_data.json`):** Streamlined to **807 unique pure-N3 words across 20 sequential lessons (`Bài 1 → Bài 20`)**: removed 10 stray N4/N5 entries and 7 duplicate kanji entries, merged tiny lessons + added 17 core N3 compound verbs, stripped redundant `"Bài XX - "` prefixes, filled **100%** of `exampleJp`, `exampleRomaji`, `exampleVi`, and `note`, and fixed romanization typos while preserving all 790 retained word IDs.
- **Consumer-Friendly Vietnamese UI (PC & Android):** Removed technical jargon (`FSRS v5`, `Ed25519`, `SHA-256`, `GitHub`, `.kotojp`, `1.0x`/`0.7x`, `90%`, `UAC`, `manifest`, `APK`, raw paths, Romaji filter chip on PC Dictionary, and duplicate sidebar version footer) in favor of plain learner-friendly Vietnamese copy. Moved PC keyboard shortcuts into hover tooltips and unified the Romaji toggle in **Thống kê → Cài đặt học tập**.
- **Performance & Schema Hygiene:** Eliminated N+1 SQL `julianday` loop in `get_dashboard_stats()` using pure-Rust `parse_ymd_to_days()`, and removed unused `pitch_accent` / `furigana_json` columns from fresh SQLite schemas.
- **Documentation & Packaging:** Added direct latest-release download buttons and logo header to `README.md`, download links to `docs/USER_GUIDE_VI.md`, updated `docs/ARCHITECTURE.md` to v3.1.0, and updated `scripts/package-windows-zip.py` quick guide (`20 bài`, clean consumer copy).

### Fixed
- **GPUI Brand Mark & Windows Taskbar Icon:** Fixed the solid-square `APP_MARK` alpha-mask tinting bug in GPUI 0.3 by switching to a transparent 24×24 `app-mark.svg` silhouette; pinned Win32 icon resource ID `"1"` in `apppc-rs/build.rs` and bound `WM_SETICON` on the active window (`std::ptr::without_provenance::<u16>(1)`).
- **Automated Quality Invariants:** Updated Rust core tests (14 tests), headless GPUI E2E tests (7 tests), and Android unit tests (checking all 26 vector drawables and 807-word dataset invariants).

---

## [3.0.0] - 2026-12-24

### Added
- **Zen-Clean UX/UI Overhaul (1:1 PC GPUI 0.3 & Android Jetpack Compose):**
  - Eliminated duplicate KPIs, headers, and heatmaps: **Hôm nay** now centers on 1 Hero card + 1 primary CTA + 3 KPI cards + smart lesson suggestions; **Thống kê** owns the sole 30-day heatmap, clickable Leech words, Study Settings (`Mục tiêu ngày`, `Romaji`, Android `Nhắc ôn hàng ngày`), `.kotojp` Backup & Restore, and Ed25519 Updater.
  - Added full **4-mode Quiz parity** (`Chọn nghĩa`, `Chọn cách đọc`, `Nghe hiểu` with auto-play TTS, `Điền vào câu`) + lesson filter on both PC and Android, plus keyboard shortcuts (`1–4`, `Enter`/`Space`) on PC and `↑`/`↓` navigation in Spotlight (`Ctrl+K`).
  - Added free-practice fallback (`get_lesson_practice_cards`) so **Ôn lại bài** always opens cards even when `due == 0`.
  - Restored streamlined **`.kotojp` Backup & Restore** (native `rfd` dialogs on Windows, SAF on Android) with favorite-safe transaction merge.
- **Single Source of Truth Dataset:** Consolidated `vocab_data.json` (807 words, 22 lessons) into `data/vocab_data.json`, shared by both Rust embedding and Android Gradle `assets.srcDirs`.

### Fixed
- **Critical Android Bugs & Dark Mode WCAG:**
  - Fixed Flashcard session hijacking and every-2nd-card skipping after rating/favorite taps; fixed Dictionary filter wiping & stale bottom-sheet state; added 150ms debounced/cancellable search.
  - Fixed Dark Mode primary button contrast (**2.98:1 → 6.29:1 AA+**) and dynamic light/dark system bar icons.
  - Fixed `KotoJpCore` native handle leaks, swallowed `CancellationException`, missing `POST_NOTIFICATIONS` permission check, widget refresh after reviews, narrow-screen 2×2 FSRS buttons, `Quiz` initial `0/0` flash, and `UpdateVerifier`/`ApkInstaller` `versionCode` alignment.
- **Core Engine (`kotojp-core`) Hardening:**
  - Fixed FSRS v5 `Review` branch to use pre-update `D`, fractional `elapsed_days`, `saturating_add` overflow guards, realistic `>= 14` day auto-mastered threshold, and rounded month interval formatting.
  - Fixed **35-day streak truncation** (now unlimited accurate calendar streak via grouped SQL), **Quiz 700-word cutoff** (now all 807 words with deduplicated options and non-leaking `fill_blank`), `toggle_mastered` SRS fields, Katakana↔Hiragana & NFD diacritic/macron search, escaped `%`/`_` wildcards, `0.0%` retention when no logs exist, and `PRAGMA busy_timeout = 5000`.
- **Windows Desktop (`apppc-rs`) Security & Reliability:**
  - Eliminated PowerShell TTS string-interpolation injection by passing text/rate via environment variables; fixed shutdown/zombie child race.
  - Fixed elevated UAC updater path quoting on paths with spaces (`C:\Program Files\...`), UAC cancel handling, non-elevated relaunch, `--self-test` pipe deadlock (`Stdio::null()` + `wait()`), in-flight lock, filename traversal check, `api.github.com/repos/` allowlist, disk checks on target drive, WAL/SHM legacy DB migration, and native Win32 error dialog on startup failure.
- **CI/CD & Scripts:**
  - Fixed `sign-windows.ps1` ignoring `signtool verify` exit code, `generate-android-keystore.sh` SIGPIPE, `release.yml` concurrency + `updater-metadata` worktree + `env:` passing, and updated `package-windows-zip.py` / `bump-version.py` for v3.0.0.

### Removed
- Permanently removed dead modules, scripts, icons, dependencies, and duplicate datasets from pre-v2.8 features (`kanji.rs`, `confusables.rs`, `sync.rs`, `kotojp-core/data/`, `appandroid-kt/app/src/main/assets/`, 6 unused PC tray/Tauri icons, 9 unused SVGs/drawables, `extract_soumatome.py`, `build_kanji_dataset.py`, `open-lan-sync-firewall.ps1`, `navigation-compose`, `glance-material3`, and ~1,000+ lines of dead UI state/components).

---

## [2.8.0] - 2026-12-23

### Added
- **206 New N3 Vocabulary Words (`601 → 807` words, `22` lessons):**
  - Added vocabulary extracted from textbook photos across **Bài 31** (38), **Bài 33** (30), **Bài 34** (21), **Bài 35** (25), **Bài 36** (7, right page), **Bài 37** (3, right page), **Bài 39** (38), and **Bài 40** (44) in both `vocab_data.json` and Android `assets/vocab_data.json`.
  - Auto-upgrades existing SQLite databases to dataset version `2026-12-23-v2.8.0` on startup (`INSERT OR IGNORE`) while preserving all user FSRS review progress.

### Changed
- **Streamlined PC Desktop (`kotojp-ui`) & Android (`appandroid-kt`) UI:**
  - Removed non-core/cluttered features (offline AI assistant, Kanji N3 tab/writing/handwriting, confusable pairs, pitch accent/12-form conjugation bloat, typing mode, LAN Wi-Fi sync, and manual backup/restore).
  - Retained **100% of the Ed25519 GitHub Auto-Updater** (`HoangPhuc-P/kotojp-releases`) along with core learning flows: Vocab Dictionary, 22 Lessons, Flashcard SRS (shuffle, Furigana/Kanji/Meaning/Hán Việt toggles, VN-JP/JP-VN direction), Quiz, and Stats/Leech Words.

### Fixed
- **Backward-Compatible Android Auto-Update Manifest (`.github/workflows/release.yml`):**
  - Restored `manifest.json` and `manifest.json.sig` in GitHub Release Assets alongside the `updater-metadata` branch so older Android builds (`v2.4.0`–`v2.6.0`) no longer fail with *"thiếu manifest.json hoặc chữ ký số manifest.json.sig"* when checking for updates.

---

## [2.7.0] - 2026-12-16

### Fixed
- **GPUI Scrollbars & Responsive Multi-Viewport PC Layout (`kotojp-ui`):**
  - Enabled always-visible high-contrast scrollbars (`ScrollbarMode::Always` with crisp track/thumb contrast in Light & Dark modes) across `Theme::update`, and fixed `.overflow_y_scrollbar().id(...)` wiring + bounded `.flex_1().min_h(0).overflow_hidden()` containers so each tab and pane scrolls independently without pushing siblings off-screen.
  - Added vertical scrollbar to **Hỏi nhanh ngữ pháp** (`dict-assistant-scroll`) and **Gợi ý vẽ tay** (`hw-candidates-scroll`), and added padding clearance so scrollbars never overlap text or buttons.
  - Made every screen & modal responsive (`Home` 1/2/4-col KPI & 1/2/3-col lessons, `Dictionary` fluid split + truncated lesson selector + collapsible confusable comparison cards, `Practice` flexible Flashcard height & 2×2 FSRS buttons + single-column Quiz/Writing on narrow windows, `Courses` dynamic 1..3-col lessons & 3..8-col Kanji tiles, `Stats` 2-col -> 1-col collapse, flexible modals), verified at `1280×800`, `960×680`, and `780×580` in `flow_17` & `flow_18`.

### Changed
- **Zero Background Tasks / Clean Exit (`apppc-rs`):**
  - Completely removed System Tray (`tray-icon`, `muda`) and OS-wide global hotkey (`global-hotkey`) along with `Box::leak` and 60ms background polling loops.
  - Configured `QuitMode::LastWindowClosed` + `cx.on_app_quit(...)` cleanup and converted the Tokio runtime, TTS worker, and UI wakeup signal (`async-channel`) to lazy / event-driven execution (`0%` idle CPU, zero lingering background processes on exit). In-app `Ctrl+K` / `Ctrl+Shift+J` Spotlight shortcuts remain active.
- **Clean Portable Windows ZIP & Slim 2-Asset Releases (`scripts/package-windows-zip.py`, `.github/workflows/release.yml`, Auto-Updater):**
  - Packaged Windows desktop releases as **`KotoJP-windows-x64.zip`** extracting into a tidy `KotoJP/` folder (`KotoJP.exe`, `HuongDanSuDung.txt`, `open-lan-sync-firewall.ps1`, `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`).
  - Slimmed public GitHub Release Assets down to **ONLY 2 clear downloads** (`KotoJP-windows-x64.zip` and `KotoJP-android.apk`); kept `KotoJP-android.aab` strictly as a CI Play Store build artifact and published signed `manifest.json` + `.sig` metadata on a dedicated `updater-metadata` branch (`raw.githubusercontent.com/<repo>/updater-metadata/`).
  - Upgraded both PC (`updater.rs` with pure-Rust `zip`, Zip-Slip/zip-bomb protection, PE + `--self-test` verification, and atomic `.bak` rollback) and Android (`UpdateVerifier.kt` + `GithubAppUpdater.kt`) to verify Ed25519 manifests from `updater-metadata` (with Release asset fallback).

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
