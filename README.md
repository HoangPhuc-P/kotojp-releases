<div align="center">

<img src="shared-design/app-icon.svg" width="88" height="88" alt="KotoJP Logo" />

# KotoJP

**Offline-First JLPT N3 Studio + 23,000-Word Dictionary & 2,136 Jōyō Kanji — Shared Rust Core · GPUI 0.3 Desktop · Jetpack Compose Android**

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

## Highlights (v4.0.0)

**KotoJP** is a minimal, distraction-free Japanese vocabulary and dictionary studio built around one shared Rust engine (`kotojp-core`) and unified **Zen-Clean** native interfaces on Windows PC and Android:

- **23,000-Word Offline Dictionary + 2,136 Jōyō Kanji + 807 Curated N3 Words (`20` lessons):** Combines the canonical JLPT N3 deck (`data/vocab_data.json`, 100% examples & notes) with `data/dict_core.json.gz` (1.23 MB: JMdict Common N5–N1, 17,182 Kanjium pitch accents, 577 Gairaigo loanword origins) and `data/kanji_joyo.json.gz` (91 KB: 2,136 Jōyō Kanji with 1,900 Hán Việt readings, On/Kun, radicals, strokes, and JLPT levels).
- **Latin-Alphabet Lookup, Recursive Deinflection & 10-Form Conjugation:** Instant search by Kanji, Hiragana/Katakana, Romaji (macron-folded), accent-stripped Vietnamese (NFC/NFD), English, Hán Việt, and Gairaigo origins. Includes recursive verb/adjective deinflection (e.g. `tabenakatta` → `食べる`), visual Pitch Accent contours, Kanji breakdown with compound jump, search history, and 10-form conjugation tables with per-row TTS.
- **Quick Dictionary 2.0 (PC & Android):** 2-pane live dictionary modal on Windows (`Ctrl+K` in-app + zero-polling Win32 global hotkey `Ctrl+Shift+J` reading short clipboard text). Android supports system text selection (`ACTION_PROCESS_TEXT` **"Tra KotoJP"**), `ACTION_SEND`, and a TopAppBar Quick Search button.
- **1-Tap Offline QR Code LAN Sync (2-Way, AES-256-GCM):** PC hosts an ephemeral Tokio HTTP endpoint (`3-min` timeout, QR matrix + 6-digit PIN) and Android scans offline via CameraX + ZXing (RFC1918 private-IP allowlist + manual IP/PIN fallback). Syncs FSRS cards, review logs, favorites, settings, mined words, and personal notes in `<1s` with zero cloud or account — `.kotojp` file backup/restore remains available as a fallback.
- **Active Learning Studio & SRS Analytics:** Full 19-weight FSRS v5 scheduling (`New`, `Learning`, `Review`, `Relearning`), configurable target retention (`85% / 90% / 95%`), new cards/day cap, auto-speak on flip, **Hoàn tác (Undo)**, **Active Recall Typing Mode (`Gõ đáp án`)** with live Romaji→Hiragana IME, 4-mode Quiz linked to daily goal/streak, Mine-to-SRS (`Từ của tôi`, `lesson = 0`), QR-synced personal notes, 14-day SRS Review Forecast, Card Maturity stacked bar, and 30-day activity heatmap.
- **Unified Full-Color Brand Icon & 32 Vector Icons:** Pixel-consistent Torii + Sakura Coral emblem (`1.35x` optical zoom matching Android Adaptive Icon crop) rendered natively via `gpui::img` in PC TitleBar, bound on Windows taskbar/class icons (`SetCurrentProcessExplicitAppUserModelID`, `EnumThreadWindows`, `WM_SETICON`, `SetClassLongPtrW`), and mirrored via `ic_brand_badge.xml` on Android TopAppBar. All **32** UI icons are generated from `shared-design/generate_icons.py`.
- **Instant Offline Audio & 1-Click Signed Auto-Update:** Windows uses a warm persistent Japanese SAPI worker (`<20ms` repeat latency, base64 UTF-8 over stdin, friendly missing-voice notice); Android uses native `TextToSpeech` (`Locale.JAPANESE`). Built-in Ed25519-verified auto-updater safely installs new releases while preserving all study data.

---

## Five Zen-Clean Screens (1:1 PC & Android)

