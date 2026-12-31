//! CoreSite backend library.
//!
//! The crate is organized as a domain-oriented modular monolith. Each layer
//! exposes only the capabilities intended for use by the other layers.

pub mod application;
pub mod domains;
pub mod infrastructure;
pub mod interface;
