//! Consolidated `SignalR` Durable Object (DO) hibernation helpers.
//!
//! [`SignalrAttachment`] persists `SignalR` handshake completion, negotiated
//! protocol, user identity, and group memberships across Cloudflare Durable
//! Object hibernation evictions.

use serde::{Deserialize, Serialize};

use crate::hibernation::{HibernatingState, HibernatingWsHub, HibernationError};

/// Per-connection `SignalR` state stored as a hibernating WebSocket attachment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignalrAttachment {
    /// `SignalR` connection identifier.
    pub connection_id: String,
    /// Negotiated hub protocol name (for example `"json"` or `"messagepack"`).
    pub protocol: String,
    /// Negotiated hub protocol version.
    pub protocol_version: u32,
    /// True once the `SignalR` handshake frame has succeeded.
    pub handshake_complete: bool,
    /// `SignalR` groups joined by this connection.
    pub groups: Vec<String>,
    /// Optional authenticated user identifier.
    pub user_id: Option<String>,
}

impl SignalrAttachment {
    /// Create a pending `SignalR` attachment before handshake completion.
    #[must_use]
    pub fn pending(connection_id: impl Into<String>) -> Self {
        Self {
            connection_id: connection_id.into(),
            protocol: String::new(),
            protocol_version: 0,
            handshake_complete: false,
            groups: Vec::new(),
            user_id: None,
        }
    }

    /// Mark the `SignalR` handshake complete with the negotiated protocol and version.
    pub fn complete_handshake(&mut self, protocol: impl Into<String>, version: u32) {
        self.protocol = protocol.into();
        self.protocol_version = version;
        self.handshake_complete = true;
    }

    /// Add `group` if not already present.
    pub fn join_group(&mut self, group: impl Into<String>) {
        let name = group.into();
        if !self.groups.contains(&name) {
            self.groups.push(name);
        }
    }

    /// Remove `group` if present.
    pub fn leave_group(&mut self, group: &str) {
        self.groups.retain(|g| g != group);
    }
}

/// Type alias for a hibernating WebSocket hub carrying [`SignalrAttachment`].
pub type SignalrWsHub<'a, S> = HibernatingWsHub<'a, S, SignalrAttachment>;

/// Broadcast a `SignalR` text frame to all sockets tagged with `group`.
///
/// # Errors
/// Returns [`HibernationError`] when sending to any matching socket fails.
pub fn broadcast_signalr_group<S: HibernatingState>(
    hub: &SignalrWsHub<'_, S>,
    group: &str,
    frame: &str,
) -> Result<usize, HibernationError> {
    hub.broadcast_text_tagged(group, frame)
}
