#![forbid(unsafe_code)]

//! Password hashing and verification using Argon2id.

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use rand_core::OsRng;

use crate::error::SecurityError;

/// Argon2id memory cost in KiB for newly generated hashes.
const MEMORY_COST_KIB: u32 = 19 * 1024;

/// Argon2id time cost for newly generated hashes.
const TIME_COST: u32 = 2;

/// Argon2id parallelism for newly generated hashes.
const PARALLELISM: u32 = 1;

/// Expected Argon2id version.
const ARGON2_VERSION: u32 = 19;

/// Maximum accepted length of a stored PHC password hash.
const MAX_STORED_HASH_LENGTH: usize = 256;

/// Minimum accepted encoded salt length.
const MIN_SALT_LENGTH: usize = 4;

/// Maximum accepted encoded salt length.
const MAX_SALT_LENGTH: usize = 64;

/// Minimum accepted password hash output length in bytes.
const MIN_OUTPUT_LENGTH: usize = 10;

/// Maximum accepted password hash output length in bytes.
const MAX_OUTPUT_LENGTH: usize = 64;

/// Maximum accepted memory cost in KiB during verification.
const MAX_VERIFY_MEMORY_KIB: u32 = 64 * 1024;

/// Maximum accepted time cost during verification.
const MAX_VERIFY_TIME_COST: u32 = 4;

/// Maximum accepted parallelism during verification.
const MAX_VERIFY_PARALLELISM: u32 = 4;

/// Result of verifying a password against a stored hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordVerification {
    /// Whether the supplied password matches the stored hash.
    pub verified: bool,

    /// Whether the stored hash should be replaced with a new hash.
    pub needs_rehash: bool,
}

/// Creates an Argon2id instance using the current hashing policy.
fn argon2_instance() -> Result<Argon2<'static>, SecurityError> {
    let params = Params::new(MEMORY_COST_KIB, TIME_COST, PARALLELISM, None)
        .map_err(|_| SecurityError::PasswordHashingFailed)?;

    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

/// Validates the algorithm, version, parameters, salt, and output
/// of a parsed PHC password hash before verification.
fn validate_password_hash(parsed_hash: &PasswordHash<'_>) -> Result<(), SecurityError> {
    if parsed_hash.algorithm.as_str() != "argon2id" {
        return Err(SecurityError::InvalidPasswordHash);
    }

    if parsed_hash.version != Some(ARGON2_VERSION) {
        return Err(SecurityError::InvalidPasswordHash);
    }

    let salt = parsed_hash
        .salt
        .as_ref()
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let salt_length = salt.as_str().len();

    if !(MIN_SALT_LENGTH..=MAX_SALT_LENGTH).contains(&salt_length) {
        return Err(SecurityError::InvalidPasswordHash);
    }

    let output = parsed_hash
        .hash
        .as_ref()
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let output_length = output.as_bytes().len();

    if !(MIN_OUTPUT_LENGTH..=MAX_OUTPUT_LENGTH).contains(&output_length) {
        return Err(SecurityError::InvalidPasswordHash);
    }

    // Accept exactly three parameters: m, t, and p.
    // Reject unknown, duplicated, malformed, or missing parameters.
    let mut has_memory = false;
    let mut has_time = false;
    let mut has_parallelism = false;

    for parameter in parsed_hash.params.as_str().split(',') {
        let (name, value) = parameter
            .split_once('=')
            .ok_or(SecurityError::InvalidPasswordHash)?;

        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(SecurityError::InvalidPasswordHash);
        }

        match name {
            "m" if !has_memory => has_memory = true,
            "t" if !has_time => has_time = true,
            "p" if !has_parallelism => has_parallelism = true,
            _ => return Err(SecurityError::InvalidPasswordHash),
        }
    }

    if !has_memory || !has_time || !has_parallelism {
        return Err(SecurityError::InvalidPasswordHash);
    }

    let memory_cost = parsed_hash
        .params
        .get_decimal("m")
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let time_cost = parsed_hash
        .params
        .get_decimal("t")
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let parallelism = parsed_hash
        .params
        .get_decimal("p")
        .ok_or(SecurityError::InvalidPasswordHash)?;

    if !(MEMORY_COST_KIB..=MAX_VERIFY_MEMORY_KIB).contains(&memory_cost) {
        return Err(SecurityError::InvalidPasswordHash);
    }

    if !(1..=MAX_VERIFY_TIME_COST).contains(&time_cost) {
        return Err(SecurityError::InvalidPasswordHash);
    }

    if !(1..=MAX_VERIFY_PARALLELISM).contains(&parallelism) {
        return Err(SecurityError::InvalidPasswordHash);
    }

    Ok(())
}

/// Hashes a password using Argon2id.
///
/// A cryptographically random salt is generated for every hash.
///
/// # Errors
///
/// Returns an error if password hashing fails.
pub fn hash_password(password: &str) -> Result<String, SecurityError> {
    let argon2 = argon2_instance()?;
    let salt = SaltString::generate(&mut OsRng);

    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| SecurityError::PasswordHashingFailed)
}

