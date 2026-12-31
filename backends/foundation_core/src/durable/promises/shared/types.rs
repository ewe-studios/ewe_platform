//! Core data models, configuration, and signed request payloads for durable promises and tasks.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::routing::ActionDescriptor;
use crate::durable::promises::shared::store::PromiseStore;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use core::fmt;
use core::future::Future;
use core::pin::Pin;
use core::time::Duration;
use foundation_compact::cron::{
    CalendarDate, HolidayCalendar, HolidayPolicy, HolidayRule, ObservedRule, Weekday,
};
use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_compact::rng::Rng;
use foundation_compact::uuid::UuidV8;
use foundation_errstacks::ErrorTrace;
use foundation_storage::cas::{CasDigest, CasDocumentRef};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Deterministic version eight universally unique identifier (UUID) for a [`Promise`].
///
/// Seeded from `unique_name` alone, never from `version`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PromiseId(UuidV8);

impl PromiseId {
    /// Derives a deterministic promise identifier from `unique_name` via BLAKE3.
    #[must_use]
    pub fn from_unique_name(unique_name: &str) -> Self {
        Self(UuidV8::from_blake3_seed(unique_name.as_bytes()))
    }

    /// Wraps an existing version eight UUID.
    #[must_use]
    pub const fn from_uuid(uuid: UuidV8) -> Self {
        Self(uuid)
    }

    /// Borrows the inner version eight UUID.
    #[must_use]
    pub const fn as_uuid(&self) -> &UuidV8 {
        &self.0
    }
}

impl fmt::Display for PromiseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Deterministic version eight UUID for a [`Task`].
///
/// Seeded from `task::{promise_name}` alone, never from `version`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TaskId(UuidV8);

impl TaskId {
    /// Formats the canonical linked task name for a promise name.
    #[must_use]
    pub fn task_name_for(promise_name: &str) -> String {
        format!("task::{promise_name}")
    }

    /// Derives a deterministic task identifier from `task::{promise_name}` via BLAKE3.
    #[must_use]
    pub fn from_promise_name(promise_name: &str) -> Self {
        let task_name = Self::task_name_for(promise_name);
        Self(UuidV8::from_blake3_seed(task_name.as_bytes()))
    }

    /// Wraps an existing version eight UUID.
    #[must_use]
    pub const fn from_uuid(uuid: UuidV8) -> Self {
        Self(uuid)
    }

    /// Borrows the inner version eight UUID.
    #[must_use]
    pub const fn as_uuid(&self) -> &UuidV8 {
        &self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Lifecycle state of a [`Promise`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PromiseStatus {
    /// Operation has not settled yet.
    Pending,
    /// Operation finished with success.
    Resolved,
    /// Operation finished with failure details.
    RejectedFailed,
    /// Server expired the promise after `deadline`.
    RejectedTimeout,
    /// Authorized caller or worker cancelled the promise.
    RejectedCancelled,
}

impl PromiseStatus {
    /// Returns `true` when this status is terminal and permanent.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        !matches!(self, Self::Pending)
    }

    #[must_use]
    const fn tag_byte(self) -> u8 {
        match self {
            Self::Pending => 0,
            Self::Resolved => 1,
            Self::RejectedFailed => 2,
            Self::RejectedTimeout => 3,
            Self::RejectedCancelled => 4,
        }
    }
}

/// Lifecycle state of a [`Task`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskStatus {
    /// Ready for a matching worker to claim.
    Pending,
    /// Exclusively owned by a worker with an active lease.
    Locked,
    /// Previously locked, now released or lease-expired and claimable.
    Unlocked,
    /// Waiting for one or more non-detached child promises to settle.
    Blocked,
    /// Worker completed the task successfully.
    Fulfilled,
    /// Worker completed the task with failure details.
    Failed,
    /// Server expired the task after `deadline`.
    Expired,
    /// Authorized caller or worker cancelled the task.
    Cancelled,
}

impl TaskStatus {
    /// Returns `true` when this status is terminal and permanent.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Fulfilled | Self::Failed | Self::Expired | Self::Cancelled
        )
    }

    #[must_use]
    const fn tag_byte(self) -> u8 {
        match self {
            Self::Pending => 0,
            Self::Locked => 1,
            Self::Unlocked => 2,
            Self::Blocked => 3,
            Self::Fulfilled => 4,
            Self::Failed => 5,
            Self::Expired => 6,
            Self::Cancelled => 7,
        }
    }
}

/// Optional executable task record linked one-to-one with a [`Promise`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// Deterministic task identifier seeded from `task::{promise_name}`.
    pub id: TaskId,
    /// Linked task name (`task::{promise_name}`).
    pub task_name: String,
    /// Current lifecycle status.
    pub status: TaskStatus,
    /// Monotonically increasing concurrency fence token.
    pub fence: u64,
    /// Verified public key of the currently owning worker, if locked.
    pub locked_by: Option<ActorPublicKey>,
    /// Lease expiration timestamp in Coordinated Universal Time (UTC) unix milliseconds.
    pub lock_expires_at: Option<u64>,
    /// Verified public key of the actor that settled or cancelled this task, if any.
    pub settled_by: Option<ActorPublicKey>,
    /// Current execution attempt number starting at `1`.
    pub attempt: u32,
    /// Maximum total attempts allowed (`1` means no retries).
    pub max_attempts: u32,
    /// Optional retry policy attached to this task.
    pub retry_policy: Option<RetryPolicy>,
    /// Failure payload recorded from the most recent retryable failure.
    pub last_error: Option<PromisePayload>,
}

/// Explicit retryability wrapper for typed task errors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryableError<E> {
    /// Transient error that the store may retry according to the task retry policy.
    Retryable(E),
    /// Permanent error that settles the task immediately with zero retries.
    Permanent(E),
}

/// Wire-ready failure payload returned by a durable task handler.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskFailure {
    /// Transient failure payload eligible for retry.
    Retryable(PromisePayload),
    /// Permanent failure payload that settles the promise immediately.
    Permanent(PromisePayload),
}

impl TaskFailure {
    /// Returns `true` when this failure is eligible for automatic retry.
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(self, Self::Retryable(_))
    }

    /// Borrows the inner failure [`PromisePayload`].
    #[must_use]
    pub const fn payload(&self) -> &PromisePayload {
        match self {
            Self::Retryable(payload) | Self::Permanent(payload) => payload,
        }
    }

    /// Consumes this failure and returns the inner [`PromisePayload`].
    #[must_use]
    pub fn into_payload(self) -> PromisePayload {
        match self {
            Self::Retryable(payload) | Self::Permanent(payload) => payload,
        }
    }

    /// Converts an [`ErrorTrace`] into a [`TaskFailure`] preserving its retryability flag.
    #[must_use]
    pub fn from_error_trace<C>(err: &ErrorTrace<C>) -> Self
    where
        C: core::error::Error + Send + Sync + 'static,
    {
        let payload = PromisePayload::text(err.to_string());
        if err.is_retryable() {
            Self::Retryable(payload)
        } else {
            Self::Permanent(payload)
        }
    }
}

impl From<PromisePayload> for TaskFailure {
    fn from(payload: PromisePayload) -> Self {
        Self::Permanent(payload)
    }
}

impl From<RetryableError<PromisePayload>> for TaskFailure {
    fn from(err: RetryableError<PromisePayload>) -> Self {
        match err {
            RetryableError::Retryable(payload) => Self::Retryable(payload),
            RetryableError::Permanent(payload) => Self::Permanent(payload),
        }
    }
}

impl<C> From<ErrorTrace<C>> for TaskFailure
where
    C: core::error::Error + Send + Sync + 'static,
{
    fn from(err: ErrorTrace<C>) -> Self {
        Self::from_error_trace(&err)
    }
}

/// Conversion trait from durable task handler error types into [`TaskFailure`].
pub trait IntoTaskFailure {
    /// Converts this handler error into a wire-ready [`TaskFailure`].
    fn into_task_failure(self) -> TaskFailure;
}

impl IntoTaskFailure for PromisePayload {
    fn into_task_failure(self) -> TaskFailure {
        TaskFailure::Permanent(self)
    }
}

impl IntoTaskFailure for TaskFailure {
    fn into_task_failure(self) -> TaskFailure {
        self
    }
}

impl IntoTaskFailure for RetryableError<PromisePayload> {
    fn into_task_failure(self) -> TaskFailure {
        TaskFailure::from(self)
    }
}

impl<C> IntoTaskFailure for ErrorTrace<C>
where
    C: core::error::Error + Send + Sync + 'static,
{
    fn into_task_failure(self) -> TaskFailure {
        TaskFailure::from_error_trace(&self)
    }
}

/// Deterministic delay calculation strategy between retry attempts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BackoffStrategy {
    /// Constant delay in milliseconds before each retry.
    Fixed {
        /// Delay duration in milliseconds.
        delay_ms: u64,
    },
    /// Exponential delay using integer basis points (`10_000` equals `1.0x`).
    Exponential {
        /// Base delay in milliseconds for retry after attempt 1.
        initial_delay_ms: u64,
        /// Multiplier in basis points (`>= 10_000`).
        multiplier_bps: u32,
        /// Upper cap on computed delay in milliseconds.
        max_delay_ms: u64,
    },
}

/// Retry behavior attached to a task-backed promise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RetryPolicy {
    /// Maximum total execution attempts (`1` means no retries).
    pub max_attempts: u32,
    /// Backoff delay strategy between attempts.
    pub backoff: BackoffStrategy,
    /// Deterministic jitter range in basis points (`0..=10_000`).
    pub jitter_bps: u32,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 1,
            backoff: BackoffStrategy::Exponential {
                initial_delay_ms: 1_000,
                multiplier_bps: 20_000,
                max_delay_ms: 60_000,
            },
            jitter_bps: 0,
        }
    }
}

impl RetryPolicy {
    /// Validates this retry policy against `max_retry_attempts`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidRetryPolicy`] when any bound is violated.
    pub fn validate(&self, max_retry_attempts: u32) -> Result<(), PromiseStoreError> {
        if self.max_attempts == 0 || self.max_attempts > max_retry_attempts {
            return Err(PromiseStoreError::InvalidRetryPolicy {
                reason: format!(
                    "max_attempts must be between 1 and {max_retry_attempts}, got {}",
                    self.max_attempts
                ),
            });
        }
        if self.jitter_bps > 10_000 {
            return Err(PromiseStoreError::InvalidRetryPolicy {
                reason: format!("jitter_bps must be <= 10_000, got {}", self.jitter_bps),
            });
        }
        if let BackoffStrategy::Exponential { multiplier_bps, .. } = self.backoff {
            if multiplier_bps < 10_000 {
                return Err(PromiseStoreError::InvalidRetryPolicy {
                    reason: format!("multiplier_bps must be >= 10_000, got {multiplier_bps}"),
                });
            }
        }
        Ok(())
    }

    /// Computes the deterministic retry delay in milliseconds after `completed_attempt`.
    ///
    /// Uses pure integer arithmetic and reads jitter entropy from `rng`.
    #[must_use]
    pub fn compute_delay_ms<R: Rng + ?Sized>(&self, completed_attempt: u32, rng: &mut R) -> u64 {
        let base: u128 = match self.backoff {
            BackoffStrategy::Fixed { delay_ms } => u128::from(delay_ms),
            BackoffStrategy::Exponential {
                initial_delay_ms,
                multiplier_bps,
                max_delay_ms,
            } => {
                let cap = u128::from(max_delay_ms);
                let mut delay = u128::from(initial_delay_ms).min(cap);
                let steps = completed_attempt.saturating_sub(1);
                for _ in 0..steps {
                    delay = (delay.saturating_mul(u128::from(multiplier_bps)) / 10_000).min(cap);
                }
                delay
            }
        };

        let total = if self.jitter_bps > 0 {
            let max_jitter = (base.saturating_mul(u128::from(self.jitter_bps))) / 10_000;
            let jitter = if max_jitter == 0 {
                0
            } else {
                u128::from(rng.next_u64()) % (max_jitter + 1)
            };
            let with_jitter = base.saturating_add(jitter);
            match self.backoff {
                BackoffStrategy::Exponential { max_delay_ms, .. } if max_delay_ms > 0 => {
                    with_jitter.min(u128::from(max_delay_ms))
                }
                _ => with_jitter,
            }
        } else {
            base
        };

        u64::try_from(total).unwrap_or(u64::MAX)
    }
}

/// Adaptive circuit breaker policy scoped to `(action_name, version, root_scope)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QuarantinePolicy {
    /// Consecutive terminal failures required to enter quarantine (`>= 1`).
    pub failure_threshold: u32,
    /// At full quarantine, allow 1 probe request out of every `N` requests (`>= 1`).
    pub probe_every_n: u32,
    /// Initial quarantine depth decremented by 1 on each resolved probe (`>= 1`).
    pub recovery_successes: u32,
    /// Optional sliding decay window in milliseconds for terminal failures.
    pub window_ms: Option<u64>,
}

impl QuarantinePolicy {
    /// Validates quarantine policy bounds.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidQuarantinePolicy`] when any bound is violated.
    pub fn validate(&self) -> Result<(), PromiseStoreError> {
        if self.failure_threshold == 0 {
            return Err(PromiseStoreError::InvalidQuarantinePolicy {
                reason: String::from("failure_threshold must be >= 1"),
            });
        }
        if self.probe_every_n == 0 {
            return Err(PromiseStoreError::InvalidQuarantinePolicy {
                reason: String::from("probe_every_n must be >= 1"),
            });
        }
        if self.recovery_successes == 0 {
            return Err(PromiseStoreError::InvalidQuarantinePolicy {
                reason: String::from("recovery_successes must be >= 1"),
            });
        }
        if self.window_ms == Some(0) {
            return Err(PromiseStoreError::InvalidQuarantinePolicy {
                reason: String::from("window_ms must be >= 1 when set"),
            });
        }
        Ok(())
    }

    /// Computes the effective probe interval for `quarantine_level`.
    #[must_use]
    pub fn effective_probe_every(&self, quarantine_level: u32) -> u32 {
        let numerator = u64::from(self.probe_every_n).saturating_mul(u64::from(quarantine_level));
        let denom = u64::from(self.recovery_successes.max(1));
        let raw = numerator.div_ceil(denom).max(1);
        u32::try_from(raw).unwrap_or(u32::MAX)
    }
}

/// Quarantine lifecycle state for one `(action_name, version, scope_key)` key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuarantineStatus {
    /// Healthy; requests proceed normally.
    Active,
    /// Quarantined; only proportional probe requests proceed.
    Quarantined,
}

impl QuarantineStatus {
    /// Returns the canonical lowercase snake-case string name for this status.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Quarantined => "quarantined",
        }
    }

    /// Parses a canonical lowercase snake-case quarantine status name.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::Storage`] when `name` is not recognized.
    pub fn from_str_name(name: &str) -> Result<Self, PromiseStoreError> {
        match name {
            "active" => Ok(Self::Active),
            "quarantined" => Ok(Self::Quarantined),
            other => Err(PromiseStoreError::Storage(format!(
                "unknown quarantine status: {other}"
            ))),
        }
    }
}

/// Stored quarantine state for one `(action_name, version, scope_key)` key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineRecord {
    /// Action name protected by this quarantine record.
    pub action_name: String,
    /// Action version protected by this quarantine record.
    pub version: String,
    /// Isolated root scope key (`promise.root_scope`).
    pub scope_key: String,
    /// Current quarantine status (`Active` or `Quarantined`).
    pub status: QuarantineStatus,
    /// Policy active for this key.
    pub policy: QuarantinePolicy,
    /// Consecutive terminal failures observed within `policy.window_ms`.
    pub consecutive_failures: u32,
    /// Current quarantine depth (`0` when `Active`, `1..=recovery_successes` when `Quarantined`).
    pub quarantine_level: u32,
    /// Requests rejected or skipped since the last allowed probe.
    pub requests_since_probe: u32,
    /// Total requests rejected while in the current quarantine episode.
    pub requests_rejected: u64,
    /// `true` while one probe promise is currently running.
    pub probe_in_flight: bool,
    /// Identifier of the active probe promise when `probe_in_flight` is `true`.
    pub probe_promise_id: Option<PromiseId>,
    /// Timestamp of the most recent terminal failure in UTC unix milliseconds.
    pub last_failure_at: Option<u64>,
    /// Timestamp when this key entered quarantine in UTC unix milliseconds.
    pub quarantined_at: Option<u64>,
    /// Last update timestamp in UTC unix milliseconds.
    pub updated_at: u64,
}

/// Category of quarantine alert emitted to [`QuarantineAlertSink`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuarantineAlertKind {
    /// Key transitioned from `Active` to `Quarantined`.
    Entered,
    /// Non-probe request was rejected while key was `Quarantined`.
    Rejected,
    /// Probe promise failed and reset `quarantine_level` to full depth.
    Relapsed,
    /// Key returned to `Active` via probe recovery or `clear_quarantine`.
    Cleared,
}

