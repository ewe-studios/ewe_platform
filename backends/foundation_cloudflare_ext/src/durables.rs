//! Consolidated Durable Streams and Durable Promises helpers over D1 sessions.

use serde::{Deserialize, Serialize};

use crate::d1_sessions::{D1Constraint, D1SessionConfig};

/// Durable Stream offset checkpoint persisted alongside a D1 session bookmark.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DurableStreamCheckpoint {
    /// Stream identifier.
    pub stream_id: String,
    /// Last acknowledged stream sequence offset.
    pub offset: u64,
    /// D1 session bookmark at the time of the checkpoint.
    pub bookmark: Option<String>,
}

/// Default D1 session configuration for Durable Object state consistency.
#[must_use]
pub fn durable_d1_config() -> D1SessionConfig {
    D1SessionConfig::new().with_default_constraint(D1Constraint::FirstPrimary)
}
