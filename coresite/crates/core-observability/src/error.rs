#![forbid(unsafe_code)]

//! Observability initialization errors.

use thiserror::Error;

/// Errors produced while initializing observability.
#[derive(Debug, Error)]
pub enum ObservabilityError {
    /// The tracing filter directive is invalid.
    #[error("invalid tracing filter directive")]
    InvalidFilter,

    /// Global tracing subscriber could not be installed.
    #[error("failed to initialize global tracing subscriber")]
    SubscriberAlreadyInitialized,
}