/// Structured alert emitted on quarantine transitions and rejections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineAlert {
    /// Category of quarantine event.
    pub kind: QuarantineAlertKind,
    /// Action name for the quarantined key.
    pub action_name: String,
    /// Action version for the quarantined key.
    pub version: String,
    /// Isolated root scope key.
    pub scope_key: String,
    /// Quarantine depth after this event.
    pub quarantine_level: u32,
    /// Consecutive terminal failures recorded for this key.
    pub consecutive_failures: u32,
    /// Total requests rejected in the current quarantine episode.
    pub requests_rejected: u64,
    /// Event timestamp in UTC unix milliseconds.
    pub occurred_at: u64,
}

/// Sink receiving notifications when quarantine states change or reject requests.
pub trait QuarantineAlertSink: Send + Sync {
    /// Receives one [`QuarantineAlert`].
    fn on_alert(&self, alert: QuarantineAlert);
}

/// Default no-op [`QuarantineAlertSink`].
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopQuarantineAlertSink;

impl QuarantineAlertSink for NoopQuarantineAlertSink {
    fn on_alert(&self, _alert: QuarantineAlert) {}
}

/// Filter parameters for `list_quarantines`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineListQuery {
    /// Optional status filter.
    pub status: Option<QuarantineStatus>,
    /// Optional exact action name filter.
    pub action_name: Option<String>,
    /// Optional root scope key filter.
    pub scope_key: Option<String>,
    /// Maximum number of records to return, clamped by `PromiseConfig::max_quarantine_page_size`.
    pub limit: Option<usize>,
    /// Opaque keyset cursor from a previous [`QuarantinePage`].
    #[serde(default)]
    pub cursor: Option<String>,
}

impl QuarantineListQuery {
    /// Filters records by [`QuarantineStatus`].
    #[must_use]
    pub const fn with_status(mut self, status: QuarantineStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Filters records by exact `action_name`.
    #[must_use]
    pub fn with_action_name(mut self, action_name: impl Into<String>) -> Self {
        self.action_name = Some(action_name.into());
        self
    }

    /// Filters records by `scope_key`.
    #[must_use]
    pub fn with_scope_key(mut self, scope_key: impl Into<String>) -> Self {
        self.scope_key = Some(scope_key.into());
        self
    }

    /// Sets the requested maximum number of records in this page.
    #[must_use]
    pub const fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the opaque keyset cursor for the next page.
    #[must_use]
    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }
}

/// Page of [`QuarantineRecord`] values returned by `list_quarantines`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantinePage {
    /// Matching quarantine records in ascending `(action_name, version, scope_key)` order.
    pub records: Vec<QuarantineRecord>,
    /// Opaque keyset cursor for the next page, or `None` when no more matching records exist.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

const QUARANTINE_CURSOR_MAGIC: &[u8; 3] = b"q1\0";

/// Encodes a deterministic, URL-safe keyset cursor for [`QuarantineListQuery`].
///
/// The cursor stores `(action_name, version, scope_key)` as length-prefixed UTF-8 segments
/// encoded with unpadded URL-safe Base64.
#[must_use]
pub fn encode_quarantine_cursor(action_name: &str, version: &str, scope_key: &str) -> String {
    let mut raw = Vec::with_capacity(
        QUARANTINE_CURSOR_MAGIC.len() + 12 + action_name.len() + version.len() + scope_key.len(),
    );
    raw.extend_from_slice(QUARANTINE_CURSOR_MAGIC);
    for part in [action_name, version, scope_key] {
        let len = u32::try_from(part.len()).unwrap_or(u32::MAX);
        raw.extend_from_slice(&len.to_be_bytes());
        raw.extend_from_slice(part.as_bytes());
    }
    URL_SAFE_NO_PAD.encode(raw)
}

/// Decodes a quarantine pagination cursor produced by [`encode_quarantine_cursor`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidQuery`] when the cursor encoding, header, lengths,
/// or UTF-8 segments are invalid.
pub fn decode_quarantine_cursor(raw: &str) -> Result<(String, String, String), PromiseStoreError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(raw)
        .map_err(|_| PromiseStoreError::InvalidQuery {
            reason: String::from("quarantine cursor is not valid URL-safe base64"),
        })?;
    let Some(mut rest) = bytes.strip_prefix(QUARANTINE_CURSOR_MAGIC) else {
        return Err(PromiseStoreError::InvalidQuery {
            reason: String::from("quarantine cursor has an invalid header"),
        });
    };
    let mut parts = Vec::with_capacity(3);
    for _ in 0..3 {
        if rest.len() < 4 {
            return Err(PromiseStoreError::InvalidQuery {
                reason: String::from("quarantine cursor is truncated"),
            });
        }
        let (len_bytes, tail) = rest.split_at(4);
        let len = usize::try_from(u32::from_be_bytes([
            len_bytes[0],
            len_bytes[1],
            len_bytes[2],
            len_bytes[3],
        ]))
        .map_err(|_| PromiseStoreError::InvalidQuery {
            reason: String::from("quarantine cursor segment length is out of range"),
        })?;
        if tail.len() < len {
            return Err(PromiseStoreError::InvalidQuery {
                reason: String::from("quarantine cursor segment exceeds payload length"),
            });
        }
        let (seg_bytes, next_rest) = tail.split_at(len);
        let segment =
            String::from_utf8(seg_bytes.to_vec()).map_err(|_| PromiseStoreError::InvalidQuery {
                reason: String::from("quarantine cursor segment is not valid UTF-8"),
            })?;
        parts.push(segment);
        rest = next_rest;
    }
    if !rest.is_empty() {
        return Err(PromiseStoreError::InvalidQuery {
            reason: String::from("quarantine cursor contains trailing bytes"),
        });
    }
    let scope_key = parts.pop().unwrap_or_default();
    let version = parts.pop().unwrap_or_default();
    let action_name = parts.pop().unwrap_or_default();
    Ok((action_name, version, scope_key))
}

/// Signed request payload for `clear_quarantine`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearQuarantineRequest {
    /// Action name to clear.
    pub action_name: String,
    /// Action version to clear.
    pub version: String,
    /// Isolated root scope key to clear.
    pub scope_key: String,
}

/// Structured metadata describing a document attached to a [`Promise`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentMetadata {
    /// Multipurpose Internet Mail Extensions (MIME) content type.
    pub content_type: String,
    /// Exact payload size in bytes.
    pub byte_length: u64,
    /// Optional 32-byte BLAKE3 digest of the document bytes.
    pub content_hash: Option<[u8; 32]>,
    /// Optional external storage uniform resource identifier (URI).
    pub storage_uri: Option<String>,
    /// Ordered key-value attributes attached to the document.
    pub attributes: BTreeMap<String, String>,
}

/// Document attachment carried on a [`Promise`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PromiseDocument {
    /// No document is attached.
    #[default]
    None,
    /// External document reference without inline bytes.
    External(DocumentMetadata),
    /// Inline document bytes paired with metadata.
    Inline {
        /// Raw document bytes.
        blob: Vec<u8>,
        /// Metadata describing `blob`.
        metadata: DocumentMetadata,
    },
    /// Content-Addressable Storage (CAS) document reference without inline bytes.
    Cas(CasDocumentRef),
}

#[derive(Serialize, Deserialize)]
struct CanonicalDocumentMetadata {
    content_type: String,
    byte_length: u64,
    content_hash: Option<String>,
    storage_uri: Option<String>,
    attributes: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct CanonicalCasDocumentMetadata {
    kind: String,
    manifest_digest: CasDigest,
    content_digest: CasDigest,
    total_bytes: u64,
    chunk_count: u32,
    content_type: String,
    namespace: Option<String>,
    #[serde(default)]
    attributes: BTreeMap<String, String>,
}

fn validate_nonempty_no_control(value: &str, field: &str) -> Result<(), PromiseStoreError> {
    if value.trim().is_empty() {
        return Err(PromiseStoreError::InvalidDocument {
            reason: format!("{field} must not be empty"),
        });
    }
    if value.chars().any(char::is_control) {
        return Err(PromiseStoreError::InvalidDocument {
            reason: format!("{field} must not contain control characters"),
        });
    }
    Ok(())
}

fn encode_hex32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_hex32(hex: &str) -> Result<[u8; 32], PromiseStoreError> {
    let raw = hex.as_bytes();
    if raw.len() != 64 {
        return Err(PromiseStoreError::Storage(format!(
            "expected 64-character hex content_hash, got {} bytes",
            raw.len()
        )));
    }
    let mut out = [0u8; 32];
    for (idx, &[hi_byte, lo_byte]) in raw.as_chunks::<2>().0.iter().enumerate() {
        let hi = decode_hex_nibble(hi_byte).ok_or_else(|| {
            PromiseStoreError::Storage(String::from("invalid hex digit in content_hash"))
        })?;
        let lo = decode_hex_nibble(lo_byte).ok_or_else(|| {
            PromiseStoreError::Storage(String::from("invalid hex digit in content_hash"))
        })?;
        out[idx] = (hi << 4) | lo;
    }
    Ok(out)
}

fn serialize_canonical_metadata(meta: &DocumentMetadata) -> Result<String, PromiseStoreError> {
    let canonical = CanonicalDocumentMetadata {
        content_type: meta.content_type.clone(),
        byte_length: meta.byte_length,
        content_hash: meta.content_hash.as_ref().map(encode_hex32),
        storage_uri: meta.storage_uri.clone(),
        attributes: meta.attributes.clone(),
    };
    serde_json::to_string(&canonical).map_err(|err| {
        PromiseStoreError::Storage(format!("document metadata serialization failed: {err}"))
    })
}

fn serialize_canonical_cas_metadata(cas_ref: &CasDocumentRef) -> Result<String, PromiseStoreError> {
    let canonical = CanonicalCasDocumentMetadata {
        kind: String::from("cas"),
        manifest_digest: cas_ref.manifest_digest,
        content_digest: cas_ref.content_digest,
        total_bytes: cas_ref.total_bytes,
        chunk_count: cas_ref.chunk_count,
        content_type: cas_ref.content_type.clone(),
        namespace: cas_ref.namespace.clone(),
        attributes: cas_ref.attributes.clone(),
    };
    serde_json::to_string(&canonical).map_err(|err| {
        PromiseStoreError::Storage(format!("cas document metadata serialization failed: {err}"))
    })
}

/// Normalized document tuple: `(document, optional inline blob, optional canonical JSON metadata)`.
pub type NormalizedDocument = (PromiseDocument, Option<Vec<u8>>, Option<String>);

fn validate_cas_document(
    cas_ref: CasDocumentRef,
    config: &PromiseConfig,
) -> Result<NormalizedDocument, PromiseStoreError> {
    validate_nonempty_no_control(&cas_ref.content_type, "content_type")?;
    if let Some(namespace) = cas_ref.namespace.as_deref() {
        validate_nonempty_no_control(namespace, "namespace")?;
    }
    if cas_ref.total_bytes > 0 && cas_ref.chunk_count == 0 {
        return Err(PromiseStoreError::InvalidDocument {
            reason: String::from("cas document with total_bytes > 0 requires chunk_count > 0"),
        });
    }
    if cas_ref.total_bytes == 0 && cas_ref.chunk_count > 0 {
        return Err(PromiseStoreError::InvalidDocument {
            reason: String::from("cas document with total_bytes == 0 requires chunk_count == 0"),
        });
    }
    let json = serialize_canonical_cas_metadata(&cas_ref)?;
    if json.len() > config.max_document_metadata_bytes {
        return Err(PromiseStoreError::InvalidDocument {
            reason: format!(
                "document metadata exceeds maximum of {} bytes",
                config.max_document_metadata_bytes
            ),
        });
    }
    Ok((PromiseDocument::Cas(cas_ref), None, Some(json)))
}

/// Validates and normalizes a [`PromiseDocument`] against [`PromiseConfig`] limits.
///
/// Returns the normalized document, optional inline blob bytes, and optional
/// canonical compact JavaScript Object Notation (JSON) metadata string.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidDocument`] when format, hash, or size checks fail.
pub fn validate_and_normalize_document(
    doc: PromiseDocument,
    config: &PromiseConfig,
) -> Result<NormalizedDocument, PromiseStoreError> {
    match doc {
        PromiseDocument::None => Ok((PromiseDocument::None, None, None)),
        PromiseDocument::External(meta) => {
            validate_nonempty_no_control(&meta.content_type, "content_type")?;
            let Some(uri) = meta.storage_uri.as_deref() else {
                return Err(PromiseStoreError::InvalidDocument {
                    reason: String::from("external document requires storage_uri"),
                });
            };
            validate_nonempty_no_control(uri, "storage_uri")?;

            let json = serialize_canonical_metadata(&meta)?;
            if json.len() > config.max_document_metadata_bytes {
                return Err(PromiseStoreError::InvalidDocument {
                    reason: format!(
                        "document metadata exceeds maximum of {} bytes",
                        config.max_document_metadata_bytes
                    ),
                });
            }
            Ok((PromiseDocument::External(meta), None, Some(json)))
        }
        PromiseDocument::Inline {
            blob,
            metadata: mut meta,
        } => {
            validate_nonempty_no_control(&meta.content_type, "content_type")?;
            if meta.storage_uri.is_some() {
                return Err(PromiseStoreError::InvalidDocument {
                    reason: String::from("inline document must not set storage_uri"),
                });
            }
            if blob.len() > config.max_document_blob_bytes {
                return Err(PromiseStoreError::InvalidDocument {
                    reason: format!(
                        "inline document blob exceeds maximum of {} bytes",
                        config.max_document_blob_bytes
                    ),
                });
            }
            let expected_len = u64::try_from(blob.len()).unwrap_or(u64::MAX);
            if meta.byte_length != expected_len {
                return Err(PromiseStoreError::InvalidDocument {
                    reason: format!(
                        "inline document byte_length {} does not match blob length {}",
                        meta.byte_length,
                        blob.len()
                    ),
                });
            }
            let digest = Blake3Hasher::hash_bytes(&blob);
            match meta.content_hash {
                None => meta.content_hash = Some(digest),
                Some(given) if given == digest => {}
                Some(_) => {
                    return Err(PromiseStoreError::InvalidDocument {
                        reason: String::from("inline document content_hash does not match blob"),
                    });
                }
            }

            let json = serialize_canonical_metadata(&meta)?;
            if json.len() > config.max_document_metadata_bytes {
                return Err(PromiseStoreError::InvalidDocument {
                    reason: format!(
                        "document metadata exceeds maximum of {} bytes",
                        config.max_document_metadata_bytes
                    ),
                });
            }
            let stored_blob = blob.clone();
            Ok((
                PromiseDocument::Inline {
                    blob,
                    metadata: meta,
                },
                Some(stored_blob),
                Some(json),
            ))
        }
        PromiseDocument::Cas(cas_ref) => validate_cas_document(cas_ref, config),
    }
}

/// Decodes a stored [`PromiseDocument`] from optional blob and canonical JSON metadata.
///
/// Does not enforce [`PromiseConfig`] size limits so existing records remain readable.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when a blob exists without metadata or JSON is invalid.
pub fn decode_stored_document(
    blob: Option<Vec<u8>>,
    metadata_json: Option<String>,
) -> Result<PromiseDocument, PromiseStoreError> {
    match (blob, metadata_json) {
        (None, None) => Ok(PromiseDocument::None),
        (Some(_), None) => Err(PromiseStoreError::Storage(String::from(
            "document_blob present without document_metadata",
        ))),
        (blob_opt, Some(json)) => {
            let value: JsonValue = serde_json::from_str(&json).map_err(|err| {
                PromiseStoreError::Storage(format!("invalid document_metadata JSON: {err}"))
            })?;
            if let Some(kind_val) = value.get("kind") {
                match kind_val.as_str() {
                    Some("cas") => {
                        if blob_opt.is_some() {
                            return Err(PromiseStoreError::Storage(String::from(
                                "cas document must not carry document_blob",
                            )));
                        }
                        let canonical: CanonicalCasDocumentMetadata = serde_json::from_value(value)
                            .map_err(|err| {
                                PromiseStoreError::Storage(format!(
                                    "invalid cas document_metadata JSON: {err}"
                                ))
                            })?;
                        Ok(PromiseDocument::Cas(CasDocumentRef {
                            manifest_digest: canonical.manifest_digest,
                            content_digest: canonical.content_digest,
                            total_bytes: canonical.total_bytes,
                            chunk_count: canonical.chunk_count,
                            content_type: canonical.content_type,
                            namespace: canonical.namespace,
                            attributes: canonical.attributes,
                        }))
                    }
                    other => Err(PromiseStoreError::Storage(format!(
                        "unknown document_metadata kind: {other:?}"
                    ))),
                }
            } else {
                let canonical: CanonicalDocumentMetadata =
                    serde_json::from_value(value).map_err(|err| {
                        PromiseStoreError::Storage(format!("invalid document_metadata JSON: {err}"))
                    })?;
                let content_hash = canonical
                    .content_hash
                    .as_deref()
                    .map(decode_hex32)
                    .transpose()?;
                let metadata = DocumentMetadata {
                    content_type: canonical.content_type,
                    byte_length: canonical.byte_length,
                    content_hash,
                    storage_uri: canonical.storage_uri,
                    attributes: canonical.attributes,
                };
                match blob_opt {
                    Some(bytes) => Ok(PromiseDocument::Inline {
                        blob: bytes,
                        metadata,
                    }),
                    None => Ok(PromiseDocument::External(metadata)),
                }
            }
        }
    }
}

/// Typed payload carried as promise input `data` or terminal `result`.
///
/// Storage backends split text and binary formats cleanly.
/// `Json` and `Text` store in `TEXT` with `NULL` blob.
/// Binary formats store a JavaScript Object Notation (JSON) descriptor in `TEXT` and raw bytes in the blob column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PromisePayload {
    /// Structured JSON value with optional key-value metadata.
    Json {
        /// JSON value payload.
        value: JsonValue,
        /// Sorted key-value metadata for this payload.
        metadata: BTreeMap<String, String>,
    },
    /// Plain or typed text value with optional content type and metadata.
    Text {
        /// UTF-8 text payload.
        value: String,
        /// Optional Multipurpose Internet Mail Extensions (MIME) content type.
        content_type: Option<String>,
        /// Sorted key-value metadata for this payload.
        metadata: BTreeMap<String, String>,
    },
    /// Raw binary bytes with optional content type and metadata.
    Binary {
        /// Raw binary bytes.
        data: Vec<u8>,
        /// Optional MIME content type.
        content_type: Option<String>,
        /// Sorted key-value metadata for this payload.
        metadata: BTreeMap<String, String>,
    },
    /// Protocol Buffers (Protobuf) message bytes with schema identifier.
    Protobuf {
        /// Fully qualified Protobuf schema or message name.
        schema: String,
        /// Raw Protobuf wire bytes.
        data: Vec<u8>,
        /// Sorted key-value metadata for this payload.
        metadata: BTreeMap<String, String>,
    },
    /// `FlatBuffers` message bytes with schema identifier.
    Flatbuffers {
        /// `FlatBuffers` schema or root table name.
        schema: String,
        /// Raw `FlatBuffers` wire bytes.
        data: Vec<u8>,
        /// Sorted key-value metadata for this payload.
        metadata: BTreeMap<String, String>,
    },
    /// Apache Arrow Inter-Process Communication (IPC) bytes with optional schema identifier.
    Arrow {
        /// Optional Arrow schema identifier.
        schema: Option<String>,
        /// Raw Arrow IPC bytes.
        data: Vec<u8>,
        /// Sorted key-value metadata for this payload.
        metadata: BTreeMap<String, String>,
    },
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum StoredPayloadDescriptor<'a> {
    Json {
        value: &'a JsonValue,
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        metadata: &'a BTreeMap<String, String>,
    },
    Text {
        value: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        content_type: Option<&'a str>,
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        metadata: &'a BTreeMap<String, String>,
    },
    Binary {
        #[serde(skip_serializing_if = "Option::is_none")]
        content_type: Option<&'a str>,
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        metadata: &'a BTreeMap<String, String>,
    },
    Protobuf {
        schema: &'a str,
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        metadata: &'a BTreeMap<String, String>,
    },
    Flatbuffers {
        schema: &'a str,
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        metadata: &'a BTreeMap<String, String>,
    },
    Arrow {
        #[serde(skip_serializing_if = "Option::is_none")]
        schema: Option<&'a str>,
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        metadata: &'a BTreeMap<String, String>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum OwnedPayloadDescriptor {
    Json {
        value: JsonValue,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    },
    Text {
        value: String,
        #[serde(default)]
        content_type: Option<String>,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    },
    Binary {
        #[serde(default)]
        content_type: Option<String>,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    },
    Protobuf {
        schema: String,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    },
    Flatbuffers {
        schema: String,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    },
    Arrow {
        #[serde(default)]
        schema: Option<String>,
        #[serde(default)]
        metadata: BTreeMap<String, String>,
    },
}

impl Default for PromisePayload {
    fn default() -> Self {
        Self::empty()
    }
}

impl PromisePayload {
    /// Creates an empty JSON object payload (`{}`) with no metadata.
    #[must_use]
    pub fn empty() -> Self {
        Self::Json {
            value: json!({}),
            metadata: BTreeMap::new(),
        }
    }

