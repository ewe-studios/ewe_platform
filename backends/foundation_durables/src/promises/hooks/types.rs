//! Core types, configuration, signals, and traits for `PromiseServer` hooks.

use crate::promises::core::PromiseServerError;
use crate::promises::hooks::handle::PromiseServerHandle;
use crate::promises::hooks::streams::DurableEventStreams;
use core::future::Future;
use core::pin::Pin;
use core::time::Duration;
use derive_more::{Display, Error};
use foundation_core::durable::promises::shared::{
    ApprovalRequest, AuditEventType, PromiseAuditEvent, PromiseId, PromiseStatus, QuarantineAlert,
};
use foundation_core::durable::streams::shared::{ReadLimit, StreamName, StreamOffset};
use foundation_core::valtron::{EventQueue, QueueReadiness};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Errors returned during hook validation, attachment, stream access, or event handling.
#[derive(Debug, Display, Error)]
pub enum HookError {
    /// Subscription target or prefix failed validation.
    #[display("invalid hook subscription: {_0}")]
    InvalidSubscription(#[error(not(source))] String),
    /// Durable event stream operation failed.
    #[display("hook stream error: {_0}")]
    Stream(#[error(not(source))] String),
    /// Underlying promise server call failed.
    #[display("hook server error: {_0}")]
    Server(PromiseServerError),
    /// Hook failed while loading an offset or handling a batch.
    #[display("hook handler error: {_0}")]
    Handler(#[error(not(source))] String),
    /// Valtron task scheduling failed during hook attachment.
    #[display("hook runtime error: {_0}")]
    Runtime(#[error(not(source))] String),
    /// `attach_hooks` was already called on this `PromiseServer` instance.
    #[display("hooks are already attached to this PromiseServer")]
    AlreadyAttached,
}

impl From<PromiseServerError> for HookError {
    fn from(err: PromiseServerError) -> Self {
        Self::Server(err)
    }
}

/// Configurable limits for server hooks and notification queues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookConfig {
    /// Bounded capacity of each hook's Valtron [`EventQueue`] notification buffer (defaults to `256`).
    pub notification_queue_capacity: usize,
    /// Maximum number of distinct registered `PrefixStream` targets (defaults to `256`).
    pub max_prefix_streams: usize,
    /// Default maximum chunks read per batch by [`StreamEventHook`] (defaults to `64`).
    pub default_batch_chunks: usize,
    /// Default maximum bytes read per batch by [`StreamEventHook`] (defaults to `1_048_576`, 1 mebibyte,
    /// matching nginx default `client_max_body_size`).
    pub default_batch_bytes: usize,
    /// Retry delay after a transient stream read or `on_batch` error (defaults to `500` milliseconds).
    pub error_backoff: Duration,
}

impl Default for HookConfig {
    fn default() -> Self {
        Self {
            notification_queue_capacity: 256,
            max_prefix_streams: 256,
            default_batch_chunks: 64,
            default_batch_bytes: 1_048_576,
            error_backoff: Duration::from_millis(500),
        }
    }
}

impl HookConfig {
    /// Sets the bounded capacity of each hook notification queue.
    ///
    /// Values less than `1` clamp to `1`.
    #[must_use]
    pub const fn with_notification_queue_capacity(mut self, capacity: usize) -> Self {
        self.notification_queue_capacity = if capacity == 0 { 1 } else { capacity };
        self
    }

    /// Sets the maximum number of distinct registered `PrefixStream` targets.
    ///
    /// Values less than `1` clamp to `1`.
    #[must_use]
    pub const fn with_max_prefix_streams(mut self, max_streams: usize) -> Self {
        self.max_prefix_streams = if max_streams == 0 { 1 } else { max_streams };
        self
    }

    /// Sets the default maximum chunks read per batch by [`StreamEventHook`].
    ///
    /// Values less than `1` clamp to `1`.
    #[must_use]
    pub const fn with_default_batch_chunks(mut self, chunks: usize) -> Self {
        self.default_batch_chunks = if chunks == 0 { 1 } else { chunks };
        self
    }

    /// Sets the default maximum bytes read per batch by [`StreamEventHook`].
    ///
    /// Values less than `1` clamp to `1`.
    #[must_use]
    pub const fn with_default_batch_bytes(mut self, bytes: usize) -> Self {
        self.default_batch_bytes = if bytes == 0 { 1 } else { bytes };
        self
    }

    /// Sets the retry delay after a transient stream read or `on_batch` error.
    #[must_use]
    pub const fn with_error_backoff(mut self, backoff: Duration) -> Self {
        self.error_backoff = backoff;
        self
    }
}

/// Explicit subscription target for a [`ServerHook`] or [`StreamEventHook`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum HookSubscription {
    /// Subscribes to the standard `"audit"` durable event stream.
    AuditStream,
    /// Subscribes to the standard `"quarantine"` durable event stream.
    QuarantineStream,
    /// Subscribes to the standard `"approval-requests"` durable event stream.
    ApprovalRequestsStream,
    /// Subscribes to a named durable stream fed by promises matching `prefix`.
    PrefixStream {
        /// Durable stream name receiving matching lifecycle events.
        stream_name: StreamName,
        /// Non-empty normalized prefix matching `PromiseName` grammar
        /// (for example `"orders.*"`, `"orders"`, or `"orders.eu::*"`).
        /// Empty strings, embedded whitespace, bare `"*"`, and `"task::*"` are rejected.
        prefix: String,
    },
    /// Runs background work with no event stream subscription (for example audit pruning).
    BackgroundOnly,
}

/// Lifecycle event emitted to matching `PrefixStream` targets on promise and task transitions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromiseLifecycleEvent {
    /// Audit sequence number of the underlying persisted audit row.
    pub seq: u64,
    /// Transition kind (same vocabulary as [`AuditEventType`]).
    pub event_type: AuditEventType,
    /// Promise identifier.
    pub promise_id: PromiseId,
    /// Normalized promise unique name used for prefix matching.
    pub unique_name: String,
    /// Normalized workflow root scope.
    pub root_scope: String,
    /// Action name.
    pub action_name: String,
    /// Action version.
    pub version: String,
    /// Post-transition promise status.
    pub status: PromiseStatus,
    /// Optional flat ancestry group identifier.
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Event timestamp in Coordinated Universal Time (UTC) Unix milliseconds.
    pub occurred_at: u64,
}

/// Typed event persisted as JavaScript Object Notation (JSON) chunks in `PromiseServer` durable event streams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload", rename_all = "snake_case")]
pub enum ServerEvent {
    /// Append-only audit event written to the `"audit"` stream.
    Audit(PromiseAuditEvent),
    /// Quarantine state transition or rejection written to the `"quarantine"` stream.
    Quarantine(QuarantineAlert),
    /// Scoped promise or task lifecycle event written to a matching `PrefixStream`.
    PromiseLifecycle(PromiseLifecycleEvent),
    /// Approval request emitted when an authorizer returns `RequireApproval`.
    ApprovalRequested(ApprovalRequest),
}

/// Notification pushed into a hook's Valtron [`EventQueue`] when new events are durable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookNotification {
    /// Name of the durable stream that received new events.
    pub stream_name: StreamName,
}

