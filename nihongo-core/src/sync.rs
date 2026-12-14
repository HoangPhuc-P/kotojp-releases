use crate::db::Database;
use crate::error::NihonGoError;
use crate::models::{SyncPayload, SyncResult};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread::JoinHandle;
use std::time::{Duration, UNIX_EPOCH};

/// Configuration pointing the LAN server to the local signed Android APK and Gradle version file.
#[derive(Debug, Clone)]
pub struct ApkProviderConfig {
    pub apk_path: PathBuf,
    pub gradle_path: Option<PathBuf>,
    pub fallback_version_name: String,
    pub fallback_version_code: i32,
}

/// Metadata returned by `GET /apk/info` and desktop UI commands.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ApkInfoResponse {
    pub available: bool,
    pub filename: String,
    pub version_name: String,
    pub version_code: i32,
    pub size_bytes: u64,
    pub modified_unix: u64,
    pub file_path: String,
    pub error: Option<String>,
}

/// Parse `versionName = "..."` and `versionCode = <int>` from `app/build.gradle.kts`.
pub fn parse_gradle_version(gradle_path: &Path) -> Option<(String, i32)> {
    let raw = std::fs::read_to_string(gradle_path).ok()?;
    let mut version_name: Option<String> = None;
    let mut version_code: Option<i32> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("versionCode") {
            let rhs = rest.trim_start();
            if let Some(val) = rhs.strip_prefix('=') {
                let digits = val.split_whitespace().next().unwrap_or("");
                if let Ok(code) = digits.parse::<i32>() {
                    version_code = Some(code);
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("versionName") {
            let rhs = rest.trim_start();
            if let Some(val) = rhs.strip_prefix('=') {
                let val_trim = val.trim();
                if let Some(after_open) = val_trim.strip_prefix('"') {
                    if let Some(end_idx) = after_open.find('"') {
                        version_name = Some(after_open[..end_idx].to_string());
                    }
                }
            }
        }
    }

    match (version_name, version_code) {
        (Some(name), Some(code)) => Some((name, code)),
        _ => None,
    }
}

/// Resolve current APK availability, version, and file metadata fresh from disk.
pub fn resolve_apk_info(cfg_opt: &Option<ApkProviderConfig>) -> ApkInfoResponse {
    let Some(cfg) = cfg_opt.as_ref() else {
        return ApkInfoResponse {
            available: false,
            filename: "KotoJP.apk".into(),
            version_name: String::new(),
            version_code: 0,
            size_bytes: 0,
            modified_unix: 0,
            file_path: String::new(),
            error: Some("Chưa cấu hình đường dẫn KotoJP.apk trên máy tính.".into()),
        };
    };

    let (version_name, version_code) = cfg
        .gradle_path
        .as_deref()
        .and_then(parse_gradle_version)
        .unwrap_or_else(|| (cfg.fallback_version_name.clone(), cfg.fallback_version_code));

    let filename = cfg
        .apk_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("KotoJP.apk")
        .to_string();
    let file_path_str = cfg.apk_path.to_string_lossy().to_string();

    match std::fs::metadata(&cfg.apk_path) {
        Ok(meta) if meta.is_file() && meta.len() > 0 => {
            let modified_unix = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            ApkInfoResponse {
                available: true,
                filename,
                version_name,
                version_code,
                size_bytes: meta.len(),
                modified_unix,
                file_path: file_path_str,
                error: None,
            }
        }
        _ => ApkInfoResponse {
            available: false,
            filename,
            version_name,
            version_code,
            size_bytes: 0,
            modified_unix: 0,
            file_path: file_path_str,
            error: Some(
                "Chưa tìm thấy file KotoJP.apk trên PC. Hãy bấm 'Build lại APK mới' trước.".into(),
            ),
        },
    }
}

/// Lightweight, zero-dependency HTTP/1.1 LAN Sync server for two-way PC <-> Android delta sync.
pub struct LanSyncServer {
    pub port: u16,
    pub local_ips: Vec<String>,
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl LanSyncServer {
    pub fn start(db: Arc<Mutex<Database>>, bind_port: u16) -> Result<Self, NihonGoError> {
        Self::start_with_apk(db, bind_port, Arc::new(Mutex::new(None)))
    }

    pub fn start_with_apk(
        db: Arc<Mutex<Database>>,
        bind_port: u16,
        apk_provider: Arc<Mutex<Option<ApkProviderConfig>>>,
    ) -> Result<Self, NihonGoError> {
        let listener = TcpListener::bind(("0.0.0.0", bind_port))?;
        listener.set_nonblocking(true)?;
        let actual_port = listener.local_addr()?.port();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);

        let handle = std::thread::spawn(move || {
            while !stop_clone.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _addr)) => {
                        let db_ref = Arc::clone(&db);
                        let apk_ref = Arc::clone(&apk_provider);
                        std::thread::spawn(move || {
                            let _ = handle_client(stream, &db_ref, &apk_ref);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    Err(_) => break,
                }
            }
        });

        let local_ips = detect_local_ipv4s();
        Ok(Self {
            port: actual_port,
            local_ips,
            stop_flag,
            handle: Some(handle),
        })
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for LanSyncServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn handle_client(
    mut stream: TcpStream,
    db: &Arc<Mutex<Database>>,
    apk_provider: &Arc<Mutex<Option<ApkProviderConfig>>>,
) -> Result<(), NihonGoError> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = req_line.split_whitespace().collect();
    if parts.len() < 2 {
        return write_http_response(
            &mut stream,
            400,
            "Bad Request",
            b"{\"error\":\"bad request\"}",
        );
    }
    let method = parts[0];
    let path = parts[1];

    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_length > 32 * 1024 * 1024 {
        return write_http_response(
            &mut stream,
            413,
            "Payload Too Large",
            b"{\"error\":\"too large\"}",
        );
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body)?;
    }

    let path_only = path.split('?').next().unwrap_or(path);
    match (method, path_only) {
        ("GET", "/") => {
            let info = {
                let guard = apk_provider.lock().map_err(|_| NihonGoError::Sync {
                    msg: "APK lock poisoned".into(),
                })?;
                resolve_apk_info(&guard)
            };
            let html = build_ota_landing_html(&info);
            write_response_with_type(
                &mut stream,
                200,
                "OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            )
        }
        ("GET", "/apk/info") => {
            let info = {
                let guard = apk_provider.lock().map_err(|_| NihonGoError::Sync {
                    msg: "APK lock poisoned".into(),
                })?;
                resolve_apk_info(&guard)
            };
            let json = serde_json::to_vec(&info)?;
            write_http_response(&mut stream, 200, "OK", &json)
        }
        ("GET", "/apk/download") => {
            let apk_path_opt = {
                let guard = apk_provider.lock().map_err(|_| NihonGoError::Sync {
                    msg: "APK lock poisoned".into(),
                })?;
                guard.as_ref().map(|c| c.apk_path.clone())
            };
            if let Some(apk_path) = apk_path_opt {
                if let Ok(mut file) = std::fs::File::open(&apk_path) {
                    if let Ok(meta) = file.metadata() {
                        if meta.is_file() && meta.len() > 0 {
                            let _ = stream.set_write_timeout(Some(Duration::from_secs(120)));
                            let header = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/vnd.android.package-archive\r\nContent-Disposition: attachment; filename=\"KotoJP.apk\"\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                                meta.len()
                            );
                            stream.write_all(header.as_bytes())?;
                            std::io::copy(&mut file, &mut stream)?;
                            stream.flush()?;
                            return Ok(());
                        }
                    }
                }
            }
            write_http_response(
                &mut stream,
                404,
                "Not Found",
                b"{\"error\":\"Chua co file KotoJP.apk tren PC\"}",
            )
        }
        ("GET", "/ping") => {
            let guard = db.lock().map_err(|_| NihonGoError::Sync {
                msg: "DB lock poisoned".into(),
            })?;
            let dev = guard.get_device_id()?;
            let vocab_n = guard.vocab_count()?;
            let resp = format!(
                "{{\"app\":\"NihonGO\",\"version\":1,\"device_id\":\"{}\",\"vocab_count\":{}}}",
                dev, vocab_n
            );
            write_http_response(&mut stream, 200, "OK", resp.as_bytes())
        }
        ("POST", "/sync") => {
            let peer_payload: SyncPayload = serde_json::from_slice(&body)?;
            let local_payload = {
                let guard = db.lock().map_err(|_| NihonGoError::Sync {
                    msg: "DB lock poisoned".into(),
                })?;
                let _merge_res = guard.merge_sync_payload(&peer_payload)?;
                guard.export_sync_payload()?
            };
            let json = serde_json::to_vec(&local_payload)?;
            write_http_response(&mut stream, 200, "OK", &json)
        }
        _ => write_http_response(&mut stream, 404, "Not Found", b"{\"error\":\"not found\"}"),
    }
}

fn build_ota_landing_html(info: &ApkInfoResponse) -> String {
    let body_section = if info.available {
        let size_mb = info.size_bytes as f64 / (1024.0 * 1024.0);
        let ver_label = if info.version_name.is_empty() {
            "Bản mới nhất".to_string()
        } else {
            format!("v{} (build {})", info.version_name, info.version_code)
        };
        format!(
            "<div class=\"meta\">Phiên bản: <strong>{}</strong><br/>Dung lượng: <strong>{:.1} MB</strong></div>\
             <a class=\"btn\" href=\"/apk/download\">Tải xuống KotoJP.apk</a>\
             <p class=\"note\">Sau khi tải xong, bấm mở file APK để cập nhật (giữ nguyên toàn bộ từ đã học). Từ bản 2.2.0 trở đi, bạn có thể tắt hẳn Tùy chọn nhà phát triển / Gỡ lỗi và cập nhật trực tiếp ngay trong app KotoJP.</p>",
            ver_label, size_mb
        )
    } else {
        let msg = info
            .error
            .as_deref()
            .unwrap_or("Chưa tìm thấy file APK trên máy tính.");
        format!("<div class=\"err\">{}</div>", msg)
    };

    format!(
        "<!doctype html><html lang=\"vi\"><head><meta charset=\"utf-8\"/>\
        <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>\
        <title>Cập nhật KotoJP Android</title>\
        <style>body{{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;background:#f4f5f7;color:#111827;margin:0;padding:24px;display:flex;justify-content:center;}}\
        .card{{background:#fff;border-radius:18px;padding:24px;max-width:420px;width:100%;box-shadow:0 6px 24px rgba(15,23,42,.08);text-align:center;}}\
        h1{{font-size:20px;margin:0 0 8px;color:#1e3a8a;}}\
        .sub{{font-size:14px;color:#4b5563;margin:0 0 18px;}}\
        .meta{{background:#eef2ff;border-radius:12px;padding:12px;font-size:14px;margin-bottom:18px;line-height:1.6;}}\
        .btn{{display:block;background:#2563eb;color:#fff;text-decoration:none;font-weight:700;padding:14px 18px;border-radius:12px;font-size:16px;}}\
        .note{{font-size:13px;color:#4b5563;line-height:1.5;margin-top:16px;text-align:left;}}\
        .err{{background:#fef2f2;color:#b91c1c;border-radius:12px;padding:12px;font-size:14px;}}</style></head>\
        <body><div class=\"card\"><h1>KotoJP Android</h1>\
        <p class=\"sub\">Cập nhật trực tiếp qua Wi-Fi nội bộ (Không cần USB / ADB)</p>\
        {}</div></body></html>",
        body_section
    )
}

fn write_http_response(
    stream: &mut TcpStream,
    code: u16,
    reason: &str,
    body: &[u8],
) -> Result<(), NihonGoError> {
    write_response_with_type(
        stream,
        code,
        reason,
        "application/json; charset=utf-8",
        body,
    )
}

fn write_response_with_type(
    stream: &mut TcpStream,
    code: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) -> Result<(), NihonGoError> {
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        code,
        reason,
        content_type,
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

/// Client call: sends local SyncPayload to `peer_host_port` (e.g., `192.168.1.12:47890` or `http://192.168.1.12:47890`),
/// merges peer's response into local DB, and returns `SyncResult`.
pub fn sync_with_peer(
    db: &Arc<Mutex<Database>>,
    peer_addr: &str,
) -> Result<SyncResult, NihonGoError> {
    let addr = normalize_peer_addr(peer_addr)?;
    let local_payload = {
        let guard = db.lock().map_err(|_| NihonGoError::Sync {
            msg: "DB lock poisoned".into(),
        })?;
        guard.export_sync_payload()?
    };
    let req_body = serde_json::to_vec(&local_payload)?;

    let mut stream = TcpStream::connect(&addr).map_err(|e| NihonGoError::Sync {
        msg: format!("Không kết nối được tới {}: {}", addr, e),
    })?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));

    let req = format!(
        "POST /sync HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        addr,
        req_body.len()
    );
    stream.write_all(req.as_bytes())?;
    stream.write_all(&req_body)?;
    stream.flush()?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;

    let sep = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| NihonGoError::Sync {
            msg: "Invalid HTTP response from peer".into(),
        })?;
    let header_str = String::from_utf8_lossy(&raw[..sep]);
    if !header_str.contains("200") {
        return Err(NihonGoError::Sync {
            msg: format!(
                "Peer returned error: {}",
                header_str.lines().next().unwrap_or("")
            ),
        });
    }
    let resp_body = &raw[sep + 4..];
    let peer_payload: SyncPayload = serde_json::from_slice(resp_body)?;

    let guard = db.lock().map_err(|_| NihonGoError::Sync {
        msg: "DB lock poisoned".into(),
    })?;
    guard.merge_sync_payload(&peer_payload)
}

