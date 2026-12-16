# KotoJP Technical Architecture

KotoJP follows a **shared-core, native-shell** architecture: all domain logic, persistence, Japanese linguistic processing, spaced repetition, and network synchronization live in a single Rust crate (`kotojp-core`), consumed natively by both Windows Desktop (`apppc-rs` + `kotojp-ui`) and Android (`appandroid-kt`).

---

## 1. Core Engine (`kotojp-core/`)

| Module | File | Responsibility |
| :--- | :--- | :--- |
| **Database & Search** | `src/db.rs` | Embedded SQLite with FTS5 full-text indexing across Kanji, Hiragana, Romaji, Han-Viet, and accent-normalized Vietnamese meanings |
| **Spaced Repetition** | `src/fsrs.rs` | FSRS v5 19-weight scheduler (`New`, `Learning`, `Review`, `Relearning`), retrievability `R(t, S)`, interval preview, and leech tracking |
| **Japanese NLP & IME** | `src/japanese.rs` | Romaji-to-Kana IME (`hiragana`/`katakana`), Furigana ruby segmentation, Pitch Accent mora contours, 12-form verb/adjective conjugation |
| **Kanji & Handwriting** | `src/kanji.rs` | KanjiVG SVG path parser, stroke-by-stroke accuracy scorer, and multi-stroke handwriting candidate ranking |
| **Confusables & Assistant** | `src/confusables.rs` | Offline rule-based & pair-indexed comparison engine for commonly confused JLPT N5–N3 words |
| **LAN Sync** | `src/sync.rs` | Zero-dependency HTTP/1.1 sync server & client exchanging JSON delta payloads (`Last-Write-Wins` per card + review log merge) |
| **Data Models & Errors** | `src/models.rs`, `src/error.rs` | UniFFI-compatible records/enums and `thiserror` error types (`KotoJpError`) |
| **UniFFI Exports** | `src/lib.rs`, `src/bin/uniffi_bindgen.rs` | Proc-macro UniFFI bindings generating Kotlin interfaces (`uniffi.kotojp_core`) |

### Embedded Data
- `vocab_data.json` — 601 curated vocabulary items (Lessons 1 and 18–30).
- `kotojp-core/data/kanji_n3_soumatome.json` — 741 Kanji entries (including 336 N3 Kanji) enriched with KanjiVG SVG stroke paths.

---

## 2. Shared Rust UI & Desktop Client (`kotojp-ui/` + `apppc-rs/`)

- **UI Framework:** Pure Rust **GPUI 0.3** (`gpui = "0.3.0"`, `gpui_platform = "0.3.0"`, `gpui-component = "1.0.0"`) rendered via native Windows Direct3D 11 shaders and DirectWrite text shaping, zero WebView2 dependency.
- **Fonts & Typography:** Embedded SIL OFL `Be Vietnam Pro` + `Noto Sans JP` loaded via `cx.text_system().add_fonts(...)` so mixed Vietnamese/Japanese text and Furigana align accurately at any DPI.
- **Icons, Canvas & Accessibility:** Embedded 24x24 SVG icons served via `KotoAssets` (`gpui::AssetSource`), GPU-accelerated `gpui::canvas` + `PathBuilder` for Pitch Accent contours and 60fps KanjiVG stroke playback/drawing, high-contrast Light/Dark themes meeting **WCAG 2.1 AA+/AAA**, `ScrollbarMode::Always`, responsive multi-viewport layouts, and 18 headless `#[gpui::test]` full-flow UX/UI tests.
- **Desktop Integrations (`apppc-rs/`):**
  - Portable `KotoJP-windows-x64.zip` package (`KotoJP/` folder containing `KotoJP.exe`, `HuongDanSuDung.txt`, `open-lan-sync-firewall.ps1`, licenses) storing data in `kotojp_data/kotojp.db` next to the executable (with silent one-time migration from legacy `nihongo_data/nihongo.db`, plus LocalAppData and temp fallbacks).
  - Clean `QuitMode::LastWindowClosed` lifecycle with zero system tray or idle background polling (`async-channel` event-driven wakeup, lazy Tokio runtime & TTS worker, `cx.on_app_quit` cleanup), plus in-app Spotlight shortcuts (`Ctrl+K` / `Ctrl+Shift+J`) and native file dialogs (`rfd`).
  - Offline Japanese speech synthesis via Windows `System.Speech.Synthesis` (SAPI).
  - Built-in `--self-test` verification flag (`kotojp-desktop.exe --self-test`).

