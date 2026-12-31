#![forbid(unsafe_code)]

//! Global tracing subscriber initialization.

use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::{LogFormat, ObservabilityConfig},
    error::ObservabilityError,
};

/// Initializes the global observability subscriber.
///
/// This function should be called once during application startup,
/// before spawning application tasks.
///
/// # Errors
///
/// Returns an error if the filter is invalid or another global
/// subscriber has already been installed.
pub fn init_observability(config: &ObservabilityConfig) -> Result<(), ObservabilityError> {
    let filter =
        EnvFilter::try_new(&config.filter).map_err(|_| ObservabilityError::InvalidFilter)?;

    let registry = tracing_subscriber::registry().with(filter);

    match config.format {
        LogFormat::Pretty => {
            registry
                .with(tracing_subscriber::fmt::layer().pretty())
                .try_init()
                .map_err(|_| ObservabilityError::SubscriberAlreadyInitialized)?;
        }

        LogFormat::Json => {
            registry
                .with(tracing_subscriber::fmt::layer().json())
                .try_init()
                .map_err(|_| ObservabilityError::SubscriberAlreadyInitialized)?;
        }
    }

    Ok(())
}
