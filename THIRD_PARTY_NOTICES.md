# Third-Party Notices & Attributions

KotoJP (NihonGO) incorporates or derives from the following open-source projects and datasets.
All original source code in this repository is licensed under the MIT License (see `LICENSE`),
while bundled datasets and third-party components remain subject to their respective licenses.

---

## 1. Datasets & Linguistic Resources

### KanjiVG (Kanji Vector Graphics)
- **Source:** https://github.com/KanjiVG/kanjivg
- **Copyright:** Ulrich Apel and KanjiVG contributors
- **License:** Creative Commons Attribution-ShareAlike 3.0 Unported (CC BY-SA 3.0)
- **License URL:** https://creativecommons.org/licenses/by-sa/3.0/
- **Usage:** Stroke order SVG path data (`strokes_svg`) embedded in `nihongo-core/data/kanji_n3_soumatome.json` and `appandroid-kt/app/src/main/assets/kanji_n3_soumatome.json` for stroke-order practice and handwriting recognition. Any redistribution or modification of those stroke path files must preserve attribution and share under CC BY-SA 3.0.

### kanji-data
- **Source:** https://github.com/davidluzgouveia/kanji-data
- **License:** MIT License
- **Usage:** Kanji readings (onyomi/kunyomi), stroke counts, JLPT metadata, and English glosses referenced by `scripts/build_kanji_dataset.py`.

### FSRS v5 (Free Spaced Repetition Scheduler)
- **Source:** https://github.com/open-spaced-repetition/fsrs4anki
- **License:** MIT License
- **Usage:** Default FSRS v5 parameters and memory-stability scheduling formulas implemented in `nihongo-core/src/fsrs.rs`.

---

## 2. UI & Iconography

### Lucide-compatible UI Icon Geometry
- **Source:** https://lucide.dev
- **License:** ISC License
- **Usage:** Minimalist 24x24 `2px` rounded-stroke UI icons in `shared-design/icons/`.

---

## 3. Vendored & Core Dependencies

### webview2-com-sys (with custom dynamic loader patch)
- **Upstream:** https://github.com/wravery/webview2-rs
- **License:** MIT OR Apache-2.0
- **Usage:** Vendored under `apppc-rs/src-tauri/vendor/webview2-com-sys` with a self-contained dynamic `WebView2Loader.dll` loader so the Windows binary runs standalone without external DLLs.

### Major Runtime Frameworks & Libraries
- **Rust (`nihongo-core`, `apppc-rs`)**: `tauri` (MIT/Apache-2.0), `rusqlite` + bundled SQLite3 FTS5 (MIT / Public Domain), `uniffi` (MPL-2.0), `serde` / `serde_json` (MIT/Apache-2.0), `thiserror` (MIT/Apache-2.0), `rand` (MIT/Apache-2.0).
- **Android (`appandroid-kt`)**: Kotlin, Jetpack Compose, AndroidX Material 3, Navigation Compose, WorkManager, Glance AppWidget (Apache-2.0), Java Native Access / JNA (LGPL-2.1 OR Apache-2.0).
