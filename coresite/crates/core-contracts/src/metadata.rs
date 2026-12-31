#![forbid(unsafe_code)]

//! Metadata shared by integration events.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::identifiers::{CorrelationId, EventId};

/// Common metadata attached to an integration event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventMetadata {
    /// Unique event identifier.
    pub event_id: EventId,

    /// Event schema name.
    pub event_type: String,

    /// Event schema version.
    pub event_version: u16,

    /// Time when the event was created.
    pub occurred_at: DateTime<Utc>,

    /// Identifier connecting related operations.
    pub correlation_id: CorrelationId,

    /// Name of the domain that produced the event.
    pub source: String,
}

impl EventMetadata {
    /// Creates event metadata.
    pub fn new(
        event_id: EventId,
        event_type: impl Into<String>,
        event_version: u16,
        occurred_at: DateTime<Utc>,
        correlation_id: CorrelationId,
        source: impl Into<String>,
    ) -> Self {
        Self {
            event_id,
            event_type: event_type.into(),
            event_version,
            occurred_at,
            correlation_id,
            source: source.into(),
        }
    }
}
