use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use kotojp_core::KotoJpCore;
use kotojp_ui::platform::{LanSyncSessionInfo, PlatformEvent};
use qrcode::QrCode;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

const MAX_SYNC_BODY_BYTES: usize = 16 * 1024 * 1024;
const SESSION_TIMEOUT_SECS: u64 = 180;

#[derive(Default)]
pub struct LanSyncHandle {
    cancel_tx: Mutex<Option<watch::Sender<bool>>>,
}

impl LanSyncHandle {
    pub fn stop(&self) {
        if let Ok(mut guard) = self.cancel_tx.lock()
            && let Some(tx) = guard.take()
        {
            let _ = tx.send(true);
        }
    }

    pub fn start(
        &self,
        rt: &tokio::runtime::Runtime,
        core: Arc<KotoJpCore>,
        ev_tx: mpsc::Sender<PlatformEvent>,
        sig_tx: async_channel::Sender<()>,
    ) {
        self.stop();
        let (tx, rx) = watch::channel(false);
        if let Ok(mut guard) = self.cancel_tx.lock() {
            *guard = Some(tx);
        }
        rt.spawn(async move {
            run_sync_session(core, ev_tx, sig_tx, rx).await;
        });
    }
}

fn is_rfc1918_ipv4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1])) || (o[0] == 192 && o[1] == 168)
}

fn collect_lan_ipv4s() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push_unique = |ip: Ipv4Addr| {
        if is_rfc1918_ipv4(ip) {
            let s = ip.to_string();
            if !out.contains(&s) {
                out.push(s);
            }
        }
    };

    // Primary outbound interface via UDP connect probe (no packets sent)
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0")
        && sock.connect("8.8.8.8:80").is_ok()
        && let Ok(addr) = sock.local_addr()
        && let IpAddr::V4(v4) = addr.ip()
    {
        push_unique(v4);
    }

    // Fallback: parse `ipconfig` on Windows so multi-NIC setups list all LAN IPs
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(output) = std::process::Command::new("ipconfig")
            .creation_flags(0x08000000)
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if !line.contains("IPv4") {
                    continue;
                }
                if let Some(after_colon) = line.rsplit(':').next() {
                    let cand = after_colon.trim().split('(').next().unwrap_or("").trim();
                    if let Ok(ip) = cand.parse::<Ipv4Addr>() {
                        push_unique(ip);
                    }
                }
            }
        }
    }

    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn build_qr_modules(uri: &str) -> Result<(Vec<bool>, usize), String> {
    let code = QrCode::new(uri.as_bytes()).map_err(|e| format!("Không thể tạo mã QR: {e}"))?;
    let size = code.width();
    let mut modules = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let is_dark = matches!(code[(x, y)], qrcode::Color::Dark);
            modules.push(is_dark);
        }
    }
    Ok((modules, size))
}

