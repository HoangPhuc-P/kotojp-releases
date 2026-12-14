use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use ed25519_dalek::{Signature, VerifyingKey};
use futures_util::StreamExt;
use nihongo_core::NihonGoCore;
use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::Emitter;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_REPO: &str = env!("KOTOJP_GITHUB_REPO");
pub const UPDATE_PUBLIC_KEY_B64: &str = env!("KOTOJP_UPDATE_PUBKEY");

const MAX_MANIFEST_BYTES: usize = 512 * 1024;
const MAX_SIG_BYTES: usize = 4 * 1024;
const MIN_FREE_SPACE_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct AppVersionInfo {
    pub version: String,
    pub repo: String,
    pub signature_verified_enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub status: String, // "up_to_date" | "available"
    pub current_version: String,
    pub latest_version: String,
    pub size_bytes: u64,
    pub release_notes: String,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgressEvent {
    pub stage: String, // "downloading" | "verifying" | "testing" | "installing"
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseManifest {
    pub schema_version: u32,
    pub app: String,
    pub repo: String,
    pub version: String,
    pub tag: String,
    #[serde(default)]
    pub release_notes: String,
    pub windows: Option<WindowsAssetManifest>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WindowsAssetManifest {
    pub filename: String,
    pub size: u64,
    pub sha256: String,
    pub download_url: String,
}

#[derive(Debug, Clone)]
pub struct VerifiedWindowsUpdate {
    pub version: String,
    pub filename: String,
    pub size: u64,
    pub sha256: String,
    pub download_url: String,
}

#[derive(Debug, Deserialize)]
struct GithubReleaseAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct GithubReleasePayload {
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<GithubReleaseAsset>,
}

#[derive(Default)]
struct CachedUpdaterData {
    etag: Option<String>,
    cached_release_json: Option<String>,
    verified_update: Option<VerifiedWindowsUpdate>,
}

#[derive(Default)]
pub struct UpdaterState {
    inner: Mutex<CachedUpdaterData>,
}

pub fn get_app_version_info() -> AppVersionInfo {
    AppVersionInfo {
        version: CURRENT_VERSION.to_string(),
        repo: GITHUB_REPO.to_string(),
        signature_verified_enabled: !UPDATE_PUBLIC_KEY_B64.trim().is_empty(),
    }
}

/// Remove leftover `.bak` executable and temporary update directory from a prior self-update.
pub fn cleanup_old_update_artifacts() {
    if let Ok(exe) = std::env::current_exe() {
        let bak_os = format!("{}.bak", exe.to_string_lossy());
        let bak_path = PathBuf::from(bak_os);
        if bak_path.exists() {
            let _ = std::fs::remove_file(&bak_path);
        }
    }
    let tmp_dir = std::env::temp_dir().join("kotojp-update");
    if tmp_dir.exists() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}

pub fn validate_https_github_url(url_str: &str, repo: &str) -> Result<reqwest::Url, String> {
    let parsed = reqwest::Url::parse(url_str.trim())
        .map_err(|_| "URL tải bản cập nhật không hợp lệ.".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Chỉ cho phép kết nối HTTPS an toàn tới GitHub.".to_string());
    }
    let host = parsed
        .host_str()
        .map(|h| h.to_ascii_lowercase())
        .ok_or_else(|| "URL cập nhật thiếu tên miền.".to_string())?;

    let allowed = matches!(
        host.as_str(),
        "api.github.com"
            | "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
    );
    if !allowed {
        return Err(format!("Từ chối tên miền không tin cậy: {}", host));
    }

    if host == "github.com" {
        let expected_prefix = format!("/{}/releases/download/", repo.to_ascii_lowercase());
        let actual_path = parsed.path().to_ascii_lowercase();
        if !actual_path.starts_with(&expected_prefix) {
            return Err(
                "Đường dẫn tải trên github.com không thuộc repo phát hành chính thức.".into(),
            );
        }
    }

    Ok(parsed)
}

pub fn verify_ed25519_signature(
    message: &[u8],
    sig_b64: &str,
    pubkey_b64: &str,
) -> Result<(), String> {
    let pub_bytes = BASE64
        .decode(pubkey_b64.trim())
        .map_err(|_| "Khóa công khai Ed25519 không hợp lệ.".to_string())?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| "Độ dài khóa công khai Ed25519 phải là 32 bytes.".to_string())?;
    let verifying_key = VerifyingKey::from_bytes(&pub_arr)
        .map_err(|_| "Không thể khởi tạo khóa công khai Ed25519.".to_string())?;

    let sig_bytes = BASE64
        .decode(sig_b64.trim())
        .map_err(|_| "Chữ ký manifest không đúng định dạng Base64.".to_string())?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "Độ dài chữ ký Ed25519 phải là 64 bytes.".to_string())?;
    let signature = Signature::from_bytes(&sig_arr);

    verifying_key
        .verify_strict(message, &signature)
        .map_err(|_| {
            "Xác thực chữ ký số Ed25519 thất bại! Bản cập nhật có thể đã bị chỉnh sửa.".to_string()
        })
}

pub fn is_newer_version(remote: &str, current: &str) -> Result<bool, String> {
    let remote_clean = remote.trim().trim_start_matches(['v', 'V']);
    let current_clean = current.trim().trim_start_matches(['v', 'V']);
    let r = semver::Version::parse(remote_clean)
        .map_err(|_| format!("Phiên bản từ xa không hợp lệ: {}", remote))?;
    let c = semver::Version::parse(current_clean)
        .map_err(|_| format!("Phiên bản hiện tại không hợp lệ: {}", current))?;
    Ok(r > c)
}

#[cfg(test)]
pub fn sha256_file_hex(path: &Path) -> Result<(u64, String), String> {
    let mut file = std::fs::File::open(path)
        .map_err(|e| format!("Không mở được file để kiểm tra SHA-256: {}", e))?;
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    let mut buf = [0u8; 16 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Lỗi đọc file khi tính SHA-256: {}", e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((total, hex::encode(hasher.finalize())))
}

pub fn verify_pe_header(path: &Path) -> Result<(), String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Không mở được file .exe tải về: {}", e))?;
    let mut dos = [0u8; 64];
    file.read_exact(&mut dos)
        .map_err(|_| "File tải về quá nhỏ, không phải ứng dụng Windows hợp lệ.".to_string())?;
    if &dos[0..2] != b"MZ" {
        return Err("File tải về không đúng định dạng Windows Executable (MZ).".into());
    }
    let pe_offset = u32::from_le_bytes([dos[0x3c], dos[0x3d], dos[0x3e], dos[0x3f]]) as u64;
    file.seek(SeekFrom::Start(pe_offset))
        .map_err(|_| "Header PE trong file tải về bị lỗi.".to_string())?;
    let mut pe_sig = [0u8; 4];
    file.read_exact(&mut pe_sig)
        .map_err(|_| "Header PE trong file tải về bị cắt cụt.".to_string())?;
    if &pe_sig != b"PE\0\0" {
        return Err("File tải về không phải binary PE hợp lệ.".into());
    }
    Ok(())
}

#[cfg(windows)]
fn available_disk_space(dir: &Path) -> Result<u64, String> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            lpDirectoryName: *const u16,
            lpFreeBytesAvailableToCaller: *mut u64,
            lpTotalNumberOfBytes: *mut u64,
            lpTotalNumberOfFreeBytes: *mut u64,
        ) -> i32;
    }

    let wide: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut free_to_caller: u64 = 0;
    let mut total: u64 = 0;
    let mut total_free: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_to_caller,
            &mut total,
            &mut total_free,
        )
    };
    if ok == 0 {
        return Err("Không kiểm tra được dung lượng ổ đĩa trống.".into());
    }
    Ok(free_to_caller)
}

