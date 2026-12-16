//! Shared foundational types for YUNQUE.

use std::io;

/// Errors shared by YUNQUE crates.
#[derive(Debug, thiserror::Error)]
pub enum YunqueError {
    /// An operating-system or network I/O operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// An HTTP client request failed.
    #[error("HTTP error: {0}")]
    Http(String),

    /// A supplied value was invalid.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// An operation could not complete because the requested resource was unavailable.
    #[error("resource unavailable: {0}")]
    Unavailable(String),
}

/// Convenient result type used throughout YUNQUE.
pub type Result<T> = std::result::Result<T, YunqueError>;
