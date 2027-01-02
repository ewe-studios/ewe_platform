//! Consolidated Sandbox Durable Object (DO) session helpers.

use serde::{Deserialize, Serialize};

use crate::d1_sessions::{D1Constraint, D1SessionConfig};

/// Configuration for a Sandbox Durable Object backed by D1 sessions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxDoConfig {
    /// Namespace prefix for sandbox state rows.
    pub namespace: String,
    /// D1 session configuration for read-your-writes consistency.
    pub d1_session: D1SessionConfig,
}

impl Default for SandboxDoConfig {
    fn default() -> Self {
        Self {
            namespace: "sandbox".to_string(),
            d1_session: D1SessionConfig::new().with_default_constraint(D1Constraint::FirstPrimary),
        }
    }
}

/// Serializable reference to a sandbox session stored in a Durable Object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxSessionRef {
    /// Sandbox instance identifier.
    pub sandbox_id: String,
    /// Latest D1 bookmark associated with this sandbox session.
    pub bookmark: Option<String>,
}