    /// Creates a [`PromisePayload::Json`] variant with empty metadata.
    #[must_use]
    pub const fn json(value: JsonValue) -> Self {
        Self::Json {
            value,
            metadata: BTreeMap::new(),
        }
    }

    /// Creates a [`PromisePayload::Text`] variant with no content type and empty metadata.
    #[must_use]
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text {
            value: value.into(),
            content_type: None,
            metadata: BTreeMap::new(),
        }
    }

    /// Creates a [`PromisePayload::Binary`] variant with no content type and empty metadata.
    #[must_use]
    pub fn binary(data: impl Into<Vec<u8>>) -> Self {
        Self::Binary {
            data: data.into(),
            content_type: None,
            metadata: BTreeMap::new(),
        }
    }

    /// Creates a [`PromisePayload::Protobuf`] variant with empty metadata.
    #[must_use]
    pub fn protobuf(schema: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self::Protobuf {
            schema: schema.into(),
            data: data.into(),
            metadata: BTreeMap::new(),
        }
    }

    /// Creates a [`PromisePayload::Flatbuffers`] variant with empty metadata.
    #[must_use]
    pub fn flatbuffers(schema: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self::Flatbuffers {
            schema: schema.into(),
            data: data.into(),
            metadata: BTreeMap::new(),
        }
    }

    /// Creates a [`PromisePayload::Arrow`] variant with empty metadata.
    #[must_use]
    pub fn arrow(schema: Option<String>, data: impl Into<Vec<u8>>) -> Self {
        Self::Arrow {
            schema,
            data: data.into(),
            metadata: BTreeMap::new(),
        }
    }

    fn blob_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Json { .. } | Self::Text { .. } => None,
            Self::Binary { data, .. }
            | Self::Protobuf { data, .. }
            | Self::Flatbuffers { data, .. }
            | Self::Arrow { data, .. } => Some(data.as_slice()),
        }
    }

    fn encode_descriptor(&self) -> Result<String, PromiseStoreError> {
        let descriptor = match self {
            Self::Json { value, metadata } => StoredPayloadDescriptor::Json { value, metadata },
            Self::Text {
                value,
                content_type,
                metadata,
            } => StoredPayloadDescriptor::Text {
                value,
                content_type: content_type.as_deref(),
                metadata,
            },
            Self::Binary {
                content_type,
                metadata,
                ..
            } => StoredPayloadDescriptor::Binary {
                content_type: content_type.as_deref(),
                metadata,
            },
            Self::Protobuf {
                schema, metadata, ..
            } => StoredPayloadDescriptor::Protobuf { schema, metadata },
            Self::Flatbuffers {
                schema, metadata, ..
            } => StoredPayloadDescriptor::Flatbuffers { schema, metadata },
            Self::Arrow {
                schema, metadata, ..
            } => StoredPayloadDescriptor::Arrow {
                schema: schema.as_deref(),
                metadata,
            },
        };
        serde_json::to_string(&descriptor).map_err(|err| {
            PromiseStoreError::InvalidPayload(format!(
                "failed to serialize payload descriptor: {err}"
            ))
        })
    }

    /// Splits this payload into canonical JSON text and optional raw binary bytes.
    ///
    /// `Json` and `Text` return `(json_text, None)`.
    /// Binary formats return `(json_descriptor, Some(raw_bytes))` with zero Base64 overhead.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidPayload`] if JSON serialization fails.
    pub fn encode_for_storage(&self) -> Result<(String, Option<Vec<u8>>), PromiseStoreError> {
        let json_text = self.encode_descriptor()?;
        let blob = self.blob_bytes().map(<[u8]>::to_vec);
        Ok((json_text, blob))
    }

    /// Reconstructs a [`PromisePayload`] from stored JSON text and an optional raw blob.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidPayload`] if the JSON descriptor is malformed,
    /// a binary kind is missing its blob, or a text or JSON kind carries a blob.
    pub fn decode_from_storage(
        json_text: &str,
        blob: Option<Vec<u8>>,
    ) -> Result<Self, PromiseStoreError> {
        let descriptor: OwnedPayloadDescriptor =
            serde_json::from_str(json_text).map_err(|err| {
                PromiseStoreError::InvalidPayload(format!(
                    "failed to parse payload descriptor: {err}"
                ))
            })?;
        match descriptor {
            OwnedPayloadDescriptor::Json { value, metadata } => {
                if blob.is_some() {
                    return Err(PromiseStoreError::InvalidPayload(String::from(
                        "json payload must not include a binary blob",
                    )));
                }
                Ok(Self::Json { value, metadata })
            }
            OwnedPayloadDescriptor::Text {
                value,
                content_type,
                metadata,
            } => {
                if blob.is_some() {
                    return Err(PromiseStoreError::InvalidPayload(String::from(
                        "text payload must not include a binary blob",
                    )));
                }
                Ok(Self::Text {
                    value,
                    content_type,
                    metadata,
                })
            }
            OwnedPayloadDescriptor::Binary {
                content_type,
                metadata,
            } => {
                let data = blob.ok_or_else(|| {
                    PromiseStoreError::InvalidPayload(String::from(
                        "binary payload requires a binary blob",
                    ))
                })?;
                Ok(Self::Binary {
                    data,
                    content_type,
                    metadata,
                })
            }
            OwnedPayloadDescriptor::Protobuf { schema, metadata } => {
                let data = blob.ok_or_else(|| {
                    PromiseStoreError::InvalidPayload(String::from(
                        "protobuf payload requires a binary blob",
                    ))
                })?;
                Ok(Self::Protobuf {
                    schema,
                    data,
                    metadata,
                })
            }
            OwnedPayloadDescriptor::Flatbuffers { schema, metadata } => {
                let data = blob.ok_or_else(|| {
                    PromiseStoreError::InvalidPayload(String::from(
                        "flatbuffers payload requires a binary blob",
                    ))
                })?;
                Ok(Self::Flatbuffers {
                    schema,
                    data,
                    metadata,
                })
            }
            OwnedPayloadDescriptor::Arrow { schema, metadata } => {
                let data = blob.ok_or_else(|| {
                    PromiseStoreError::InvalidPayload(String::from(
                        "arrow payload requires a binary blob",
                    ))
                })?;
                Ok(Self::Arrow {
                    schema,
                    data,
                    metadata,
                })
            }
        }
    }

    /// Returns the total encoded byte length of the JSON descriptor plus any raw blob bytes.
    #[must_use]
    pub fn encoded_byte_len(&self) -> usize {
        let text_len = self.encode_descriptor().map_or(0, |text| text.len());
        let blob_len = self.blob_bytes().map_or(0, <[u8]>::len);
        text_len.saturating_add(blob_len)
    }

    fn write_canonical_logical_bytes(&self, out: &mut Vec<u8>) -> Result<(), PromiseStoreError> {
        push_str(out, "promise_payload:v1");
        match self {
            Self::Json { value, metadata } => {
                out.push(0);
                let canonical = serde_json::to_string(value).map_err(|err| {
                    PromiseStoreError::InvalidPayload(format!(
                        "failed to serialize json payload value: {err}"
                    ))
                })?;
                push_str(out, &canonical);
                push_metadata(out, metadata);
            }
            Self::Text {
                value,
                content_type,
                metadata,
            } => {
                out.push(1);
                push_str(out, value);
                push_opt_str(out, content_type.as_deref());
                push_metadata(out, metadata);
            }
            Self::Binary {
                data,
                content_type,
                metadata,
            } => {
                out.push(2);
                push_bytes(out, data);
                push_opt_str(out, content_type.as_deref());
                push_metadata(out, metadata);
            }
            Self::Protobuf {
                schema,
                data,
                metadata,
            } => {
                out.push(3);
                push_str(out, schema);
                push_bytes(out, data);
                push_metadata(out, metadata);
            }
            Self::Flatbuffers {
                schema,
                data,
                metadata,
            } => {
                out.push(4);
                push_str(out, schema);
                push_bytes(out, data);
                push_metadata(out, metadata);
            }
            Self::Arrow {
                schema,
                data,
                metadata,
            } => {
                out.push(5);
                push_opt_str(out, schema.as_deref());
                push_bytes(out, data);
                push_metadata(out, metadata);
            }
        }
        Ok(())
    }

    /// Computes a deterministic 32-byte BLAKE3 digest over the canonical logical payload fields.
    ///
    /// Hashes the variant tag and logical fields directly before any storage column split.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidPayload`] if JSON serialization fails.
    pub fn compute_blake3_hash(&self) -> Result<[u8; 32], PromiseStoreError> {
        let mut out = Vec::new();
        self.write_canonical_logical_bytes(&mut out)?;
        Ok(Blake3Hasher::hash_bytes(&out))
    }
}

/// Durable aggregate root representing an asynchronous operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Promise {
    /// Deterministic identifier seeded from `unique_name` alone.
    pub id: PromiseId,
    /// Intent-scoped unique name.
    pub unique_name: String,
    /// Root workflow scope.
    pub root_scope: String,
    /// Optional root promise identifier for non-root descendants.
    ///
    /// `None` for a root promise (`parent == None`).
    /// `Some(root_id)` for a direct child or deeper descendant in the same root tree.
    pub root: Option<PromiseId>,
    /// Optional direct parent promise within the same root scope.
    pub parent: Option<PromiseId>,
    /// When `true`, this child never blocks its parent task.
    pub detached: bool,
    /// Action or function name.
    pub action_name: String,
    /// Immutable action version string.
    pub version: String,
    /// Typed input payload.
    pub data: PromisePayload,
    /// Server-computed BLAKE3 digest of `data`.
    pub data_hash: [u8; 32],
    /// Structured opaque key-value metadata.
    pub metadata: BTreeMap<String, String>,
    /// Verified public key of the creator.
    pub requester_identity: ActorPublicKey,
    /// Verified public key of the actor that settled or cancelled this promise, if any.
    pub settled_by: Option<ActorPublicKey>,
    /// Nullable typed outcome payload for any terminal state.
    pub result: Option<PromisePayload>,
    /// Optional scheduled start timestamp in UTC unix milliseconds.
    ///
    /// When `Some(ts)` with `ts > now`, a linked task cannot be claimed until `now >= ts`.
    pub start_at: Option<u64>,
    /// Expiration timestamp in UTC unix milliseconds.
    pub deadline: u64,
    /// Current lifecycle status.
    pub status: PromiseStatus,
    /// Optional linked task when created by `create_task`.
    pub task: Option<Task>,
    /// Attached document state (defaults to [`PromiseDocument::None`]).
    pub document: PromiseDocument,
    /// Monotonic document version; starts at `0` and increases by `1` on each update.
    pub document_version: u64,
    /// Optional per-promise quarantine policy override.
    pub quarantine_policy: Option<QuarantinePolicy>,
    /// Optional normalized flat ancestry group identifier.
    pub ancestry_group_id: Option<String>,
    /// When `true`, the promise stays parked until an external trigger arrives or `start_at` elapses.
    #[serde(default)]
    pub awaiting_trigger: bool,
    /// Optional typed payload delivered by `trigger_promise`.
    #[serde(default)]
    pub trigger_payload: Option<PromisePayload>,
    /// Coordinated Universal Time (UTC) unix millisecond timestamp when `trigger_promise` ran.
    #[serde(default)]
    pub triggered_at: Option<u64>,
    /// Optional validated dot-delimited action scope (`None` by default).
    #[serde(default)]
    pub scope: Option<String>,
}

/// Snapshot of the latest promises in one flat `ancestry_group_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AncestrySnapshot {
    /// Latest promise in the group regardless of status (pending, resolved, or rejected).
    pub latest: Option<Promise>,
    /// Latest promise in the group whose status is [`PromiseStatus::Resolved`].
    pub latest_resolved: Option<Promise>,
}

impl AncestrySnapshot {
    /// Returns `true` when neither `latest` nor `latest_resolved` is present.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.latest.is_none() && self.latest_resolved.is_none()
    }

    /// Borrows the latest promise in the group, if present.
    #[must_use]
    pub const fn latest(&self) -> Option<&Promise> {
        self.latest.as_ref()
    }

    /// Borrows the latest resolved promise in the group, if present.
    #[must_use]
    pub const fn latest_resolved(&self) -> Option<&Promise> {
        self.latest_resolved.as_ref()
    }

    /// Borrows the result payload of `latest_resolved`, if present.
    #[must_use]
    pub fn latest_resolved_result(&self) -> Option<&PromisePayload> {
        self.latest_resolved
            .as_ref()
            .and_then(|promise| promise.result.as_ref())
    }
}

