#![forbid(unsafe_code)]

//! Generic result alias.

use crate::DomainError;

/// Result type for operations using the generic domain error.
pub type CoreResult<T> = Result<T, DomainError>;
