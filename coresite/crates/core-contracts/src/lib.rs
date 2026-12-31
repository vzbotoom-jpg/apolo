#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Shared technical contracts for the CoreSite application.
//!
//! This crate contains stable data structures used at explicit
//! integration boundaries.
//!
//! It must not contain domain implementations, database repositories,
//! HTTP handlers, or application-specific business workflows.

pub mod events;
pub mod identifiers;
pub mod integration;
pub mod metadata;

pub use identifiers::{CorrelationId, EventId, OrganizationId, TenantId};
pub use metadata::EventMetadata;