/// Normalizes and validates a flat `ancestry_group_id` against `max_bytes`.
///
/// Trims surrounding whitespace, converts American Standard Code for Information Interchange
/// (ASCII) letters to lowercase, checks non-emptiness and `max_bytes`, and allows only
/// `[a-z0-9_-]`.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidAncestryGroupId`] when validation fails.
pub fn normalize_ancestry_group_id(
    raw: &str,
    max_bytes: usize,
) -> Result<String, PromiseStoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PromiseStoreError::InvalidAncestryGroupId {
            reason: String::from("ancestry_group_id must not be empty"),
        });
    }
    let normalized = trimmed.to_ascii_lowercase();
    if max_bytes == 0 || normalized.len() > max_bytes {
        return Err(PromiseStoreError::InvalidAncestryGroupId {
            reason: format!(
                "ancestry_group_id length {} exceeds maximum of {max_bytes} bytes",
                normalized.len()
            ),
        });
    }
    if let Some(bad) = normalized
        .bytes()
        .find(|b| !matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
    {
        return Err(PromiseStoreError::InvalidAncestryGroupId {
            reason: format!(
                "ancestry_group_id contains disallowed byte 0x{bad:02x}; allowed characters are [a-z0-9_-]"
            ),
        });
    }
    Ok(normalized)
}

/// Summary handle for a created or existing [`Promise`] and its optional [`Task`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromiseHandle {
    /// Deterministic identifier seeded from `unique_name`.
    pub id: PromiseId,
    /// Intent-scoped unique name.
    pub unique_name: String,
    /// Root workflow scope.
    pub root_scope: String,
    /// Optional root promise identifier for non-root descendants.
    pub root: Option<PromiseId>,
    /// Optional direct parent promise identifier.
    pub parent: Option<PromiseId>,
    /// Action or function name.
    pub action_name: String,
    /// Immutable action version string.
    pub version: String,
    /// When `true`, this child never blocks its parent task.
    pub detached: bool,
    /// Optional scheduled start timestamp in UTC unix milliseconds.
    pub start_at: Option<u64>,
    /// Expiration timestamp in UTC unix milliseconds.
    pub deadline: u64,
    /// Current promise lifecycle status.
    pub status: PromiseStatus,
    /// Optional linked task identifier.
    pub task_id: Option<TaskId>,
    /// Optional linked task lifecycle status.
    pub task_status: Option<TaskStatus>,
    /// Optional normalized flat ancestry group identifier.
    pub ancestry_group_id: Option<String>,
    /// When `true`, the promise is awaiting an external trigger.
    #[serde(default)]
    pub awaiting_trigger: bool,
    /// Optional validated dot-delimited action scope (`None` by default).
    #[serde(default)]
    pub scope: Option<String>,
}

impl PromiseHandle {
    /// Builds a [`PromiseHandle`] summary from a [`Promise`].
    #[must_use]
    pub fn from_promise(promise: &Promise) -> Self {
        Self {
            id: promise.id,
            unique_name: promise.unique_name.clone(),
            root_scope: promise.root_scope.clone(),
            root: promise.root,
            parent: promise.parent,
            action_name: promise.action_name.clone(),
            version: promise.version.clone(),
            detached: promise.detached,
            start_at: promise.start_at,
            deadline: promise.deadline,
            status: promise.status,
            task_id: promise.task.as_ref().map(|task| task.id),
            task_status: promise.task.as_ref().map(|task| task.status),
            ancestry_group_id: promise.ancestry_group_id.clone(),
            awaiting_trigger: promise.awaiting_trigger,
            scope: promise.scope.clone(),
        }
    }
}

/// Result of `create_promise` or `create_task` distinguishing new creation from idempotent replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreateOutcome {
    /// Store persisted a new promise record.
    Created {
        /// Newly created promise.
        promise: Promise,
        /// Latest prior promises in `promise.ancestry_group_id` when set.
        ancestry: Option<AncestrySnapshot>,
    },
    /// Store returned an existing matching promise record unchanged.
    Existing {
        /// Existing matched promise.
        promise: Promise,
        /// Current group head excluding `promise.id` when `promise.ancestry_group_id` is set.
        ancestry: Option<AncestrySnapshot>,
    },
}

impl CreateOutcome {
    /// Constructs a [`CreateOutcome::Created`] value.
    #[must_use]
    pub const fn created(promise: Promise, ancestry: Option<AncestrySnapshot>) -> Self {
        Self::Created { promise, ancestry }
    }

    /// Constructs a [`CreateOutcome::Existing`] value.
    #[must_use]
    pub const fn existing(promise: Promise, ancestry: Option<AncestrySnapshot>) -> Self {
        Self::Existing { promise, ancestry }
    }

    /// Returns `true` when this outcome created a new record.
    #[must_use]
    pub const fn is_created(&self) -> bool {
        matches!(self, Self::Created { .. })
    }

    /// Returns `true` when this outcome matched an existing record.
    #[must_use]
    pub const fn is_existing(&self) -> bool {
        matches!(self, Self::Existing { .. })
    }

    /// Borrows the inner [`Promise`].
    #[must_use]
    pub const fn promise(&self) -> &Promise {
        match self {
            Self::Created { promise, .. } | Self::Existing { promise, .. } => promise,
        }
    }

    /// Borrows the optional [`AncestrySnapshot`] returned with this outcome.
    #[must_use]
    pub const fn ancestry(&self) -> Option<&AncestrySnapshot> {
        match self {
            Self::Created { ancestry, .. } | Self::Existing { ancestry, .. } => ancestry.as_ref(),
        }
    }

    /// Consumes this outcome and returns the inner [`Promise`].
    #[must_use]
    pub fn into_promise(self) -> Promise {
        match self {
            Self::Created { promise, .. } | Self::Existing { promise, .. } => promise,
        }
    }

    /// Consumes this outcome and returns `(promise, ancestry)`.
    #[must_use]
    pub fn into_parts(self) -> (Promise, Option<AncestrySnapshot>) {
        match self {
            Self::Created { promise, ancestry } | Self::Existing { promise, ancestry } => {
                (promise, ancestry)
            }
        }
    }

    /// Returns the deterministic [`PromiseId`].
    #[must_use]
    pub const fn id(&self) -> PromiseId {
        self.promise().id
    }

    /// Borrows the promise's `unique_name`.
    #[must_use]
    pub fn unique_name(&self) -> &str {
        &self.promise().unique_name
    }

    /// Returns the promise's current [`PromiseStatus`].
    #[must_use]
    pub const fn status(&self) -> PromiseStatus {
        self.promise().status
    }

    /// Borrows the optional linked [`Task`].
    #[must_use]
    pub const fn task(&self) -> Option<&Task> {
        self.promise().task.as_ref()
    }

    /// Returns the optional linked [`TaskId`].
    #[must_use]
    pub fn task_id(&self) -> Option<TaskId> {
        self.promise().task.as_ref().map(|task| task.id)
    }

    /// Builds a [`PromiseHandle`] summary from this outcome.
    #[must_use]
    pub fn handle(&self) -> PromiseHandle {
        PromiseHandle::from_promise(self.promise())
    }

    /// Consumes this outcome and returns a [`PromiseHandle`] summary.
    #[must_use]
    pub fn into_handle(self) -> PromiseHandle {
        PromiseHandle::from_promise(&self.into_promise())
    }

    /// Converts this outcome into a future that resolves when the promise settles.
    pub fn into_future<S: PromiseStore + 'static>(
        self,
        store: Arc<S>,
    ) -> Pin<Box<dyn Future<Output = Result<Promise, PromiseStoreError>> + Send>> {
        let id = self.id();
        Box::pin(async move { store.wait_settled(id).await })
    }
}

/// Configurable defaults and size limits for durable promises and tasks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromiseConfig {
    /// Default lifetime when a caller omits `deadline`.
    ///
    /// Defaults to 24 hours (`86_400` seconds), matching the Resonate TypeScript SDK.
    pub default_deadline: Duration,
    /// Maximum deadline duration in milliseconds from creation time.
    ///
    /// Defaults to `86_400_000` milliseconds (24 hours).
    pub max_deadline_duration_ms: u64,
    /// Default version for local taskless promises when omitted.
    ///
    /// Defaults to `"0.0.1"`.
    pub default_taskless_version: String,
    /// Maximum length in bytes of `unique_name`, `root_scope`, `action_name`, and `version`.
    ///
    /// Defaults to `1024` bytes.
    pub max_name_bytes: usize,
    /// Maximum size in bytes of opaque `data`.
    ///
    /// Defaults to `1_048_576` bytes (1 MiB), matching nginx default body size.
    pub max_data_bytes: usize,
    /// Maximum size in bytes of opaque `result`.
    ///
    /// Defaults to `1_048_576` bytes (1 MiB), matching nginx default body size.
    pub max_result_bytes: usize,
    /// Maximum combined size in bytes of `metadata` keys and values.
    ///
    /// Defaults to `65_536` bytes (64 KiB).
    pub max_metadata_bytes: usize,
    /// Upper cap on a single lock or renew lease duration.
    ///
    /// Defaults to `3_600` seconds (1 hour).
    pub max_lease_duration: Duration,
    /// Maximum size in bytes of an inline [`PromiseDocument`] blob.
    ///
    /// Defaults to `1_048_576` bytes (1 MiB), matching nginx default body size.
    pub max_document_blob_bytes: usize,
    /// Maximum size in bytes of canonical JavaScript Object Notation (JSON) [`DocumentMetadata`].
    ///
    /// Defaults to `16_384` bytes (16 KiB).
    pub max_document_metadata_bytes: usize,
    /// Records `Heartbeated` audit events on `renew_lease` when `true`.
    ///
    /// Defaults to `false` to avoid high-volume heartbeat noise in the audit log.
    pub audit_heartbeats: bool,
    /// Maximum number of audit events returned per `list_audit_events` page.
    ///
    /// Defaults to `100`, matching standard REST pagination bounds.
    pub max_audit_page_size: usize,
    /// Maximum number of missed slots fired per schedule in one `tick_schedules` call.
    ///
    /// Defaults to `10`, bounding catch-up bursts per tick.
    pub max_schedule_catch_up_runs: u32,
    /// Maximum number of schedules returned per `list_schedules` page.
    ///
    /// Defaults to `100`, matching standard REST pagination bounds.
    pub max_schedule_page_size: usize,
    /// Upper cap on `RetryPolicy::max_attempts`.
    ///
    /// Defaults to `10`, matching conservative workflow retry caps.
    pub max_retry_attempts: u32,
    /// Optional store-wide fallback [`QuarantinePolicy`] when a request omits one.
    ///
    /// Defaults to `None`.
    pub default_quarantine_policy: Option<QuarantinePolicy>,
    /// Maximum number of quarantine records returned per `list_quarantines` page.
    ///
    /// Defaults to `100`, matching standard REST pagination bounds.
    pub max_quarantine_page_size: usize,
    /// Maximum length in bytes of a normalized flat `ancestry_group_id`.
    ///
    /// Defaults to `256` bytes, matching standard bounded database identifier columns.
    pub max_ancestry_group_id_bytes: usize,
    /// Maximum number of calendar days to scan when evaluating a holiday calendar.
    ///
    /// Defaults to `366` days (one full leap year).
    pub max_calendar_search_days: u32,
    /// Maximum number of [`HolidayRule`] entries allowed in one [`HolidayCalendar`].
    ///
    /// Defaults to `512` rules.
    pub max_calendar_rules: usize,
    /// Maximum number of active [`DateRange`](foundation_compact::cron::DateRange) windows in one [`HolidayCalendar`].
    ///
    /// Defaults to `64` windows.
    pub max_calendar_active_windows: usize,
    /// Maximum size in bytes of a compact JSON-serialized [`HolidayCalendar`].
    ///
    /// Defaults to `65_536` bytes (64 KiB), matching `max_metadata_bytes`.
    pub max_calendar_json_bytes: usize,
    /// Maximum number of records returned per `list_dead_letters` page.
    ///
    /// Defaults to `100`, matching `max_audit_page_size` and `max_schedule_page_size`.
    pub max_list_limit: usize,
    /// Maximum number of audit identifiers deleted per Structured Query Language (SQL) statement in `AuditDeleteFilter::ByIds`.
    ///
    /// Defaults to `500`, staying well below SQLite bind parameter limits.
    pub audit_delete_batch_size: usize,
    /// Maximum UTF-8 byte length of an optional action, worker, or approval scope.
    ///
    /// Defaults to `256` bytes.
    pub max_scope_bytes: usize,
}

impl Default for PromiseConfig {
    fn default() -> Self {
        Self {
            default_deadline: Duration::from_hours(24),
            max_deadline_duration_ms: 86_400_000,
            default_taskless_version: String::from("0.0.1"),
            max_name_bytes: 1024,
            max_data_bytes: 1_048_576,
            max_result_bytes: 1_048_576,
            max_metadata_bytes: 65_536,
            max_lease_duration: Duration::from_hours(1),
            max_document_blob_bytes: 1_048_576,
            max_document_metadata_bytes: 16_384,
            audit_heartbeats: false,
            max_audit_page_size: 100,
            max_schedule_catch_up_runs: 10,
            max_schedule_page_size: 100,
            max_retry_attempts: 10,
            default_quarantine_policy: None,
            max_quarantine_page_size: 100,
            max_ancestry_group_id_bytes: 256,
            max_calendar_search_days: 366,
            max_calendar_rules: 512,
            max_calendar_active_windows: 64,
            max_calendar_json_bytes: 65_536,
            max_list_limit: 100,
            audit_delete_batch_size: 500,
            max_scope_bytes: 256,
        }
    }
}

impl PromiseConfig {
    /// Sets the maximum UTF-8 byte length for action, worker, and approval scopes.
    #[must_use]
    pub const fn with_max_scope_bytes(mut self, bytes: usize) -> Self {
        self.max_scope_bytes = bytes;
        self
    }

    /// Sets the default deadline duration.
    #[must_use]
    pub const fn with_default_deadline(mut self, duration: Duration) -> Self {
        self.default_deadline = duration;
        self
    }

    /// Sets the maximum deadline duration in milliseconds.
    #[must_use]
    pub const fn with_max_deadline_duration_ms(mut self, ms: u64) -> Self {
        self.max_deadline_duration_ms = ms;
        self
    }

    /// Sets the default version string for local taskless promises.
    #[must_use]
    pub fn with_default_taskless_version(mut self, version: impl Into<String>) -> Self {
        self.default_taskless_version = version.into();
        self
    }

    /// Sets the maximum byte length for name fields.
    #[must_use]
    pub const fn with_max_name_bytes(mut self, bytes: usize) -> Self {
        self.max_name_bytes = bytes;
        self
    }

    /// Sets the maximum byte length for `data`.
    #[must_use]
    pub const fn with_max_data_bytes(mut self, bytes: usize) -> Self {
        self.max_data_bytes = bytes;
        self
    }

    /// Sets the maximum byte length for `result`.
    #[must_use]
    pub const fn with_max_result_bytes(mut self, bytes: usize) -> Self {
        self.max_result_bytes = bytes;
        self
    }

    /// Sets the maximum combined byte length for `metadata`.
    #[must_use]
    pub const fn with_max_metadata_bytes(mut self, bytes: usize) -> Self {
        self.max_metadata_bytes = bytes;
        self
    }

    /// Sets the upper cap for a single lease duration.
    #[must_use]
    pub const fn with_max_lease_duration(mut self, duration: Duration) -> Self {
        self.max_lease_duration = duration;
        self
    }

    /// Sets the maximum byte length for an inline document blob.
    #[must_use]
    pub const fn with_max_document_blob_bytes(mut self, bytes: usize) -> Self {
        self.max_document_blob_bytes = bytes;
        self
    }

    /// Sets the maximum byte length for canonical JSON document metadata.
    #[must_use]
    pub const fn with_max_document_metadata_bytes(mut self, bytes: usize) -> Self {
        self.max_document_metadata_bytes = bytes;
        self
    }

    /// Enables or disables `Heartbeated` audit event recording on `renew_lease`.
    #[must_use]
    pub const fn with_audit_heartbeats(mut self, enabled: bool) -> Self {
        self.audit_heartbeats = enabled;
        self
    }

    /// Sets the maximum number of audit events returned per page.
    #[must_use]
    pub const fn with_max_audit_page_size(mut self, max_page_size: usize) -> Self {
        self.max_audit_page_size = max_page_size;
        self
    }

    /// Sets the maximum number of missed runs fired per schedule in one `tick_schedules` call.
    #[must_use]
    pub const fn with_max_schedule_catch_up_runs(mut self, max_runs: u32) -> Self {
        self.max_schedule_catch_up_runs = max_runs;
        self
    }

