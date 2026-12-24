# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `3.0.x` (Rust Core + GPUI 0.3 Direct3D 11 + Jetpack Compose) | Yes |

---

## Security & Privacy Architecture

- **Offline-First Study Core:** All vocabulary lookup, FSRS v5 scheduling, Quiz generation, `.kotojp` backups, and study history run 100% locally with zero telemetry or analytics.
- **Opt-In Signed Auto-Updater (PC & Android):**
  - Network requests occur only when the user clicks **Kiểm tra cập nhật**.
  - Every request and redirect is restricted to HTTPS (port 443, no userInfo, no `..` traversal) on official GitHub release hosts: `api.github.com/repos/<repo>/`, `github.com/<repo>/releases/download/`, `raw.githubusercontent.com/<repo>/updater-metadata/`, `objects.githubusercontent.com`, and `release-assets.githubusercontent.com`.
  - Release metadata (`manifest.json`) is verified with an **Ed25519** signature (`manifest.json.sig`) against the compile-time embedded public key before trusting download URLs, sizes, or hashes.
  - Downloaded binaries must match exact byte size and **SHA-256** digest, pass strict **anti-downgrade** checks (`versionCode > installed` on Android; `semver > current` on Windows), and pass platform integrity checks (PE header + `--self-test` + `.bak` rollback on Windows; package ID + signing certificate pinning on Android).
- **Safe Native Integrations:**
  - Windows SAPI TTS passes text and rate exclusively through environment variables (`$env:KOTOJP_TTS_TEXT`, `$env:KOTOJP_TTS_RATE`) with zero command-line string interpolation.
  - Android disables cleartext HTTP traffic (`usesCleartextTraffic` removed) and Android auto-backup of live SQLite WAL files (`allowBackup="false"`), using explicit `.kotojp` backup files instead.
- **App Signing Hygiene:**
  - Release keystores (`.jks`, `.keystore`), `.pfx` certificates, `scripts/.update-signing.key`, and `keystore.properties` are strictly gitignored and verified by CI `repo-hygiene`.
  - Release workflows inject signing secrets exclusively via encrypted GitHub Actions Secrets.

---

## Reporting a Vulnerability

1. **Do not** disclose vulnerabilities publicly if they affect active users.
2. Use GitHub **Private Vulnerability Reporting** ("Security" tab → "Report a vulnerability") or contact the repository maintainer directly.
3. Include reproduction steps, affected component (`kotojp-core`, `kotojp-ui`, `apppc-rs`, or `appandroid-kt`), and impact assessment.

We aim to acknowledge reports within 72 hours.