/// Wakeable signal passed to each attached hook, backed by Valtron's [`EventQueue`].
#[derive(Clone, Debug)]
pub struct HookSignal {
    queue: EventQueue<HookNotification>,
}

impl HookSignal {
    /// Builds a new [`HookSignal`] with a bounded Valtron [`EventQueue`].
    #[must_use]
    pub fn bounded(capacity: usize) -> Self {
        Self {
            queue: EventQueue::bounded(capacity.max(1)),
        }
    }

    /// Wraps an existing Valtron [`EventQueue`] as a [`HookSignal`].
    #[must_use]
    pub const fn from_queue(queue: EventQueue<HookNotification>) -> Self {
        Self { queue }
    }

    /// Pops one queued [`HookNotification`] if available.
    #[must_use]
    pub fn try_recv(&self) -> Option<HookNotification> {
        self.queue.pop().ok()
    }

    /// Drains all queued coalesced notifications and returns the drained count.
    #[must_use]
    pub fn drain(&self) -> usize {
        let mut count = 0;
        while self.queue.pop().is_ok() {
            count += 1;
        }
        count
    }

    /// Returns a [`QueueReadiness`] handle for parking a Valtron task via `TaskStatus::Depends`.
    #[must_use]
    pub fn readiness(&self) -> QueueReadiness<HookNotification> {
        self.queue.readiness()
    }

    /// Returns `true` when the server has closed this hook signal.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.queue.is_closed()
    }

    /// Pushes one notification, evicting the oldest entry if the queue is full.
    pub fn notify(&self, stream_name: StreamName) {
        let _ = self.queue.force_push(HookNotification { stream_name });
    }

    /// Closes the signal queue and wakes any parked Valtron tasks.
    pub fn close(&self) {
        let _ = self.queue.close();
    }
}

/// Context passed to every attached server hook.
#[derive(Clone)]
pub struct ServerHookContext {
    /// Type-erased handle to query promises, stream pages, and prune audit logs.
    pub server: PromiseServerHandle,
    /// Read handle to durable event streams (`audit`, `quarantine`, and registered prefix streams).
    pub streams: DurableEventStreams,
}

/// Low-level hook that owns its own Valtron task lifecycle after attachment.
pub trait ServerHook: Send + Sync + 'static {
    /// Stable human-readable hook name for diagnostics.
    fn name(&self) -> &str;

    /// Explicit stream subscriptions required by this hook.
    fn subscriptions(&self) -> Vec<HookSubscription>;

    /// Called once when the server attaches hooks.
    ///
    /// The hook may spawn its own Valtron work directly using `ctx` and `signal`.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] when attachment or initial task scheduling fails.
    fn on_attach(
        self: Arc<Self>,
        ctx: ServerHookContext,
        signal: HookSignal,
    ) -> Result<(), HookError>;
}

/// High-level stream-driven hook managed by the framework's Valtron `TaskIterator`.
pub trait StreamEventHook: Send + Sync + 'static {
    /// Stable human-readable hook name for diagnostics.
    fn name(&self) -> &str;

    /// Single explicit stream subscription (`AuditStream`, `QuarantineStream`, or `PrefixStream`).
    ///
    /// `BackgroundOnly` is rejected for `StreamEventHook`.
    fn subscription(&self) -> HookSubscription;

    /// Maximum bytes and chunks read per batch (defaults to 1 mebibyte and 64 chunks).
    fn read_limit(&self) -> ReadLimit {
        ReadLimit::new(Some(1_048_576), Some(64))
    }

    /// Loads the last persisted stream offset before the first read (`None` starts from stream start).
    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>>;

    /// Processes one non-empty batch of [`ServerEvent`] items together with `next_offset`.
    ///
    /// The hook persists `next_offset` atomically with its own side effects inside `on_batch`.
    fn on_batch<'a>(
        &'a self,
        ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>>;
}