#[cfg(not(windows))]
fn available_disk_space(_dir: &Path) -> Result<u64, String> {
    Ok(u64::MAX)
}

fn check_disk_space(dir: &Path, asset_size: u64) -> Result<(), String> {
    let required = ((asset_size as f64) * 2.5) as u64;
    let required = required.max(MIN_FREE_SPACE_BYTES);
    let free = available_disk_space(dir)?;
    if free < required {
        let need_mb = required / (1024 * 1024);
        let free_mb = free / (1024 * 1024);
        return Err(format!(
            "Ổ đĩa không đủ dung lượng trống (cần {} MB, còn {} MB).",
            need_mb, free_mb
        ));
    }
    Ok(())
}

fn build_http_client(repo: &str) -> Result<reqwest::Client, String> {
    let repo_owned = repo.to_string();
    let redirect_policy = Policy::custom(move |attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Quá nhiều chuyển hướng HTTP khi tải từ GitHub.");
        }
        match validate_https_github_url(attempt.url().as_str(), &repo_owned) {
            Ok(_) => attempt.follow(),
            Err(err) => attempt.error(err),
        }
    });

    reqwest::Client::builder()
        .use_rustls_tls()
        .https_only(true)
        .redirect(redirect_policy)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(180))
        .user_agent(format!("KotoJP-Desktop/{}", CURRENT_VERSION))
        .build()
        .map_err(|e| format!("Không thể khởi tạo HTTP client: {}", e))
}

