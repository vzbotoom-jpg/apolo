#![forbid(unsafe_code)]

//! Explicit integration-boundary contracts.
//!
//! Domain-specific request and response structures should be defined
//! in the domain that owns the relevant capability.
//!
//! This module is reserved for contracts that genuinely need to be
//! shared across independent application boundaries.
