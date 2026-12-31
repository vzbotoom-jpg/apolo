#![forbid(unsafe_code)]

//! Token-related data structures.

pub mod claims;

pub use claims::{Audience, TokenClaims};