---

## 3. Android Client (`appandroid-kt/`)

- **UI:** Kotlin + Jetpack Compose + Material 3 (`vn.kotojp.app`, synced 1:1 with `kotojp-ui` navigation, copy, and tokens).
- **Native Bridge:** `libkotojp_core.so` (`arm64-v8a`, `x86_64`) accessed via generated UniFFI Kotlin bindings (`uniffi/kotojp_core/kotojp_core.kt`) and JNA.
- **Platform Features:**
  - Android `TextToSpeech` (`Locale.JAPANESE`, `0.7x` / `0.95x` rates).
  - Glance Home Screen Widget (`KotoJpWidget.kt`) showing due cards & streak.
  - WorkManager periodic reminder worker (`SrsReminderWorker.kt`).

---

## 4. Design System (`shared-design/`)

- `tokens.json` — WCAG 2.1 AA+/AAA High-Contrast Light/Dark palettes (`schemaVersion: 2`), typography scale, spacing, and semantic colors enforced by automated contrast unit tests on both Rust (`kotojp-ui`) and Android (`KotoJpUnitTest`).
- `generate_icons.py` — Generates 24x24 UI SVGs, Windows `icon.ico` + tray icons (`apppc-rs/icons/`), and Android Adaptive Icons (`mipmap-anydpi-v26`, `mipmap-*`, `drawable/ic_ui_*.xml`).

---

## 5. Signed Auto-Update Architecture (`release.config.json`)

Both desktop (`apppc-rs/src/updater.rs`) and Android (`appandroid-kt/.../update/`) embed the target GitHub repository (`HoangPhuc-P/kotojp-releases`) and Ed25519 public key at build time.

- **Manifest Signing (CI):** `scripts/sign-release-manifest.py` creates `manifest.json` + `SHA256SUMS.txt` and signs their raw bytes with `UPDATE_SIGNING_PRIVATE_KEY` (`manifest.json.sig`, `SHA256SUMS.txt.sig`). To keep public GitHub Releases clean with only **`KotoJP-windows-x64.zip`** and **`KotoJP-android.apk`**, CI publishes signed `manifest.json` + `.sig` to the dedicated **`updater-metadata`** branch (`latest/` and `releases/<tag>/`).
- **1-Click Check:** User clicks **Kiểm tra cập nhật** in Tab 5; the client queries `api.github.com` (with `If-None-Match` ETag caching), downloads `manifest.json` and `manifest.json.sig` from allowlisted HTTPS GitHub hosts (`raw.githubusercontent.com/<repo>/updater-metadata/`, falling back to release assets), and verifies the Ed25519 signature before trusting any field.
- **Pre-Install Verification & Atomic Apply:**
   - **Common:** Anti-downgrade SemVer/`versionCode` check, free disk space check (`>= 2.5x` asset size), streaming download with exact size + SHA-256 verification.
   - **Windows PC:** Extracts `KotoJP-windows-x64.zip` safely (Zip-Slip & size-limit checks), validates PE header, runs `KotoJP.exe --self-test`, stops LAN sync cleanly, and swaps `KotoJP.exe` + companion docs via a hidden PowerShell helper with `.bak` automatic rollback (preserving `kotojp_data/`) and auto-restart.
   - **Android:** Validates `PackageArchiveInfo` (`packageName`, `versionCode`, `minSdk`, ABI support, and SHA-256 signing-certificate match against the currently installed app) before launching `ACTION_VIEW` via `FileProvider`.
