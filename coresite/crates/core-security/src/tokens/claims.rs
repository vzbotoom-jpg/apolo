#![forbid(unsafe_code)]

//! Standard JWT claims and validation.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// JWT audience claim.
///
/// Supports both a single audience string and multiple audiences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Audience {
    /// A single intended recipient.
    Single(String),

    /// Multiple intended recipients.
    Multiple(Vec<String>),
}

/// Errors produced when validating JWT claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ClaimsValidationError {
    /// Subject is empty or contains only whitespace.
    #[error("subject must not be empty")]
    EmptySubject,

    /// Issuer is empty or contains only whitespace.
    #[error("issuer must not be empty")]
    EmptyIssuer,

    /// Token identifier is empty or contains only whitespace.
    #[error("token identifier must not be empty")]
    EmptyTokenId,

    /// Audience is empty.
    #[error("audience must contain at least one recipient")]
    EmptyAudience,

    /// An audience value is empty or contains only whitespace.
    #[error("audience values must not be empty")]
    EmptyAudienceValue,

    /// Audience contains duplicate recipients.
    #[error("audience must not contain duplicate recipients")]
    DuplicateAudience,

    /// Expiration must be later than issuance.
    #[error("expiration must be later than issuance")]
    InvalidExpiration,

    /// Issuance time exceeds the allowed clock skew.
    #[error("issued-at time is in the future beyond allowed clock skew")]
    IssuedAtInFuture,

    /// Token has expired beyond the allowed clock skew.
    #[error("token has expired")]
    Expired,
}

impl Audience {
    /// Returns an iterator over all audience values without allocating.
    pub fn values(&self) -> impl Iterator<Item = &str> {
        let values: &[String] = match self {
            Self::Single(value) => std::slice::from_ref(value),
            Self::Multiple(values) => values.as_slice(),
        };

        values.iter().map(String::as_str)
    }

    /// Checks whether the audience contains the given value.
    pub fn contains(&self, expected: &str) -> bool {
        self.values().any(|value| value == expected)
    }

    /// Validates audience values.
    ///
    /// Empty values and duplicate recipients are rejected.
    pub fn validate(&self) -> Result<(), ClaimsValidationError> {
        let mut seen = HashSet::new();
        let mut count = 0;

        for value in self.values() {
            if value.trim().is_empty() {
                return Err(ClaimsValidationError::EmptyAudienceValue);
            }

            if !seen.insert(value) {
                return Err(ClaimsValidationError::DuplicateAudience);
            }

            count += 1;
        }

        if count == 0 {
            return Err(ClaimsValidationError::EmptyAudience);
        }

        Ok(())
    }
}

/// Standard JWT claims used by application authentication.
///
/// Authorization roles and permissions are deliberately excluded.
/// They must be resolved through the current authorization context.
///
/// Deserialization does not automatically validate claims.
/// Call [`TokenClaims::validate_at`] before trusting deserialized claims.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenClaims {
    /// Subject identifier.
    pub sub: String,

    /// Token issuer.
    pub iss: String,

    /// Token audience.
    pub aud: Audience,

    /// Token expiration time in Unix seconds.
    pub exp: u64,

    /// Token issued-at time in Unix seconds.
    pub iat: u64,

    /// Token identifier used for tracking or revocation.
    pub jti: String,
}

