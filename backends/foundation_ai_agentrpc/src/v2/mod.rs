//! Thin additive RPC v2 facade over `foundation_ai::agentic_v2`.
//!
//! Leaves the existing v1 [`crate::service::AgentRpcService`] and `core::turn`
//! completely untouched and requires zero `foundation_sandbox` dependency.

use crate::error::AgentRpcError;
use foundation_ai::agentic_v2::{
    decide_bound_approval, AgenticContext, AgenticSession, AgenticV2Error, ConversationFactory,
    ConversationHandle, ConversationSpec, ConversationState, SessionVisibility, SubAgentSpawnSpec,
    TurnAncestryView, TurnStream,
};
use foundation_auth::authorization::AuthPrincipal;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{ApprovalDecision, ApprovalRequest, PromiseId};

fn map_agentic_error(err: AgenticV2Error) -> AgentRpcError {
    match err {
        AgenticV2Error::ConversationNotFound { conversation_id } => {
            AgentRpcError::InstanceNotFound(conversation_id)
        }
        AgenticV2Error::InvalidStreamOffset { .. }
        | AgenticV2Error::InvalidToolDescriptor { .. }
        | AgenticV2Error::ApprovalBindingMismatch { .. } => {
            AgentRpcError::InvalidArgument(err.to_string())
        }
        AgenticV2Error::InvalidConfiguration { reason }
        | AgenticV2Error::MissingContext { reason } => AgentRpcError::Config(reason),
        AgenticV2Error::ScopeDenied { .. }
        | AgenticV2Error::PolicyDenied { .. }
        | AgenticV2Error::SessionPrivateDenied { .. }
        | AgenticV2Error::ApprovalAlreadyConsumed { .. }
        | AgenticV2Error::SelfApprovalForbidden { .. }
        | AgenticV2Error::HumanApproverRequired { .. }
        | AgenticV2Error::UnauthorizedEscalation { .. }
        | AgenticV2Error::Unauthorized { .. } => AgentRpcError::Auth(err.to_string()),
        AgenticV2Error::RejectedTimeout { reason } | AgenticV2Error::Aborted { reason } => {
            AgentRpcError::InstanceBusy(reason)
        }
        AgenticV2Error::Storage { reason } => AgentRpcError::Storage(reason),
        AgenticV2Error::Durable { reason } | AgenticV2Error::Internal { reason } => {
            AgentRpcError::Inference(reason)
        }
    }
}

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

    /// Returns a forked [`Ctx`] guaranteed to carry `self.agentic_ctx`.
    fn bound_ctx(&self, ctx: &Ctx) -> Ctx {
        let bound = ctx.fork();
        if bound.get::<AgenticContext>().is_none() {
            bound.store(self.agentic_ctx.clone());
        }
        bound
    }

    /// Creates a new shared agentic session owned by `caller`.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on invalid caller identity or storage failure.
    pub async fn create_session(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
    ) -> Result<AgenticSession, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        AgenticSession::create(&bound, caller)
            .await
            .map_err(map_agentic_error)
    }

    /// Creates a new durable conversation or opens an existing one by specification.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on invalid configuration, missing session, or access denial.
    pub async fn create_conversation(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        spec: ConversationSpec,
    ) -> Result<ConversationHandle, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        ConversationFactory::get_or_create(&bound, caller, spec)
            .await
            .map_err(map_agentic_error)
    }

    /// Resurrects a conversation from `conversation_id` alone and returns its
    /// persisted state and ancestry view (`latest` vs `latest_resolved`).
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the conversation does not exist or access is denied.
    pub async fn resurrect_conversation(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
    ) -> Result<(ConversationState, TurnAncestryView), AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let handle = ConversationFactory::resurrect(&bound, caller, conversation_id)
            .await
            .map_err(map_agentic_error)?;
        let ancestry = handle
            .ancestry_view(&bound)
            .await
            .map_err(map_agentic_error)?;
        Ok((handle.state().clone(), ancestry))
    }

    /// Forks a branch conversation from `conversation_id`'s `latest_resolved` checkpoint.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the parent does not exist or access is denied.
    pub async fn fork_conversation(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
    ) -> Result<ConversationHandle, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let parent = ConversationFactory::resurrect(&bound, caller, conversation_id)
            .await
            .map_err(map_agentic_error)?;
        parent.fork(&bound).await.map_err(map_agentic_error)
    }

    /// Spawns a sub-agent conversation after enforcing transitive non-escalation.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the parent is missing or escalation is attempted.
    pub async fn spawn_sub_agent(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        parent_conversation_id: &str,
        spec: SubAgentSpawnSpec,
    ) -> Result<ConversationHandle, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let parent = ConversationFactory::resurrect(&bound, caller, parent_conversation_id)
            .await
            .map_err(map_agentic_error)?;
        parent
            .spawn_sub_agent(&bound, spec)
            .await
            .map_err(map_agentic_error)
    }

    /// Starts a new `turn_id`-tagged turn on `conversation_id`.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on authorization failure, missing conversation, or runtime error.
    pub async fn start_turn(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
        prompt: String,
    ) -> Result<PromiseId, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let handle = ConversationFactory::resurrect(&bound, caller, conversation_id)
            .await
            .map_err(map_agentic_error)?;
        handle
            .start_turn(&bound, prompt)
            .await
            .map_err(map_agentic_error)
    }

    /// Opens an authorized `turn_id`-filtered [`TurnStream`] starting at `from_offset`.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on authorization failure, missing conversation,
    /// or invalid stream offset.
    pub async fn open_turn_stream(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
        turn_id: PromiseId,
        from_offset: u64,
    ) -> Result<TurnStream, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let handle = ConversationFactory::resurrect(&bound, caller, conversation_id)
            .await
            .map_err(map_agentic_error)?;
        handle
            .open_turn_stream(&bound, turn_id, from_offset)
            .await
            .map_err(map_agentic_error)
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
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
        prompt: String,
        from_offset: Option<u64>,
    ) -> Result<(PromiseId, TurnStream), AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let handle = ConversationFactory::resurrect(&bound, caller, conversation_id)
            .await
            .map_err(map_agentic_error)?;
        let turn_id = handle
            .start_turn(&bound, prompt)
            .await
            .map_err(map_agentic_error)?;
        let stream = handle
            .open_turn_stream(&bound, turn_id, from_offset.unwrap_or(0))
            .await
            .map_err(map_agentic_error)?;
        Ok((turn_id, stream))
    }

    /// Records a `Human`-only, non-self-approval decision for a bound approval request.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the decider is not `Human`, attempts
    /// self-approval, or the approval is missing or cancelled.
    pub async fn decide_approval(
        &self,
        ctx: &Ctx,
        decider: AuthPrincipal,
        approval_id: &str,
        decision: ApprovalDecision,
    ) -> Result<ApprovalRequest, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        decide_bound_approval(&bound, &decider, approval_id, decision)
            .await
            .map_err(map_agentic_error)
    }

    /// Aborts a specific `turn_id` on `conversation_id`, cascading cancellation
    /// to attached child work while sparing detached background sub-agents.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] on authorization failure or missing conversation.
    pub async fn abort_turn(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
        turn_id: PromiseId,
        reason: String,
    ) -> Result<(), AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let handle = ConversationFactory::resurrect(&bound, caller, conversation_id)
            .await
            .map_err(map_agentic_error)?;
        handle
            .abort_turn(&bound, turn_id, reason)
            .await
            .map_err(map_agentic_error)
    }

    /// Atomically locks a session to `Private` (`closeOutside`) with `triggering_caller`
    /// as sole owner before outside elevated authority activates.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the session is missing or parameters are invalid.
    pub async fn close_outside(
        &self,
        ctx: &Ctx,
        session_id: &str,
        triggering_caller: &AuthPrincipal,
        elevation_id: String,
        expires_at_ms: Option<u64>,
    ) -> Result<SessionVisibility, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let session = AgenticSession::load(&bound, session_id)
            .await
            .map_err(map_agentic_error)?;
        session
            .close_outside(&bound, triggering_caller, elevation_id, expires_at_ms)
            .await
            .map_err(map_agentic_error)
    }

    /// Releases an outside elevation lock on `session_id`, restoring `Shared` visibility.
    ///
    /// # Errors
    ///
    /// Returns [`AgentRpcError`] if the session is missing or storage fails.
    pub async fn release_outside(
        &self,
        ctx: &Ctx,
        session_id: &str,
        elevation_id: &str,
    ) -> Result<SessionVisibility, AgentRpcError> {
        let bound = self.bound_ctx(ctx);
        let session = AgenticSession::load(&bound, session_id)
            .await
            .map_err(map_agentic_error)?;
        session
            .release_outside(&bound, elevation_id)
            .await
            .map_err(map_agentic_error)
    }
}
