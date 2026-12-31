#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Minimal architectural primitives for CoreSite.
//!
//! This crate contains generic types shared by application domains.
//!
//! It must not contain:
//! - Domain-specific entities or value objects.
//! - Database implementations.
//! - HTTP framework types.
//! - Authentication or authorization policies.
//! - Application workflows.

pub mod errors;
pub mod pagination;
pub mod result;

pub use errors::DomainError;
pub use pagination::PageRequest;
pub use result::CoreResult;
