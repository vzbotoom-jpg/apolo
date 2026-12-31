#![forbid(unsafe_code)]

//! Generic domain error representation.

use thiserror::Error;

/// Errors representing generic domain operation failures.
///
/// Specific domains should define their own detailed errors
/// and convert them to this type only when a shared abstraction
/// is genuinely required.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    /// Requested resource does not exist.
    #[error("resource not found")]
    NotFound,

    /// Operation violates a domain invariant.
    #[error("domain invariant violated: {0}")]
    InvariantViolation(String),

    /// Requested operation is not allowed.
    #[error("operation is not permitted")]
    OperationNotPermitted,

    /// Resource state does not allow the requested operation.
    #[error("invalid resource state: {0}")]
    InvalidState(String),

    /// A conflicting operation has already occurred.
    #[error("operation conflict: {0}")]
    Conflict(String),
}