async fn run_sync_session(
    core: Arc<KotoJpCore>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
    mut cancel_rx: watch::Receiver<bool>,
) {
    let ips = collect_lan_ipv4s();
    if ips.is_empty() {
        let _ = ev_tx.send(PlatformEvent::LanSyncError(
            "Không tìm thấy mạng Wi-Fi / LAN nội bộ trên máy tính.".into(),
        ));
        let _ = sig_tx.try_send(());
        return;
    }

    let listener = match TcpListener::bind("0.0.0.0:0").await {
        Ok(l) => l,
        Err(e) => {
            let _ = ev_tx.send(PlatformEvent::LanSyncError(format!(
                "Không thể mở cổng đồng bộ nội bộ: {e}"
            )));
            let _ = sig_tx.try_send(());
            return;
        }
    };
    let port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(e) => {
            let _ = ev_tx.send(PlatformEvent::LanSyncError(format!(
                "Không thể xác định cổng đồng bộ: {e}"
            )));
            let _ = sig_tx.try_send(());
            return;
        }
    };

    let mut key_bytes = [0u8; 32];
    for b in &mut key_bytes {
        *b = rand::random::<u8>();
    }
    let key_b64 = URL_SAFE_NO_PAD.encode(key_bytes);
    let pin_num: u32 = 100_000 + (rand::random::<u32>() % 900_000);
    let pin = format!("{pin_num:06}");
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "KotoJP-PC".into());
    let host_clean: String = host
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(24)
        .collect();

    let uri = format!(
        "kotojp://sync?v=1&ips={}&port={port}&key={key_b64}&pin={pin}&host={host_clean}",
        ips.join(",")
    );

    let (qr_modules, qr_size) = match build_qr_modules(&uri) {
        Ok(q) => q,
        Err(msg) => {
            let _ = ev_tx.send(PlatformEvent::LanSyncError(msg));
            let _ = sig_tx.try_send(());
            return;
        }
    };

    let expires_at_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() + SESSION_TIMEOUT_SECS)
        .unwrap_or(0);

    let _ = ev_tx.send(PlatformEvent::LanSyncStarted(LanSyncSessionInfo {
        qr_modules,
        qr_size,
        ips,
        port,
        pin: pin.clone(),
        key_b64: key_b64.clone(),
        expires_at_sec,
    }));
    let _ = sig_tx.try_send(());

    let deadline = tokio::time::Instant::now() + Duration::from_secs(SESSION_TIMEOUT_SECS);
    let mut synced_once = false;

    loop {
        tokio::select! {
            _ = cancel_rx.changed() => {
                if *cancel_rx.borrow() {
                    break;
                }
            }
            _ = tokio::time::sleep_until(deadline) => {
                break;
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, _peer)) => {
                        match handle_connection(stream, &core, &pin, &key_b64).await {
                            Ok(Some(summary)) => {
                                synced_once = true;
                                let _ = ev_tx.send(PlatformEvent::LanSyncCompleted(summary));
                                let _ = sig_tx.try_send(());
                                // Keep alive briefly or finish cleanly after 1 successful 2-way sync
                                tokio::time::sleep(Duration::from_millis(250)).await;
                                break;
                            }
                            Ok(None) => {}
                            Err(err) => {
                                let _ = ev_tx.send(PlatformEvent::LanSyncError(err));
                                let _ = sig_tx.try_send(());
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    }

    if !synced_once {
        let _ = ev_tx.send(PlatformEvent::LanSyncStopped);
        let _ = sig_tx.try_send(());
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    core: &Arc<KotoJpCore>,
    expected_pin: &str,
    key_b64: &str,
) -> Result<Option<String>, String> {
    let mut buf = Vec::with_capacity(8192);
    let mut tmp = [0u8; 4096];

    // Read HTTP headers up to \r\n\r\n (max 16 KB)
    let header_end = loop {
        let n = tokio::time::timeout(Duration::from_secs(10), stream.read(&mut tmp))
            .await
            .map_err(|_| "Kết nối đồng bộ bị hết thời gian.".to_string())?
            .map_err(|e| format!("Lỗi đọc kết nối: {e}"))?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > 16 * 1024 {
            write_http_response(
                &mut stream,
                "431 Request Header Fields Too Large",
                "text/plain",
                b"headers too large",
            )
            .await;
            return Ok(None);
        }
    };

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let mut content_len: usize = 0;
    let mut pin_header = String::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let vl = v.trim();
            if kl == "content-length" {
                content_len = vl.parse::<usize>().unwrap_or(0);
            } else if kl == "x-kotojp-pin" {
                pin_header = vl.to_string();
            }
        }
    }

    if method == "GET" && path == "/kotojp/ping" {
        write_http_response(&mut stream, "200 OK", "text/plain", b"kotojp-sync-v1").await;
        return Ok(None);
    }

    if method != "POST" || path != "/kotojp/sync" {
        write_http_response(&mut stream, "404 Not Found", "text/plain", b"not found").await;
        return Ok(None);
    }

    if !constant_time_eq(pin_header.as_bytes(), expected_pin.as_bytes()) {
        write_http_response(&mut stream, "403 Forbidden", "text/plain", b"invalid pin").await;
        return Err("Điện thoại gửi sai mã PIN đồng bộ.".into());
    }

    if content_len == 0 || content_len > MAX_SYNC_BODY_BYTES {
        write_http_response(
            &mut stream,
            "400 Bad Request",
            "text/plain",
            b"invalid body size",
        )
        .await;
        return Err("Kích thước gói đồng bộ không hợp lệ.".into());
    }

    let body_start = header_end + 4;
    let mut body = Vec::with_capacity(content_len);
    if buf.len() > body_start {
        body.extend_from_slice(&buf[body_start..]);
    }
    while body.len() < content_len {
        let n = tokio::time::timeout(Duration::from_secs(15), stream.read(&mut tmp))
            .await
            .map_err(|_| "Hết thời gian nhận dữ liệu đồng bộ.".to_string())?
            .map_err(|e| format!("Lỗi đọc dữ liệu đồng bộ: {e}"))?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);

    // 1. Decrypt incoming backup JSON from Android
    let incoming_json = kotojp_core::decrypt_sync_payload(body, key_b64.to_string())
        .map_err(|e| format!("Giải mã đồng bộ thất bại: {e}"))?;

    // 2. 2-way merge inside SQLite transaction
    let merge_res = core
        .import_backup_json(incoming_json)
        .map_err(|e| format!("Gộp dữ liệu thất bại: {e}"))?;

    // 3. Export merged DB state & encrypt response back to Android
    let merged_json = core
        .export_backup_json()
        .map_err(|e| format!("Xuất dữ liệu gộp thất bại: {e}"))?;
    let enc_resp = kotojp_core::encrypt_sync_payload(merged_json, key_b64.to_string())
        .map_err(|e| format!("Mã hóa phản hồi thất bại: {e}"))?;

    write_http_response(&mut stream, "200 OK", "application/octet-stream", &enc_resp).await;

    Ok(Some(format!(
        "Đồng bộ QR thành công! Gộp {} mục, thêm {} lượt ôn mới.",
        merge_res.cards_updated, merge_res.logs_added
    )))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

async fn write_http_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes()).await;
    let _ = stream.write_all(body).await;
    let _ = stream.flush().await;
}
