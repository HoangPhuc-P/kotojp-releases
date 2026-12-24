use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
pub enum KotoJpError {
    #[error("{msg}")]
    Database { msg: String },
    #[error("{msg}")]
    Json { msg: String },
    #[error("{msg}")]
    Io { msg: String },
    #[error("{msg}")]
    InvalidInput { msg: String },
}

impl From<rusqlite::Error> for KotoJpError {
    fn from(_err: rusqlite::Error) -> Self {
        Self::Database {
            msg: "Không thể truy cập dữ liệu học tập. Vui lòng thử lại.".into(),
        }
    }
}

impl From<serde_json::Error> for KotoJpError {
    fn from(_err: serde_json::Error) -> Self {
        Self::Json {
            msg: "Định dạng dữ liệu JSON không hợp lệ.".into(),
        }
    }
}

impl From<std::io::Error> for KotoJpError {
    fn from(_err: std::io::Error) -> Self {
        Self::Io {
            msg: "Không thể đọc hoặc ghi tệp dữ liệu.".into(),
        }
    }
}