async fn download_small_asset(
    client: &reqwest::Client,
    url: &str,
    repo: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let parsed = validate_https_github_url(url, repo)?;
    let resp = client
        .get(parsed)
        .send()
        .await
        .map_err(|e| format!("Không thể tải dữ liệu xác thực từ GitHub: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Không tải được tệp xác thực từ GitHub (HTTP {}).",
            resp.status().as_u16()
        ));
    }

    if let Some(len) = resp.content_length() {
        if len > max_bytes as u64 {
            return Err("Tệp manifest vượt quá kích thước cho phép.".into());
        }
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Lỗi đọc dữ liệu manifest từ GitHub: {}", e))?;
    if bytes.len() > max_bytes {
        return Err("Tệp manifest vượt quá kích thước cho phép.".into());
    }
    Ok(bytes.to_vec())
}

pub async fn check_for_update(state: &UpdaterState) -> Result<UpdateCheckResult, String> {
    let client = build_http_client(GITHUB_REPO)?;
    let api_url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        GITHUB_REPO
    );
    let parsed_api = validate_https_github_url(&api_url, GITHUB_REPO)?;

    let (prev_etag, prev_body) = {
        let guard = state
            .inner
            .lock()
            .map_err(|_| "Lỗi trạng thái bộ nhớ kiểm tra cập nhật.".to_string())?;
        (guard.etag.clone(), guard.cached_release_json.clone())
    };

    let mut req = client
        .get(parsed_api)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(etag) = &prev_etag {
        req = req.header("If-None-Match", etag);
    }

    let resp = req.send().await.map_err(|e| {
        if e.is_timeout() {
            "Kết nối GitHub bị quá thời gian. Vui lòng thử lại.".to_string()
        } else {
            "Không thể kết nối GitHub. Hãy kiểm tra kết nối mạng.".to_string()
        }
    })?;

    let status = resp.status().as_u16();
    let new_etag = resp
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let release_json_str = if status == 304 {
        prev_body.ok_or_else(|| "Không có dữ liệu cache cho phản hồi 304.".to_string())?
    } else if status == 404 {
        return Err("Chưa có bản phát hành chính thức nào trên GitHub.".into());
    } else if status == 403 || status == 429 {
        return Err(
            "GitHub đang giới hạn tốc độ truy vấn API, vui lòng thử lại sau ít phút.".into(),
        );
    } else if !(200..300).contains(&status) {
        return Err(format!("GitHub trả về mã lỗi HTTP {}.", status));
    } else {
        resp.text()
            .await
            .map_err(|e| format!("Lỗi đọc phản hồi từ GitHub: {}", e))?
    };

    let release: GithubReleasePayload = serde_json::from_str(&release_json_str)
        .map_err(|_| "Dữ liệu phát hành từ GitHub không hợp lệ.".to_string())?;

    if let Ok(mut guard) = state.inner.lock() {
        if let Some(et) = new_etag {
            guard.etag = Some(et);
        }
        guard.cached_release_json = Some(release_json_str);
    }

    let manifest_asset = release
        .assets
        .iter()
        .find(|a| a.name == "manifest.json")
        .ok_or_else(|| {
            format!(
                "Bản phát hành {} thiếu tệp manifest.json.",
                release.tag_name
            )
        })?;
    let sig_asset = release
        .assets
        .iter()
        .find(|a| a.name == "manifest.json.sig")
        .ok_or_else(|| {
            format!(
                "Bản phát hành {} thiếu chữ ký số manifest.json.sig.",
                release.tag_name
            )
        })?;

    let manifest_bytes = download_small_asset(
        &client,
        &manifest_asset.browser_download_url,
        GITHUB_REPO,
        MAX_MANIFEST_BYTES,
    )
    .await?;
    let sig_bytes = download_small_asset(
        &client,
        &sig_asset.browser_download_url,
        GITHUB_REPO,
        MAX_SIG_BYTES,
    )
    .await?;
    let sig_str = String::from_utf8(sig_bytes)
        .map_err(|_| "Chữ ký manifest.json.sig không đúng mã hóa UTF-8.".to_string())?;

    verify_ed25519_signature(&manifest_bytes, &sig_str, UPDATE_PUBLIC_KEY_B64)?;

    let manifest: ReleaseManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| "Nội dung manifest.json không hợp lệ.".to_string())?;

    if manifest.schema_version != 1 {
        return Err("Phiên bản định dạng manifest không được hỗ trợ.".into());
    }
    if !manifest.app.eq_ignore_ascii_case("KotoJP") {
        return Err("Manifest không thuộc ứng dụng KotoJP.".into());
    }
    if !manifest.repo.eq_ignore_ascii_case(GITHUB_REPO) {
        return Err("Manifest không khớp với repository phát hành chính thức.".into());
    }
    if manifest.tag != release.tag_name {
        return Err("Tag phiên bản trong manifest không khớp với GitHub Release.".into());
    }

    let win = manifest
        .windows
        .ok_or_else(|| "Bản phát hành này chưa có gói cập nhật cho Windows.".to_string())?;

    let _ = validate_https_github_url(&win.download_url, GITHUB_REPO)?;
    if win.sha256.len() != 64 || !win.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Mã SHA-256 trong manifest không hợp lệ.".into());
    }

    let release_asset = release
        .assets
        .iter()
        .find(|a| a.name == win.filename)
        .ok_or_else(|| format!("Không tìm thấy tệp {} trên GitHub Release.", win.filename))?;
    if release_asset.size != win.size {
        return Err("Kích thước tệp trên GitHub không khớp với manifest đã ký.".into());
    }

    let newer = is_newer_version(&manifest.version, CURRENT_VERSION)?;
    let notes = if !manifest.release_notes.trim().is_empty() {
        manifest.release_notes.trim().to_string()
    } else {
        release.body.trim().to_string()
    };

    if !newer {
        if let Ok(mut guard) = state.inner.lock() {
            guard.verified_update = None;
        }
        return Ok(UpdateCheckResult {
            status: "up_to_date".to_string(),
            current_version: CURRENT_VERSION.to_string(),
            latest_version: manifest.version,
            size_bytes: win.size,
            release_notes: notes,
            verified: true,
        });
    }

    let verified = VerifiedWindowsUpdate {
        version: manifest.version.clone(),
        filename: win.filename,
        size: win.size,
        sha256: win.sha256.to_ascii_lowercase(),
        download_url: win.download_url,
    };
    if let Ok(mut guard) = state.inner.lock() {
        guard.verified_update = Some(verified);
    }

    Ok(UpdateCheckResult {
        status: "available".to_string(),
        current_version: CURRENT_VERSION.to_string(),
        latest_version: manifest.version,
        size_bytes: win.size,
        release_notes: notes,
        verified: true,
    })
}

