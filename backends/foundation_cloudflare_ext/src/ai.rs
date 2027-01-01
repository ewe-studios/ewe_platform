//! Consolidated Artificial Intelligence (AI) Durable Object (DO) hibernation helpers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::hibernation::{HibernatingState, HibernatingWsHub};

/// Typed WebSocket hibernation attachment for an AI agent session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiSessionAttachment {
    /// Stable AI session identifier.
    pub session_id: String,
    /// Active model identifier for this session.
    pub model: String,
    /// Completed conversation turn count.
    pub turn_count: u32,
    /// Custom per-session metadata preserved across hibernation.
    pub metadata: BTreeMap<String, String>,
}

/// Type alias for a hibernating WebSocket hub carrying [`AiSessionAttachment`].
pub type AiWsHub<'a, S> = HibernatingWsHub<'a, S, AiSessionAttachment>;

/// Construct a default [`AiWsHub`] over a [`HibernatingState`].
#[must_use]
pub fn ai_hub<S: HibernatingState>(state: &S) -> AiWsHub<'_, S> {
    HibernatingWsHub::new(state)
}
