//! Configuration, worker registration payloads, and typed server errors.

use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::ActorPublicKey;
use foundation_core::durable::promises::shared::{CanonicalSigningPayload, PromiseStoreError};
use serde::{Deserialize, Serialize};

/// Operational limits and policy settings for [`crate::promises::PromiseServer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromiseServerConfig {
    /// Rejects `create_task` when no active worker advertises `(action_name, version)`.
    ///
    /// Defaults to `false`.
    pub require_registered_action: bool,
    /// Default and maximum Time To Live (TTL) in milliseconds for a worker registration.
    ///
    /// Defaults to `60_000` milliseconds (60 seconds).
    pub worker_capability_ttl_ms: u64,
    /// Fallback polling interval in milliseconds for `WatchPromise` on backends without push wakeups.
    ///
    /// Defaults to `50` milliseconds.
    pub watch_poll_interval_ms: u64,
    /// Maximum number of active worker registrations tracked by the server.
    ///
    /// Defaults to `1_024`.
    pub max_workers: usize,
    /// Maximum number of `(action_name, version)` pairs allowed in one worker registration.
    ///
    /// Defaults to `256`.
    pub max_capabilities_per_worker: usize,
    /// Maximum byte length of a plain HTTP JavaScript Object Notation (JSON) request body.
    ///
    /// Defaults to `1_048_576` bytes (1 MiB), matching nginx default client body size.
    pub max_json_body_bytes: usize,
}

impl Default for PromiseServerConfig {
    fn default() -> Self {
        Self {
            require_registered_action: false,
            worker_capability_ttl_ms: 60_000,
            watch_poll_interval_ms: 50,
            max_workers: 1_024,
            max_capabilities_per_worker: 256,
            max_json_body_bytes: 1_048_576,
        }
    }
}

impl PromiseServerConfig {
    /// Sets whether `create_task` requires an active registered worker for the target action.
    #[must_use]
    pub const fn with_require_registered_action(mut self, required: bool) -> Self {
        self.require_registered_action = required;
        self
    }

    /// Sets the default and maximum worker capability registration Time To Live (TTL) in milliseconds.
    #[must_use]
    pub const fn with_worker_capability_ttl_ms(mut self, ttl_ms: u64) -> Self {
        self.worker_capability_ttl_ms = ttl_ms;
        self
    }

    /// Sets the fallback polling interval in milliseconds for `WatchPromise`.
    #[must_use]
    pub const fn with_watch_poll_interval_ms(mut self, interval_ms: u64) -> Self {
        self.watch_poll_interval_ms = interval_ms;
        self
    }

    /// Sets the maximum number of tracked worker registrations.
    #[must_use]
    pub const fn with_max_workers(mut self, max_workers: usize) -> Self {
        self.max_workers = max_workers;
        self
    }

    /// Sets the maximum number of `(action_name, version)` capabilities per worker.
    #[must_use]
    pub const fn with_max_capabilities_per_worker(mut self, max_capabilities: usize) -> Self {
        self.max_capabilities_per_worker = max_capabilities;
        self
    }

    /// Sets the maximum byte length for plain HTTP/JSON request bodies.
    #[must_use]
    pub const fn with_max_json_body_bytes(mut self, max_bytes: usize) -> Self {
        self.max_json_body_bytes = max_bytes;
        self
    }
}

/// Signed request payload for worker capability registration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterWorkerPayload {
    /// Logical worker identifier.
    pub worker_id: String,
    /// `(action_name, version)` pairs served by this worker.
    pub capabilities: Vec<(String, String)>,
    /// Optional requested lease Time To Live (TTL) in milliseconds.
    pub ttl_ms: Option<u64>,
}

fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(bytes);
}

fn push_str(out: &mut Vec<u8>, value: &str) {
    push_bytes(out, value.as_bytes());
}

impl CanonicalSigningPayload for RegisterWorkerPayload {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "register_worker:v1");
        push_str(&mut out, &self.worker_id);
        let cap_len = u64::try_from(self.capabilities.len()).unwrap_or(u64::MAX);
        out.extend_from_slice(&cap_len.to_be_bytes());
        for (action_name, version) in &self.capabilities {
            push_str(&mut out, action_name);
            push_str(&mut out, version);
        }
        match self.ttl_ms {
            Some(ms) => {
                out.push(1);
                out.extend_from_slice(&ms.to_be_bytes());
            }
            None => out.push(0),
        }
        out
    }
}

/// Active worker capability registration recorded by [`crate::promises::PromiseServer`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerRegistration {
    /// Logical worker identifier.
    pub worker_id: String,
    /// Verified worker public key.
    pub actor_public_key: ActorPublicKey,
    /// `(action_name, version)` pairs advertised by this worker.
    pub capabilities: Vec<(String, String)>,
    /// Registration timestamp in Coordinated Universal Time (UTC) unix milliseconds.
    pub registered_at_ms: u64,
    /// Expiration timestamp in Coordinated Universal Time (UTC) unix milliseconds.
    pub expires_at_ms: u64,
    /// Optional server-push wakeup endpoint for this worker (for example `do://PROMISE_WORKERS/worker-1`).
    #[serde(default)]
    pub notify_endpoint: Option<String>,
    /// Optional validated dot-delimited worker scope.
    #[serde(default)]
    pub scope: Option<String>,
}

/// Typed errors returned by [`crate::promises::PromiseServer`] and remote helper methods.
#[derive(Clone, Debug, Display, Error, PartialEq, Eq)]
pub enum PromiseServerError {
    /// Underlying [`PromiseStoreError`] from storage or validation.
    #[display("promise store error: {_0}")]
    Store(PromiseStoreError),

    /// No active worker serves `(action_name, version)` while `require_registered_action` is `true`.
    #[display("no active worker registered for action {action_name} version {version}")]
    UnregisteredAction {
        /// Requested action name.
        action_name: String,
        /// Requested action version.
        version: String,
    },

    /// Active worker registry reached `max_workers` or `max_capabilities_per_worker`.
    #[display("worker registration limit exceeded")]
    WorkerLimitExceeded,

    /// Malformed or unsupported request payload.
    #[display("invalid request: {_0}")]
    InvalidRequest(#[error(ignore)] String),
}

impl From<PromiseStoreError> for PromiseServerError {
    fn from(value: PromiseStoreError) -> Self {
        Self::Store(value)
    }
}
