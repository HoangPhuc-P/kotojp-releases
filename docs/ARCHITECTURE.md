# KotoJP Technical Architecture (v4.0.0)

KotoJP follows a **shared-core, native-shell** architecture: all domain logic, persistence, Japanese search normalization, spaced repetition, quiz generation, and `.kotojp` backup merging live in a single Rust crate (`kotojp-core`), consumed natively by both Windows Desktop (`apppc-rs` + `kotojp-ui`) and Android (`appandroid-kt`).

---

## 1. Core Engine (`kotojp-core/`)

| Module | File | Responsibility |
| :--- | :--- | :--- |
| **Database & Search** | `src/db.rs`, `src/db_ext.rs` | Embedded SQLite (`WAL`, `busy_timeout = 5000`) with FTS5 + escaped `LIKE` ranking; 23,000-entry offline N5–N1 dictionary + 2,136 Jōyō Kanji; `custom_vocab` (Mine-to-SRS `lesson = 0`), `user_notes`, `search_history`, 14-day review forecast, card maturity stats; `undo_stack`; quiz-to-SRS integration; v2 backup merge with `favorite_updated_at`, `custom_vocab`, and `user_notes` |
| **Japanese NLP & Sync Crypto** | `src/romaji.rs`, `src/deinflect.rs`, `src/conjugate.rs`, `src/sync.rs` | Live Hepburn/Kunrei Romaji → Hiragana IME, recursive verb/adjective deinflection (incl. Latin input), 10-form conjugation tables, and gzip + AES-256-GCM (`AAD = "kotojp-sync-v1"`) payload encryption/decryption shared by PC and Android |
| **Spaced Repetition** | `src/fsrs.rs` | FSRS v5 19-weight scheduler (`New`, `Learning`, `Review`, `Relearning`), configurable target retention (`85% / 90% / 95%`), fractional `elapsed_days`, pre-update `D` transitions, interval previews, and `>= 14`-day mastery |
| **Japanese Text** | `src/japanese.rs` | NFC/NFD Vietnamese & macron diacritic stripping, Romaji normalization, Katakana→Hiragana folding, and okurigana/bracket-aware Furigana ruby segmentation |
| **Data Models & Errors** | `src/models.rs`, `src/error.rs` | Streamlined UniFFI records/enums and Vietnamese user-friendly `KotoJpError` |
| **UniFFI Exports** | `src/lib.rs`, `src/bin/uniffi_bindgen.rs` | Generates Kotlin bindings (`uniffi.kotojp_core`) for Android |

### Single Source of Truth Datasets
- `data/vocab_data.json` — **807 pure JLPT N3 vocabulary entries across 20 sequential lessons (`Bài 1 → Bài 20`)** with 100% Japanese/Romaji/Vietnamese examples and memory tips.
- `data/dict_core.json.gz` (1.23 MB) — **23,000 high-frequency N5–N1 entries** (807 curated N3 + 22,193 EDRDG JMdict Common) with 17,182 Kanjium pitch accents and 577 Gairaigo loanword origins.
- `data/kanji_joyo.json.gz` (91 KB) — **2,136 Jōyō Kanji** with Hán Việt, On/Kun readings, radicals, stroke counts, and JLPT tags (generated reproducibly via `scripts/build-dictionary-pack.py`).
- Embedded at compile time on PC (`include_str!`/`include_bytes!`) and bundled directly into Android APK assets via Gradle `sourceSets.main.assets.srcDirs("../../data")`.
- `VOCAB_DATASET_VERSION` and `DICT_PACK_VERSION` are exported once from `kotojp-core/src/lib.rs` (via UniFFI) so PC and Android stay in sync.

---

## 2. Shared Rust UI & Desktop Client (`kotojp-ui/` + `apppc-rs/`)

