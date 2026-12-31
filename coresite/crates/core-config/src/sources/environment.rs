#![forbid(unsafe_code)]

//! Environment-variable configuration source.

use config::{Config, ConfigError, Environment};
use serde::de::DeserializeOwned;

/// Loads a typed configuration structure from environment variables.
///
/// Environment variables must use the provided prefix.
///
/// Nested configuration fields use double underscores as separators.
///
/// For example:
///
/// ```text
/// CORESITE__APP__NAME=CoreSite
/// CORESITE__HTTP__PORT=8080
/// CORESITE__DATABASE__MAX_CONNECTIONS=20
/// ```
///
/// The corresponding Rust structure may contain nested fields:
///
/// ```rust,ignore
/// #[derive(serde::Deserialize)]
/// struct AppConfig {
///     app: AppSettings,
///     http: HttpSettings,
///     database: DatabaseSettings,
/// }
/// ```
///
/// # Arguments
///
/// * `prefix` - Environment-variable prefix, such as `CORESITE`.
///
/// # Errors
///
/// Returns an error if configuration cannot be built or deserialized.
///
/// # Example
///
/// ```rust,ignore
/// let settings: AppConfig =
///     core_config::load_from_environment("CORESITE")?;
/// ```
pub fn load_from_environment<T>(prefix: &str) -> Result<T, ConfigError>
where
    T: DeserializeOwned,
{
    Config::builder()
        .add_source(
            Environment::with_prefix(prefix)
                .separator("__")
                .try_parsing(true),
        )
        .build()?
        .try_deserialize()
}
