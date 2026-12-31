#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Configuration loading utilities for Apolo applications.
//!
//! This crate provides generic configuration loading mechanisms.
//! Application-specific configuration structures should be defined
//! by the application or crate that owns them.

pub mod sources;

pub use sources::environment::load_from_environment;
