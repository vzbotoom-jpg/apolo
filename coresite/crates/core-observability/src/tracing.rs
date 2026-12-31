#![forbid(unsafe_code)]

//! Tracing configuration helpers.

use tracing_subscriber::EnvFilter;

use crate::error::ObservabilityError;

/// Builds a tracing environment filter.
pub fn build_filter(directive: &str) -> Result<EnvFilter, ObservabilityError> {
    EnvFilter::try_new(directive).map_err(|_| ObservabilityError::SubscriberAlreadyInitialized)
}
