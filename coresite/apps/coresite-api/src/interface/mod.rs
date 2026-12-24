//! Inbound interfaces such as HTTP handlers and transport DTOs.
//!
//! Interface code delegates to application use cases and must not access
//! persistence implementations directly.

pub mod http;
