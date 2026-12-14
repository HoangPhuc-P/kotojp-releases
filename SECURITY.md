# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `2.4.x` (Rust Core + Tauri v2 + Compose) | Yes |
| `1.x` (`legacy/`) | No (archived) |

---

## Security & Privacy Architecture

- **Offline-First Study Core:** All vocabulary lookup, FSRS scheduling, Kanji recognition, and study history run 100% locally with zero telemetry or analytics.
- **Opt-In Signed Auto-Updater (PC & Android):**
  - Network requests occur only when the user clicks **Kiểm tra cập nhật**.
  - Every request and redirect is restricted to HTTPS on official GitHub release hosts (`api.github.com`, `github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`).
  - Release metadata (`manifest.json`) is verified with an **Ed25519** signature (`manifest.json.sig`) against the compile-time embedded public key before trusting download URLs, sizes, or hashes.
  - Downloaded binaries must match exact byte size and **SHA-256** digest, pass strict **anti-downgrade** checks, and pass platform integrity checks (PE header + `--self-test` + `.bak` rollback on Windows; package ID + signing certificate pinning against the installed app on Android).
- **LAN Wi-Fi Sync (`nihongo-core/src/sync.rs`):**
  - The HTTP/1.1 sync server binds only when explicitly started by the user on the local network and stops automatically when disabled or when the app closes.
  - Only run LAN Sync on trusted private Wi-Fi networks, as traffic is plain HTTP over LAN for zero-configuration pairing between PC and Android.
  - Incoming payload size is capped at 32 MiB to prevent memory exhaustion.
- **App Signing Hygiene:**
  - Release keystores (`.jks`, `.keystore`), `.pfx` certificates, `scripts/.update-signing.key`, and `keystore.properties` are strictly gitignored and must never be committed.
  - CI/CD release workflows inject signing secrets exclusively through encrypted GitHub Actions Secrets.

---

## Reporting a Vulnerability

If you discover a security vulnerability (for example, in the LAN sync parser, SQLite query handling, or build/signing configuration):

1. **Do not** disclose it in a public GitHub issue if it could affect active users.
2. Use GitHub's **Private Vulnerability Reporting** ("Security" tab -> "Report a vulnerability") or contact the repository maintainer directly.
3. Include reproduction steps, affected component (`nihongo-core`, `apppc-rs`, or `appandroid-kt`), and impact assessment.

We aim to acknowledge reports within 72 hours and provide a fix or mitigation plan promptly.