    /// Sets the maximum number of schedules returned per `list_schedules` page.
    #[must_use]
    pub const fn with_max_schedule_page_size(mut self, max_page_size: usize) -> Self {
        self.max_schedule_page_size = max_page_size;
        self
    }

    /// Sets the upper cap on `RetryPolicy::max_attempts`.
    #[must_use]
    pub const fn with_max_retry_attempts(mut self, max_attempts: u32) -> Self {
        self.max_retry_attempts = max_attempts;
        self
    }

    /// Sets the store-wide default [`QuarantinePolicy`].
    #[must_use]
    pub const fn with_default_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.default_quarantine_policy = Some(policy);
        self
    }

    /// Sets the maximum number of quarantine records returned per `list_quarantines` page.
    #[must_use]
    pub const fn with_max_quarantine_page_size(mut self, max_page_size: usize) -> Self {
        self.max_quarantine_page_size = max_page_size;
        self
    }

    /// Sets the maximum byte length for a normalized flat `ancestry_group_id`.
    #[must_use]
    pub const fn with_max_ancestry_group_id_bytes(mut self, bytes: usize) -> Self {
        self.max_ancestry_group_id_bytes = bytes;
        self
    }

    /// Sets the maximum number of calendar days scanned during holiday calendar evaluation.
    #[must_use]
    pub const fn with_max_calendar_search_days(mut self, days: u32) -> Self {
        self.max_calendar_search_days = days;
        self
    }

    /// Sets the maximum number of rules allowed in one [`HolidayCalendar`].
    #[must_use]
    pub const fn with_max_calendar_rules(mut self, limit: usize) -> Self {
        self.max_calendar_rules = limit;
        self
    }

    /// Sets the maximum number of active windows allowed in one [`HolidayCalendar`].
    #[must_use]
    pub const fn with_max_calendar_active_windows(mut self, limit: usize) -> Self {
        self.max_calendar_active_windows = limit;
        self
    }

    /// Sets the maximum compact JSON byte length for a [`HolidayCalendar`].
    #[must_use]
    pub const fn with_max_calendar_json_bytes(mut self, bytes: usize) -> Self {
        self.max_calendar_json_bytes = bytes;
        self
    }

    /// Sets the maximum number of items returned per `list_dead_letters` page.
    #[must_use]
    pub const fn with_max_list_limit(mut self, limit: usize) -> Self {
        self.max_list_limit = limit;
        self
    }

    /// Sets the maximum number of audit identifiers deleted per batch in `AuditDeleteFilter::ByIds`.
    ///
    /// Values less than `1` clamp to `1`.
    #[must_use]
    pub const fn with_audit_delete_batch_size(mut self, batch_size: usize) -> Self {
        self.audit_delete_batch_size = if batch_size == 0 { 1 } else { batch_size };
        self
    }
}

/// Kind of real state transition recorded in the append-only promise audit log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    /// New promise or linked task was created.
    Created,
    /// Worker acquired an exclusive task lease.
    Locked,
    /// Owning worker renewed an active task lease while `audit_heartbeats` is `true`.
    Heartbeated,
    /// Owning worker released its active task lease voluntarily.
    Unlocked,
    /// Server clock expired an active task lease.
    LeaseExpired,
    /// Authorized actor updated or cleared the attached promise document.
    DocumentUpdated,
    /// Non-detached child creation expanded an ancestor promise deadline.
    DeadlineExpanded,
    /// Promise settled into `Resolved` or `RejectedFailed`.
    Settled,
    /// Promise transitioned to `RejectedCancelled`.
    Cancelled,
    /// Server clock expired a pending promise into `RejectedTimeout`.
    Expired,
    /// Retryable task failure unlocked the task and scheduled a delayed retry via `start_at`.
    RetryScheduled,
    /// Terminal failures crossed `failure_threshold` and placed the scope key in quarantine.
    QuarantineEntered,
    /// A quarantined probe failed terminally and reset `quarantine_level` to full depth.
    QuarantineRelapsed,
    /// A quarantined key recovered to `Active` status.
    QuarantineCleared,
    /// An external trigger unblocked a promise awaiting a trigger.
    PromiseTriggered,
    /// A guarded mutation triggered a pending human approval request.
    ApprovalRequested,
    /// A human principal approved a pending approval request.
    ApprovalGranted,
    /// A human principal denied a pending approval request.
    ApprovalDenied,
    /// The authorization boundary denied a request before target existence checks.
    AuthorizationDenied,
}

impl AuditEventType {
    /// Returns the canonical lowercase snake-case string name for this event type.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Locked => "locked",
            Self::Heartbeated => "heartbeated",
            Self::Unlocked => "unlocked",
            Self::LeaseExpired => "lease_expired",
            Self::DocumentUpdated => "document_updated",
            Self::DeadlineExpanded => "deadline_expanded",
            Self::Settled => "settled",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::RetryScheduled => "retry_scheduled",
            Self::QuarantineEntered => "quarantine_entered",
            Self::QuarantineRelapsed => "quarantine_relapsed",
            Self::QuarantineCleared => "quarantine_cleared",
            Self::PromiseTriggered => "promise_triggered",
            Self::ApprovalRequested => "approval_requested",
            Self::ApprovalGranted => "approval_granted",
            Self::ApprovalDenied => "approval_denied",
            Self::AuthorizationDenied => "authorization_denied",
        }
    }

    /// Parses a canonical lowercase snake-case audit event type name.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::Storage`] when `name` is not a recognized event type.
    pub fn from_str_name(name: &str) -> Result<Self, PromiseStoreError> {
        match name {
            "created" => Ok(Self::Created),
            "locked" => Ok(Self::Locked),
            "heartbeated" => Ok(Self::Heartbeated),
            "unlocked" => Ok(Self::Unlocked),
            "lease_expired" => Ok(Self::LeaseExpired),
            "document_updated" => Ok(Self::DocumentUpdated),
            "deadline_expanded" => Ok(Self::DeadlineExpanded),
            "settled" => Ok(Self::Settled),
            "cancelled" => Ok(Self::Cancelled),
            "expired" => Ok(Self::Expired),
            "retry_scheduled" => Ok(Self::RetryScheduled),
            "quarantine_entered" => Ok(Self::QuarantineEntered),
            "quarantine_relapsed" => Ok(Self::QuarantineRelapsed),
            "quarantine_cleared" => Ok(Self::QuarantineCleared),
            "promise_triggered" => Ok(Self::PromiseTriggered),
            "approval_requested" => Ok(Self::ApprovalRequested),
            "approval_granted" => Ok(Self::ApprovalGranted),
            "approval_denied" => Ok(Self::ApprovalDenied),
            "authorization_denied" => Ok(Self::AuthorizationDenied),
            other => Err(PromiseStoreError::Storage(format!(
                "unknown audit event type: {other}"
            ))),
        }
    }
}

/// Immutable append-only audit record for one real promise or task state transition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromiseAuditEvent {
    /// Strictly increasing store-wide sequence number starting at `1`.
    pub seq: u64,
    /// Deterministic version eight universally unique identifier (`UUIDv8`) for this event.
    pub event_id: UuidV8,
    /// Identifier of the promise that transitioned.
    pub promise_id: PromiseId,
    /// Normalized lowercase root workflow scope.
    pub root_scope: String,
    /// Linked task identifier when the promise has a task.
    pub task_id: Option<TaskId>,
    /// Transition kind.
    pub event_type: AuditEventType,
    /// Verified actor public key, or `None` for system clock expiries.
    pub actor_identity: Option<ActorPublicKey>,
    /// Post-transition task fence token, or `None` for taskless promises.
    pub fence: Option<u64>,
    /// Prior status string, or `None` on `Created`.
    pub from_status: Option<String>,
    /// Resulting status string after the transition.
    pub to_status: String,
    /// Event timestamp in Coordinated Universal Time (UTC) unix milliseconds from the injected clock.
    pub occurred_at: u64,
    /// Structured JavaScript Object Notation (JSON) object carrying transition-specific details.
    pub details: JsonValue,
}

impl PromiseAuditEvent {
    /// Derives a deterministic version eight universally unique identifier (`UUIDv8`)
    /// from `(promise_id, seq, event_type)` using BLAKE3 with no global randomness.
    #[must_use]
    pub fn derive_event_id(promise_id: PromiseId, seq: u64, event_type: AuditEventType) -> UuidV8 {
        let mut seed = Vec::with_capacity(64);
        push_str(&mut seed, "durable_promise_audit:v1");
        seed.extend_from_slice(promise_id.as_uuid().as_uuid().as_bytes());
        seed.extend_from_slice(&seq.to_be_bytes());
        push_str(&mut seed, event_type.as_str());
        UuidV8::from_blake3_seed(&seed)
    }
}

/// Filter and cursor pagination parameters for `list_audit_events`.
///
/// Non-`None` filters combine with logical `AND`.
/// [`AuditEventQuery::default`] scans all audit events in strict ascending `seq` order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEventQuery {
    /// Restricts results to events for one promise.
    pub promise_id: Option<PromiseId>,
    /// Restricts results to events matching this root scope (normalized to lowercase).
    pub root_scope: Option<String>,
    /// Returns only events with `seq > after_seq`.
    pub after_seq: Option<u64>,
    /// Maximum number of events to return, clamped by `PromiseConfig::max_audit_page_size`.
    pub limit: Option<usize>,
}

impl AuditEventQuery {
    /// Filters audit events to a single [`PromiseId`].
    #[must_use]
    pub const fn for_promise(mut self, promise_id: PromiseId) -> Self {
        self.promise_id = Some(promise_id);
        self
    }

    /// Filters audit events to a workflow root scope (matched case-insensitively).
    #[must_use]
    pub fn for_root_scope(mut self, root_scope: impl Into<String>) -> Self {
        self.root_scope = Some(root_scope.into());
        self
    }

    /// Sets the exclusive lower-bound sequence cursor (`seq > after_seq`).
    #[must_use]
    pub const fn after_seq(mut self, seq: u64) -> Self {
        self.after_seq = Some(seq);
        self
    }

    /// Sets the requested maximum number of events in this page.
    #[must_use]
    pub const fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// Page of ordered [`PromiseAuditEvent`] records returned by `list_audit_events`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEventPage {
    /// Matching audit events in strict ascending `seq` order.
    pub events: Vec<PromiseAuditEvent>,
    /// Sequence cursor for the next page, or `None` when no further matching events exist.
    pub next_after_seq: Option<u64>,
}

/// Deterministic canonical byte encoding for request signature generation and verification.
pub trait CanonicalSigningPayload {
    /// Encodes this request payload into canonical bytes for signing.
    fn signing_bytes(&self) -> Vec<u8>;
}

/// Signed request envelope proving the caller's public-key identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedRequest<T> {
    /// Claimed actor public key.
    pub actor: ActorPublicKey,
    /// Typed operation payload.
    pub payload: T,
    /// Cryptographic signature over `payload.signing_bytes()`.
    pub signature: RequestSignature,
}

impl<T: CanonicalSigningPayload> SignedRequest<T> {
    /// Signs `payload` with `signer` and returns a [`SignedRequest`].
    ///
    /// # Errors
    ///
    /// Returns [`SigningError`] when the signer fails.
    pub fn sign(signer: &dyn ActorSigner, payload: T) -> Result<Self, SigningError> {
        let bytes = payload.signing_bytes();
        let signature = signer.sign(&bytes)?;
        Ok(Self {
            actor: signer.public_key().clone(),
            payload,
            signature,
        })
    }

    /// Verifies this request's signature using `verifier`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidSignature`] when verification fails.
    pub fn verify(&self, verifier: &dyn SignatureVerifier) -> Result<(), PromiseStoreError> {
        let bytes = self.payload.signing_bytes();
        verifier
            .verify(&self.actor, &bytes, &self.signature)
            .map_err(|_| PromiseStoreError::InvalidSignature)
    }
}

/// Request payload for `create_promise`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePromiseRequest {
    /// Intent-scoped unique promise name.
    pub unique_name: String,
    /// Root workflow scope.
    pub root_scope: String,
    /// Optional direct parent promise identifier.
    pub parent: Option<PromiseId>,
    /// Fence held by the owning worker when creating a child under a parent task.
    pub parent_fence: Option<u64>,
    /// When `true`, this child never blocks its parent task.
    pub detached: bool,
    /// Action or function name.
    pub action_name: String,
    /// Optional version; defaults to `PromiseConfig::default_taskless_version`.
    pub version: Option<String>,
    /// Typed input payload.
    pub data: PromisePayload,
    /// Structured opaque metadata.
    pub metadata: BTreeMap<String, String>,
    /// Optional scheduled start instant in UTC unix milliseconds.
    pub start_at: Option<u64>,
    /// Optional expiration instant in UTC unix milliseconds.
    pub deadline: Option<u64>,
    /// Initial document attached to the promise.
    pub document: PromiseDocument,
    /// Optional per-promise quarantine policy override.
    pub quarantine_policy: Option<QuarantinePolicy>,
    /// Optional flat ancestry group identifier.
    pub ancestry_group_id: Option<String>,
    /// When `true`, the promise awaits an external trigger before becoming claimable.
    #[serde(default)]
    pub awaiting_trigger: bool,
    /// Optional validated dot-delimited action scope (`None` by default).
    #[serde(default)]
    pub scope: Option<String>,
}

/// Request payload for `create_task`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTaskRequest {
    /// Intent-scoped unique promise name.
    pub unique_name: String,
    /// Root workflow scope.
    pub root_scope: String,
    /// Optional direct parent promise identifier.
    pub parent: Option<PromiseId>,
    /// Fence held by the owning worker when creating a child under a parent task.
    pub parent_fence: Option<u64>,
    /// When `true`, this child never blocks its parent task.
    pub detached: bool,
    /// Action or function name.
    pub action_name: String,
    /// Required immutable action version.
    pub version: String,
    /// Typed input payload.
    pub data: PromisePayload,
    /// Structured opaque metadata.
    pub metadata: BTreeMap<String, String>,
    /// Optional scheduled start instant in UTC unix milliseconds.
    pub start_at: Option<u64>,
    /// Optional expiration instant in UTC unix milliseconds.
    pub deadline: Option<u64>,
    /// Initial document attached to the promise.
    pub document: PromiseDocument,
    /// Optional retry policy for this task.
    pub retry_policy: Option<RetryPolicy>,
    /// Optional per-task quarantine policy override.
    pub quarantine_policy: Option<QuarantinePolicy>,
    /// Optional flat ancestry group identifier.
    pub ancestry_group_id: Option<String>,
    /// When `true`, the task awaits an external trigger before becoming claimable.
    #[serde(default)]
    pub awaiting_trigger: bool,
    /// Optional validated dot-delimited action scope (`None` by default).
    #[serde(default)]
    pub scope: Option<String>,
}

/// Request payload for `update_document`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDocumentRequest {
    /// Identifier of the target promise.
    pub promise_id: PromiseId,
    /// Expected current task fence; `None` for taskless promises, `Some(fence)` for tasks.
    pub expected_fence: Option<u64>,
    /// Expected current `document_version` to prevent stale replays.
    pub expected_document_version: u64,
    /// Replacement document state.
    pub document: PromiseDocument,
}

/// Request payload for `lock_task`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockTaskRequest {
    /// Identifier of the promise owning the task.
    pub promise_id: PromiseId,
    /// Requested lease duration in milliseconds; must be strictly positive.
    pub lease_duration_ms: i64,
}

/// Request payload for `renew_lease`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenewLeaseRequest {
    /// Identifier of the promise owning the task.
    pub promise_id: PromiseId,
    /// Expected current task fence.
    pub fence: u64,
    /// Requested new lease duration in milliseconds; must be strictly positive.
    pub lease_duration_ms: i64,
}

/// Request payload for `release_lock`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseLockRequest {
    /// Identifier of the promise owning the task.
    pub promise_id: PromiseId,
    /// Expected current task fence.
    pub fence: u64,
}

/// Request payload for `settle_promise` (taskless promises only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlePromiseRequest {
    /// Identifier of the taskless promise.
    pub promise_id: PromiseId,
    /// Expected immutable promise version.
    pub version: String,
    /// Target terminal status (`Resolved` or `RejectedFailed` only).
    pub status: PromiseStatus,
    /// Optional typed outcome payload.
    pub result: Option<PromisePayload>,
}

/// Request payload for `settle_task` (task-backed promises only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettleTaskRequest {
    /// Identifier of the promise owning the task.
    pub promise_id: PromiseId,
    /// Expected current task fence.
    pub fence: u64,
    /// Expected immutable promise version.
    pub version: String,
    /// Target terminal task status (`Fulfilled` or `Failed` only).
    pub status: TaskStatus,
    /// Optional typed outcome payload.
    pub result: Option<PromisePayload>,
    /// When `true` and `status == TaskStatus::Failed`, the store may reschedule a retry.
    #[serde(default)]
    pub retryable: bool,
}

