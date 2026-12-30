//! Typed errors for durable promise and task store operations.

use crate::durable::promises::shared::types::{Promise, ScheduleId};
use derive_more::{Debug, Display, Error};

/// Errors returned by [`crate::durable::promises::shared::PromiseStore`] operations.
#[derive(Clone, Debug, Display, Error, PartialEq, Eq)]
pub enum PromiseStoreError {
    /// Existing record for the same unique name has different parameters.
    #[display("parameter conflict with existing record")]
    ParameterConflict,

    /// New task deadline is at or before server time.
    #[display("deadline is at or before server time")]
    PastDeadline,

    /// Requested deadline exceeds the configured maximum duration or violates ancestor limits.
    #[display("deadline exceeds configured maximum duration")]
    InvalidDeadline,

    /// Lease duration is zero, negative, or exceeds limits.
    #[display("lease duration must be greater than zero")]
    InvalidLeaseDuration,

    /// Requested promise or task does not exist.
    #[display("promise or task not found")]
    NotFound,

    /// Task is not currently in a locked state.
    #[display("task is not locked")]
    NotLocked,

    /// Caller identity does not match the owning worker.
    #[display("caller is not the owning worker")]
    NotOwner,

    /// Supplied fence does not match the current task fence.
    #[display("task fence does not match")]
    FenceMismatch,

    /// Task lease expired before the operation ran.
    #[display("task lease has expired")]
    LeaseExpired,

    /// Promise deadline passed on the server clock.
    #[display("promise deadline has expired")]
    DeadlineExpired,

    /// Parent task cannot settle while non-detached children stay pending.
    #[display("parent task is blocked by pending children")]
    BlockedByPendingChildren,

    /// Caller supplied a version that differs from the stored promise version.
    #[display("version does not match promise version")]
    VersionMismatch,

    /// Caller attempted direct taskless settlement on a task-backed promise.
    #[display("task-backed promise rejects direct taskless settlement")]
    DirectTasklessSettleForbidden,

