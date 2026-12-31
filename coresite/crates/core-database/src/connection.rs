#![forbid(unsafe_code)]

//! Database connection-pool construction.

use sqlx::mysql::MySqlPoolOptions;

use crate::{config::DatabaseConfig, error::DatabaseError, pool::DatabasePool};

/// Creates a MySQL connection pool.
///
/// Configuration is validated before a connection is attempted.
///
/// # Errors
///
/// Returns an error if the configuration is invalid or SQLx
/// cannot establish the connection pool.
pub async fn connect(config: &DatabaseConfig) -> Result<DatabasePool, DatabaseError> {
    config.validate()?;

    let pool = MySqlPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(config.acquire_timeout)
        .max_lifetime(Some(config.max_lifetime))
        .idle_timeout(Some(config.idle_timeout))
        .connect(&config.url)
        .await?;

    Ok(pool)
}
