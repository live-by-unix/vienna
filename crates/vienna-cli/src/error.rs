use thiserror::Error;

#[derive(Debug, Error)]
pub enum ViennaError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("engine error: {0}")]
    Engine(String),

    #[error("engine protocol error: {0}")]
    Protocol(String),

    #[error("integration error: {0}")]
    Integration(String),

    #[error("not configured: {0}")]
    NotConfigured(String),

    #[error("authentication required: {0}")]
    AuthRequired(String),

    #[error("network error: {0}")]
    Network(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, ViennaError>;

/// Process exit codes, kept stable for scripting.
pub mod exit {
    pub const OK: i32 = 0;
    pub const ERROR: i32 = 1;
    pub const USAGE: i32 = 2;
    pub const NOT_CONFIGURED: i32 = 3;
    pub const ENGINE_FAILURE: i32 = 4;
}