/// Request payload for `cancel`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelPromiseRequest {
    /// Identifier of the target promise.
    pub promise_id: PromiseId,
    /// Active task fence when an owning worker cancels its own task.
    pub fence: Option<u64>,
    /// Optional typed cancellation detail payload.
    pub result: Option<PromisePayload>,
}

fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(bytes);
}

fn push_str(out: &mut Vec<u8>, value: &str) {
    push_bytes(out, value.as_bytes());
}

fn push_opt_promise_id(out: &mut Vec<u8>, value: Option<PromiseId>) {
    match value {
        Some(id) => {
            out.push(1);
            out.extend_from_slice(id.as_uuid().as_uuid().as_bytes());
        }
        None => out.push(0),
    }
}

fn push_opt_u64(out: &mut Vec<u8>, value: Option<u64>) {
    match value {
        Some(num) => {
            out.push(1);
            out.extend_from_slice(&num.to_be_bytes());
        }
        None => out.push(0),
    }
}

fn push_opt_str(out: &mut Vec<u8>, value: Option<&str>) {
    match value {
        Some(text) => {
            out.push(1);
            push_str(out, text);
        }
        None => out.push(0),
    }
}

fn push_payload(out: &mut Vec<u8>, payload: &PromisePayload) {
    let _ = payload.write_canonical_logical_bytes(out);
}

fn push_opt_payload(out: &mut Vec<u8>, payload: Option<&PromisePayload>) {
    match payload {
        Some(value) => {
            out.push(1);
            push_payload(out, value);
        }
        None => out.push(0),
    }
}

fn push_metadata(out: &mut Vec<u8>, metadata: &BTreeMap<String, String>) {
    let len = u64::try_from(metadata.len()).unwrap_or(u64::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    for (key, value) in metadata {
        push_str(out, key);
        push_str(out, value);
    }
}

fn push_opt_hash32(out: &mut Vec<u8>, value: Option<[u8; 32]>) {
    match value {
        Some(hash) => {
            out.push(1);
            out.extend_from_slice(&hash);
        }
        None => out.push(0),
    }
}

fn push_document_metadata(out: &mut Vec<u8>, meta: &DocumentMetadata) {
    push_str(out, &meta.content_type);
    out.extend_from_slice(&meta.byte_length.to_be_bytes());
    push_opt_hash32(out, meta.content_hash);
    push_opt_str(out, meta.storage_uri.as_deref());
    push_metadata(out, &meta.attributes);
}

fn push_promise_document(out: &mut Vec<u8>, doc: &PromiseDocument) {
    match doc {
        PromiseDocument::None => out.push(0),
        PromiseDocument::External(meta) => {
            out.push(1);
            push_document_metadata(out, meta);
        }
        PromiseDocument::Inline { blob, metadata } => {
            out.push(2);
            push_bytes(out, blob);
            push_document_metadata(out, metadata);
        }
        PromiseDocument::Cas(cas_ref) => {
            out.push(3);
            out.extend_from_slice(cas_ref.manifest_digest.as_bytes());
            out.extend_from_slice(cas_ref.content_digest.as_bytes());
            out.extend_from_slice(&cas_ref.total_bytes.to_be_bytes());
            out.extend_from_slice(&cas_ref.chunk_count.to_be_bytes());
            push_str(out, &cas_ref.content_type);
            push_opt_str(out, cas_ref.namespace.as_deref());
            push_metadata(out, &cas_ref.attributes);
        }
    }
}

fn push_opt_retry_policy(out: &mut Vec<u8>, policy: Option<RetryPolicy>) {
    match policy {
        None => out.push(0),
        Some(p) => {
            out.push(1);
            out.extend_from_slice(&p.max_attempts.to_be_bytes());
            match p.backoff {
                BackoffStrategy::Fixed { delay_ms } => {
                    out.push(0);
                    out.extend_from_slice(&delay_ms.to_be_bytes());
                }
                BackoffStrategy::Exponential {
                    initial_delay_ms,
                    multiplier_bps,
                    max_delay_ms,
                } => {
                    out.push(1);
                    out.extend_from_slice(&initial_delay_ms.to_be_bytes());
                    out.extend_from_slice(&multiplier_bps.to_be_bytes());
                    out.extend_from_slice(&max_delay_ms.to_be_bytes());
                }
            }
            out.extend_from_slice(&p.jitter_bps.to_be_bytes());
        }
    }
}

fn push_opt_quarantine_policy(out: &mut Vec<u8>, policy: Option<QuarantinePolicy>) {
    match policy {
        None => out.push(0),
        Some(p) => {
            out.push(1);
            out.extend_from_slice(&p.failure_threshold.to_be_bytes());
            out.extend_from_slice(&p.probe_every_n.to_be_bytes());
            out.extend_from_slice(&p.recovery_successes.to_be_bytes());
            push_opt_u64(out, p.window_ms);
        }
    }
}

impl CanonicalSigningPayload for CreatePromiseRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "create_promise:v1");
        push_str(&mut out, &self.unique_name);
        push_str(&mut out, &self.root_scope);
        push_opt_promise_id(&mut out, self.parent);
        push_opt_u64(&mut out, self.parent_fence);
        out.push(u8::from(self.detached));
        push_str(&mut out, &self.action_name);
        push_opt_str(&mut out, self.version.as_deref());
        push_payload(&mut out, &self.data);
        push_metadata(&mut out, &self.metadata);
        push_opt_u64(&mut out, self.start_at);
        push_opt_u64(&mut out, self.deadline);
        push_promise_document(&mut out, &self.document);
        push_opt_quarantine_policy(&mut out, self.quarantine_policy);
        push_opt_str(&mut out, self.ancestry_group_id.as_deref());
        out.push(u8::from(self.awaiting_trigger));
        push_opt_str(&mut out, self.scope.as_deref());
        out
    }
}

impl CanonicalSigningPayload for CreateTaskRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "create_task:v1");
        push_str(&mut out, &self.unique_name);
        push_str(&mut out, &self.root_scope);
        push_opt_promise_id(&mut out, self.parent);
        push_opt_u64(&mut out, self.parent_fence);
        out.push(u8::from(self.detached));
        push_str(&mut out, &self.action_name);
        push_str(&mut out, &self.version);
        push_payload(&mut out, &self.data);
        push_metadata(&mut out, &self.metadata);
        push_opt_u64(&mut out, self.start_at);
        push_opt_u64(&mut out, self.deadline);
        push_promise_document(&mut out, &self.document);
        push_opt_retry_policy(&mut out, self.retry_policy);
        push_opt_quarantine_policy(&mut out, self.quarantine_policy);
        push_opt_str(&mut out, self.ancestry_group_id.as_deref());
        out.push(u8::from(self.awaiting_trigger));
        push_opt_str(&mut out, self.scope.as_deref());
        out
    }
}

impl CanonicalSigningPayload for UpdateDocumentRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "update_document:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        push_opt_u64(&mut out, self.expected_fence);
        out.extend_from_slice(&self.expected_document_version.to_be_bytes());
        push_promise_document(&mut out, &self.document);
        out
    }
}

impl CanonicalSigningPayload for LockTaskRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "lock_task:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        out.extend_from_slice(&self.lease_duration_ms.to_be_bytes());
        out
    }
}

impl CanonicalSigningPayload for RenewLeaseRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "renew_lease:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        out.extend_from_slice(&self.fence.to_be_bytes());
        out.extend_from_slice(&self.lease_duration_ms.to_be_bytes());
        out
    }
}

impl CanonicalSigningPayload for ReleaseLockRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "release_lock:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        out.extend_from_slice(&self.fence.to_be_bytes());
        out
    }
}

impl CanonicalSigningPayload for SettlePromiseRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "settle_promise:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        push_str(&mut out, &self.version);
        out.push(self.status.tag_byte());
        push_opt_payload(&mut out, self.result.as_ref());
        out
    }
}

impl CanonicalSigningPayload for SettleTaskRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "settle_task:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        out.extend_from_slice(&self.fence.to_be_bytes());
        push_str(&mut out, &self.version);
        out.push(self.status.tag_byte());
        push_opt_payload(&mut out, self.result.as_ref());
        out.push(u8::from(self.retryable));
        out
    }
}

impl CanonicalSigningPayload for CancelPromiseRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "cancel_promise:v1");
        out.extend_from_slice(self.promise_id.as_uuid().as_uuid().as_bytes());
        push_opt_u64(&mut out, self.fence);
        push_opt_payload(&mut out, self.result.as_ref());
        out
    }
}

/// Deterministic version eight universally unique identifier (UUID) for a [`Schedule`].
///
/// Seeded from domain tag `"durable_schedule:v1"` and the normalized lowercase `unique_name`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ScheduleId(UuidV8);

impl ScheduleId {
    /// Derives a deterministic schedule identifier from `unique_name` via BLAKE3.
    #[must_use]
    pub fn from_unique_name(unique_name: &str) -> Self {
        let normalized = unique_name.to_ascii_lowercase();
        let mut seed = Vec::with_capacity(32 + normalized.len());
        push_str(&mut seed, "durable_schedule:v1");
        push_str(&mut seed, &normalized);
        Self(UuidV8::from_blake3_seed(&seed))
    }

    /// Wraps an existing version eight UUID.
    #[must_use]
    pub const fn from_uuid(uuid: UuidV8) -> Self {
        Self(uuid)
    }

    /// Borrows the inner version eight UUID.
    #[must_use]
    pub const fn as_uuid(&self) -> &UuidV8 {
        &self.0
    }
}

impl fmt::Display for ScheduleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Lifecycle state of a recurring [`Schedule`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleStatus {
    /// Schedule is active and fires when `next_run_at <= now`.
    Active,
    /// Schedule is paused with `next_run_at == None`.
    Paused,
    /// Schedule is soft-deleted with `next_run_at == None`.
    Deleted,
}

impl ScheduleStatus {
    /// Returns the canonical lowercase snake-case string name for this status.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Deleted => "deleted",
        }
    }

    /// Parses a canonical lowercase snake-case schedule status name.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::Storage`] when `name` is not recognized.
    pub fn from_str_name(name: &str) -> Result<Self, PromiseStoreError> {
        match name {
            "active" => Ok(Self::Active),
            "paused" => Ok(Self::Paused),
            "deleted" => Ok(Self::Deleted),
            other => Err(PromiseStoreError::Storage(format!(
                "unknown schedule status: {other}"
            ))),
        }
    }
}

/// Policy controlling behavior when a schedule fires while its previous run is still `Pending`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlapPolicy {
    /// Skip spawning a new task when `last_promise_id` is still `Pending`.
    #[default]
    Skip,
    /// Spawn a new task concurrently even when `last_promise_id` is still `Pending`.
    Allow,
    /// Cancel the still-`Pending` previous promise before spawning the new task.
    CancelPrevious,
}

impl OverlapPolicy {
    /// Returns the canonical lowercase snake-case string name for this policy.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::Allow => "allow",
            Self::CancelPrevious => "cancel_previous",
        }
    }

    /// Parses a canonical lowercase snake-case overlap policy name.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::Storage`] when `name` is not recognized.
    pub fn from_str_name(name: &str) -> Result<Self, PromiseStoreError> {
        match name {
            "skip" => Ok(Self::Skip),
            "allow" => Ok(Self::Allow),
            "cancel_previous" => Ok(Self::CancelPrevious),
            other => Err(PromiseStoreError::Storage(format!(
                "unknown overlap policy: {other}"
            ))),
        }
    }

    #[must_use]
    const fn tag_byte(self) -> u8 {
        match self {
            Self::Skip => 0,
            Self::Allow => 1,
            Self::CancelPrevious => 2,
        }
    }
}

/// Policy controlling how missed fire slots execute when `tick_schedules` runs late.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MisfirePolicy {
    /// Fire once for the latest missed slot, then advance `next_run_at` past `now`.
    #[default]
    FireOnce,
    /// Skip all missed slots and advance `next_run_at` past `now`.
    SkipMissed,
    /// Fire up to `min(max_runs, config.max_schedule_catch_up_runs)` missed slots in order.
    CatchUp {
        /// Caller-requested upper bound on catch-up runs per tick.
        max_runs: u32,
    },
}

fn push_misfire_policy(out: &mut Vec<u8>, policy: MisfirePolicy) {
    match policy {
        MisfirePolicy::FireOnce => out.push(0),
        MisfirePolicy::SkipMissed => out.push(1),
        MisfirePolicy::CatchUp { max_runs } => {
            out.push(2);
            out.extend_from_slice(&max_runs.to_be_bytes());
        }
    }
}

/// Durable recurring cron schedule record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    /// Deterministic identifier seeded from lowercase `unique_name`.
    pub id: ScheduleId,
    /// Normalized lowercase schedule name.
    pub unique_name: String,
    /// Cron expression (5-field, 6-field, or macro).
    pub cron: String,
    /// Timezone string (`"UTC"`, `±HH:MM`, or IANA name).
    pub timezone: String,
    /// Action name for spawned tasks.
    pub action_name: String,
    /// Action version for spawned tasks.
    pub version: String,
    /// Typed input payload for spawned tasks.
    pub data: PromisePayload,
    /// Server-computed BLAKE3 digest of `data`.
    pub data_hash: [u8; 32],
    /// Structured opaque metadata copied onto spawned tasks.
    pub metadata: BTreeMap<String, String>,
    /// Execution deadline window in milliseconds from each `fire_ts`.
    pub promise_timeout_ms: u64,
    /// Overlap policy when `last_promise_id` is still `Pending`.
    pub overlap_policy: OverlapPolicy,
    /// Misfire policy when multiple slots pass before `tick_schedules`.
    pub misfire_policy: MisfirePolicy,
    /// Current lifecycle status.
    pub status: ScheduleStatus,
    /// Next scheduled fire timestamp in UTC unix milliseconds, or `None` when paused or deleted.
    pub next_run_at: Option<u64>,
    /// Most recent fired slot timestamp in UTC unix milliseconds, if any.
    pub last_run_at: Option<u64>,
    /// Most recent spawned promise identifier, if any.
    pub last_promise_id: Option<PromiseId>,
    /// Verified public key of the creator authorized to pause, resume, or delete this schedule.
    pub requester_identity: ActorPublicKey,
    /// Creation timestamp in UTC unix milliseconds.
    pub created_at: u64,
    /// Last modification timestamp in UTC unix milliseconds.
    pub updated_at: u64,
    /// Optional retry policy copied onto spawned tasks.
    pub retry_policy: Option<RetryPolicy>,
    /// Optional quarantine policy copied onto spawned tasks.
    pub quarantine_policy: Option<QuarantinePolicy>,
    /// Optional normalized flat ancestry group identifier copied onto spawned tasks.
    pub ancestry_group_id: Option<String>,
    /// Optional holiday calendar controlling non-working days and active date windows.
    #[serde(default)]
    pub calendar: Option<HolidayCalendar>,
    /// Policy controlling how cron matches on non-working days are handled.
    #[serde(default)]
    pub holiday_policy: HolidayPolicy,
}

/// Result of `create_schedule` distinguishing new creation from idempotent replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreateScheduleOutcome {
    /// Store persisted a new schedule record.
    Created(Schedule),
    /// Store returned an existing matching schedule record unchanged.
    Existing(Schedule),
}

impl CreateScheduleOutcome {
    /// Returns `true` when this outcome created a new record.
    #[must_use]
    pub const fn is_created(&self) -> bool {
        matches!(self, Self::Created(_))
    }

    /// Returns `true` when this outcome matched an existing record.
    #[must_use]
    pub const fn is_existing(&self) -> bool {
        matches!(self, Self::Existing(_))
    }

    /// Borrows the inner [`Schedule`].
    #[must_use]
    pub const fn schedule(&self) -> &Schedule {
        match self {
            Self::Created(schedule) | Self::Existing(schedule) => schedule,
        }
    }

    /// Consumes this outcome and returns the inner [`Schedule`].
    #[must_use]
    pub fn into_schedule(self) -> Schedule {
        match self {
            Self::Created(schedule) | Self::Existing(schedule) => schedule,
        }
    }
}