| Tab | Focus |
| :--- | :--- |
| **1. Hôm nay** | Single Hero card with daily goal progress & 1 primary CTA, 3 clean KPI cards (`Chuỗi học`, `Đã thuộc`, `Độ ghi nhớ`), optional Leech nudge, and 3 smart suggested lessons |
| **2. Tra cứu** | 23,000-word offline dictionary + 807 N3 words + 2,136 Jōyō Kanji; Latin/Romaji/VI/EN/Gairaigo search, deinflection, Pitch Accent contour, Kanji breakdown + compound jump, 10-form Conjugation, search history, `+ Thêm vào SRS`, and **Quick Dictionary 2.0** (`Ctrl+K` / `Ctrl+Shift+J` on PC, `Tra KotoJP` on Android) |
| **3. Luyện tập** | **Thẻ ghi nhớ** (hide ratings until flip, **Hoàn tác**, Shuffle, personal notes, auto-speak), **Trắc nghiệm** (4 modes linked to daily goal & streak), & **Gõ đáp án** (Active Recall Typing with live Romaji→Hiragana IME) |
| **4. Khóa học** | 20 sequential pure-N3 lessons (`Bài 1 → Bài 20`) + **Từ của tôi** (`lesson = 0` mined entries) with progress bars, `%` mastered, direct word browsing, and `Ôn thẻ (X)` / `Ôn lại bài` actions |
| **5. Thống kê** | 30-day activity heatmap, 14-day SRS Review Forecast, Card Maturity bar, clickable Leech words, Study Settings (`Mục tiêu ngày`, `Độ ghi nhớ mục tiêu`, `Thẻ mới/ngày`, `Romaji`, `Tự đọc khi lật`, Android `Nhắc ôn`), **1-Tap QR Code LAN Sync**, Backup & Restore, and 1-click Auto-Update |

---

## Architecture

```text
+------------------------------------------------------------------------+
|          shared-design/ & data/{vocab,dict_core,kanji_joyo}            |
|  WCAG AA+/AAA tokens.json · 32 icons + app-icon.png · 23k dict + 2,136 |
+-----------------------------------+------------------------------------+
                                    |
          +-------------------------+-------------------------+
          v                                                   v
+-------------------------+                         +-------------------------+
|   apppc-rs/ (PC)        |                         | appandroid-kt/ (Phone)  |
|   GPUI 0.3 + Direct3D11 |                         | Kotlin + Compose M3     |
|   kotojp-ui (Rust)      |                         | QuickLookupActivity     |
|   Ctrl+Shift+J Hotkey   |                         | CameraX + ZXing QR Sync |
|   QR LAN Sync Host      |                         | Glance Widget + Worker  |
|   Warm SAPI TTS Worker  |                         | Android TTS + SAF       |
+------------+------------+                         +------------+------------+
             | Direct Rust crate                                 | UniFFI + JNA (.so)
             +-------------------------+-------------------------+
                                       v
                         +---------------------------+
                         |       kotojp-core/        |
                         |  SQLite FTS5 · FSRS v5    |
                         |  Romaji IME · Deinflect   |
                         |  Conjugate · AES-256-GCM  |
                         |  Undo · Quiz · Forecast   |
                         +---------------------------+
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed module documentation.

---

## Repository Structure

| Path | Description |
| :--- | :--- |
| `data/vocab_data.json` | Canonical 807-word, 20-lesson pure JLPT N3 dataset (shared by PC & Android, 100% examples & notes) |
| `data/dict_core.json.gz` | 23,000-entry N5–N1 offline dictionary (1.23 MB: JMdict Common, 17,182 pitch accents, 577 Gairaigo origins) |
| `data/kanji_joyo.json.gz` | 2,136 Jōyō Kanji offline pack (91 KB: Hán Việt, On/Kun, radicals, strokes, JLPT levels) |
| `kotojp-core/` | Shared Rust library (`db`, `db_ext`, `fsrs`, `japanese`, `romaji`, `deinflect`, `conjugate`, `sync`, `models`, `error`, `uniffi-bindgen`) |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) Zen-Clean desktop UI, 2-pane Quick Dictionary, QR renderer & headless `#[gpui::test]` E2E flows |
| `apppc-rs/` | Native Windows Desktop host (`KotoJP.exe`, Direct3D 11, Win32 AppUserModelID/`WM_SETICON`, `Ctrl+Shift+J` hotkey, LAN QR sync host, warm SAPI TTS, signed updater) |
| `appandroid-kt/` | Native Android app (`vn.kotojp.app`, Jetpack Compose M3, `QuickLookupActivity`, CameraX/ZXing QR scanner, Glance Widget, WorkManager, UniFFI `.so`) |
| `shared-design/` | Design tokens (`tokens.json`), `app-icon.svg`, `icons/app-icon.png`, 32 SVG UI icons, and `generate_icons.py` |
| `scripts/` | Dictionary pack builder (`build-dictionary-pack.py`), version sync, Windows ZIP packager, Ed25519 manifest signer, and signing helpers |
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
