//! Application layer: use cases, orchestration, and provider-owned ports.
//!
//! This layer depends on domain concepts and abstractions, never on transport
//! frameworks or concrete infrastructure adapters.

pub mod ports;
pub mod use_cases;