fn emit_progress(
    app: &tauri::AppHandle,
    stage: &str,
    downloaded: u64,
    total: u64,
    message: impl Into<String>,
) {
    let percent = if total > 0 {
        ((downloaded as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as u8
    } else {
        0
    };
    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: stage.to_string(),
            downloaded,
            total,
            percent,
            message: message.into(),
        },
    );
}

#[cfg(windows)]
fn get_authenticode_status(path: &Path) -> Option<String> {
    use std::os::windows::process::CommandExt;

    let escaped = path.to_string_lossy().replace('\'', "''");
    let ps = format!(
        "(Get-AuthenticodeSignature -LiteralPath '{}').Status.ToString()",
        escaped
    );
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .creation_flags(0x08000000);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(windows)]
fn verify_authenticode_if_current_signed(current_exe: &Path, new_exe: &Path) -> Result<(), String> {
    if get_authenticode_status(current_exe).as_deref() == Some("Valid") {
        let new_status = get_authenticode_status(new_exe).unwrap_or_default();
        if new_status != "Valid" {
            return Err(format!(
                "Chữ ký Authenticode của bản mới không hợp lệ ({}).",
                new_status
            ));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn verify_authenticode_if_current_signed(
    _current_exe: &Path,
    _new_exe: &Path,
) -> Result<(), String> {
    Ok(())
}

fn run_preflight_self_test(new_exe: &Path) -> Result<(), String> {
    let mut cmd = std::process::Command::new(new_exe);
    cmd.arg("--self-test")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Không thể chạy kiểm tra bản mới (--self-test): {}", e))?;

    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    return Err("Kiểm tra bản mới (--self-test) bị quá thời gian.".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(format!("Lỗi khi chờ --self-test: {}", e));
            }
        }
    };

    if !status.success() {
        return Err("Bản cập nhật không vượt qua kiểm tra tự động (--self-test).".into());
    }
    Ok(())
}

fn is_parent_writable(exe_path: &Path) -> bool {
    let Some(parent) = exe_path.parent() else {
        return false;
    };
    let probe = parent.join(format!(".kotojp_write_probe_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

#[cfg(windows)]
fn spawn_atomic_swap_helper(
    update_dir: &Path,
    target_exe: &Path,
    new_exe: &Path,
    needs_elevation: bool,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let script_path = update_dir.join("apply-update.ps1");
    let script_content = r#"param(
    [Parameter(Mandatory=$true)][string]$TargetExe,
    [Parameter(Mandatory=$true)][string]$NewExe,
    [Parameter(Mandatory=$true)][int]$TargetPid
)
$ErrorActionPreference = "Stop"
$deadline = (Get-Date).AddSeconds(20)
while ((Get-Date) -lt $deadline) {
    if (-not (Get-Process -Id $TargetPid -ErrorAction SilentlyContinue)) { break }
    Start-Sleep -Milliseconds 250
}
Start-Sleep -Milliseconds 300
$bakExe = "$TargetExe.bak"
if (Test-Path -LiteralPath $bakExe) {
    Remove-Item -LiteralPath $bakExe -Force -ErrorAction SilentlyContinue
}
$movedOld = $false
try {
    if (Test-Path -LiteralPath $TargetExe) {
        Move-Item -LiteralPath $TargetExe -Destination $bakExe -Force
        $movedOld = $true
    }
    Move-Item -LiteralPath $NewExe -Destination $TargetExe -Force
    Start-Process -FilePath $TargetExe
} catch {
    if ($movedOld -and (Test-Path -LiteralPath $bakExe) -and -not (Test-Path -LiteralPath $TargetExe)) {
        Move-Item -LiteralPath $bakExe -Destination $TargetExe -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $TargetExe) {
        Start-Process -FilePath $TargetExe
    }
    exit 1
}
"#;
    std::fs::write(&script_path, script_content)
        .map_err(|e| format!("Không thể tạo script cập nhật: {}", e))?;

    let pid_str = std::process::id().to_string();
    if needs_elevation {
        let sq = |p: &Path| p.to_string_lossy().replace('\'', "''");
        let ps_elevate = format!(
            "Start-Process -FilePath 'powershell.exe' -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-WindowStyle','Hidden','-File','{}','-TargetExe','{}','-NewExe','{}','-TargetPid','{}') -Verb RunAs",
            sq(&script_path),
            sq(target_exe),
            sq(new_exe),
            pid_str
        );
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &ps_elevate,
            ])
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| format!("Không thể khởi chạy tiến trình cập nhật (UAC): {}", e))?;
    } else {
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
                &script_path.to_string_lossy(),
                "-TargetExe",
                &target_exe.to_string_lossy(),
                "-NewExe",
                &new_exe.to_string_lossy(),
                "-TargetPid",
                &pid_str,
            ])
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| format!("Không thể khởi chạy tiến trình cập nhật: {}", e))?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn spawn_atomic_swap_helper(
    _update_dir: &Path,
    _target_exe: &Path,
    _new_exe: &Path,
    _needs_elevation: bool,
) -> Result<(), String> {
    Err("Tự động cài đặt bản cập nhật chỉ hỗ trợ trên Windows.".into())
}