    /// Promise is already in a terminal state.
    #[display("promise is already settled")]
    AlreadySettled(#[error(ignore)] Box<Promise>),

    /// Caller is neither the recorded requester nor the active owning worker.
    #[display("caller is not authorized to cancel promise")]
    UnauthorizedCancel,

    /// Request signature failed verification against the claimed actor public key.
    #[display("request signature is invalid")]
    InvalidSignature,

    /// Parent-child lineage violates same-root, existence, or acyclic rules.
    #[display("invalid parent-child lineage")]
    InvalidLineage,

    /// Backend name limits violate `max_segment_bytes >= 1` or `max_name_bytes >= max_segment_bytes`.
    #[display("invalid name limits")]
    InvalidNameLimits,

    /// Promise name starts with the reserved `task::` prefix.
    #[display("promise name must not start with reserved task:: prefix")]
    ReservedTaskPrefix,

    /// Raw promise name violates root, direct-child, or nested sub-child syntax.
    #[display("invalid promise name syntax")]
    InvalidPromiseName,

    /// Segment is empty or contains a forbidden character.
    #[display("invalid promise name segment")]
    InvalidSegment,

    /// Segment UTF-8 byte length exceeds `NameLimits::max_segment_bytes`.
    #[display("segment exceeds maximum byte length")]
    SegmentTooLong,

    /// Promise name UTF-8 byte length exceeds `NameLimits::max_name_bytes`.
    #[display("promise name exceeds maximum byte length")]
    NameTooLong,

    /// Child nesting depth exceeds `NameLimits::max_nesting_depth`.
    #[display("promise nesting depth exceeds maximum")]
    NestingDepthExceeded,

    /// Requested compact identifier length is outside `1..=128`.
    #[display("compact identifier length must be between 1 and 128")]
    InvalidCompactIdLength,

    /// Client supplied a forbidden or non-terminal settlement status.
    #[display("invalid settlement status")]
    InvalidSettlementStatus,

    /// Request field exceeds configured size limits.
    #[display("configured limit exceeded")]
    LimitExceeded,

    /// Payload encoding, decoding, or structure is invalid.
    #[display("invalid payload: {_0}")]
    InvalidPayload(#[error(ignore)] String),

    /// Attached document fails format, hash, or size validation.
    #[display("invalid attached document: {reason}")]
    InvalidDocument {
        /// Explanation of the validation failure.
        reason: String,
    },

    /// Caller supplied an outdated or mismatched `expected_document_version`.
    #[display("document version conflict: expected {expected}, actual {actual}")]
    DocumentVersionConflict {
        /// Version supplied by the caller.
        expected: u64,
        /// Current version stored on the promise.
        actual: u64,
    },

    /// Task cannot be locked before its scheduled `start_at` timestamp.
    #[display("task is not ready until {start_at}")]
    NotReadyYet {
        /// Scheduled Coordinated Universal Time (UTC) unix millisecond timestamp when the task becomes claimable.
        start_at: u64,
    },

    /// Task cannot be locked because it is still awaiting an external trigger.
    #[display("task is awaiting an external trigger")]
    AwaitingTrigger {
        /// Optional fallback Coordinated Universal Time (UTC) unix millisecond start timestamp.
        start_at: Option<u64>,
    },

    /// Caller attempted to trigger a promise that is not awaiting an external trigger.
    #[display("promise is not awaiting an external trigger")]
    NotAwaitingTrigger,

    /// Caller supplied an invalid metrics or dead-letter query filter or cursor.
    #[display("invalid query: {reason}")]
    InvalidQuery {
        /// Explanation of the query validation failure.
        reason: String,
    },

    /// Schedule definition or lifecycle transition is invalid.
    #[display("invalid schedule: {reason}")]
    InvalidSchedule {
        /// Explanation of the validation failure.
        reason: String,
    },

    /// Requested schedule identifier does not exist.
    #[display("schedule not found: {_0}")]
    ScheduleNotFound(#[error(ignore)] ScheduleId),

    /// Caller is not the schedule requester authorized to mutate this schedule.
    #[display("caller is not authorized to modify schedule")]
    UnauthorizedScheduleAction,

    /// Retry policy parameters violate bounds.
    #[display("invalid retry policy: {reason}")]
    InvalidRetryPolicy {
        /// Explanation of the retry policy validation failure.
        reason: String,
    },

    /// Quarantine policy parameters violate bounds.
    #[display("invalid quarantine policy: {reason}")]
    InvalidQuarantinePolicy {
        /// Explanation of the quarantine policy validation failure.
        reason: String,
    },

    /// Ancestry group identifier fails normalization, character set, or length checks.
    #[display("invalid ancestry_group_id: {reason}")]
    InvalidAncestryGroupId {
        /// Explanation of the validation failure.
        reason: String,
    },

    /// Action key `(action_name, version, scope_key)` is quarantined and rejected this request.
    #[display(
        "action {action_name}@{version} in scope {scope_key} is quarantined (level {quarantine_level}, rejected {requests_rejected})"
    )]
    Quarantined {
        /// Action name currently quarantined.
        action_name: String,
        /// Action version currently quarantined.
        version: String,
        /// Isolated root scope key.
        scope_key: String,
        /// Current quarantine depth (`1..=recovery_successes`).
        quarantine_level: u32,
        /// Total requests rejected in the current quarantine episode.
        requests_rejected: u64,
    },

    /// Required context capability is missing.
    #[display("required context is missing")]
    MissingContext,

    /// Action, worker, or approval target scope failed syntax or length validation.
    #[display("invalid scope: {reason}")]
    InvalidScope {
        /// Explanation of the scope validation failure.
        reason: String,
    },

    /// Worker attempted to access or claim a task outside its configured scope.
    #[display("task scope does not match worker scope")]
    ScopeMismatch,

    /// Authorization boundary rejected the request.
    #[display("authorization denied: {reason}")]
    AuthorizationDenied {
        /// Opaque non-empty denial reason.
        reason: String,
    },

    /// Guarded mutation requires human approval before execution.
    #[display("approval required ({approval_id}) for scope {target_scope}: {reason}")]
    ApprovalRequired {
        /// Unique identifier of the pending approval request.
        approval_id: String,
        /// Validated target scope for the approval request.
        target_scope: String,
        /// Reason approval is required.
        reason: String,
        /// Approval request expiry time in Coordinated Universal Time (UTC) unix milliseconds.
        expires_at_ms: u64,
    },

    /// Requested approval identifier does not exist.
    #[display("approval request not found: {_0}")]
    ApprovalNotFound(#[error(ignore)] String),

    /// Approval request or decision violates validation rules.
    #[display("invalid approval request or decision: {reason}")]
    ApprovalInvalid {
        /// Explanation of the approval validation failure.
        reason: String,
    },

    /// Approval request passed its expiry timestamp.
    #[display("approval request expired: {_0}")]
    ApprovalExpired(#[error(ignore)] String),

    /// Approval request was already decided and cannot be decided again.
    #[display("approval request already decided: {_0}")]
    ApprovalAlreadyDecided(#[error(ignore)] String),

    /// Approval request was already consumed and cannot be replayed.
    #[display("approval request already consumed: {_0}")]
    ApprovalConsumed(#[error(ignore)] String),

    /// Requester attempted to approve their own approval request.
    #[display("requester cannot approve their own approval request")]
    SelfApprovalForbidden,

    /// Worker or running durable action attempted to mutate shared routing rules.
    #[display("workers and running durable actions cannot mutate shared routing rules")]
    RoutingMutationForbidden,

    /// Mandatory audit recording or post-mutation audit update failed.
    #[display("audit failure: {_0}")]
    AuditFailure(#[error(ignore)] String),

    /// Underlying storage failure.
    #[display("storage error: {_0}")]
    Storage(#[error(ignore)] String),
}
