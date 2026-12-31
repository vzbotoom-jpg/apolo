#![forbid(unsafe_code)]

//! Database connection configuration.

use std::time::Duration;

use thiserror::Error;

/// Database configuration.
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    /// MySQL connection URL.
    pub url: String,

    /// Maximum number of connections in the pool.
    pub max_connections: u32,

    /// Minimum number of idle connections maintained by the pool.
    pub min_connections: u32,

    /// Maximum time spent acquiring a connection.
    pub acquire_timeout: Duration,

    /// Maximum lifetime of a connection.
    pub max_lifetime: Duration,

    /// Maximum idle duration of a connection.
    pub idle_timeout: Duration,
}

impl DatabaseConfig {
    /// Creates a database configuration.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            max_connections: 20,
            min_connections: 2,
            acquire_timeout: Duration::from_secs(5),
            max_lifetime: Duration::from_secs(30 * 60),
            idle_timeout: Duration::from_secs(10 * 60),
        }
    }

    /// Validates database configuration.
    pub fn validate(&self) -> Result<(), DatabaseConfigError> {
        if self.url.trim().is_empty() {
            return Err(DatabaseConfigError::EmptyUrl);
        }

        if self.max_connections == 0 {
            return Err(DatabaseConfigError::ZeroMaxConnections);
        }

        if self.min_connections > self.max_connections {
            return Err(DatabaseConfigError::InvalidConnectionRange);
        }

        if self.acquire_timeout.is_zero() {
            return Err(DatabaseConfigError::ZeroAcquireTimeout);
        }

        if self.max_lifetime.is_zero() {
            return Err(DatabaseConfigError::ZeroMaxLifetime);
        }

        if self.idle_timeout.is_zero() {
            return Err(DatabaseConfigError::ZeroIdleTimeout);
        }

        Ok(())
    }
}

/// Database configuration validation errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DatabaseConfigError {
    /// Connection URL is empty.
    #[error("database URL cannot be empty")]
    EmptyUrl,

    /// Maximum connection count is zero.
    #[error("maximum connections must be greater than zero")]
    ZeroMaxConnections,

    /// Minimum connections exceed maximum connections.
    #[error("minimum connections cannot exceed maximum connections")]
    InvalidConnectionRange,

    /// Acquire timeout is zero.
    #[error("acquire timeout must be greater than zero")]
    ZeroAcquireTimeout,

    /// Maximum connection lifetime is zero.
    #[error("maximum connection lifetime must be greater than zero")]
    ZeroMaxLifetime,

    /// Idle timeout is zero.
    #[error("idle timeout must be greater than zero")]
    ZeroIdleTimeout,
}
