#![forbid(unsafe_code)]

//! Observability configuration.

/// Output format for application logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// Human-readable formatted logs.
    Pretty,

    /// Structured JSON logs.
    Json,
}

/// Configuration for application observability.
#[derive(Debug, Clone)]
pub struct ObservabilityConfig {
    /// Tracing filter directive.
    pub filter: String,

    /// Selected output format.
    pub format: LogFormat,
}

impl Default for ObservabilityConfig {
    fn default() -> Self {
        Self {
            filter: "info".to_owned(),
            format: LogFormat::Json,
        }
    }
}