pub async fn download_and_apply_update(
    app: tauri::AppHandle,
    core: Arc<NihonGoCore>,
    updater: &UpdaterState,
) -> Result<(), String> {
    let update = {
        let guard = updater
            .inner
            .lock()
            .map_err(|_| "Lỗi trạng thái bộ nhớ cập nhật.".to_string())?;
        guard
            .verified_update
            .clone()
            .ok_or_else(|| "Vui lòng kiểm tra phiên bản mới trước khi cập nhật.".to_string())?
    };

    if !is_newer_version(&update.version, CURRENT_VERSION)? {
        return Err("Bạn đang sử dụng phiên bản mới nhất rồi.".into());
    }

    let update_dir = std::env::temp_dir().join("kotojp-update");
    if update_dir.exists() {
        let _ = std::fs::remove_dir_all(&update_dir);
    }
    std::fs::create_dir_all(&update_dir)
        .map_err(|e| format!("Không tạo được thư mục tạm cập nhật: {}", e))?;

    check_disk_space(&update_dir, update.size)?;

    let part_path = update_dir.join(format!("{}.part", update.filename));
    let final_new_path = update_dir.join(&update.filename);

    let client = build_http_client(GITHUB_REPO)?;
    let parsed_url = validate_https_github_url(&update.download_url, GITHUB_REPO)?;

    emit_progress(
        &app,
        "downloading",
        0,
        update.size,
        format!("Đang tải phiên bản v{}...", update.version),
    );

    let resp = client
        .get(parsed_url)
        .send()
        .await
        .map_err(|e| format!("Lỗi tải bản cập nhật từ GitHub: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Không tải được bản cập nhật từ GitHub (HTTP {}).",
            resp.status().as_u16()
        ));
    }

    let mut file =
        std::fs::File::create(&part_path).map_err(|e| format!("Không thể ghi file tạm: {}", e))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut last_emit: u64 = 0;
    let mut stream = resp.bytes_stream();

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| {
            let _ = std::fs::remove_file(&part_path);
            format!("Kết nối bị gián đoạn khi đang tải: {}", e)
        })?;
        file.write_all(&chunk).map_err(|e| {
            let _ = std::fs::remove_file(&part_path);
            format!("Lỗi ghi đĩa khi đang tải: {}", e)
        })?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        if downloaded > update.size {
            let _ = std::fs::remove_file(&part_path);
            return Err("Kích thước file tải về vượt quá manifest đã ký.".into());
        }

        if downloaded - last_emit >= 64 * 1024 || downloaded == update.size {
            last_emit = downloaded;
            emit_progress(
                &app,
                "downloading",
                downloaded,
                update.size,
                format!("Đang tải v{}...", update.version),
            );
        }
    }
    file.flush()
        .map_err(|e| format!("Lỗi hoàn tất ghi file: {}", e))?;
    drop(file);

    emit_progress(
        &app,
        "verifying",
        update.size,
        update.size,
        "Đang xác thực SHA-256 & định dạng ứng dụng...",
    );

    if downloaded != update.size {
        let _ = std::fs::remove_file(&part_path);
        return Err(format!(
            "Tải thiếu dữ liệu ({} / {} bytes).",
            downloaded, update.size
        ));
    }

    let actual_sha = hex::encode(hasher.finalize());
    if actual_sha != update.sha256 {
        let _ = std::fs::remove_file(&part_path);
        return Err("Mã kiểm tra SHA-256 không khớp! Đã hủy cài đặt để đảm bảo an toàn.".into());
    }

    if let Err(err) = verify_pe_header(&part_path) {
        let _ = std::fs::remove_file(&part_path);
        return Err(err);
    }

    if final_new_path.exists() {
        let _ = std::fs::remove_file(&final_new_path);
    }
    std::fs::rename(&part_path, &final_new_path)
        .map_err(|e| format!("Không thể chuẩn bị file thực thi mới: {}", e))?;

    emit_progress(
        &app,
        "testing",
        update.size,
        update.size,
        "Đang kiểm tra khởi chạy an toàn (--self-test)...",
    );

    if let Err(err) = run_preflight_self_test(&final_new_path) {
        let _ = std::fs::remove_file(&final_new_path);
        return Err(err);
    }

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Không xác định được đường dẫn ứng dụng hiện tại: {}", e))?;

    if let Err(err) = verify_authenticode_if_current_signed(&current_exe, &final_new_path) {
        let _ = std::fs::remove_file(&final_new_path);
        return Err(err);
    }

    emit_progress(
        &app,
        "installing",
        update.size,
        update.size,
        "Đang cài đặt và khởi động lại KotoJP...",
    );

    let _ = core.stop_lan_sync_server();
    let needs_elevation = !is_parent_writable(&current_exe);
    spawn_atomic_swap_helper(&update_dir, &current_exe, &final_new_path, needs_elevation)?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn test_https_github_url_allowlist() {
        assert!(validate_https_github_url(
            "https://api.github.com/repos/HoangPhuc-P/kotojp-releases/releases/latest",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_ok());
        assert!(validate_https_github_url(
            "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.4.0/KotoJP-windows-x64.exe",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_ok());
        assert!(validate_https_github_url(
            "https://objects.githubusercontent.com/github-production-release-asset-123/asset.exe",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_ok());
        assert!(validate_https_github_url(
            "https://release-assets.githubusercontent.com/asset.exe",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_ok());

        // Reject HTTP, untrusted hosts, and wrong repo path
        assert!(validate_https_github_url(
            "http://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.4.0/a.exe",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_err());
        assert!(validate_https_github_url(
            "https://evil.example.com/KotoJP.exe",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_err());
        assert!(validate_https_github_url(
            "https://github.com/other/repo/releases/download/v1.0.0/KotoJP.exe",
            "HoangPhuc-P/kotojp-releases"
        )
        .is_err());
    }

    #[test]
    fn test_ed25519_sign_and_tamper_rejection() {
        let seed = [7u8; 32];
        let signing_key = SigningKey::from_bytes(&seed);
        let pub_b64 = BASE64.encode(signing_key.verifying_key().to_bytes());
        let msg = b"{\"version\":\"2.4.0\"}";
        let sig_b64 = BASE64.encode(signing_key.sign(msg).to_bytes());

        assert!(verify_ed25519_signature(msg, &sig_b64, &pub_b64).is_ok());
        assert!(verify_ed25519_signature(b"{\"version\":\"2.4.1\"}", &sig_b64, &pub_b64).is_err());
        assert!(verify_ed25519_signature(msg, "invalid-b64", &pub_b64).is_err());
    }

    #[test]
    fn test_semver_anti_downgrade() {
        assert!(is_newer_version("2.4.1", "2.4.0").unwrap());
        assert!(is_newer_version("v2.5.0", "2.4.0").unwrap());
        assert!(!is_newer_version("2.4.0", "2.4.0").unwrap());
        assert!(!is_newer_version("2.3.9", "2.4.0").unwrap());
        assert!(is_newer_version("invalid", "2.4.0").is_err());
    }

    #[test]
    fn test_sha256_and_manifest_parsing() {
        let tmp = std::env::temp_dir().join(format!("kotojp_upd_test_{}.bin", std::process::id()));
        std::fs::write(&tmp, b"hello-kotojp").unwrap();
        let (size, digest) = sha256_file_hex(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(size, 12);
        assert_eq!(digest.len(), 64);

        let json = r#"{
          "schema_version": 1,
          "app": "KotoJP",
          "repo": "HoangPhuc-P/kotojp-releases",
          "version": "2.5.0",
          "tag": "v2.5.0",
          "release_notes": "Bug fixes",
          "windows": {
            "filename": "KotoJP-windows-x64.exe",
            "size": 12345,
            "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.5.0/KotoJP-windows-x64.exe"
          }
        }"#;
        let parsed: ReleaseManifest = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.version, "2.5.0");
        assert_eq!(parsed.windows.unwrap().filename, "KotoJP-windows-x64.exe");
    }

    #[test]
    fn test_embedded_config_present() {
        assert_eq!(GITHUB_REPO, "HoangPhuc-P/kotojp-releases");
        let decoded = BASE64.decode(UPDATE_PUBLIC_KEY_B64.trim()).unwrap();
        assert_eq!(decoded.len(), 32);
    }
}
