//! Conversation lifecycle, cross-host resurrection, multi-conversation session hub,
//! `turn_id`-filtered streaming, and bound approval decisions.

use crate::agentic_v2::error::AgenticV2Error;
use crate::agentic_v2::handle::AgenticHandle;
use crate::agentic_v2::state::{
    ConversationSpec, ConversationState, SessionVisibility, SubAgentSpawnSpec, TurnAncestryView,
    TurnStreamEvent,
};
use foundation_auth::authorization::AuthPrincipal;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{ApprovalDecision, ApprovalRequest, PromiseId};

/// Hydrated runtime handle for a durable conversation on the current host.
#[derive(Clone)]
pub struct ConversationHandle {
    state: ConversationState,
    handle: AgenticHandle,
}

impl ConversationHandle {
    /// Constructs a hydrated conversation handle from persisted state and capability handle.
    #[must_use]
    pub const fn from_parts(state: ConversationState, handle: AgenticHandle) -> Self {
        Self { state, handle }
    }

    /// Returns the persisted durable conversation state.
    #[must_use]
    pub const fn state(&self) -> &ConversationState {
        &self.state
    }

    /// Returns the single central capability handle for this conversation.
    #[must_use]
    pub const fn capability_handle(&self) -> &AgenticHandle {
        &self.handle
    }

    /// Loads the latest ancestry view comparing `latest` against `latest_resolved`.
    pub async fn ancestry_view(&self, _ctx: &Ctx) -> Result<TurnAncestryView, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Starts a new durable turn promise in `ancestry_group_id = conversation_id`.
    ///
    /// Multiple turns on the same conversation may run concurrently; every
    /// appended stream event carries its `turn_id`.
    pub async fn start_turn(
        &self,
        _ctx: &Ctx,
        _prompt: String,
    ) -> Result<PromiseId, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Opens an authorized `TurnStream` filtered to `turn_id` starting at `from_offset`.
    pub async fn open_turn_stream(
        &self,
        _ctx: &Ctx,
        _turn_id: PromiseId,
        _from_offset: u64,
    ) -> Result<TurnStream, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Aborts an in-flight turn, cascading cancellation to attached child tools,
    /// parked approval waits, and in-flight compaction while sparing detached sub-agents.
    pub async fn abort_turn(
        &self,
        _ctx: &Ctx,
        _turn_id: PromiseId,
        _reason: String,
    ) -> Result<(), AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Forks a branch conversation from this conversation's `latest_resolved` checkpoint
    /// with an independent durable message stream.
    pub async fn fork(&self, _ctx: &Ctx) -> Result<Self, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Spawns a sub-agent conversation after verifying transitive non-escalation.
    pub async fn spawn_sub_agent(
        &self,
        _ctx: &Ctx,
        _spec: SubAgentSpawnSpec,
    ) -> Result<Self, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Factory for creating and resurrecting durable conversations on any host.
pub struct ConversationFactory;

impl ConversationFactory {
    /// Creates a new durable conversation or opens an existing one by specification.
    pub async fn get_or_create(
        _ctx: &Ctx,
        _caller: AuthPrincipal,
        _spec: ConversationSpec,
    ) -> Result<ConversationHandle, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Resurrects a durable conversation on any host from `conversation_id` alone
    /// by loading persisted fields and attaching local runtime context from `ctx`.
    pub async fn resurrect(
        _ctx: &Ctx,
        _caller: AuthPrincipal,
        _conversation_id: &str,
    ) -> Result<ConversationHandle, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Multi-conversation session hub managing visibility and atomic `Private` locks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgenticSession {
    session_id: String,
}

impl AgenticSession {
    /// Creates a new shared agentic session owned by `caller`.
    pub async fn create(_ctx: &Ctx, _caller: AuthPrincipal) -> Result<Self, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Loads an existing agentic session by `session_id`.
    pub async fn load(_ctx: &Ctx, _session_id: &str) -> Result<Self, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Returns the unique session identifier.
    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Lists all main, forked, and sub-agent conversation identifiers in this session.
    pub async fn list_conversations(&self, _ctx: &Ctx) -> Result<Vec<String>, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Returns the authoritative live visibility state of this session.
    pub async fn visibility(&self, _ctx: &Ctx) -> Result<SessionVisibility, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Atomically locks this session to `Private` (`closeOutside`) with
    /// `triggering_caller` as sole owner before outside elevated authority activates.
    pub async fn close_outside(
        &self,
        _ctx: &Ctx,
        _triggering_caller: &AuthPrincipal,
        _elevation_id: String,
        _expires_at_ms: Option<u64>,
    ) -> Result<SessionVisibility, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Releases an outside elevation lock, restoring `Shared` session visibility.
    pub async fn release_outside(
        &self,
        _ctx: &Ctx,
        _elevation_id: &str,
    ) -> Result<SessionVisibility, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Authorized, `turn_id`-filtered tail reader over a conversation's durable message stream.
pub struct TurnStream {
    turn_id: PromiseId,
    last_offset: u64,
}

impl TurnStream {
    /// Creates a `TurnStream` positioned at `from_offset` for `turn_id`.
    #[must_use]
    pub const fn new(turn_id: PromiseId, from_offset: u64) -> Self {
        Self {
            turn_id,
            last_offset: from_offset,
        }
    }

    /// Returns the `turn_id` this stream filters on.
    #[must_use]
    pub const fn turn_id(&self) -> PromiseId {
        self.turn_id
    }

    /// Returns the last seen durable stream offset.
    #[must_use]
    pub const fn last_offset(&self) -> u64 {
        self.last_offset
    }

    /// Reads the next event matching `self.turn_id`, returning `Ok(None)` after
    /// yielding the terminal [`crate::agentic_v2::TurnEventKind::Settled`] event.
    pub async fn next_event(&mut self) -> Result<Option<TurnStreamEvent>, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Records a `Human`-only, non-self-approval decision on a bound approval request.
pub async fn decide_bound_approval(
    _ctx: &Ctx,
    _decider: &AuthPrincipal,
    _approval_id: &str,
    _decision: ApprovalDecision,
) -> Result<ApprovalRequest, AgenticV2Error> {
    todo!("Story 17 Step 2")
}
