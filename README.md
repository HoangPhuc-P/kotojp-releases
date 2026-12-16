<div align="center">

# KotoJP

**Offline-First Japanese Learning Studio — Shared Rust Core + Pure Rust GPUI 0.3 Desktop + Kotlin Jetpack Compose Android (WCAG High-Contrast)**

[![CI](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/HoangPhuc-P/kotojp-releases?color=4F46E5)](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-4F46E5.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%20%2B%20SQLite%20FTS5-orange.svg)](kotojp-core/Cargo.toml)
[![Desktop](https://img.shields.io/badge/Desktop-GPUI%200.3%20%2B%20Direct3D%2011-4338CA.svg)](apppc-rs/Cargo.toml)
[![Android](https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84.svg)](appandroid-kt/app/build.gradle.kts)

*Zero cloud telemetry · Zero ads · FSRS v5 Spaced Repetition · Two-way LAN Wi-Fi Sync · 1-Click Signed GitHub Updates*

</div>

---

## Overview

**KotoJP** (powered by `kotojp-core` and `kotojp-ui`) is a cross-platform, 100% offline Japanese study suite built around a single shared Rust engine:

- **Instant Dictionary & Search:** Search 601 curated N3 vocabulary entries (14 lessons) by Kanji, Hiragana/Katakana, Romaji, Han-Viet, or accent-stripped Vietnamese meaning in `< 2 ms`.
- **Smart Spaced Repetition (FSRS v5):** Full Free Spaced Repetition Scheduler v5 state tracking (`New`, `Learning`, `Review`, `Relearning`), beginner-friendly 4-level grading (`Quên rồi` / `Hơi khó` / `Nhớ tốt` / `Quá dễ`), interval previews, daily goal presets, streak heatmap, and leech practice.
- **Japanese NLP Engine:** Centered Furigana ruby rendering, Pitch Accent contour charts with beginner notes, 12-form verb/adjective conjugation, and a live Romaji-to-Kana IME.
- **Kanji Hub & Handwriting Recognition:** 741 Kanji entries (including 336 JLPT N3 Kanji) with KanjiVG stroke-order paths, animated stroke playback, stroke-by-stroke tracing practice, and multi-stroke handwriting recognition.
- **Confusable Word Pairs & Quick Helper:** Instant offline comparison of 26+ commonly confused JLPT N5–N3 pairs without any LLM or external API.
- **Two-Way LAN Wi-Fi Sync:** Built-in zero-dependency HTTP/1.1 delta sync server/client (`Last-Write-Wins` by card timestamp + review log merge) to synchronize progress directly between PC and Android on local Wi-Fi, plus `.kotojp` JSON backup export/import and legacy `user_progress.json` migration.
- **1-Click Signed Auto-Update (PC & Android):** Built-in opt-in updater in **Tab 5 (Thống kê)** checks `HoangPhuc-P/kotojp-releases` with zero user input, verifies an **Ed25519** signed `manifest.json`, validates **SHA-256** checksums, enforces **anti-downgrade**, runs preflight checks (`--self-test` + `.bak` rollback on Windows; signing-certificate pinning on Android), and updates cleanly.

---

## Architecture

```text
+-------------------------------------------------------------------+
|                         shared-design/                            |
|   tokens.json (Aizome Indigo & Sakura Coral) + SVG icon pipeline  |
+---------------------------------+---------------------------------+
                                  |
         +------------------------+------------------------+
         v                                                 v
+------------------------+                       +------------------------+
|   apppc-rs/ (PC)       |                       | appandroid-kt/ (Phone) |
|   GPUI 0.3 + Direct3D11|                       | Kotlin + Compose M3    |
|   kotojp-ui (Rust)     |                       | Synced 1:1 with PC UI  |
|   Windows SAPI TTS     |                       | Android TTS + Glance   |
|   In-app Ctrl+K Search |                       | WorkManager Reminders  |
+-----------+------------+                       +-----------+------------+
            | Direct Rust crate                              | UniFFI + JNA (.so)
            +------------------------+-----------------------+
                                     v
                        +-------------------------+
                        |     kotojp-core/        |
                        |  SQLite FTS5 · FSRS v5  |
                        |  IME · Pitch · KanjiVG  |
                        |  LAN Sync HTTP Server   |
                        +-------------------------+
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for module-level details.

---

## Repository Structure

| Path | Description |
| :--- | :--- |
| `kotojp-core/` | Shared Rust library (`db`, `fsrs`, `japanese`, `kanji`, `confusables`, `sync`, `uniffi-bindgen`) and unit/integration tests |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) UI crate (DirectWrite BeVietnamPro + NotoSansJP fonts, bundled SVG icons, WCAG High-Contrast Light/Dark themes, always-visible scrollbars, responsive 5 screens & overlays, 18 `#[gpui::test]` E2E UX/UI flows) |
| `apppc-rs/` | Native Windows Desktop app (`gpui` + `gpui_platform`, Direct3D 11, Windows SAPI TTS, `rfd` dialogs, clean `LastWindowClosed` exit with zero background tasks, Ed25519 `.zip` updater) |
| `appandroid-kt/` | Native Android app (`vn.kotojp.app`, Kotlin, Jetpack Compose, Material 3, Glance Widget, WorkManager, UniFFI `.so` bindings) |
| `shared-design/` | Unified design tokens (`tokens.json`), master `app-icon.svg`, UI SVG icons, and `generate_icons.py` asset generator |
| `scripts/` | Dataset extraction/build scripts, Ed25519 manifest signing, version synchronization, and keystore/signing helpers |
| `release.config.json` | Single source of truth for GitHub release repo, version, Android `versionCode`, and Ed25519 public key |
| `docs/` | Technical architecture, app signing guide, and Vietnamese user guide |
| `vocab_data.json` | Canonical 601-word N3 vocabulary dataset |

---

## Getting Started

### Prerequisites

- **Rust toolchain** (`rustup`, `cargo`, `rustc`) — for `kotojp-core`, `kotojp-ui`, and `apppc-rs`
- **JDK 21** + **Android SDK** (`compileSdk 35`, `build-tools 36.0.0`) + `cargo-ndk` — for `appandroid-kt`
- **Python 3.10+** + `Pillow` (optional) — only if regenerating icons or Kanji datasets

### 1. Run Workspace Tests & Checks

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### 2. Build & Self-Test Desktop App (`apppc-rs`)

```powershell
cargo build -p kotojp-desktop --release
# Standalone verification (Fonts, SQLite FTS5, NLP, FSRS v5, WCAG Contrast, GPUI state):
.\target\release\kotojp-desktop.exe --self-test
```

### 3. Build Android App (`appandroid-kt`)

Set `sdk.dir` in `appandroid-kt/local.properties` (or `ANDROID_HOME`), build native libraries with `cargo-ndk`, ensure JDK 21 is active, and run:

```powershell
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt
.\gradlew.bat testDebugUnitTest assembleDebug
```

To build a signed release APK/AAB, see [docs/SIGNING.md](docs/SIGNING.md).

### 4. Publish a Signed Release (Maintainers)

```powershell
# 1. Bump version across release.config.json, apppc-rs/Cargo.toml & build.gradle.kts
python scripts/bump-version.py --patch

# 2. Verify all manifests match
python scripts/bump-version.py --check

# 3. Commit, tag, and push to trigger .github/workflows/release.yml
git add -A; git commit -m "chore(release): vX.Y.Z"
git tag vX.Y.Z
git push origin main --tags
```

---

## Documentation

- [Architecture Overview](docs/ARCHITECTURE.md)
- [App Signing & Release Guide (Android & Windows)](docs/SIGNING.md)
- [Hướng Dẫn Sử Dụng (Tiếng Việt)](docs/USER_GUIDE_VI.md)
- [Contributing Guidelines](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

---

## License & Attributions

This project's source code is licensed under the [MIT License](LICENSE).
Bundled linguistic datasets (including **KanjiVG** CC BY-SA 3.0 stroke paths and **kanji-data** MIT metadata), SIL OFL fonts (**Be Vietnam Pro**, **Noto Sans JP**), and third-party libraries are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