impl TokenClaims {
    /// Validates claim structure and temporal consistency.
    ///
    /// `now` is the current Unix timestamp in seconds.
    /// `clock_skew` is the maximum permitted clock difference in seconds.
    ///
    /// Expiration is exclusive: a token is expired when
    /// `exp <= now - clock_skew`.
    pub fn validate_at(&self, now: u64, clock_skew: u64) -> Result<(), ClaimsValidationError> {
        if self.sub.trim().is_empty() {
            return Err(ClaimsValidationError::EmptySubject);
        }

        if self.iss.trim().is_empty() {
            return Err(ClaimsValidationError::EmptyIssuer);
        }

        if self.jti.trim().is_empty() {
            return Err(ClaimsValidationError::EmptyTokenId);
        }

        self.aud.validate()?;

        if self.exp <= self.iat {
            return Err(ClaimsValidationError::InvalidExpiration);
        }

        if self.iat > now.saturating_add(clock_skew) {
            return Err(ClaimsValidationError::IssuedAtInFuture);
        }

        if self.exp <= now.saturating_sub(clock_skew) {
            return Err(ClaimsValidationError::Expired);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Audience, ClaimsValidationError, TokenClaims};

    fn valid_claims() -> TokenClaims {
        TokenClaims {
            sub: "user-123".to_owned(),
            iss: "https://auth.coresite.example".to_owned(),
            aud: Audience::Multiple(vec![
                "coresite-api".to_owned(),
                "coresite-workspace".to_owned(),
            ]),
            exp: 2_000,
            iat: 1_000,
            jti: "token-123".to_owned(),
        }
    }

    #[test]
    fn serializes_single_audience_as_string() {
        let audience = Audience::Single("coresite-api".to_owned());

        let json = serde_json::to_string(&audience).expect("audience serialization should succeed");

        assert_eq!(json, r#""coresite-api""#);
    }

    #[test]
    fn serializes_multiple_audiences_as_array() {
        let audience = Audience::Multiple(vec![
            "coresite-api".to_owned(),
            "coresite-workspace".to_owned(),
        ]);

        let json = serde_json::to_string(&audience).expect("audience serialization should succeed");

        assert_eq!(json, r#"["coresite-api","coresite-workspace"]"#);
    }

    #[test]
    fn deserializes_single_audience() {
        let audience: Audience =
            serde_json::from_str(r#""coresite-api""#).expect("single audience should deserialize");

        assert_eq!(audience, Audience::Single("coresite-api".to_owned()));
    }

    #[test]
    fn deserializes_multiple_audiences() {
        let audience: Audience = serde_json::from_str(r#"["coresite-api","coresite-workspace"]"#)
            .expect("multiple audiences should deserialize");

        assert_eq!(
            audience,
            Audience::Multiple(vec![
                "coresite-api".to_owned(),
                "coresite-workspace".to_owned(),
            ])
        );
    }

    #[test]
    fn checks_audience_membership() {
        let audience = Audience::Multiple(vec![
            "coresite-api".to_owned(),
            "coresite-workspace".to_owned(),
        ]);

        assert!(audience.contains("coresite-api"));
        assert!(!audience.contains("coresite-worker"));
    }

    #[test]
    fn returns_audience_values_without_changing_them() {
        let audience = Audience::Multiple(vec![
            "coresite-api".to_owned(),
            "coresite-workspace".to_owned(),
        ]);

        let values: Vec<&str> = audience.values().collect();

        assert_eq!(values, vec!["coresite-api", "coresite-workspace"]);
    }

    #[test]
    fn accepts_valid_single_audience() {
        assert!(
            Audience::Single("coresite-api".to_owned())
                .validate()
                .is_ok()
        );
    }

    #[test]
    fn rejects_empty_single_audience() {
        assert_eq!(
            Audience::Single(String::new()).validate(),
            Err(ClaimsValidationError::EmptyAudienceValue)
        );
    }

    #[test]
    fn rejects_empty_audience_array() {
        assert_eq!(
            Audience::Multiple(vec![]).validate(),
            Err(ClaimsValidationError::EmptyAudience)
        );
    }

    #[test]
    fn rejects_blank_audience_value() {
        assert_eq!(
            Audience::Multiple(vec!["coresite-api".to_owned(), "  ".to_owned()]).validate(),
            Err(ClaimsValidationError::EmptyAudienceValue)
        );
    }

    #[test]
    fn rejects_duplicate_audience_values() {
        assert_eq!(
            Audience::Multiple(vec!["coresite-api".to_owned(), "coresite-api".to_owned(),])
                .validate(),
            Err(ClaimsValidationError::DuplicateAudience)
        );
    }

    #[test]
    fn accepts_valid_claims() {
        assert!(valid_claims().validate_at(1_500, 0).is_ok());
    }

    #[test]
    fn rejects_empty_subject() {
        let mut claims = valid_claims();
        claims.sub = "  ".to_owned();

        assert_eq!(
            claims.validate_at(1_500, 0),
            Err(ClaimsValidationError::EmptySubject)
        );
    }

    #[test]
    fn rejects_empty_issuer() {
        let mut claims = valid_claims();
        claims.iss.clear();

        assert_eq!(
            claims.validate_at(1_500, 0),
            Err(ClaimsValidationError::EmptyIssuer)
        );
    }

    #[test]
    fn rejects_empty_token_identifier() {
        let mut claims = valid_claims();
        claims.jti.clear();

        assert_eq!(
            claims.validate_at(1_500, 0),
            Err(ClaimsValidationError::EmptyTokenId)
        );
    }

    #[test]
    fn rejects_invalid_expiration_order() {
        let mut claims = valid_claims();
        claims.exp = claims.iat;

        assert_eq!(
            claims.validate_at(1_500, 0),
            Err(ClaimsValidationError::InvalidExpiration)
        );
    }

    #[test]
    fn rejects_issued_at_beyond_clock_skew() {
        let claims = valid_claims();

        assert_eq!(
            claims.validate_at(900, 50),
            Err(ClaimsValidationError::IssuedAtInFuture)
        );
    }

    #[test]
    fn accepts_issued_at_within_clock_skew() {
        let mut claims = valid_claims();
        claims.iat = 1_050;
        claims.exp = 2_000;

        assert!(claims.validate_at(1_000, 50).is_ok());
    }

    #[test]
    fn rejects_token_expired_at_exact_boundary() {
        let mut claims = valid_claims();
        claims.exp = 1_500;

        assert_eq!(
            claims.validate_at(1_500, 0),
            Err(ClaimsValidationError::Expired)
        );
    }

    #[test]
    fn accepts_token_within_expiration_clock_skew() {
        let mut claims = valid_claims();
        claims.exp = 1_450;

        assert!(claims.validate_at(1_500, 100).is_ok());
    }

    #[test]
    fn rejects_token_expired_beyond_clock_skew() {
        let mut claims = valid_claims();
        claims.exp = 1_399;

        assert_eq!(
            claims.validate_at(1_500, 100),
            Err(ClaimsValidationError::Expired)
        );
    }

    #[test]
    fn accepts_exact_issued_at_clock_skew_boundary() {
        let mut claims = valid_claims();
        claims.iat = 1_050;
        claims.exp = 2_000;

        assert!(claims.validate_at(1_000, 50).is_ok());
    }
}
