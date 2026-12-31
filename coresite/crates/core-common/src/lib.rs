#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Common, domain-neutral utilities for the Apolo ecosystem.
//!
//! This crate must remain lightweight and must not contain:
//! - Business rules.
//! - Domain-specific entities.
//! - Database implementations.
//! - HTTP or framework-specific types.
//! - Authentication or authorization policies.

pub mod collections;
pub mod constants;
pub mod extensions;
pub mod utilities;
