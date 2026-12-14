use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
pub enum NihonGoError {
    #[error("Database error: {msg}")]
    Database { msg: String },
    #[error("JSON parse error: {msg}")]
    Json { msg: String },
    #[error("IO error: {msg}")]
    Io { msg: String },
    #[error("Sync error: {msg}")]
    Sync { msg: String },
    #[error("Invalid input: {msg}")]
    InvalidInput { msg: String },
}

impl From<rusqlite::Error> for NihonGoError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database {
            msg: err.to_string(),
        }
    }
}

impl From<serde_json::Error> for NihonGoError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json {
            msg: err.to_string(),
        }
    }
}

impl From<std::io::Error> for NihonGoError {
    fn from(err: std::io::Error) -> Self {
        Self::Io {
            msg: err.to_string(),
        }
    }
}
