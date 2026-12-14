# Legacy v1 Implementations (Archived)

This directory preserves the original v1 prototypes kept only for reference and progress migration:

- `apppc/` — Original single-file C# WPF desktop application (`NihonGO.cs`), which stored study progress in `user_progress.json`.
- `appandroid/` — Original Java `WebView` Android wrapper (`MainActivity.java` + `assets/index.html`).

Active development now lives in:
- `nihongo-core/` (shared Rust core)
- `apppc-rs/` (Tauri v2 desktop app)
- `appandroid-kt/` (Kotlin + Jetpack Compose Android app)

Users migrating from `legacy/apppc/user_progress.json` can import their legacy file directly from **Stats & Sync** in both KotoJP Studio (Desktop) and KotoJP (Android).
