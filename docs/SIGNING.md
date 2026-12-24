# App Signing & Release Guide

This document covers all three cryptographic signing layers for **KotoJP**, locally and in GitHub Actions CI/CD:
1. **Ed25519 Update Manifest Signing** (cross-platform verification for PC & Android auto-updates)
2. **Android Release Keystore Signing** (`V1/V2/V3` APK & AAB)
3. **Windows Authenticode Code Signing** (`SHA-256` + RFC 3161 timestamp)

> **Security rule:** Never commit `.jks`, `.keystore`, `.pfx`, `.p12`, `.update-signing.key`, `keystore.properties`, or signing passwords to Git. All of these patterns are excluded in `.gitignore`.

---

## 1. Ed25519 Update Manifest Signing (PC & Android Auto-Updater)

Both desktop and Android apps embed the **Ed25519 public key** from [`release.config.json`](../release.config.json) at compile time (`update_public_key_ed25519`). On release, CI generates `manifest.json` and `SHA256SUMS.txt` and signs them using the private key stored in GitHub Secret `UPDATE_SIGNING_PRIVATE_KEY`.

### Generate / Rotate the Ed25519 Keypair

```powershell
python scripts/generate-update-keypair.py
```

This creates:
- `scripts/.update-signing.key` (gitignored 32-byte Base64 private seed)
- Updates `update_public_key_ed25519` inside `release.config.json`

Verify manifest signing locally:
```powershell
python scripts/sign-release-manifest.py self-test
```

---

## 2. Android Release Signing (`appandroid-kt`)

`appandroid-kt/app/build.gradle.kts` automatically configures `signingConfigs.release` when signing credentials are supplied via either:
1. `appandroid-kt/keystore.properties` (for local builds), **or**
2. Environment variables `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD` (for CI/CD).

### Generate a Local Release Keystore

```powershell
# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -File .\scripts\generate-android-keystore.ps1

# macOS / Linux
bash ./scripts/generate-android-keystore.sh
```

> **Important:** Back up `appandroid-kt/keystore/kotojp-release.jks` and `appandroid-kt/keystore.properties` offline. Android in-app updates pin the installed signing certificate; losing this keystore prevents seamless updates for existing installs.

### Build & Verify Signed Release APK / AAB Locally

```powershell
# 1. Build native Rust core shared libraries for Android ABIs
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release

# 2. Assemble & sign APK / AAB
$env:JAVA_HOME = "C:\Program Files\Android\openjdk\jdk-21.0.8"
$env:PATH = "$env:JAVA_HOME\bin;$env:PATH"
cd appandroid-kt
.\gradlew.bat testReleaseUnitTest assembleRelease bundleRelease --no-daemon

# 3. Verify V1/V2/V3 signature
& "C:\Program Files (x86)\Android\android-sdk\build-tools\36.0.0\apksigner.bat" verify --verbose --print-certs app\build\outputs\apk\release\app-release.apk
```

---

## 3. Windows Code Signing (`apppc-rs`)

`apppc-rs/build.rs` embeds the Windows icon and version metadata via `winres`, while `scripts/sign-windows.ps1` applies SHA-256 Authenticode signing with DigiCert RFC 3161 timestamping.

```powershell
# Local self-signed test cert
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 -CreateTestCert

# Production .pfx signing (applied to KotoJP.exe before packaging KotoJP-windows-x64.zip)
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"
```

---

## 4. GitHub Actions Release Secrets

Configure these secrets under **Settings -> Secrets and variables -> Actions** in `HoangPhuc-P/kotojp-releases`:

| Secret Name | Required | How to Generate Value (PowerShell) |
| :--- | :---: | :--- |
| `UPDATE_SIGNING_PRIVATE_KEY` | **Yes** | `Get-Content scripts\.update-signing.key -Raw` |
| `ANDROID_KEYSTORE_BASE64` | **Yes** | `[Convert]::ToBase64String([IO.File]::ReadAllBytes("appandroid-kt/keystore/kotojp-release.jks"))` |
| `ANDROID_KEYSTORE_PASSWORD` | **Yes** | `storePassword` from `appandroid-kt/keystore.properties` |
| `ANDROID_KEY_ALIAS` | **Yes** | `keyAlias` from `appandroid-kt/keystore.properties` (default: `kotojp`) |
| `ANDROID_KEY_PASSWORD` | **Yes** | `keyPassword` from `appandroid-kt/keystore.properties` |
| `WINDOWS_CERTIFICATE_BASE64` | Optional | `[Convert]::ToBase64String([IO.File]::ReadAllBytes("kotojp-codesign.pfx"))` |
| `WINDOWS_CERTIFICATE_PASSWORD` | Optional | Password for the `.pfx` certificate |

---

## 5. Release Checklist

1. Update [`CHANGELOG.md`](../CHANGELOG.md) with notes for the new version.
2. Synchronize version numbers across all manifests:
   ```powershell
   python scripts/bump-version.py --version X.Y.Z
   python scripts/bump-version.py --check
   ```
3. Commit, tag, and push:
   ```powershell
   git add -A
   git commit -m "chore(release): vX.Y.Z"
   git tag vX.Y.Z
   git push origin main --tags
   ```
4. `.github/workflows/release.yml` automatically validates version sync & secrets, runs tests and `--self-test`, verifies APK signing (`apksigner verify`), packages `KotoJP-windows-x64.zip`, publishes Ed25519-signed `manifest.json` & `.sig` to `updater-metadata`, and publishes a **4-asset GitHub Release** (`KotoJP-windows-x64.zip`, `KotoJP-android.apk`, `manifest.json`, `manifest.json.sig`; keeping `.aab` as a workflow artifact).
