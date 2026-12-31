#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Database infrastructure for CoreSite.
//!
//! This crate provides MySQL connection-pool construction,
//! connection health checks, and database configuration.
//!
//! It must not contain domain entities, business rules,
//! domain repositories, or cross-domain data access policies.

pub mod config;
pub mod connection;
pub mod error;
pub mod health;
pub mod pool;

pub use config::DatabaseConfig;
pub use connection::connect;
pub use error::DatabaseError;
pub use health::check_connection;
pub use pool::DatabasePool;
