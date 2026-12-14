use thiserror::Error;

pub type Result<T> = std::result::Result<T, CoreError>;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("vault not unlocked — call unlock() first")]
    Locked,

    #[error("a vault already exists on this device; use unlock instead of register")]
    VaultExists,

    #[error("no vault found on this device; register first")]
    NoVault,

    #[error("invalid credentials (wrong username or password)")]
    InvalidCredentials,

    #[error("backup file is corrupted or unsupported: {0}")]
    BadBackup(String),

    #[error("backup decryption failed — wrong username/password or file tampered")]
    BackupDecryptFailed,

    #[error("backup version mismatch: file is {file}, app supports up to {app}")]
    BackupVersion { file: u32, app: u32 },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("cryptography error: {0}")]
    Crypto(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("invalid input: {0}")]
    Invalid(String),

    #[error("{0}")]
    Other(String),
}

impl From<argon2::Error> for CoreError {
    fn from(e: argon2::Error) -> Self {
        CoreError::Crypto(format!("argon2: {e}"))
    }
}

impl From<argon2::password_hash::Error> for CoreError {
    fn from(e: argon2::password_hash::Error) -> Self {
        CoreError::Crypto(format!("argon2 ph: {e}"))
    }
}

impl From<aes_gcm::Error> for CoreError {
    fn from(e: aes_gcm::Error) -> Self {
        CoreError::Crypto(format!("aes-gcm: {e}"))
    }
}

impl From<base64::DecodeError> for CoreError {
    fn from(e: base64::DecodeError) -> Self {
        CoreError::Crypto(format!("base64: {e}"))
    }
}