/// Request payload for `create_schedule`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateScheduleRequest {
    /// Unique schedule name.
    pub unique_name: String,
    /// Cron expression (5-field, 6-field, or macro).
    pub cron: String,
    /// Timezone string (`"UTC"`, `±HH:MM`, or IANA name).
    pub timezone: String,
    /// Action name for spawned tasks.
    pub action_name: String,
    /// Action version for spawned tasks.
    pub version: String,
    /// Typed input payload for spawned tasks.
    pub data: PromisePayload,
    /// Structured opaque metadata copied onto spawned tasks.
    pub metadata: BTreeMap<String, String>,
    /// Execution deadline window in milliseconds from each `fire_ts`.
    pub promise_timeout_ms: u64,
    /// Overlap policy when `last_promise_id` is still `Pending`.
    pub overlap_policy: OverlapPolicy,
    /// Misfire policy when multiple slots pass before `tick_schedules`.
    pub misfire_policy: MisfirePolicy,
    /// Optional retry policy copied onto spawned tasks.
    pub retry_policy: Option<RetryPolicy>,
    /// Optional quarantine policy copied onto spawned tasks.
    pub quarantine_policy: Option<QuarantinePolicy>,
    /// Optional flat ancestry group identifier copied onto spawned tasks.
    pub ancestry_group_id: Option<String>,
    /// Optional holiday calendar controlling non-working days and active date windows.
    #[serde(default)]
    pub calendar: Option<HolidayCalendar>,
    /// Policy controlling how cron matches on non-working days are handled.
    #[serde(default)]
    pub holiday_policy: HolidayPolicy,
}

impl CreateScheduleRequest {
    /// Creates a [`CreateScheduleRequestBuilder`] with sensible defaults.
    ///
    /// Defaults:
    /// - `timezone`: `"UTC"`
    /// - `promise_timeout_ms`: `60_000` (60 seconds)
    /// - `overlap_policy`: [`OverlapPolicy::Skip`]
    /// - `misfire_policy`: [`MisfirePolicy::FireOnce`]
    /// - `holiday_policy`: [`HolidayPolicy::Skip`]
    #[must_use]
    #[allow(clippy::needless_pass_by_value)]
    pub fn builder(
        unique_name: impl Into<String>,
        cron: impl Into<String>,
        action: impl ActionDescriptor,
        data: PromisePayload,
    ) -> CreateScheduleRequestBuilder {
        CreateScheduleRequestBuilder {
            unique_name: unique_name.into(),
            cron: cron.into(),
            timezone: String::from("UTC"),
            action_name: action.action_name().to_owned(),
            version: action.version().to_owned(),
            data,
            metadata: BTreeMap::new(),
            promise_timeout_ms: 60_000,
            overlap_policy: OverlapPolicy::Skip,
            misfire_policy: MisfirePolicy::FireOnce,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            calendar: None,
            holiday_policy: HolidayPolicy::Skip,
        }
    }
}

/// Fluent builder for [`CreateScheduleRequest`].
#[derive(Clone, Debug)]
pub struct CreateScheduleRequestBuilder {
    unique_name: String,
    cron: String,
    timezone: String,
    action_name: String,
    version: String,
    data: PromisePayload,
    metadata: BTreeMap<String, String>,
    promise_timeout_ms: u64,
    overlap_policy: OverlapPolicy,
    misfire_policy: MisfirePolicy,
    retry_policy: Option<RetryPolicy>,
    quarantine_policy: Option<QuarantinePolicy>,
    ancestry_group_id: Option<String>,
    calendar: Option<HolidayCalendar>,
    holiday_policy: HolidayPolicy,
}

impl CreateScheduleRequestBuilder {
    /// Sets the schedule timezone (`"UTC"`, `±HH:MM`, or IANA name).
    #[must_use]
    pub fn with_timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = timezone.into();
        self
    }

    /// Sets the execution deadline window in milliseconds from each fire timestamp.
    #[must_use]
    pub const fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.promise_timeout_ms = timeout_ms;
        self
    }

    /// Sets the [`OverlapPolicy`] when a previous run is still pending.
    #[must_use]
    pub const fn with_overlap_policy(mut self, policy: OverlapPolicy) -> Self {
        self.overlap_policy = policy;
        self
    }

    /// Sets the [`MisfirePolicy`] when multiple slots pass before a tick.
    #[must_use]
    pub const fn with_misfire_policy(mut self, policy: MisfirePolicy) -> Self {
        self.misfire_policy = policy;
        self
    }

    /// Attaches a [`RetryPolicy`] copied onto spawned tasks.
    #[must_use]
    pub const fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = Some(policy);
        self
    }

    /// Attaches a [`QuarantinePolicy`] copied onto spawned tasks.
    #[must_use]
    pub const fn with_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.quarantine_policy = Some(policy);
        self
    }

    /// Attaches a flat ancestry group identifier copied onto spawned tasks.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Attaches a [`HolidayCalendar`] controlling non-working days and active date windows.
    #[must_use]
    pub fn with_calendar(mut self, calendar: HolidayCalendar) -> Self {
        self.calendar = Some(calendar);
        self
    }

    /// Sets the [`HolidayPolicy`] controlling how cron matches on non-working days behave.
    #[must_use]
    pub const fn with_holiday_policy(mut self, policy: HolidayPolicy) -> Self {
        self.holiday_policy = policy;
        self
    }

    /// Inserts one metadata key-value entry copied onto spawned tasks.
    #[must_use]
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Consumes this builder and returns the finished [`CreateScheduleRequest`].
    #[must_use]
    pub fn build(self) -> CreateScheduleRequest {
        CreateScheduleRequest {
            unique_name: self.unique_name,
            cron: self.cron,
            timezone: self.timezone,
            action_name: self.action_name,
            version: self.version,
            data: self.data,
            metadata: self.metadata,
            promise_timeout_ms: self.promise_timeout_ms,
            overlap_policy: self.overlap_policy,
            misfire_policy: self.misfire_policy,
            retry_policy: self.retry_policy,
            quarantine_policy: self.quarantine_policy,
            ancestry_group_id: self.ancestry_group_id,
            calendar: self.calendar,
            holiday_policy: self.holiday_policy,
        }
    }
}

/// Request payload for `pause_schedule`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PauseScheduleRequest {
    /// Identifier of the schedule to pause.
    pub schedule_id: ScheduleId,
}

/// Request payload for `resume_schedule`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeScheduleRequest {
    /// Identifier of the schedule to resume.
    pub schedule_id: ScheduleId,
}

/// Request payload for `delete_schedule`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteScheduleRequest {
    /// Identifier of the schedule to soft-delete.
    pub schedule_id: ScheduleId,
}

/// Filter and cursor pagination parameters for `list_schedules`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleListQuery {
    /// Optional status filter.
    pub status: Option<ScheduleStatus>,
    /// Exclusive lower-bound cursor on lowercase `unique_name`.
    pub after_name: Option<String>,
    /// Maximum number of schedules to return, clamped by `PromiseConfig::max_schedule_page_size`.
    pub limit: Option<usize>,
}

impl ScheduleListQuery {
    /// Filters schedules to one [`ScheduleStatus`].
    #[must_use]
    pub const fn with_status(mut self, status: ScheduleStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Sets the exclusive lower-bound `unique_name` cursor.
    #[must_use]
    pub fn after_name(mut self, name: impl Into<String>) -> Self {
        self.after_name = Some(name.into());
        self
    }

    /// Sets the requested maximum number of schedules in this page.
    #[must_use]
    pub const fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// Page of ordered [`Schedule`] records returned by `list_schedules`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulePage {
    /// Matching schedules ordered by `unique_name ASC`.
    pub schedules: Vec<Schedule>,
    /// Cursor for the next page, or `None` when no further matching schedules exist.
    pub next_after_name: Option<String>,
}

/// Summary returned by `tick_schedules`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickSchedulesReport {
    /// Newly spawned promise identifiers created during this tick.
    pub fired_promise_ids: Vec<PromiseId>,
    /// Schedule identifiers skipped by `OverlapPolicy::Skip` during this tick.
    pub skipped_schedule_ids: Vec<ScheduleId>,
    /// Previous promise identifiers cancelled by `OverlapPolicy::CancelPrevious` during this tick.
    pub cancelled_promise_ids: Vec<PromiseId>,
    /// Pending delayed task promise identifiers whose `start_at <= now` during this tick.
    pub ready_delayed_promises: Vec<PromiseId>,
    /// Earliest upcoming active schedule `next_run_at` or pending future delayed task `start_at`.
    pub next_wake_at: Option<u64>,
}

const fn weekday_tag_byte(weekday: Weekday) -> u8 {
    match weekday {
        Weekday::Monday => 1,
        Weekday::Tuesday => 2,
        Weekday::Wednesday => 3,
        Weekday::Thursday => 4,
        Weekday::Friday => 5,
        Weekday::Saturday => 6,
        Weekday::Sunday => 7,
    }
}

const fn observed_rule_tag_byte(rule: ObservedRule) -> u8 {
    match rule {
        ObservedRule::None => 0,
        ObservedRule::NearestWeekday => 1,
        ObservedRule::FollowingMonday => 2,
    }
}

const fn holiday_policy_tag_byte(policy: HolidayPolicy) -> u8 {
    match policy {
        HolidayPolicy::Skip => 0,
        HolidayPolicy::ShiftNextBusinessDay => 1,
        HolidayPolicy::ShiftPreviousBusinessDay => 2,
    }
}

fn push_calendar_date(out: &mut Vec<u8>, date: CalendarDate) {
    out.extend_from_slice(&date.year.to_be_bytes());
    out.push(date.month.to_ne_bytes()[0]);
    out.push(date.day.to_ne_bytes()[0]);
}

fn push_opt_holiday_calendar(out: &mut Vec<u8>, calendar: Option<&HolidayCalendar>) {
    match calendar {
        None => out.push(0),
        Some(cal) => {
            out.push(1);
            push_str(out, &cal.name);
            let rules_len = u64::try_from(cal.rules.len()).unwrap_or(u64::MAX);
            out.extend_from_slice(&rules_len.to_be_bytes());
            for rule in &cal.rules {
                match *rule {
                    HolidayRule::FixedDate {
                        month,
                        day,
                        observed,
                    } => {
                        out.push(0);
                        out.push(month.to_ne_bytes()[0]);
                        out.push(day.to_ne_bytes()[0]);
                        out.push(observed_rule_tag_byte(observed));
                    }
                    HolidayRule::NthWeekdayOfMonth {
                        month,
                        weekday,
                        nth,
                    } => {
                        out.push(1);
                        out.push(month.to_ne_bytes()[0]);
                        out.push(weekday_tag_byte(weekday));
                        out.push(nth.to_ne_bytes()[0]);
                    }
                    HolidayRule::ExactDate(date) => {
                        out.push(2);
                        push_calendar_date(out, date);
                    }
                    HolidayRule::DateRange(range) => {
                        out.push(3);
                        push_calendar_date(out, range.start);
                        push_calendar_date(out, range.end);
                    }
                }
            }
            let windows_len = u64::try_from(cal.active_windows.len()).unwrap_or(u64::MAX);
            out.extend_from_slice(&windows_len.to_be_bytes());
            for window in &cal.active_windows {
                push_calendar_date(out, window.start);
                push_calendar_date(out, window.end);
            }
            out.push(u8::from(cal.exclude_weekends));
        }
    }
}

impl CanonicalSigningPayload for CreateScheduleRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "create_schedule:v1");
        push_str(&mut out, &self.unique_name);
        push_str(&mut out, &self.cron);
        push_str(&mut out, &self.timezone);
        push_str(&mut out, &self.action_name);
        push_str(&mut out, &self.version);
        push_payload(&mut out, &self.data);
        push_metadata(&mut out, &self.metadata);
        out.extend_from_slice(&self.promise_timeout_ms.to_be_bytes());
        out.push(self.overlap_policy.tag_byte());
        push_misfire_policy(&mut out, self.misfire_policy);
        push_opt_retry_policy(&mut out, self.retry_policy);
        push_opt_quarantine_policy(&mut out, self.quarantine_policy);
        push_opt_str(&mut out, self.ancestry_group_id.as_deref());
        push_opt_holiday_calendar(&mut out, self.calendar.as_ref());
        out.push(holiday_policy_tag_byte(self.holiday_policy));
        out
    }
}

impl CanonicalSigningPayload for ClearQuarantineRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "clear_quarantine:v1");
        push_str(&mut out, &self.action_name);
        push_str(&mut out, &self.version);
        push_str(&mut out, &self.scope_key);
        out
    }
}

impl CanonicalSigningPayload for PauseScheduleRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "pause_schedule:v1");
        out.extend_from_slice(self.schedule_id.as_uuid().as_uuid().as_bytes());
        out
    }
}

impl CanonicalSigningPayload for ResumeScheduleRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "resume_schedule:v1");
        out.extend_from_slice(self.schedule_id.as_uuid().as_uuid().as_bytes());
        out
    }
}

impl CanonicalSigningPayload for DeleteScheduleRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "delete_schedule:v1");
        out.extend_from_slice(self.schedule_id.as_uuid().as_uuid().as_bytes());
        out
    }
}

/// Target selector for `trigger_promise`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum TriggerTarget {
    /// Identifies the target promise by deterministic [`PromiseId`].
    ById(PromiseId),
    /// Identifies the target promise by `unique_name` (matched case-insensitively).
    ByName(String),
}

/// Signed request payload for `trigger_promise`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerPromiseRequest {
    /// Target promise identifier or unique name.
    pub target: TriggerTarget,
    /// Optional typed payload delivered by the external trigger.
    #[serde(default)]
    pub trigger_payload: Option<PromisePayload>,
    /// Optional caller-supplied idempotency key recorded in audit details.
    #[serde(default)]
    pub idempotency_key: Option<String>,
}

impl TriggerPromiseRequest {
    /// Creates a trigger request targeting one promise by [`PromiseId`].
    #[must_use]
    pub const fn by_id(id: PromiseId) -> Self {
        Self {
            target: TriggerTarget::ById(id),
            trigger_payload: None,
            idempotency_key: None,
        }
    }

    /// Creates a trigger request targeting one promise by `unique_name`.
    #[must_use]
    pub fn by_name(name: impl Into<String>) -> Self {
        Self {
            target: TriggerTarget::ByName(name.into()),
            trigger_payload: None,
            idempotency_key: None,
        }
    }

    /// Attaches the typed [`PromisePayload`] delivered by this trigger.
    #[must_use]
    pub fn with_payload(mut self, payload: PromisePayload) -> Self {
        self.trigger_payload = Some(payload);
        self
    }

    /// Attaches a caller-supplied idempotency key recorded in audit details.
    #[must_use]
    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

impl CanonicalSigningPayload for TriggerPromiseRequest {
    fn signing_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_str(&mut out, "trigger_promise:v1");
        match &self.target {
            TriggerTarget::ById(id) => {
                out.push(0);
                out.extend_from_slice(id.as_uuid().as_uuid().as_bytes());
            }
            TriggerTarget::ByName(name) => {
                out.push(1);
                push_str(&mut out, name);
            }
        }
        push_opt_payload(&mut out, self.trigger_payload.as_ref());
        push_opt_str(&mut out, self.idempotency_key.as_deref());
        out
    }
}

/// Result of `trigger_promise` distinguishing a fresh trigger from an idempotent replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerOutcome {
    /// Trigger flipped `awaiting_trigger` from `true` to `false`.
    Triggered(Promise),
    /// Promise was already triggered earlier with an identical `trigger_payload`.
    AlreadyTriggered(Promise),
}

impl TriggerOutcome {
    /// Returns `true` when this call newly triggered the promise.
    #[must_use]
    pub const fn is_triggered(&self) -> bool {
        matches!(self, Self::Triggered(_))
    }

    /// Returns `true` when this call matched an earlier identical trigger.
    #[must_use]
    pub const fn is_already_triggered(&self) -> bool {
        matches!(self, Self::AlreadyTriggered(_))
    }

    /// Borrows the resulting [`Promise`].
    #[must_use]
    pub const fn promise(&self) -> &Promise {
        match self {
            Self::Triggered(promise) | Self::AlreadyTriggered(promise) => promise,
        }
    }

    /// Consumes this outcome and returns the resulting [`Promise`].
    #[must_use]
    pub fn into_promise(self) -> Promise {
        match self {
            Self::Triggered(promise) | Self::AlreadyTriggered(promise) => promise,
        }
    }
}

/// Time window filter for operational metrics and dead-letter queries.
///
/// All ranges use half-open `[start_ms, end_ms)` UTC unix millisecond bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MetricsTimeFilter {
    /// No time restriction.
    #[default]
    All,
    /// Single UTC calendar date (`YYYY-MM-DD`), covering `[00:00:00.000Z, next day 00:00:00.000Z)`.
    Date(CalendarDate),
    /// Explicit half-open UTC unix millisecond range `[start_ms, end_ms)` where `start_ms < end_ms`.
    DateRange {
        /// Inclusive start timestamp in UTC unix milliseconds.
        start_ms: u64,
        /// Exclusive end timestamp in UTC unix milliseconds.
        end_ms: u64,
    },
}

