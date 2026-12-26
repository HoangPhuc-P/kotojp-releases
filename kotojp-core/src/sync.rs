use crate::error::KotoJpError;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::io::{Read, Write};

pub const SYNC_AAD: &[u8] = b"kotojp-sync-v1";
const NONCE_LEN: usize = 12;
const MAX_DECOMPRESSED_BYTES: usize = 32 * 1024 * 1024;

/// Decode a 32-byte AES-256 key encoded in URL-safe base64 (no padding) or standard base64.
pub fn decode_sync_key(key_b64: &str) -> Result<[u8; 32], KotoJpError> {
    let trimmed = key_b64.trim();
    let bytes = URL_SAFE_NO_PAD
        .decode(trimmed)
        .or_else(|_| STANDARD.decode(trimmed))
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Khóa đồng bộ không hợp lệ.".into(),
        })?;
    bytes.try_into().map_err(|_| KotoJpError::InvalidInput {
        msg: "Khóa đồng bộ phải đúng 32 bytes.".into(),
    })
}

/// Compress JSON with gzip and encrypt with AES-256-GCM (`[nonce 12B || ciphertext + tag]`).
pub fn encrypt_sync_payload(json: &str, key_32: &[u8; 32]) -> Result<Vec<u8>, KotoJpError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(json.as_bytes())?;
    let gz = encoder.finish()?;

    let mut nonce_bytes = [0u8; NONCE_LEN];
    for b in &mut nonce_bytes {
        *b = rand::random::<u8>();
    }
    let cipher = Aes256Gcm::new_from_slice(key_32).map_err(|_| KotoJpError::InvalidInput {
        msg: "Không thể khởi tạo mã hóa AES-256.".into(),
    })?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: &gz,
                aad: SYNC_AAD,
            },
        )
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Mã hóa gói đồng bộ thất bại.".into(),
        })?;

    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypt `[nonce 12B || ciphertext + tag]` with AES-256-GCM and gunzip (32 MB safety cap).
pub fn decrypt_sync_payload(blob: &[u8], key_32: &[u8; 32]) -> Result<String, KotoJpError> {
    if blob.len() < NONCE_LEN + 16 {
        return Err(KotoJpError::InvalidInput {
            msg: "Gói đồng bộ bị thiếu hoặc hỏng.".into(),
        });
    }
    let (nonce_bytes, ct) = blob.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new_from_slice(key_32).map_err(|_| KotoJpError::InvalidInput {
        msg: "Khóa giải mã không hợp lệ.".into(),
    })?;
    let gz = cipher
        .decrypt(
            Nonce::from_slice(nonce_bytes),
            Payload {
                msg: ct,
                aad: SYNC_AAD,
            },
        )
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Sai khóa hoặc dữ liệu đồng bộ bị sửa đổi.".into(),
        })?;

    let decoder = GzDecoder::new(&gz[..]);
    let mut limited = decoder.take((MAX_DECOMPRESSED_BYTES + 1) as u64);
    let mut out = Vec::new();
    limited.read_to_end(&mut out)?;
    if out.len() > MAX_DECOMPRESSED_BYTES {
        return Err(KotoJpError::InvalidInput {
            msg: "Gói đồng bộ vượt quá kích thước an toàn.".into(),
        });
    }
    String::from_utf8(out).map_err(|_| KotoJpError::InvalidInput {
        msg: "Nội dung đồng bộ không phải UTF-8 hợp lệ.".into(),
    })
}

/// Gunzip raw bytes with a safety limit (used for `dict_core.json.gz` & `kanji_joyo.json.gz`).
pub fn gunzip_utf8(gz_bytes: &[u8]) -> Result<String, KotoJpError> {
    let decoder = GzDecoder::new(gz_bytes);
    let mut limited = decoder.take((MAX_DECOMPRESSED_BYTES + 1) as u64);
    let mut out = Vec::new();
    limited.read_to_end(&mut out)?;
    if out.len() > MAX_DECOMPRESSED_BYTES {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp dữ liệu nén vượt quá kích thước an toàn.".into(),
        });
    }
    String::from_utf8(out).map_err(|_| KotoJpError::InvalidInput {
        msg: "Tệp dữ liệu nén không phải UTF-8 hợp lệ.".into(),
    })
}
