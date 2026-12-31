#![forbid(unsafe_code)]

//! Password hashing utilities.

pub mod password;

pub use password::{PasswordVerification, hash_password, verify_password};