impl MetricsTimeFilter {
    /// Resolves this filter into optional half-open UTC unix millisecond bounds `[start_ms, end_ms)`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidQuery`] when a calendar date is invalid or `start_ms >= end_ms`.
    pub fn resolve_bounds(&self) -> Result<Option<(u64, u64)>, PromiseStoreError> {
        match *self {
            Self::All => Ok(None),
            Self::Date(date) => {
                date.utc_day_bounds_ms()
                    .map(Some)
                    .map_err(|err| PromiseStoreError::InvalidQuery {
                        reason: err.to_string(),
                    })
            }
            Self::DateRange { start_ms, end_ms } => {
                if start_ms >= end_ms {
                    return Err(PromiseStoreError::InvalidQuery {
                        reason: format!(
                            "date range start_ms ({start_ms}) must be less than end_ms ({end_ms})"
                        ),
                    });
                }
                Ok(Some((start_ms, end_ms)))
            }
        }
    }
}

/// Filter parameters for `get_operational_metrics`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationalMetricsQuery {
    /// Time window filter.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Optional exact action name filter.
    #[serde(default)]
    pub action_name: Option<String>,
    /// Optional root workflow scope filter (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Optional flat ancestry group identifier filter (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
}

impl OperationalMetricsQuery {
    /// Creates an unrestricted query matching all operational metrics.
    #[must_use]
    pub fn all() -> Self {
        Self::default()
    }

    /// Creates a query scoped to one Coordinated Universal Time (UTC) calendar date.
    #[must_use]
    pub fn for_date(date: CalendarDate) -> Self {
        Self {
            time_filter: MetricsTimeFilter::Date(date),
            ..Self::default()
        }
    }

    /// Creates a query scoped to a half-open UTC unix millisecond range `[start_ms, end_ms)`.
    #[must_use]
    pub fn for_range(start_ms: u64, end_ms: u64) -> Self {
        Self {
            time_filter: MetricsTimeFilter::DateRange { start_ms, end_ms },
            ..Self::default()
        }
    }

    /// Filters operational metrics to one exact `action_name`.
    #[must_use]
    pub fn with_action(mut self, action_name: impl Into<String>) -> Self {
        self.action_name = Some(action_name.into());
        self
    }

    /// Filters operational metrics to one `root_scope`.
    #[must_use]
    pub fn with_scope(mut self, root_scope: impl Into<String>) -> Self {
        self.root_scope = Some(root_scope.into());
        self
    }

    /// Filters operational metrics to one flat `ancestry_group_id`.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.ancestry_group_id = Some(group_id.into());
        self
    }
}

/// Per-action terminal failure breakdown inside [`OperationalMetrics`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionFailureCount {
    /// Action name.
    pub action_name: String,
    /// Count of `RejectedFailed` promises.
    pub failed: u64,
    /// Count of `RejectedTimeout` promises.
    pub timeout: u64,
    /// Count of `RejectedCancelled` promises.
    pub cancelled: u64,
}

/// Operational health and failure counts returned by `get_operational_metrics`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationalMetrics {
    /// Count of `Pending` promises (includes `awaiting_trigger` and `locked`).
    pub pending: u64,
    /// Count of `Pending` promises with `awaiting_trigger == true`.
    pub awaiting_trigger: u64,
    /// Count of `Pending` promises whose linked task is `Locked` or `Blocked`.
    pub locked: u64,
    /// Count of `Resolved` promises.
    pub resolved: u64,
    /// Count of `RejectedFailed` promises.
    pub rejected_failed: u64,
    /// Count of `RejectedTimeout` promises.
    pub rejected_timeout: u64,
    /// Count of `RejectedCancelled` promises.
    pub rejected_cancelled: u64,
    /// Live count of `QuarantineStatus::Quarantined` records matching `action_name` and `root_scope`.
    pub active_quarantines: u64,
    /// Sum of `rejected_failed + rejected_timeout`.
    pub total_dead_letters: u64,
    /// Per-action failure breakdown sorted by `action_name ASC` (only actions with non-zero failures).
    pub by_action: Vec<ActionFailureCount>,
}

const fn default_true() -> bool {
    true
}

/// Filter and pagination parameters for `list_dead_letters`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadLetterQuery {
    /// Time window filter applied to `settled_at`.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Optional exact action name filter.
    #[serde(default)]
    pub action_name: Option<String>,
    /// Optional root workflow scope filter (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Optional flat ancestry group identifier filter (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Include `RejectedFailed` promises (defaults to `true`).
    #[serde(default = "default_true")]
    pub include_failed: bool,
    /// Include `RejectedTimeout` promises (defaults to `true`).
    #[serde(default = "default_true")]
    pub include_timeout: bool,
    /// Include `RejectedCancelled` promises (defaults to `false`).
    #[serde(default)]
    pub include_cancelled: bool,
    /// Maximum items requested; clamped by `PromiseConfig::max_list_limit`.
    pub limit: usize,
    /// Opaque keyset cursor (`"{settled_at}_{promise_id}"`) from a previous [`DeadLetterPage`].
    #[serde(default)]
    pub cursor: Option<String>,
}

impl Default for DeadLetterQuery {
    fn default() -> Self {
        Self {
            time_filter: MetricsTimeFilter::All,
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
            include_failed: true,
            include_timeout: true,
            include_cancelled: false,
            limit: 100,
            cursor: None,
        }
    }
}

impl DeadLetterQuery {
    /// Creates a dead-letter query with default filters (`limit = 100`).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filters dead-letter entries to one Coordinated Universal Time (UTC) calendar date.
    #[must_use]
    pub const fn with_date(mut self, date: CalendarDate) -> Self {
        self.time_filter = MetricsTimeFilter::Date(date);
        self
    }

    /// Filters dead-letter entries to a half-open UTC unix millisecond range `[start_ms, end_ms)`.
    #[must_use]
    pub const fn with_range(mut self, start_ms: u64, end_ms: u64) -> Self {
        self.time_filter = MetricsTimeFilter::DateRange { start_ms, end_ms };
        self
    }

    /// Filters dead-letter entries to one exact `action_name`.
    #[must_use]
    pub fn with_action(mut self, action_name: impl Into<String>) -> Self {
        self.action_name = Some(action_name.into());
        self
    }

    /// Filters dead-letter entries to one `root_scope`.
    #[must_use]
    pub fn with_scope(mut self, root_scope: impl Into<String>) -> Self {
        self.root_scope = Some(root_scope.into());
        self
    }

    /// Filters dead-letter entries to one flat `ancestry_group_id`.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Sets the requested maximum number of dead-letter entries in this page.
    #[must_use]
    pub const fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// Sets the opaque keyset cursor for the next page.
    #[must_use]
    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }
}

/// Paginated list of dead-letter promises ordered by `(settled_at DESC, id DESC)`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadLetterPage {
    /// Matching dead-letter promises in deterministic `(settled_at DESC, id DESC)` order.
    pub items: Vec<Promise>,
    /// Opaque cursor for the next page, or `None` when no further items exist.
    pub next_cursor: Option<String>,
}

/// Unique deterministic identifier of one [`PromiseAuditEvent`].
pub type AuditEntryId = UuidV8;

/// Alias for [`AuditEventPage`] returned by `list_audit_page`.
pub type AuditPage = AuditEventPage;

/// Filter and page-size parameters for paginated promise streaming (`list_promises_page`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromiseStreamFilter {
    /// Coordinated Universal Time (UTC) time window applied to `created_at`.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Optional exact promise status filter.
    #[serde(default)]
    pub status: Option<PromiseStatus>,
    /// Optional exact action name filter.
    #[serde(default)]
    pub action_name: Option<String>,
    /// Optional root workflow scope filter (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Optional flat ancestry group identifier filter (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Requested page size, clamped to `1..=PromiseConfig::max_list_limit`.
    #[serde(default)]
    pub page_size: Option<usize>,
}

impl PromiseStreamFilter {
    /// Sets the UTC time window applied to `created_at`.
    #[must_use]
    pub const fn with_time_filter(mut self, time_filter: MetricsTimeFilter) -> Self {
        self.time_filter = time_filter;
        self
    }

    /// Filters promises by exact [`PromiseStatus`].
    #[must_use]
    pub const fn with_status(mut self, status: PromiseStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Filters promises by exact `action_name`.
    #[must_use]
    pub fn with_action_name(mut self, action_name: impl Into<String>) -> Self {
        self.action_name = Some(action_name.into());
        self
    }

    /// Filters promises by root workflow scope (matched case-insensitively).
    #[must_use]
    pub fn with_root_scope(mut self, root_scope: impl Into<String>) -> Self {
        self.root_scope = Some(root_scope.into());
        self
    }

    /// Filters promises by flat `ancestry_group_id` (normalized to lowercase).
    #[must_use]
    pub fn with_ancestry_group_id(mut self, ancestry_group_id: impl Into<String>) -> Self {
        self.ancestry_group_id = Some(ancestry_group_id.into());
        self
    }

    /// Sets the requested maximum number of promises per page.
    #[must_use]
    pub const fn with_page_size(mut self, page_size: usize) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

/// Paginated list of promises ordered by `(created_at ASC, id ASC)`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromisePage {
    /// Matching promises in deterministic `(created_at ASC, id ASC)` order.
    pub items: Vec<Promise>,
    /// Opaque keyset cursor `"{created_at}_{promise_id}"` for the next page, or `None` when done.
    pub next_cursor: Option<String>,
}

/// Filter and page-size parameters for paginated audit streaming (`list_audit_page`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditStreamFilter {
    /// Restricts results to events for one promise.
    #[serde(default)]
    pub promise_id: Option<PromiseId>,
    /// Restricts results to events matching this root scope (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Restricts results to events whose promise belongs to this ancestry group (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Restricts results to one [`AuditEventType`].
    #[serde(default)]
    pub event_type: Option<AuditEventType>,
    /// UTC time window applied to `occurred_at`.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Requested page size, clamped to `1..=PromiseConfig::max_audit_page_size`.
    #[serde(default)]
    pub page_size: Option<usize>,
}

impl AuditStreamFilter {
    /// Restricts results to events for one [`PromiseId`].
    #[must_use]
    pub const fn with_promise_id(mut self, promise_id: PromiseId) -> Self {
        self.promise_id = Some(promise_id);
        self
    }

    /// Restricts results to events matching `root_scope` (matched case-insensitively).
    #[must_use]
    pub fn with_root_scope(mut self, root_scope: impl Into<String>) -> Self {
        self.root_scope = Some(root_scope.into());
        self
    }

    /// Restricts results to events whose promise belongs to `ancestry_group_id`.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, ancestry_group_id: impl Into<String>) -> Self {
        self.ancestry_group_id = Some(ancestry_group_id.into());
        self
    }

    /// Restricts results to one [`AuditEventType`].
    #[must_use]
    pub const fn with_event_type(mut self, event_type: AuditEventType) -> Self {
        self.event_type = Some(event_type);
        self
    }

    /// Sets the UTC time window applied to `occurred_at`.
    #[must_use]
    pub const fn with_time_filter(mut self, time_filter: MetricsTimeFilter) -> Self {
        self.time_filter = time_filter;
        self
    }

    /// Sets the requested maximum number of audit events per page.
    #[must_use]
    pub const fn with_page_size(mut self, page_size: usize) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

/// Target selector for pruning audit log entries via `delete_audit_logs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuditDeleteFilter {
    /// Deletes every audit log entry in the store.
    All,
    /// Deletes audit log entries whose `event_id` is in the provided list.
    ByIds(Vec<AuditEntryId>),
    /// Deletes audit log entries matching all predicates in the filter (`page_size` is ignored).
    Matching(AuditStreamFilter),
}

/// Lifecycle state of a human approval request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    /// Awaiting a human decision.
    Pending,
    /// Approved by a human principal and ready for single-use consumption.
    Approved,
    /// Denied by a human principal.
    Denied,
    /// Consumed once by the original requester before executing the guarded action.
    Consumed,
    /// Expired before decision or before consumption.
    Expired,
}

impl ApprovalStatus {
    /// Returns the lowercase wire name for this approval status.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Consumed => "consumed",
            Self::Expired => "expired",
        }
    }

    /// Parses a lowercase approval status name.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::Storage`] when `name` is not recognized.
    pub fn from_str_name(name: &str) -> Result<Self, PromiseStoreError> {
        match name {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "denied" => Ok(Self::Denied),
            "consumed" => Ok(Self::Consumed),
            "expired" => Ok(Self::Expired),
            other => Err(PromiseStoreError::Storage(format!(
                "unknown approval status: {other}"
            ))),
        }
    }
}

/// Persisted approval request created when an authorizer returns `RequireApproval`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    /// Unique approval identifier.
    pub approval_id: String,
    /// Principal kind of the original requester (`"human"`, `"agent"`, or `"worker"`).
    pub requester_kind: String,
    /// Subject identity of the original requester.
    pub requester_subject: String,
    /// Guarded action name requiring approval.
    pub action_name: String,
    /// Validated dot-delimited target scope requested for approval.
    pub target_scope: String,
    /// Non-empty policy reason explaining why approval is required.
    pub reason: String,
    /// Requested expiry timestamp in Coordinated Universal Time (UTC) unix milliseconds.
    pub expires_at_ms: u64,
    /// Current lifecycle state.
    pub status: ApprovalStatus,
    /// Scope granted by the human approver (`Some` when `Approved` or `Consumed`).
    pub granted_scope: Option<String>,
    /// Expiry granted by the human approver in UTC unix milliseconds.
    pub granted_expires_at_ms: Option<u64>,
    /// Subject identity of the human approver who decided this request.
    pub decided_by_subject: Option<String>,
    /// Reason supplied with the decision (required on `Denied`, optional on `Approved`).
    pub decision_reason: Option<String>,
    /// Creation timestamp in UTC unix milliseconds.
    pub created_at_ms: u64,
    /// Last update timestamp in UTC unix milliseconds.
    pub updated_at_ms: u64,
}

/// Human-only decision applied to a `Pending` [`ApprovalRequest`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum ApprovalDecision {
    /// Approve with a scope equal to or narrower than requested and expiry not later than requested.
    Approved {
        /// Granted dot-delimited scope.
        granted_scope: String,
        /// Granted expiry timestamp in UTC unix milliseconds.
        granted_expires_at_ms: u64,
        /// Optional human rationale.
        reason: Option<String>,
    },
    /// Deny with a mandatory non-empty reason.
    Denied {
        /// Non-empty denial reason.
        reason: String,
    },
}

/// Parameters for atomically consuming an `Approved` [`ApprovalRequest`] once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsumeApprovalRequest {
    /// Identifier of the approval request to consume.
    pub approval_id: String,
    /// Principal kind of the resubmitting caller.
    pub requester_kind: String,
    /// Subject identity of the resubmitting caller.
    pub requester_subject: String,
    /// Guarded action name being executed.
    pub action_name: String,
    /// Requested dot-delimited scope for this execution.
    pub requested_scope: String,
    /// Current wall-clock timestamp in UTC unix milliseconds.
    pub now_ms: u64,
}

/// Lifecycle state of a server-boundary [`GuardAuditEntry`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardAuditStatus {
    /// Recorded before executing an authorized `Write` or `Destructive` mutation.
    Pending,
    /// Mutation completed successfully.
    Succeeded,
    /// Mutation failed during execution.
    Failed,
    /// Point-in-time event (`AuthorizationDenied`, `ApprovalRequested`, `ApprovalGranted`, `ApprovalDenied`).
    Recorded,
}

impl GuardAuditStatus {
    /// Returns the lowercase wire name for this audit status.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Recorded => "recorded",
        }
    }

    /// Parses a lowercase guard audit status name.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::Storage`] when `name` is not recognized.
    pub fn from_str_name(name: &str) -> Result<Self, PromiseStoreError> {
        match name {
            "pending" => Ok(Self::Pending),
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "recorded" => Ok(Self::Recorded),
            other => Err(PromiseStoreError::Storage(format!(
                "unknown guard audit status: {other}"
            ))),
        }
    }
}

/// Durable server-boundary audit record for authorization denials, mutations, and approvals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardAuditEntry {
    /// Unique audit record identifier.
    pub audit_id: String,
    /// Audit event type (for example `authorization_denied`, `mutation_audit`, `approval_requested`).
    pub event_type: String,
    /// Lifecycle state of this audit entry.
    pub status: GuardAuditStatus,
    /// Caller principal kind (`"human"`, `"agent"`, `"worker"`, or `"anonymous"`).
    pub principal_kind: String,
    /// Caller subject identity (empty only when unauthenticated caller fails closed).
    pub principal_subject: String,
    /// Requested action name.
    pub action_name: String,
    /// Guarded action kind (`"read"`, `"write"`, or `"destructive"`).
    pub action_kind: String,
    /// Optional validated resource scope (never reveals target existence on `Deny`).
    pub resource_scope: Option<String>,
    /// Optional related approval identifier.
    pub approval_id: Option<String>,
    /// Optional denial or approval reason.
    pub reason: Option<String>,
    /// Event timestamp in UTC unix milliseconds.
    pub occurred_at_ms: u64,
    /// Last update timestamp in UTC unix milliseconds.
    pub updated_at_ms: u64,
    /// Structured JSON metadata (zero target existence details on `AuthorizationDenied`).
    pub details: JsonValue,
}
