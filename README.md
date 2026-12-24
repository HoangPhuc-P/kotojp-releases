<div align="center">

# KotoJP

**Offline-First JLPT N3 Vocabulary Studio — Shared Rust Core (FSRS v5) · GPUI 0.3 Desktop · Jetpack Compose Android**

[![CI](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/HoangPhuc-P/kotojp-releases?color=4F46E5)](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-4F46E5.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%20%2B%20SQLite%20FTS5-orange.svg)](kotojp-core/Cargo.toml)
[![Desktop](https://img.shields.io/badge/Desktop-GPUI%200.3%20%2B%20Direct3D%2011-4338CA.svg)](apppc-rs/Cargo.toml)
[![Android](https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84.svg)](appandroid-kt/app/build.gradle.kts)

*Zero cloud telemetry · Zero ads · Zen-Clean 5-tab UX · WCAG AA+/AAA Light & Dark · Ed25519 Signed Auto-Updates*

</div>

---

## Highlights (v3.0.0 Final)

**KotoJP** is a minimal, distraction-free, 100% offline Japanese vocabulary app built around one shared Rust engine (`kotojp-core`) and unified **Zen-Clean** interfaces on Windows PC and Android:

- **807 Curated JLPT N3 Words Across 22 Lessons:** Single canonical dataset (`data/vocab_data.json`) shared by both PC and Android with instant relevance-ranked search across Kanji, Hiragana/Katakana, Romaji (incl. macron folding), Han-Viet, accent-stripped Vietnamese (NFC & NFD), and examples.
- **Smart Spaced Repetition (FSRS v5):** Full 19-weight FSRS v5 scheduling (`New`, `Learning`, `Review`, `Relearning`), pre-flip answer hiding, real response-time tracking, 4-level Vietnamese grading (`Quên rồi` / `Hơi khó` / `Nhớ tốt` / `Quá dễ`), interval previews, accurate unlimited streak, 30-day activity heatmap, and leech practice (`lapses ≥ 3`).
- **4-Mode Quiz & Audio:** `Chọn nghĩa`, `Chọn cách đọc`, `Nghe hiểu` (auto-play TTS), and `Điền vào câu` (smart stem blanking, zero answer leaks), filterable per lesson with zero duplicate distractors.
- **Portable `.kotojp` Backup & Restore:** Export and merge progress safely across PC and Android (`is_favorite` merges independently from FSRS review state inside a SQLite transaction).
- **1-Click Signed Auto-Update (PC & Android):** Opt-in updater verifies **Ed25519** signed `manifest.json`, validates exact **SHA-256** checksums, enforces strict **anti-downgrade**, runs preflight checks (`--self-test` + `.bak` rollback on Windows; signing-certificate pinning on Android), and updates cleanly.

---

## Five Zen-Clean Screens (1:1 PC & Android)

| Tab | Focus |
| :--- | :--- |
| **1. Hôm nay** | Single Hero card with daily goal progress & 1 primary CTA, 3 clean KPI cards (`Chuỗi học`, `Đã thuộc`, `Độ ghi nhớ`), optional Leech nudge, and 3 smart suggested lessons |
| **2. Tra cứu** | Full 807-word searchable list with lesson/status filters, result count & reset, Romaji toggle, aligned Furigana, 1.0x / 0.7x TTS, Favorites, Mastered, and in-app `Ctrl+K` Spotlight (PC) |
| **3. Luyện tập** | **Thẻ ghi nhớ** (hide ratings until flip, Shuffle, lesson filter, real timing, session summary) & **Trắc nghiệm** (4 modes including Listening auto-play, keyboard `1–4` / `Enter` on PC) |
| **4. Khóa học** | 22 lesson cards with progress bars, `%` mastered, direct word browsing, and honest `Ôn thẻ (X)` / `Ôn lại bài` actions |
| **5. Thống kê** | Sole 30-day activity heatmap, clickable Leech words, Study Settings (`Mục tiêu ngày`, `Romaji`, Android `Nhắc ôn hàng ngày`), `.kotojp` Backup & Restore, and 1-click Ed25519 Updater |

---

## Architecture

```text
+-------------------------------------------------------------------+
|               shared-design/ & data/vocab_data.json               |
|  WCAG AA+/AAA tokens.json · SVG icons · 807-word single source    |
+---------------------------------+---------------------------------+
                                  |
         +------------------------+------------------------+
         v                                                 v
+------------------------+                       +------------------------+
|   apppc-rs/ (PC)       |                       | appandroid-kt/ (Phone) |
|   GPUI 0.3 + Direct3D11|                       | Kotlin + Compose M3    |
|   kotojp-ui (Rust)     |                       | Glance Widget + Worker |
|   Windows SAPI TTS     |                       | Android TTS + SAF      |
+-----------+------------+                       +-----------+------------+
            | Direct Rust crate                              | UniFFI + JNA (.so)
            +------------------------+-----------------------+
                                     v
                        +-------------------------+
                        |     kotojp-core/        |
                        |  SQLite FTS5 · FSRS v5  |
                        |  Furigana · Quiz        |
                        |  .kotojp Backup Merge   |
                        +-------------------------+
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for module details.

---

## Repository Structure

| Path | Description |
| :--- | :--- |
| `data/vocab_data.json` | Canonical 807-word, 22-lesson N3 vocabulary dataset (shared by PC & Android) |
| `kotojp-core/` | Shared Rust library (`db`, `fsrs`, `japanese`, `models`, `error`, `uniffi-bindgen`) |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) Zen-Clean desktop UI & headless `#[gpui::test]` E2E flows |
| `apppc-rs/` | Native Windows Desktop host (`KotoJP.exe`, Direct3D 11, safe env-var SAPI TTS, Ed25519 updater) |
| `appandroid-kt/` | Native Android app (`vn.kotojp.app`, Jetpack Compose M3, Glance Widget, WorkManager, UniFFI `.so`) |
| `shared-design/` | Design tokens (`tokens.json`), `app-icon.svg`, SVG icons, and `generate_icons.py` |
| `scripts/` | Version sync, Windows ZIP packager, Ed25519 manifest signer, and keystore/signing helpers |
| `docs/` | Technical architecture, signing guide, and Vietnamese user guide |
| `release.config.json` | Single source of truth for GitHub repo, version, Android `versionCode`, and Ed25519 public key |

---

## Getting Started

### Prerequisites

- **Rust toolchain** (`rustup`, `cargo`, `rustc`)
- **JDK 21** + **Android SDK** (`compileSdk 35`) + `cargo-ndk` (for Android builds)
- **Python 3.10+** + `Pillow` / `cryptography` (optional, for icon/release scripts)

### 1. Rust Checks & Tests

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### 2. Build & Self-Test Windows Desktop (`apppc-rs`)

```powershell
cargo build -p kotojp-desktop --release
$out = "$env:TEMP\kotojp-selftest.txt"
$p = Start-Process .\target\release\kotojp-desktop.exe -ArgumentList "--self-test","--self-test-out",$out -Wait -PassThru
Get-Content $out; Remove-Item $out
```

### 3. Build Android App (`appandroid-kt`)

```powershell
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt
.\gradlew.bat testDebugUnitTest lintDebug assembleDebug
```

See [docs/SIGNING.md](docs/SIGNING.md) for signed release builds.

---

## Documentation

- [Architecture Overview](docs/ARCHITECTURE.md)
- [App Signing & Release Guide](docs/SIGNING.md)
- [Hướng Dẫn Sử Dụng (Tiếng Việt)](docs/USER_GUIDE_VI.md)
- [Contributing Guidelines](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

---

## License & Attributions

Source code is licensed under the [MIT License](LICENSE). Bundled fonts (**Be Vietnam Pro**, **Noto Sans JP**), FSRS v5 algorithm formulas, icon geometry, and libraries are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
