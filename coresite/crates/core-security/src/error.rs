#![forbid(unsafe_code)]

//! Security operation errors.

use thiserror::Error;

/// Errors produced by security primitives.
#[derive(Debug, Error)]
pub enum SecurityError {
    /// Password hashing operation failed.
    #[error("password hashing failed")]
    PasswordHashingFailed,

    /// Stored password hash is invalid or cannot be parsed.
    #[error("invalid password hash")]
    InvalidPasswordHash,

    /// Token validation operation failed.
    #[error("token validation failed")]
    TokenValidationFailed,
}
