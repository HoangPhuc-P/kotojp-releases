# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `4.0.x` (Rust Core + GPUI 0.3 Direct3D 11 + Jetpack Compose) | Yes |

---

## Security & Privacy Architecture

- **Offline-First Study Core:** All vocabulary lookup, FSRS v5 scheduling, Quiz generation, `.kotojp` backups, and study history run 100% locally with zero telemetry or analytics.
- **Opt-In Signed Auto-Updater (PC & Android):**
  - Network requests occur only when the user clicks **Kiểm tra cập nhật**.
  - Every request and redirect is restricted to HTTPS (port 443, no userInfo, no `..` traversal) on official GitHub release hosts: `api.github.com/repos/<repo>/`, `github.com/<repo>/releases/download/`, `raw.githubusercontent.com/<repo>/updater-metadata/`, `objects.githubusercontent.com`, and `release-assets.githubusercontent.com`.
  - Release metadata (`manifest.json`) is verified with an **Ed25519** signature (`manifest.json.sig`) against the compile-time embedded public key before trusting download URLs, sizes, or hashes.
  - Downloaded binaries must match exact byte size and **SHA-256** digest, pass strict **anti-downgrade** checks (`versionCode > installed` on Android; `semver > current` on Windows), and pass platform integrity checks (PE header + `--self-test` + `.bak` rollback on Windows; package ID + signing certificate pinning on Android).
- **Offline QR Code LAN Sync (2-Way, Zero Cloud):**
  - The Windows PC host (`apppc-rs/src/lan_sync.rs`) runs only when explicitly opened, binds an ephemeral local port with a **3-minute auto-timeout**, enforces a **16 MB** request cap, and validates a **constant-time 6-digit PIN** (`X-KotoJP-Pin`).
  - Sync payloads are gzip-compressed and **AES-256-GCM encrypted** with `AAD = b"kotojp-sync-v1"` via the shared Rust helpers in `kotojp-core/src/sync.rs` (32 MB decompression safety cap).
  - Android `LanSyncClient.kt` strictly restricts targets to **RFC1918 private IPv4 addresses** (`10.x.x.x`, `172.16–31.x.x`, `192.168.x.x`). `network_security_config.xml` allows cleartext HTTP solely for local Wi-Fi QR sync (payload remains AES-256-GCM encrypted), while `GithubAppUpdater` strictly enforces HTTPS + Ed25519 signature verification in code.
  - QR scanning uses 100% offline **CameraX + ZXing** with zero Google Play Services; `android.permission.CAMERA` is marked `required="false"` and requested only when launching the QR scanner sheet.
- **Safe Native Integrations:**
  - Windows SAPI TTS uses a warm persistent Japanese voice worker passing `rate|base64(utf8)` payloads exclusively over stdin with zero command-line string interpolation.
  - Android disables automatic OS backup of live SQLite WAL files (`allowBackup="false"`), using explicit `.kotojp` backup files and encrypted QR LAN sync instead.
- **App Signing Hygiene:**
  - Release keystores (`.jks`, `.keystore`), `.pfx` certificates, `scripts/.update-signing.key`, and `keystore.properties` are strictly gitignored and verified by CI `repo-hygiene`.
  - Release workflows inject signing secrets exclusively via encrypted GitHub Actions Secrets.

---

## Reporting a Vulnerability

1. **Do not** disclose vulnerabilities publicly if they affect active users.
2. Use GitHub **Private Vulnerability Reporting** ("Security" tab → "Report a vulnerability") or contact the repository maintainer directly.
3. Include reproduction steps, affected component (`kotojp-core`, `kotojp-ui`, `apppc-rs`, or `appandroid-kt`), and impact assessment.

We aim to acknowledge reports within 72 hours.