- **UI Framework:** Pure Rust **GPUI 0.3** (`gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "1.0.0"`) rendered via Direct3D 11 and DirectWrite — zero WebView2 dependency.
- **Fonts & Theme:** Embedded SIL OFL `Be Vietnam Pro` + `Noto Sans JP`, Zen-Clean high-contrast Light/Dark tokens (**WCAG 2.1 AA+/AAA**), `ScrollbarMode::Always`, responsive multi-viewport layouts, and headless `#[gpui::test]` E2E flows.
- **Desktop Host (`apppc-rs/`):**
  - Portable `KotoJP-windows-x64.zip` (`KotoJP/KotoJP.exe`, `HuongDanSuDung.txt`, `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`) storing data in `kotojp_data/kotojp.db` next to the executable (with legacy `nihongo_data/nihongo.db` + `-wal`/`-shm` migration).
  - Clean `QuitMode::LastWindowClosed` lifecycle with zero tray or idle background polling; **Quick Dictionary 2.0** 2-pane modal (`Ctrl+K`) plus zero-polling Win32 global hotkey (`Ctrl+Shift+J`, reading short clipboard text); native `rfd` dialogs for `.kotojp` backup/restore; **QR Code LAN Sync Host** (`apppc-rs/src/lan_sync.rs`, ephemeral Tokio HTTP server, 3-min timeout, AES-256-GCM + gzip 2-way merge).
  - Warm persistent Windows SAPI Japanese TTS worker passing base64 UTF-8 payloads over stdin (`<20ms` repeat latency, zero injection risk, friendly missing-voice notice when no `ja-*` voice is installed).
  - Unified full-color brand icon (`shared-design/icons/app-icon.png` rendered natively in GPUI TitleBar, matching `icon.ico` and Android `ic_brand_badge.xml` at `1.35x` optical zoom), `SetCurrentProcessExplicitAppUserModelID("vn.kotojp.desktop")`, `EnumThreadWindows` + `WM_SETICON` (`SMALL`/`BIG`/`SMALL2`) + `SetClassLongPtrW` (`GCLP_HICON`/`GCLP_HICONSM`), and 32 unified UI SVG icons generated from `shared-design/generate_icons.py`.
  - Native Win32 `MessageBoxW` error reporting on startup failures and `--self-test --self-test-out <path>` verification flag.

---

## 3. Android Client (`appandroid-kt/`)

- **UI:** Kotlin 2.x + Jetpack Compose + Material 3 (`vn.kotojp.app`), synced 1:1 with `kotojp-ui` tokens and Zen-Clean 5-tab layout.
- **State & Reliability:** Atomic `_ui.update {}` state management, debounced/cancellable search, `collectAsStateWithLifecycle()`, `rememberSaveable`, dynamic light/dark system bars, `singleTop` deep-linking from Widget & notifications, SAF `.kotojp` backup/restore, `CancellationException`-safe coroutines, and `.use {}` / `onCleared()` native handle cleanup.
- **Native Bridge:** `libkotojp_core.so` (`arm64-v8a`, `x86_64`) via UniFFI Kotlin bindings and JNA.
- **Platform Features:** Android `TextToSpeech` (`Locale.JAPANESE`), **`QuickLookupActivity`** (`ACTION_PROCESS_TEXT` "Tra KotoJP" & `ACTION_SEND`), offline **CameraX + ZXing QR Scanner** (`QrScannerSheet.kt` + `LanSyncClient.kt` with RFC1918 private-IP enforcement), full-color TopAppBar brand badge (`ic_brand_badge.xml`), Active Recall Typing Mode (`Gõ đáp án`), 14-day SRS forecast, Glance Home Widget (`KotoJpWidget.kt`), and opt-in WorkManager daily reminder (`SrsReminderWorker.kt`).

---

## 4. Signed Auto-Update Architecture (`release.config.json`)

Both PC (`apppc-rs/src/updater.rs`) and Android (`appandroid-kt/.../update/`) embed `github_repo` (`HoangPhuc-P/kotojp-releases`) and `update_public_key_ed25519` at compile time.

- **CI Signing:** `scripts/sign-release-manifest.py` creates and signs `manifest.json` + `SHA256SUMS.txt` using `UPDATE_SIGNING_PRIVATE_KEY`. CI publishes signed metadata both to the `updater-metadata` branch (`latest/`, `releases/<tag>/`) and as **4 GitHub Release assets** (`KotoJP-windows-x64.zip`, `KotoJP-android.apk`, `manifest.json`, `manifest.json.sig`) for backward compatibility.
- **Verification & Apply:** Strict HTTPS GitHub allowlist (port 443, no userInfo/traversal, `/repos/<repo>/` check), Ed25519 signature check, anti-downgrade SemVer/`versionCode` check, exact byte-size + SHA-256 verification, disk-space checks, Windows `--self-test` + safe UAC elevation + `.bak` rollback (preserving `kotojp_data/`), and Android signing-certificate pinning.
