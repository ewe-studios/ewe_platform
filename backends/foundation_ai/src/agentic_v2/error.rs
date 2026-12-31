//! Error taxonomy for the durable agentic system (`agentic_v2`).

use derive_more::{Debug, Display, Error};

/// Typed errors returned by `agentic_v2` operations.
#[derive(Clone, Debug, Display, Error, PartialEq, Eq)]
pub enum AgenticV2Error {
    /// No persisted conversation exists for the requested identifier.
    #[display("conversation not found: {conversation_id}")]
    ConversationNotFound {
        /// Requested conversation identifier.
        conversation_id: String,
    },

    /// Requested stream offset exceeds the current stream end offset.
    #[display("invalid stream offset {requested} (stream end is {end_offset})")]
    InvalidStreamOffset {
        /// Caller-supplied stream offset.
        requested: u64,
        /// Current end offset of the durable stream.
        end_offset: u64,
    },

    /// Tool descriptor is missing a required field or has invalid syntax.
    #[display("invalid tool descriptor: {reason}")]
    InvalidToolDescriptor {
        /// Reason the descriptor failed validation.
        reason: String,
    },

    /// Configuration field has an invalid value (such as zero deadline or window).
    #[display("invalid configuration: {reason}")]
    InvalidConfiguration {
        /// Reason the configuration failed validation.
        reason: String,
    },

    /// Caller or agent attempted an operation outside its assigned scope.
    #[display("scope denied: {reason}")]
    ScopeDenied {
        /// Reason the scope check failed.
        reason: String,
    },

    /// Live authorizer policy denied the operation.
    #[display("policy denied: {reason}")]
    PolicyDenied {
        /// Reason returned by the authorizer.
        reason: String,
    },

    /// Session is locked to `Private` and the caller is not the sole owner.
    #[display("session is locked to private; caller is not owner")]
    SessionPrivateDenied {
        /// Session identifier that is locked.
        session_id: String,
    },

    /// Approval resume fields do not match the bound approval tuple or input hash.
    #[display("approval binding mismatch: {reason}")]
    ApprovalBindingMismatch {
        /// Field that mismatched on resume.
        reason: String,
    },

    /// Approval identifier was already consumed and cannot be replayed.
    #[display("approval already consumed: {approval_id}")]
    ApprovalAlreadyConsumed {
        /// Consumed approval identifier.
        approval_id: String,
    },

    /// Requester attempted to approve their own pending approval request.
    #[display("self-approval is forbidden for subject {subject}")]
    SelfApprovalForbidden {
        /// Subject that attempted self-approval.
        subject: String,
    },

    /// Non-human principal attempted to decide a pending approval request.
    #[display("human approver required for approval {approval_id}")]
    HumanApproverRequired {
        /// Pending approval identifier.
        approval_id: String,
    },

    /// Sub-agent spawn attempted to escalate beyond parent authority.
    #[display("unauthorized escalation: {reason}")]
    UnauthorizedEscalation {
        /// Reason the escalation check failed.
        reason: String,
    },

    /// Operation exceeded its configured deadline (`rejected_timeout`).
    #[display("operation timed out: {reason}")]
    RejectedTimeout {
        /// Description of the expired operation.
        reason: String,
    },

    /// Turn or child operation was aborted by a caller.
    #[display("operation aborted: {reason}")]
    Aborted {
        /// Reason recorded on abort.
        reason: String,
    },

    /// Caller or answer-only agent is not authorized to invoke the tool.
    #[display("unauthorized: {reason}")]
    Unauthorized {
        /// Reason the call was rejected.
        reason: String,
    },

    /// Required `AgenticContext` or runtime side-effect bundle is missing from `Ctx`.
    #[display("missing runtime context: {reason}")]
    MissingContext {
        /// Name of the missing context entry.
        reason: String,
    },

    /// Underlying key-value or stream storage operation failed.
    #[display("storage error: {reason}")]
    Storage {
        /// Underlying storage error message.
        reason: String,
    },

    /// Underlying durable promise or task operation failed.
    #[display("durable runtime error: {reason}")]
    Durable {
        /// Underlying durable runtime error message.
        reason: String,
    },

    /// Unexpected internal error.
    #[display("internal error: {reason}")]
    Internal {
        /// Internal error details.
        reason: String,
    },
}
