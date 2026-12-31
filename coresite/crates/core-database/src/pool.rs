#![forbid(unsafe_code)]

//! MySQL connection-pool abstraction.

use sqlx::MySqlPool;

/// Shared database connection pool.
pub type DatabasePool = MySqlPool;
