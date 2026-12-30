//! Thin additive RPC v2 facade over `foundation_ai::agentic_v2`.
//!
//! Leaves the existing v1 [`crate::service::AgentRpcService`] and `core::turn`
//! completely untouched.

use crate::error::AgentRpcError;
use foundation_ai::agentic_v2::{AgenticContext, ConversationState, TurnAncestryView, TurnStream};
use foundation_auth::authorization::AuthPrincipal;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{ApprovalDecision, ApprovalRequest, PromiseId};

/// Thin async RPC service facade delegating to `foundation_ai::agentic_v2`.
#[derive(Clone)]
pub struct AgentRpcV2Service {
    agentic_ctx: AgenticContext,
}

impl AgentRpcV2Service {
    /// Builds a new [`AgentRpcV2Service`] wrapping `agentic_ctx`.
    #[must_use]
    pub const fn new(agentic_ctx: AgenticContext) -> Self {
        Self { agentic_ctx }
    }

    /// Returns the injected [`AgenticContext`] held by this service.
    #[must_use]
    pub const fn agentic_context(&self) -> &AgenticContext {
        &self.agentic_ctx
    }

    /// Starts a new `turn_id`-tagged turn on `conversation_id` and opens its
    /// authorized `turn_id`-filtered [`TurnStream`].
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on authorization failure, missing conversation,
    /// invalid stream offset, or durable runtime error.
    pub async fn start_turn_stream(
        &self,
        _ctx: &Ctx,
        _caller: AuthPrincipal,
        _conversation_id: &str,
        _prompt: String,
        _from_offset: Option<u64>,
    ) -> Result<(PromiseId, TurnStream), AgentRpcError> {
        todo!("Story 17 Step 2")
    }

    /// Records a `Human`-only, non-self-approval decision for a bound approval request.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the decider is not `Human`, attempts
    /// self-approval, or the approval is missing or cancelled.
    pub async fn decide_approval(
        &self,
        _ctx: &Ctx,
        _decider: AuthPrincipal,
        _approval_id: &str,
        _decision: ApprovalDecision,
    ) -> Result<ApprovalRequest, AgentRpcError> {
        todo!("Story 17 Step 2")
    }

    /// Aborts a specific `turn_id` on `conversation_id`, cascading cancellation
    /// to attached child work while sparing detached background sub-agents.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on authorization failure or missing conversation.
    pub async fn abort_turn(
        &self,
        _ctx: &Ctx,
        _caller: AuthPrincipal,
        _conversation_id: &str,
        _turn_id: PromiseId,
        _reason: String,
    ) -> Result<(), AgentRpcError> {
        todo!("Story 17 Step 2")
    }

    /// Resurrects a conversation from `conversation_id` alone and returns its
    /// persisted state and ancestry view (`latest` vs `latest_resolved`).
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the conversation does not exist or access is denied.
    pub async fn resurrect_conversation(
        &self,
        _ctx: &Ctx,
        _caller: AuthPrincipal,
        _conversation_id: &str,
    ) -> Result<(ConversationState, TurnAncestryView), AgentRpcError> {
        todo!("Story 17 Step 2")
    }
}
