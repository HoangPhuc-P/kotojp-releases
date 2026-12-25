<div align="center">

<img src="shared-design/app-icon.svg" width="88" height="88" alt="KotoJP Logo" />

# KotoJP

**Offline-First JLPT N3 Vocabulary Studio — Shared Rust Core · GPUI 0.3 Desktop · Jetpack Compose Android**

[![CI](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/HoangPhuc-P/kotojp-releases?label=release&color=4F46E5)](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/HoangPhuc-P/kotojp-releases/total?color=059669)](https://github.com/HoangPhuc-P/kotojp-releases/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-4F46E5.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%20%2B%20SQLite%20FTS5-orange.svg)](kotojp-core/Cargo.toml)
[![Desktop](https://img.shields.io/badge/Desktop-GPUI%200.3%20%2B%20Direct3D%2011-4338CA.svg)](apppc-rs/Cargo.toml)
[![Android](https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84.svg)](appandroid-kt/app/build.gradle.kts)

<br />

[![Download for Windows](https://img.shields.io/badge/Download_Windows_x64-ZIP_Portable-4F46E5?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest/download/KotoJP-windows-x64.zip)
&nbsp;&nbsp;
[![Download for Android](https://img.shields.io/badge/Download_Android-APK_Signed-059669?style=for-the-badge&logo=android&logoColor=white)](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest/download/KotoJP-android.apk)

*100% offline · Zero ads · Zero telemetry · Zen-Clean 5-tab UX · WCAG 2.1 AA+/AAA Light & Dark*

</div>

---

## Download Latest Release

Always points to the newest published release — no account or manual navigation required:

| Platform | Direct Download | Requirements | Quick Install |
| :--- | :--- | :--- | :--- |
| **Windows PC (64-bit)** | [**`KotoJP-windows-x64.zip`**](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest/download/KotoJP-windows-x64.zip) | Windows 10 / 11 (x64) | Extract the `KotoJP` folder and run **`KotoJP.exe`** (Portable — keeps data in `kotojp_data/`). |
| **Android** | [**`KotoJP-android.apk`**](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest/download/KotoJP-android.apk) | Android 8.0+ (`arm64-v8a` / `x86_64`) | Download on your phone, allow installation from browser/files if prompted, and install. |

> **More:** [Latest Release Notes](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest) · [All Releases](https://github.com/HoangPhuc-P/kotojp-releases/releases) · [Changelog](CHANGELOG.md) · [Hướng dẫn sử dụng (Tiếng Việt)](docs/USER_GUIDE_VI.md)

<details>
<summary><b>Verify Downloads & Auto-Update Security</b></summary>

Every tagged release is built in GitHub Actions and publishes Ed25519-signed `manifest.json` and `manifest.json.sig` alongside the binaries (and on the `updater-metadata` branch). Both PC and Android in-app updaters automatically verify the Ed25519 signature, exact SHA-256 digest, version anti-downgrade rules, and preflight checks (`--self-test` + `.bak` rollback on Windows; signing-certificate pinning on Android) before applying updates.

</details>

---

## Highlights (v3.1.0)

**KotoJP** is a minimal, distraction-free Japanese vocabulary app built around one shared Rust engine (`kotojp-core`) and unified **Zen-Clean** native interfaces on Windows PC and Android:

- **807 Pure JLPT N3 Words Across 20 Sequential Lessons (`Bài 1 → Bài 20`):** Single canonical dataset (`data/vocab_data.json`) shared by both PC and Android with 100% Japanese/Romaji/Vietnamese examples and memory tips, zero duplicate entries, and instant relevance-ranked search across Kanji, Hiragana/Katakana, Romaji (with macron folding), Han-Viet, accent-stripped Vietnamese (NFC & NFD), and example sentences.
- **Smart Spaced Repetition + Undo:** Full 19-weight FSRS v5 scheduling under the hood (`New`, `Learning`, `Review`, `Relearning`), pre-flip answer hiding, **Hoàn tác (Undo)** for accidental ratings, accurate unlimited calendar streak (O(N) pure-Rust calculation), 30-day activity heatmap, and leech practice (`lapses ≥ 3`).
- **4-Mode Quiz Linked to Progress:** `Chọn nghĩa`, `Chọn cách đọc`, `Nghe hiểu` (auto-play audio), and `Điền vào câu` (smart stem blanking, zero answer leaks). Every quiz answer directly updates your daily goal, streak, heatmap, and review schedule.
- **Instant Offline Audio:** Windows uses a warm persistent Japanese SAPI worker (base64 UTF-8 over stdin, zero shell injection risk, `<20ms` repeat latency) and displays a friendly dismissible notice when no Japanese voice pack is installed instead of misreading with an English voice. Android uses native `TextToSpeech` (`Locale.JAPANESE`).
- **Unified Brand & Icon System:** All **26** UI vector icons plus Windows `icon.ico` and Android launcher mipmaps are generated from a single script (`shared-design/generate_icons.py`). Transparent `app-mark.svg` and native Win32 `WM_SETICON` keep the Torii + Sakura Coral emblem crisp across Windows titlebar/taskbar, Android top bar, Glance Widget, and notifications.
- **Consumer-Friendly Vietnamese UI:** Plain learner-oriented copy on every screen (no internal technical jargon), PC keyboard shortcuts tucked into hover tooltips, and a single unified Romaji visibility toggle in **Thống kê → Cài đặt học tập**.
- **Portable Cross-Device Backup & Restore:** Export and safely merge study progress between PC and Android inside a SQLite transaction, including per-card `favorite_updated_at` timestamps so both favorites and unfavorites stay in sync.
- **1-Click Signed Auto-Update:** Built-in updater downloads, verifies, and installs new releases on both Windows and Android while preserving all study data.

---

## Five Zen-Clean Screens (1:1 PC & Android)

| Tab | Focus |
| :--- | :--- |
| **1. Hôm nay** | Single Hero card with daily goal progress & 1 primary CTA, 3 clean KPI cards (`Chuỗi học`, `Đã thuộc`, `Độ ghi nhớ`), optional Leech nudge, and 3 smart suggested lessons |
| **2. Tra cứu** | Full 807-word searchable list with lesson/status filters, result count & reset, aligned Furigana, `Nghe` / `Nghe chậm` audio, Favorites, Mastered, and in-app Spotlight (`Ctrl+K` on PC) |
| **3. Luyện tập** | **Thẻ ghi nhớ** (hide ratings until flip, **Hoàn tác**, Shuffle, lesson filter, session summary) & **Trắc nghiệm** (4 modes linked to daily goal & streak, hover shortcut tooltips on PC) |
| **4. Khóa học** | 20 sequential pure-N3 lesson cards (`Bài 1 → Bài 20`) with progress bars, `%` mastered, direct word browsing, and `Ôn thẻ (X)` / `Ôn lại bài` actions |
| **5. Thống kê** | Sole 30-day activity heatmap, clickable Leech words, Study Settings (`Mục tiêu ngày`, `Romaji`, Android `Nhắc ôn hàng ngày`), Backup & Restore, and 1-click Auto-Update |

---

## Architecture

```text
+-------------------------------------------------------------------+
|               shared-design/ & data/vocab_data.json               |
|    WCAG AA+/AAA tokens.json · 26 icons · 807-word single source   |
+---------------------------------+---------------------------------+
                                  |
         +------------------------+------------------------+
         v                                                 v
+------------------------+                       +------------------------+
|   apppc-rs/ (PC)       |                       | appandroid-kt/ (Phone) |
|   GPUI 0.3 + Direct3D11|                       | Kotlin + Compose M3    |
|   kotojp-ui (Rust)     |                       | Glance Widget + Worker |
|   Warm SAPI TTS Worker |                       | Android TTS + SAF      |
+-----------+------------+                       +-----------+------------+
            | Direct Rust crate                              | UniFFI + JNA (.so)
            +------------------------+-----------------------+
                                     v
                        +-------------------------+
                        |     kotojp-core/        |
                        |  SQLite FTS5 · FSRS v5  |
                        |  Undo · Quiz · Furigana |
                        |  Safe Backup Merge      |
                        +-------------------------+
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed module documentation.

---

## Repository Structure

| Path | Description |
| :--- | :--- |
| `data/vocab_data.json` | Canonical 807-word, 20-lesson pure JLPT N3 dataset (shared by PC & Android, 100% examples & notes) |
| `kotojp-core/` | Shared Rust library (`db`, `fsrs`, `japanese`, `models`, `error`, `uniffi-bindgen`) |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) Zen-Clean desktop UI & headless `#[gpui::test]` E2E flows |
| `apppc-rs/` | Native Windows Desktop host (`KotoJP.exe`, Direct3D 11, Win32 `WM_SETICON`, warm SAPI TTS, signed updater) |
| `appandroid-kt/` | Native Android app (`vn.kotojp.app`, Jetpack Compose M3, Glance Widget, WorkManager, UniFFI `.so`) |
| `shared-design/` | Design tokens (`tokens.json`), `app-icon.svg`, 26 SVG icons, and `generate_icons.py` |
| `scripts/` | Version sync, Windows ZIP packager, Ed25519 manifest signer, and keystore/signing helpers |
| `docs/` | Technical architecture, signing guide, and Vietnamese user guide |
| `release.config.json` | Single source of truth for GitHub repo, version, Android `versionCode`, and Ed25519 public key |

---

## Building from Source

### Prerequisites

- **Rust toolchain** (`rustup`, `cargo`, `rustc`)
- **JDK 21** + **Android SDK** (`compileSdk 35`) + `cargo-ndk` (for Android builds)
- **Python 3.10+** (pure-stdlib fallback built into `generate_icons.py`; `cryptography` optional for signing tests)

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

See [docs/SIGNING.md](docs/SIGNING.md) for signed release builds and CI/CD secret setup.

---

## Documentation

- [Hướng Dẫn Sử Dụng (Tiếng Việt)](docs/USER_GUIDE_VI.md)
- [Architecture Overview](docs/ARCHITECTURE.md)
- [App Signing & Release Guide](docs/SIGNING.md)
- [Contributing Guidelines](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

---

## License & Attributions

Source code is licensed under the [MIT License](LICENSE). Bundled fonts (**Be Vietnam Pro**, **Noto Sans JP**), FSRS v5 algorithm formulas, icon geometry, and libraries are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
