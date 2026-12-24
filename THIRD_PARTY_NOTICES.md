# Third-Party Notices & Attributions

KotoJP incorporates or derives from the following open-source projects and fonts.
All original source code in this repository is licensed under the MIT License (see `LICENSE`),
while bundled fonts and third-party libraries remain subject to their respective licenses.

---

## 1. Algorithms & Scheduling

### FSRS v5 (Free Spaced Repetition Scheduler)
- **Source:** https://github.com/open-spaced-repetition/fsrs4anki
- **License:** MIT License
- **Usage:** Default FSRS v5 19-weight parameters and memory-stability scheduling formulas implemented in `kotojp-core/src/fsrs.rs`.

---

## 2. Embedded Fonts & Iconography

### Be Vietnam Pro
- **Source:** https://github.com/bettergui/BeVietnamPro
- **License:** SIL Open Font License 1.1 (OFL-1.1)
- **Usage:** Embedded in `kotojp-ui/assets/fonts/` for crisp Vietnamese UI typography and diacritic alignment.

### Noto Sans JP
- **Source:** https://github.com/notofonts/noto-cjk
- **License:** SIL Open Font License 1.1 (OFL-1.1)
- **Usage:** Embedded in `kotojp-ui/assets/fonts/` for complete Hiragana, Katakana, and Kanji rendering.

### Lucide-compatible UI Icon Geometry
- **Source:** https://lucide.dev
- **License:** ISC License
- **Usage:** Minimalist 24×24 `2px` rounded-stroke UI icons in `shared-design/icons/` loaded directly as GPU SVGs via `KotoAssets` (`AssetSource`) in `kotojp-ui/src/assets.rs` and Android VectorDrawables in `appandroid-kt/`.

---

## 3. Core Frameworks & Libraries

- **Rust (`kotojp-core`, `kotojp-ui`, `apppc-rs`)**: `gpui` / `gpui_platform` (Apache-2.0, Zed Industries), `gpui-component` (Apache-2.0, Longbridge), `rusqlite` + bundled SQLite3 FTS5 (MIT / Public Domain), `uniffi` (MPL-2.0), `serde` / `serde_json` (MIT/Apache-2.0), `thiserror` (MIT/Apache-2.0), `rand` (MIT/Apache-2.0), `async-channel` / `rfd` (MIT/Apache-2.0), `reqwest` / `ed25519-dalek` / `zip` / `sha2` / `semver` (MIT/Apache-2.0).
- **Android (`appandroid-kt`)**: Kotlin, Jetpack Compose, AndroidX Material 3, Lifecycle Compose, WorkManager, Glance AppWidget (Apache-2.0), EdDSA (`net.i2p.crypto:eddsa`, CC0), Java Native Access / JNA (LGPL-2.1 OR Apache-2.0).
