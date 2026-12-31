#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Security primitives for Apolo applications.
//!
//! Provides password hashing, secret handling, and token claims.
//!
//! This crate must not contain:
//! - Organization-specific authorization policies.
//! - Mall or tenant role assignments.
//! - Subscription entitlements.
//! - Business-specific access-control decisions.
//! - HTTP authentication handlers.

pub mod error;
pub mod hashing;
pub mod secrets;
pub mod tokens;

pub use error::SecurityError;
