#![forbid(unsafe_code)]

//! Database connectivity health checks.

use crate::{error::DatabaseError, pool::DatabasePool};

/// Checks whether a database connection can execute a simple query.
///
/// # Errors
///
/// Returns an error when a connection cannot be acquired
/// or the health-check query fails.
pub async fn check_connection(pool: &DatabasePool) -> Result<(), DatabaseError> {
    let mut connection = pool.acquire().await?;

    sqlx::query("SELECT 1").execute(&mut *connection).await?;

    Ok(())
}
