//! Typed errors for durable promise and task store operations.

use crate::durable::promises::shared::types::Promise;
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

    /// Client supplied a forbidden or non-terminal settlement status.
    #[display("invalid settlement status")]
    InvalidSettlementStatus,

    /// Request field exceeds configured size limits.
    #[display("configured limit exceeded")]
    LimitExceeded,

    /// Required context capability is missing.
    #[display("required context is missing")]
    MissingContext,

    /// Underlying storage failure.
    #[display("storage error: {_0}")]
    Storage(#[error(ignore)] String),
}
