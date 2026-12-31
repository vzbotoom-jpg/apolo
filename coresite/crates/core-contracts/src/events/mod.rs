#![forbid(unsafe_code)]

//! Shared event contract definitions.

use serde::{Deserialize, Serialize};

use crate::metadata::EventMetadata;

/// Envelope containing an integration event and its metadata.
///
/// `T` represents the event payload owned by the producing domain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventEnvelope<T> {
    /// Event metadata.
    pub metadata: EventMetadata,

    /// Event payload.
    pub payload: T,
}

impl<T> EventEnvelope<T> {
    /// Creates a new event envelope.
    pub const fn new(metadata: EventMetadata, payload: T) -> Self {
        Self { metadata, payload }
    }

    /// Consumes the envelope and returns its payload.
    pub fn into_payload(self) -> T {
        self.payload
    }
}
