#![forbid(unsafe_code)]

//! Database infrastructure errors.

use thiserror::Error;

/// Errors produced by database infrastructure.
#[derive(Debug, Error)]
pub enum DatabaseError {
    /// Invalid database configuration.
    #[error("invalid database configuration: {0}")]
    InvalidConfiguration(#[from] crate::config::DatabaseConfigError),

    /// SQLx database operation failed.
    #[error("database operation failed")]
    Sqlx(#[from] sqlx::Error),
}
