#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Observability infrastructure for Apolo applications.
//!
//! Provides structured logging and tracing initialization.
//!
//! This crate must not contain business logic, domain-specific
//! metrics, or sensitive application data.

pub mod config;
pub mod error;
pub mod logging;
pub mod tracing;

pub use config::{LogFormat, ObservabilityConfig};
pub use error::ObservabilityError;
pub use logging::init_observability;
