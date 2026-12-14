<div align="center">

# KotoJP (NihonGO)

**Offline-First Japanese Learning Studio — Shared Rust Core + Tauri v2 Desktop + Kotlin Jetpack Compose Android**

[![CI](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/kotojp-releases/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/HoangPhuc-P/kotojp-releases?color=4F46E5)](https://github.com/HoangPhuc-P/kotojp-releases/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-4F46E5.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%20%2B%20SQLite%20FTS5-orange.svg)](nihongo-core/Cargo.toml)
[![Desktop](https://img.shields.io/badge/Desktop-Tauri%20v2-24C8DB.svg)](apppc-rs/src-tauri/tauri.conf.json)
[![Android](https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84.svg)](appandroid-kt/app/build.gradle.kts)

*Zero cloud telemetry · Zero ads · FSRS v5 Spaced Repetition · Two-way LAN Wi-Fi Sync · 1-Click Signed GitHub Updates*

</div>

---

## Overview

**KotoJP** (internally powered by `nihongo-core`) is a cross-platform, 100% offline Japanese study suite built around a single shared Rust engine:

- **Instant Dictionary & FTS5 Search:** Search 601 curated N3 vocabulary entries (14 lessons) by Kanji, Hiragana/Katakana, Romaji, Han-Viet, or accent-stripped Vietnamese meaning in `< 2 ms`.
- **FSRS v5 Spaced Repetition:** Full Free Spaced Repetition Scheduler v5 state tracking (`New`, `Learning`, `Review`, `Relearning`), 4-level grading (`Again` / `Hard` / `Good` / `Easy`), interval previews, streak heatmap, and leech detection.
- **Japanese NLP Engine:** Furigana ruby segmentation, Pitch Accent contour rendering, 12-form verb/adjective conjugation (Groups 1/2/3 & `い`/`な` adjectives), and a live Romaji-to-Kana IME.
- **Kanji Hub & Handwriting Recognition:** 741 Kanji entries (including 336 JLPT N3 Soumatome Kanji) with KanjiVG stroke-order SVG paths, stroke-by-stroke tracing practice, and multi-stroke handwriting recognition.
- **Offline Confusable Word Pairs & Study Assistant:** Instant comparison of 20+ commonly confused JLPT N5–N3 pairs without any LLM or external API.
- **Two-Way LAN Wi-Fi Sync:** Built-in zero-dependency HTTP/1.1 delta sync server/client (`Last-Write-Wins` by card timestamp + review log merge) to synchronize progress directly between PC and Android on local Wi-Fi, plus `.nihongo` JSON backup export/import and legacy `user_progress.json` migration.
- **1-Click Signed Auto-Update (PC & Android):** Built-in opt-in updater in **Tab 5 (Stats)** checks `HoangPhuc-P/kotojp-releases` with zero user input, verifies an **Ed25519** signed `manifest.json`, validates **SHA-256** checksums, enforces **anti-downgrade**, runs preflight checks (`--self-test` + `.bak` rollback on Windows; signing-certificate pinning on Android), and updates cleanly.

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
|   Tauri v2 + Web UI    |                       | Kotlin + Compose M3    |
|   Windows SAPI TTS     |                       | Android TTS + Glance   |
|   Tray & Ctrl+Shift+J  |                       | WorkManager Reminders  |
+-----------+------------+                       +-----------+------------+
            | Direct Rust crate                              | UniFFI + JNA (.so)
            +------------------------+-----------------------+
                                     v
                        +-------------------------+
                        |     nihongo-core/       |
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
| `nihongo-core/` | Shared Rust library (`db`, `fsrs`, `japanese`, `kanji`, `confusables`, `sync`, `uniffi-bindgen`) and unit/integration tests |
| `apppc-rs/` | Windows Desktop app (Tauri v2 Rust backend, standalone embedded `WebView2Loader`, vanilla JS/CSS UI) |
| `appandroid-kt/` | Native Android app (Kotlin, Jetpack Compose, Material 3, Glance Widget, WorkManager, UniFFI `.so` bindings) |
| `shared-design/` | Unified design tokens (`tokens.json`), master `app-icon.svg`, UI SVG icons, and `generate_icons.py` asset generator |
| `scripts/` | Dataset extraction/build scripts, Ed25519 manifest signing, version synchronization, and keystore/signing helpers |
| `release.config.json` | Single source of truth for GitHub release repo, version, Android `versionCode`, and Ed25519 public key |
| `docs/` | Technical architecture, app signing guide, and Vietnamese user guide |
| `legacy/` | Archived v1 prototypes (`apppc/` C# WPF and `appandroid/` Java WebView) preserved for reference |
| `vocab_data.json` | Canonical 601-word N3 vocabulary dataset |

---

## Getting Started

### Prerequisites

- **Rust toolchain** (`rustup`, `cargo`, `rustc`) — for `nihongo-core` and `apppc-rs`
- **JDK 21** + **Android SDK** (`compileSdk 35`, `build-tools 36.0.0`) — for `appandroid-kt`
- **Python 3.10+** + `Pillow` (optional) — only if regenerating icons or Kanji datasets

### 1. Run Core Tests & Checks

```powershell
cd nihongo-core
cargo test
cargo clippy --all-targets -- -D warnings
```

### 2. Build & Self-Test Desktop App (`apppc-rs`)

```powershell
cd apppc-rs/src-tauri
cargo test
cargo build --release
# Standalone verification (WebView2, SQLite FTS5, NLP, FSRS v5, Sync/Backup):
.\target\release\nihongo-desktop.exe --self-test
```

### 3. Build Android App (`appandroid-kt`)

Set `sdk.dir` in `appandroid-kt/local.properties` (or `ANDROID_HOME`), ensure JDK 21 is active, and run:

```powershell
cd appandroid-kt
.\gradlew.bat testDebugUnitTest assembleDebug
```

To build a signed release APK/AAB, see [docs/SIGNING.md](docs/SIGNING.md).

### 4. Publish a Signed Release (Maintainers)

```powershell
# 1. Bump version across release.config.json, Cargo.toml, tauri.conf.json & build.gradle.kts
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
Bundled linguistic datasets (including **KanjiVG** CC BY-SA 3.0 stroke paths and **kanji-data** MIT metadata) and third-party libraries are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