/// Verifies a password against a stored Argon2id password hash.
///
/// Returns whether the password matches and whether the stored hash
/// should be replaced with a hash generated using the current policy.
///
/// A rehash is recommended only after successful password verification.
///
/// Hashes outside the accepted algorithm and resource policy
/// are rejected before the expensive verification operation.
///
/// # Errors
///
/// Returns an error if the stored hash is malformed, unsupported,
/// or outside the accepted verification policy.
pub fn verify_password(
    password: &str,
    stored_hash: &str,
) -> Result<PasswordVerification, SecurityError> {
    if stored_hash.len() > MAX_STORED_HASH_LENGTH {
        return Err(SecurityError::InvalidPasswordHash);
    }

    let parsed_hash =
        PasswordHash::new(stored_hash).map_err(|_| SecurityError::InvalidPasswordHash)?;

    validate_password_hash(&parsed_hash)?;

    let memory_cost = parsed_hash
        .params
        .get_decimal("m")
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let time_cost = parsed_hash
        .params
        .get_decimal("t")
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let parallelism = parsed_hash
        .params
        .get_decimal("p")
        .ok_or(SecurityError::InvalidPasswordHash)?;

    let needs_rehash =
        memory_cost != MEMORY_COST_KIB || time_cost != TIME_COST || parallelism != PARALLELISM;

    let argon2 = argon2_instance()?;

    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(PasswordVerification {
            verified: true,
            needs_rehash,
        }),
        Err(argon2::password_hash::Error::Password) => Ok(PasswordVerification {
            verified: false,
            needs_rehash: false,
        }),
        Err(_) => Err(SecurityError::InvalidPasswordHash),
    }
}

#[cfg(test)]
mod tests {
    use super::{PasswordVerification, hash_password, verify_password};

    #[test]
    fn hashes_password_successfully() {
        let hash =
            hash_password("correct horse battery staple").expect("password hashing should succeed");

        assert!(hash.starts_with("$argon2id$"));
    }

    #[test]
    fn generates_a_different_salt_for_each_hash() {
        let first = hash_password("same-password").expect("first hashing should succeed");

        let second = hash_password("same-password").expect("second hashing should succeed");

        assert_ne!(first, second);
    }

    #[test]
    fn verifies_correct_password() {
        let hash = hash_password("correct-password").expect("hashing should succeed");

        let result =
            verify_password("correct-password", &hash).expect("verification should succeed");

        assert_eq!(
            result,
            PasswordVerification {
                verified: true,
                needs_rehash: false,
            }
        );
    }

    #[test]
    fn rejects_incorrect_password() {
        let hash = hash_password("correct-password").expect("hashing should succeed");

        let result =
            verify_password("incorrect-password", &hash).expect("verification should complete");

        assert_eq!(
            result,
            PasswordVerification {
                verified: false,
                needs_rehash: false,
            }
        );
    }

    #[test]
    fn rejects_malformed_hash() {
        assert!(verify_password("password", "invalid-hash").is_err());
    }

    #[test]
    fn rejects_hash_with_wrong_algorithm() {
        let hash = "$scrypt$ln=15,r=8,p=1$c2FsdHNhbHQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_with_excessive_memory_cost() {
        let hash = "$argon2id$v=19$m=65537,t=2,p=1$c2FsdHNhbHQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_with_excessive_time_cost() {
        let hash = "$argon2id$v=19$m=19456,t=5,p=1$c2FsdHNhbHQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_with_excessive_parallelism() {
        let hash = "$argon2id$v=19$m=19456,t=2,p=5$c2FsdHNhbHQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_missing_salt_or_output() {
        let missing_salt = "$argon2id$v=19$m=19456,t=2,p=1";

        let missing_output = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ";

        assert!(verify_password("password", missing_salt).is_err());
        assert!(verify_password("password", missing_output).is_err());
    }

    #[test]
    fn rejects_hash_with_unknown_parameter() {
        let hash = "$argon2id$v=19$m=19456,t=2,p=1,x=10$c2FsdHNhbHQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_with_duplicate_parameter() {
        let hash = "$argon2id$v=19$m=19456,m=19456,t=2,p=1$c2FsdHNhbHQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_with_too_short_salt() {
        let hash = "$argon2id$v=19$m=19456,t=2,p=1$YQ$YWJjZGVmZ2hpamtsbW5vcA";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_with_too_short_output() {
        let hash = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$YWJj";

        assert!(verify_password("password", hash).is_err());
    }

    #[test]
    fn rejects_hash_exceeding_maximum_length() {
        let hash = format!(
            "{}{}",
            "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$",
            "A".repeat(300)
        );

        assert!(verify_password("password", &hash).is_err());
    }

    #[test]
    fn recommends_rehash_for_older_parameters() {
        use argon2::{
            Algorithm, Argon2, Params, Version,
            password_hash::{PasswordHasher, SaltString},
        };
        use rand_core::OsRng;

        let old_params =
            Params::new(19 * 1024, 1, 1, None).expect("old parameters should be valid");

        let old_argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, old_params);

        let salt = SaltString::generate(&mut OsRng);

        let old_hash = old_argon2
            .hash_password(b"correct-password", &salt)
            .expect("old password hashing should succeed")
            .to_string();

        let result = verify_password("correct-password", &old_hash)
            .expect("old password hash should be verified");

        assert!(result.verified);
        assert!(result.needs_rehash);
    }
}