fn normalize_peer_addr(input: &str) -> Result<String, NihonGoError> {
    let trimmed = input
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/');
    let host_port = trimmed.split('/').next().unwrap_or(trimmed);
    if host_port.is_empty() {
        return Err(NihonGoError::InvalidInput {
            msg: "Địa chỉ IP đồng bộ không hợp lệ".into(),
        });
    }
    if host_port.contains(':') {
        Ok(host_port.to_string())
    } else {
        Ok(format!("{}:47890", host_port))
    }
}

/// Detect local LAN IPv4 addresses via UDP socket connect trick (no packets sent).
pub fn detect_local_ipv4s() -> Vec<String> {
    let mut ips = Vec::new();
    for target in ["192.168.1.1:80", "10.0.0.1:80", "8.8.8.8:80"] {
        if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(target).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    let ip = addr.ip().to_string();
                    if !ip.starts_with("127.") && !ips.contains(&ip) {
                        ips.push(ip);
                    }
                }
            }
        }
    }
    if ips.is_empty() {
        ips.push("127.0.0.1".to_string());
    }
    ips
}

#[cfg(test)]
mod tests {
    use super::*;

    fn http_get(port: u16, path: &str) -> (String, Vec<u8>) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        let req = format!(
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            path, port
        );
        stream.write_all(req.as_bytes()).expect("write req");
        stream.flush().expect("flush");
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).expect("read resp");
        let sep = raw
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("header sep");
        let headers = String::from_utf8_lossy(&raw[..sep]).to_string();
        let body = raw[sep + 4..].to_vec();
        (headers, body)
    }

    #[test]
    fn apk_endpoints_serve_info_download_and_landing() {
        let tmp_dir = std::env::temp_dir().join(format!("nihongo_ota_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_dir);
        std::fs::create_dir_all(&tmp_dir).expect("mkdir");

        let db_path = tmp_dir.join("test.db");
        let db = Arc::new(Mutex::new(
            Database::open(&db_path.to_string_lossy()).expect("db"),
        ));

        let apk_bytes = b"PK\x03\x04FAKE_KOTOJP_APK_PAYLOAD_1234567890".to_vec();
        let apk_path = tmp_dir.join("KotoJP.apk");
        std::fs::write(&apk_path, &apk_bytes).expect("write apk");

        let gradle_path = tmp_dir.join("build.gradle.kts");
        std::fs::write(
            &gradle_path,
            "android {\n    defaultConfig {\n        versionCode = 4\n        versionName = \"2.2.0\"\n    }\n}\n",
        )
        .expect("write gradle");

        let provider = Arc::new(Mutex::new(Some(ApkProviderConfig {
            apk_path: apk_path.clone(),
            gradle_path: Some(gradle_path),
            fallback_version_name: "2.1.0".into(),
            fallback_version_code: 3,
        })));

        let srv = LanSyncServer::start_with_apk(db, 0, provider).expect("start server");
        let port = srv.port;

        let (info_hdr, info_body) = http_get(port, "/apk/info");
        assert!(info_hdr.contains("200 OK"), "info header: {}", info_hdr);
        let info_str = String::from_utf8_lossy(&info_body);
        assert!(
            info_str.contains("\"available\":true"),
            "info: {}",
            info_str
        );
        assert!(
            info_str.contains("\"version_name\":\"2.2.0\""),
            "info: {}",
            info_str
        );
        assert!(
            info_str.contains("\"version_code\":4"),
            "info: {}",
            info_str
        );

        let (dl_hdr, dl_body) = http_get(port, "/apk/download");
        assert!(dl_hdr.contains("200 OK"), "dl header: {}", dl_hdr);
        assert!(
            dl_hdr.contains("application/vnd.android.package-archive"),
            "dl content-type: {}",
            dl_hdr
        );
        assert_eq!(dl_body, apk_bytes);

        let (root_hdr, root_body) = http_get(port, "/");
        assert!(root_hdr.contains("200 OK"), "root header: {}", root_hdr);
        let root_str = String::from_utf8_lossy(&root_body);
        assert!(
            root_str.contains("/apk/download"),
            "root html: {}",
            root_str
        );
        assert!(root_str.contains("2.2.0"), "root html: {}", root_str);

        drop(srv);
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
