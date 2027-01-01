//! Persisted conversation state, checkpoints, `turn_id`-tagged stream events,
//! bound approvals, and sub-agent specifications for `agentic_v2`.

use crate::agentic::internals::SessionMemory;
use crate::agentic::TokenSnapshot;
use crate::agentic_v2::descriptor::ToolDescriptor;
use crate::agentic_v2::error::AgenticV2Error;
use crate::types::{Messages, ModelId};
use foundation_auth::authorization::AuthPrincipal;
use foundation_core::durable::promises::shared::{
    ApprovalStatus, PromiseDocument, PromiseId, PromisePayload, PromiseStatus,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Access visibility mode for an agentic session.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum SessionVisibility {
    /// Baseline shared mode accessible to authorized session participants.
    #[default]
    Shared,
    /// Atomically locked to a single owner while outside elevated authority is active.
    Private {
        /// Subject of the triggering caller who holds sole access while locked.
        owner: String,
        /// Unique identifier for the active outside elevation grant.
        elevation_id: String,
        /// Optional UTC Unix millisecond expiry timestamp for the lock.
        expires_at_ms: Option<u64>,
    },
}

/// Persisted multi-conversation session hub record stored in `KeyValueStore`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgenticSessionRecord {
    /// Unique session identifier.
    pub session_id: String,
    /// Primary conversation identifier in this session, once created.
    pub main_conversation_id: Option<String>,
    /// All tracked main, forked, and sub-agent conversation identifiers.
    pub conversation_ids: Vec<String>,
    /// Baseline shared participant subjects.
    pub participants: BTreeSet<String>,
    /// Current visibility and `Private` lock state.
    pub visibility: SessionVisibility,
    /// Monotonic optimistic concurrency revision counter.
    pub revision: u64,
    /// Creation timestamp in UTC Unix milliseconds.
    pub created_at_ms: u64,
    /// Last mutation timestamp in UTC Unix milliseconds.
    pub updated_at_ms: u64,
}

/// Role of a durable conversation within an agentic session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationKind {
    /// Primary conversation in a session.
    #[default]
    Main,
    /// Branch conversation forked from a parent `latest_resolved` checkpoint.
    ForkedBranch,
    /// Child sub-agent conversation spawned by a parent conversation.
    SubAgent,
}

/// Configured positive deadlines for turn execution, tools, compaction, and approvals.
///
/// Defaults match standard long-running RPC and worker bounds (5-minute turn,
/// 1-minute tool, 1-minute compaction, 15-minute approval wait).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnDeadlinesConfig {
    /// Maximum duration in milliseconds for one full conversation turn.
    pub turn_timeout_ms: u64,
    /// Maximum duration in milliseconds for one durable tool action.
    pub tool_timeout_ms: u64,
    /// Maximum duration in milliseconds for one inline memory compaction action.
    pub compaction_timeout_ms: u64,
    /// Maximum duration in milliseconds for a parked human approval wait.
    pub approval_timeout_ms: u64,
}

impl Default for TurnDeadlinesConfig {
    fn default() -> Self {
        Self {
            turn_timeout_ms: 300_000,
            tool_timeout_ms: 60_000,
            compaction_timeout_ms: 60_000,
            approval_timeout_ms: 900_000,
        }
    }
}

impl TurnDeadlinesConfig {
    /// Overrides the turn timeout in milliseconds.
    #[must_use]
    pub const fn with_turn_timeout_ms(mut self, ms: u64) -> Self {
        self.turn_timeout_ms = ms;
        self
    }

    /// Overrides the per-tool timeout in milliseconds.
    #[must_use]
    pub const fn with_tool_timeout_ms(mut self, ms: u64) -> Self {
        self.tool_timeout_ms = ms;
        self
    }

    /// Overrides the inline compaction timeout in milliseconds.
    #[must_use]
    pub const fn with_compaction_timeout_ms(mut self, ms: u64) -> Self {
        self.compaction_timeout_ms = ms;
        self
    }

    /// Overrides the approval wait timeout in milliseconds.
    #[must_use]
    pub const fn with_approval_timeout_ms(mut self, ms: u64) -> Self {
        self.approval_timeout_ms = ms;
        self
    }
}

/// Threshold configuration for inline durable memory compaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryCompactionConfig {
    /// Message count threshold that triggers inline `DistillMemory` before settlement.
    pub max_rolling_messages: usize,
    /// Token count threshold that triggers inline `DistillMemory` before settlement.
    pub max_context_tokens: u64,
    /// Maximum working-tier memory entries retained after compaction.
    pub max_working_entries: usize,
    /// Maximum observation-tier memory entries retained after compaction.
    pub max_observation_entries: usize,
    /// Maximum reflection-tier memory entries retained after compaction.
    pub max_reflection_entries: usize,
}

impl Default for MemoryCompactionConfig {
    fn default() -> Self {
        Self {
            max_rolling_messages: 10,
            max_context_tokens: 32_000,
            max_working_entries: 16,
            max_observation_entries: 32,
            max_reflection_entries: 16,
        }
    }
}

/// Specification passed when creating or opening a durable conversation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConversationSpec {
    /// Optional explicit conversation identifier; generated via injected RNG when `None`.
    pub conversation_id: Option<String>,
    /// Owning agentic session identifier.
    pub session_id: String,
    /// Role of this conversation within the session.
    pub kind: ConversationKind,
    /// Parent conversation identifier for forks and sub-agents.
    pub parent_conversation_id: Option<String>,
    /// Primary model identifier for model steps.
    pub model: ModelId,
    /// Optional model identifier for inline memory distillation.
    pub memory_model: Option<ModelId>,
    /// Optional decision model identifier for System One decision steps.
    #[serde(default)]
    pub decision_model: Option<ModelId>,
    /// System prompt stored inline or by CAS document reference.
    pub system_prompt_doc: PromiseDocument,
    /// Exact validated tool descriptors granted to this conversation.
    pub granted_tools: Vec<ToolDescriptor>,
    /// Optional validated VFS and tool scope.
    pub vfs_scope: Option<String>,
    /// Configured deadlines for turns, tools, compaction, and approvals.
    pub deadlines: TurnDeadlinesConfig,
    /// Configured inline memory compaction thresholds.
    pub compaction: MemoryCompactionConfig,
    /// Maximum recent messages retained in each settled turn checkpoint.
    pub rolling_window_limit: usize,
}

impl ConversationSpec {
    /// Creates a [`ConversationSpecBuilder`] with sensible defaults.
    ///
    /// Defaults:
    /// - `kind`: [`ConversationKind::Main`]
    /// - `system_prompt_doc`: [`PromiseDocument::None`]
    /// - `deadlines`: [`TurnDeadlinesConfig::default()`]
    /// - `compaction`: [`MemoryCompactionConfig::default()`]
    /// - `rolling_window_limit`: `10`
    #[must_use]
    pub fn builder(
        session_id: impl Into<String>,
        model: impl Into<ModelId>,
    ) -> ConversationSpecBuilder {
        ConversationSpecBuilder {
            conversation_id: None,
            session_id: session_id.into(),
            kind: ConversationKind::Main,
            parent_conversation_id: None,
            model: model.into(),
            memory_model: None,
            decision_model: None,
            system_prompt_doc: PromiseDocument::None,
            granted_tools: Vec::new(),
            vfs_scope: None,
            deadlines: TurnDeadlinesConfig::default(),
            compaction: MemoryCompactionConfig::default(),
            rolling_window_limit: 10,
        }
    }
}

/// Fluent builder for [`ConversationSpec`].
#[derive(Clone, Debug)]
pub struct ConversationSpecBuilder {
    conversation_id: Option<String>,
    session_id: String,
    kind: ConversationKind,
    parent_conversation_id: Option<String>,
    model: ModelId,
    memory_model: Option<ModelId>,
    decision_model: Option<ModelId>,
    system_prompt_doc: PromiseDocument,
    granted_tools: Vec<ToolDescriptor>,
    vfs_scope: Option<String>,
    deadlines: TurnDeadlinesConfig,
    compaction: MemoryCompactionConfig,
    rolling_window_limit: usize,
}

impl ConversationSpecBuilder {
    /// Sets an explicit conversation identifier.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.conversation_id = Some(id.into());
        self
    }

    /// Sets the [`ConversationKind`] for this conversation.
    #[must_use]
    pub const fn with_kind(mut self, kind: ConversationKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the parent conversation identifier for forks and sub-agents.
    #[must_use]
    pub fn with_parent(mut self, parent_conversation_id: impl Into<String>) -> Self {
        self.parent_conversation_id = Some(parent_conversation_id.into());
        self
    }

    /// Sets the validated VFS and tool scope.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.vfs_scope = Some(scope.into());
        self
    }

    /// Sets the granted [`ToolDescriptor`] list for this conversation.
    #[must_use]
    pub fn with_tools(mut self, tools: Vec<ToolDescriptor>) -> Self {
        self.granted_tools = tools;
        self
    }

    /// Sets the system prompt document (inline or Content-Addressable Storage reference).
    #[must_use]
    pub fn with_system_prompt(mut self, system_prompt_doc: PromiseDocument) -> Self {
        self.system_prompt_doc = system_prompt_doc;
        self
    }

    /// Sets the optional model identifier used for inline memory distillation.
    #[must_use]
    pub fn with_memory_model(mut self, memory_model: impl Into<ModelId>) -> Self {
        self.memory_model = Some(memory_model.into());
        self
    }

    /// Sets the optional decision model identifier used for System One decision steps.
    #[must_use]
    pub fn decision_model(mut self, decision_model: impl Into<ModelId>) -> Self {
        self.decision_model = Some(decision_model.into());
        self
    }

    /// Sets the optional decision model identifier used for System One decision steps.
    #[must_use]
    pub fn with_decision_model(mut self, decision_model: impl Into<ModelId>) -> Self {
        self.decision_model = Some(decision_model.into());
        self
    }

    /// Overrides the configured [`TurnDeadlinesConfig`].
    #[must_use]
    pub const fn with_deadlines(mut self, deadlines: TurnDeadlinesConfig) -> Self {
        self.deadlines = deadlines;
        self
    }

    /// Overrides the configured [`MemoryCompactionConfig`].
    #[must_use]
    pub const fn with_compaction(mut self, compaction: MemoryCompactionConfig) -> Self {
        self.compaction = compaction;
        self
    }

    /// Sets the maximum recent messages retained in each settled turn checkpoint.
    #[must_use]
    pub const fn with_rolling_window_limit(mut self, limit: usize) -> Self {
        self.rolling_window_limit = limit;
        self
    }

    /// Consumes this builder and returns the finished [`ConversationSpec`].
    #[must_use]
    pub fn build(self) -> ConversationSpec {
        ConversationSpec {
            conversation_id: self.conversation_id,
            session_id: self.session_id,
            kind: self.kind,
            parent_conversation_id: self.parent_conversation_id,
            model: self.model,
            memory_model: self.memory_model,
            decision_model: self.decision_model,
            system_prompt_doc: self.system_prompt_doc,
            granted_tools: self.granted_tools,
            vfs_scope: self.vfs_scope,
            deadlines: self.deadlines,
            compaction: self.compaction,
            rolling_window_limit: self.rolling_window_limit,
        }
    }
}

/// Persisted durable conversation fields stored in `KeyValueStore`.
///
/// Separate from host-supplied [`crate::agentic_v2::AgenticContext`] so any host
/// can resurrect a conversation from `conversation_id` alone. Contains no mutable
/// `active_turn_id` lock; concurrent turns run as independent promises in
/// `ancestry_group_id = conversation_id`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConversationState {
    /// Unique durable conversation identifier.
    pub conversation_id: String,
    /// Owning agentic session identifier.
    pub session_id: String,
    /// Role of this conversation within the session.
    pub kind: ConversationKind,
    /// Parent conversation identifier for forks and sub-agents.
    pub parent_conversation_id: Option<String>,
    /// Parent stream offset captured when this conversation was forked.
    pub fork_offset: Option<u64>,
    /// Independent durable message stream name for this conversation.
    pub stream_name: String,
    /// Primary model identifier.
    pub model: ModelId,
    /// Optional model identifier for inline memory distillation.
    pub memory_model: Option<ModelId>,
    /// Optional decision model identifier for System One decision steps.
    #[serde(default)]
    pub decision_model: Option<ModelId>,
    /// System prompt stored inline or by CAS document reference.
    pub system_prompt_doc: PromiseDocument,
    /// Exact validated tool descriptors granted to this conversation.
    pub granted_tools: Vec<ToolDescriptor>,
    /// Optional validated VFS and tool scope.
    pub vfs_scope: Option<String>,
    /// Mirrored session visibility snapshot (live checks read authoritative session record).
    pub session_visibility: SessionVisibility,
    /// Configured deadlines for turns, tools, compaction, and approvals.
    pub deadlines: TurnDeadlinesConfig,
    /// Configured inline memory compaction thresholds.
    pub compaction: MemoryCompactionConfig,
    /// Maximum recent messages retained in each settled turn checkpoint.
    pub rolling_window_limit: usize,
    /// Monotonic optimistic concurrency revision counter.
    pub revision: u64,
}

/// Settled `resolved` turn checkpoint stored in the conversation ancestry group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnCheckpoint {
    /// Monotonic turn sequence number.
    pub turn_number: u64,
    /// Working-tier consolidated memories.
    pub working_memory: Vec<SessionMemory>,
    /// Observation-tier consolidated memories.
    pub observation_memory: Vec<SessionMemory>,
    /// Reflection-tier consolidated memories.
    pub reflection_memory: Vec<SessionMemory>,
    /// Bounded rolling window of recent messages grouped by `turn_id` in settlement order.
    pub rolling_messages: Vec<Messages>,
    /// Exact durable stream offset after this turn's terminal settlement event.
    pub stream_offset: u64,
    /// Cumulative token accounting snapshot.
    pub token_snapshot: TokenSnapshot,
    /// Active tool descriptors at settlement.
    pub active_tools: Vec<ToolDescriptor>,
}

/// Per-conversation ancestry view comparing `latest` against `latest_resolved`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnAncestryView {
    /// Newest turn promise identifier in the conversation ancestry group.
    pub latest_promise_id: Option<PromiseId>,
    /// Status of the newest turn promise.
    pub latest_status: Option<PromiseStatus>,
    /// Newest `Resolved` turn promise identifier.
    pub latest_resolved_promise_id: Option<PromiseId>,
    /// Settled checkpoint payload from `latest_resolved_promise_id`.
    pub latest_resolved: Option<TurnCheckpoint>,
    /// `true` when `latest_promise_id != latest_resolved_promise_id`.
    pub latest_diverged: bool,
}

/// Terminal settlement outcome appended as the final event of every turn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum TurnSettlement {
    /// Turn completed and advanced `latest_resolved`.
    Resolved {
        /// Stream offset recorded on the settled checkpoint.
        checkpoint_offset: u64,
        /// Token accounting snapshot at turn completion.
        token_snapshot: TokenSnapshot,
    },
    /// Turn failed without advancing `latest_resolved`.
    Failed {
        /// Failure summary.
        reason: String,
    },
    /// Turn was aborted without advancing `latest_resolved`.
    Aborted {
        /// Abort reason.
        reason: String,
    },
    /// Turn exceeded its deadline without advancing `latest_resolved`.
    RejectedTimeout {
        /// Timeout reason.
        reason: String,
    },
}

/// Payload variant of a durable [`TurnStreamEvent`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TurnEventKind {
    /// Incremental model text output.
    TextDelta {
        /// Text chunk appended by the model step.
        text: String,
    },
    /// Durable tool call started (requires `tool_call_id` on the enclosing event).
    ToolCallStarted {
        /// Canonical durable tool action name.
        action_name: String,
    },
    /// Durable tool call emitted progress (requires `tool_call_id` on the enclosing event).
    ToolCallProgress {
        /// Canonical durable tool action name.
        action_name: String,
        /// Progress update text or summary.
        detail: String,
    },
    /// Durable tool call finished (requires `tool_call_id` on the enclosing event).
    ToolCallCompleted {
        /// Canonical durable tool action name.
        action_name: String,
        /// Whether the tool succeeded.
        ok: bool,
    },
    /// Tool call parked on a triggerable `Human` approval wait.
    ApprovalRequested {
        /// Bound approval identifier.
        approval_id: String,
        /// Guarded durable action name.
        action_name: String,
        /// Validated target scope.
        target_scope: String,
    },
    /// Pending approval request received a decision or terminal state change.
    ApprovalDecided {
        /// Bound approval identifier.
        approval_id: String,
        /// Resulting approval status.
        status: ApprovalStatus,
    },
    /// Inline memory compaction completed before turn settlement.
    MemoryCompacted {
        /// Working-tier entry count after compaction.
        working: usize,
        /// Observation-tier entry count after compaction.
        observation: usize,
        /// Reflection-tier entry count after compaction.
        reflection: usize,
    },
    /// Terminal settlement event ending this turn's stream.
    Settled(TurnSettlement),
}

/// Ordered durable stream event appended to a conversation's `DurableStream`.
///
/// Every event carries its owning `turn_id` so concurrent turns on one
/// conversation append atomically and each [`crate::agentic_v2::TurnStream`]
/// filters by `turn_id`. Every tool-call event also carries `tool_call_id`
/// (and optional `stage_index`) so parallel tool calls never collide.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnStreamEvent {
    /// Owning turn promise identifier.
    pub turn_id: PromiseId,
    /// Tool call identifier set on every tool-call event for `(turn_id, tool_call_id)` isolation.
    pub tool_call_id: Option<String>,
    /// Optional zero-based stage index for tool-call events.
    pub stage_index: Option<u32>,
    /// Monotonic durable stream offset assigned on append.
    pub offset: u64,
    /// Event timestamp in UTC Unix milliseconds from the injected clock.
    pub timestamp_ms: u64,
    /// Event payload variant.
    pub kind: TurnEventKind,
}

/// Strict six-tuple binding stored with every `RequireApproval` request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalBinding {
    /// Conversation where the guarded action was invoked.
    pub conversation_id: String,
    /// Triggering caller principal (cannot self-approve).
    pub caller_principal: AuthPrincipal,
    /// Acting agent principal.
    pub agent_principal: AuthPrincipal,
    /// Canonical guarded action name.
    pub action_name: String,
    /// Validated target scope for the action.
    pub target_scope: String,
    /// Lowercase hex BLAKE3 digest of canonical serialized tool input arguments.
    pub input_hash: String,
}

impl ApprovalBinding {
    /// Computes the canonical lowercase hex BLAKE3 digest for tool input bytes.
    #[must_use]
    pub fn compute_input_hash(canonical_input_json: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let digest = foundation_compact::crypto::Blake3Hasher::hash_bytes(canonical_input_json);
        let mut out = String::with_capacity(64);
        for byte in digest {
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
        out
    }

    /// Verifies that all six binding fields match `other` exactly.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::ApprovalBindingMismatch`] if any field differs.
    pub fn verify_match(&self, other: &Self) -> Result<(), AgenticV2Error> {
        if self.conversation_id != other.conversation_id {
            return Err(AgenticV2Error::ApprovalBindingMismatch {
                reason: format!(
                    "conversation_id mismatch: expected '{}', got '{}'",
                    self.conversation_id, other.conversation_id
                ),
            });
        }
        if self.caller_principal != other.caller_principal {
            return Err(AgenticV2Error::ApprovalBindingMismatch {
                reason: String::from("caller_principal mismatch"),
            });
        }
        if self.agent_principal != other.agent_principal {
            return Err(AgenticV2Error::ApprovalBindingMismatch {
                reason: String::from("agent_principal mismatch"),
            });
        }
        if self.action_name != other.action_name {
            return Err(AgenticV2Error::ApprovalBindingMismatch {
                reason: format!(
                    "action_name mismatch: expected '{}', got '{}'",
                    self.action_name, other.action_name
                ),
            });
        }
        if self.target_scope != other.target_scope {
            return Err(AgenticV2Error::ApprovalBindingMismatch {
                reason: format!(
                    "target_scope mismatch: expected '{}', got '{}'",
                    self.target_scope, other.target_scope
                ),
            });
        }
        if self.input_hash != other.input_hash {
            return Err(AgenticV2Error::ApprovalBindingMismatch {
                reason: format!(
                    "input_hash mismatch: expected '{}', got '{}'",
                    self.input_hash, other.input_hash
                ),
            });
        }
        Ok(())
    }
}

fn canonicalize_json(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut sorted: std::collections::BTreeMap<&String, serde_json::Value> =
                std::collections::BTreeMap::new();
            for (k, v) in map {
                sorted.insert(k, canonicalize_json(v));
            }
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k.clone(), v);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(canonicalize_json).collect())
        }
        other => other.clone(),
    }
}

/// Serializes `payload` to canonical bytes for deterministic BLAKE3 approval hashing.
pub(crate) fn canonical_payload_bytes(payload: &PromisePayload) -> Result<Vec<u8>, AgenticV2Error> {
    match payload {
        PromisePayload::Json { value, .. } => {
            let canonical = canonicalize_json(value);
            serde_json::to_vec(&canonical).map_err(|err| AgenticV2Error::Internal {
                reason: format!("failed to serialize canonical JSON payload: {err}"),
            })
        }
        other => serde_json::to_vec(other).map_err(|err| AgenticV2Error::Internal {
            reason: format!("failed to serialize canonical payload: {err}"),
        }),
    }
}

/// Bound approval payload published to the `"approval-requests"` durable stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundApprovalRequest {
    /// Unique approval identifier.
    pub approval_id: String,
    /// Triggerable wait promise identifier parked on this approval.
    pub wait_promise_id: PromiseId,
    /// Strict six-tuple binding including BLAKE3 `input_hash`.
    pub binding: ApprovalBinding,
    /// Approval expiry timestamp in UTC Unix milliseconds.
    pub expires_at_ms: u64,
    /// Reason returned by the authorizer.
    pub reason: String,
}

/// Specification passed to [`crate::agentic_v2::SpawnSubAgent`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubAgentSpawnSpec {
    /// Optional explicit child conversation identifier.
    pub child_conversation_id: Option<String>,
    /// Model identifier for the child sub-agent.
    pub model: ModelId,
    /// Optional decision model identifier for the child sub-agent (must not escalate).
    #[serde(default)]
    pub decision_model: Option<ModelId>,
    /// Child system prompt stored inline or by CAS reference.
    pub system_prompt_doc: PromiseDocument,
    /// Exact validated tool descriptors granted to the sub-agent (empty = answer-only).
    pub granted_tools: Vec<ToolDescriptor>,
    /// Optional child VFS scope (must be equal or narrower than parent scope).
    pub vfs_scope: Option<String>,
    /// When `true`, the child survives parent turn aborts unless explicitly cancelled.
    pub detached: bool,
}

impl SubAgentSpawnSpec {
    /// Creates a [`SubAgentSpawnSpecBuilder`] with an answer-only tool set by default.
    #[must_use]
    pub fn builder(model: impl Into<ModelId>) -> SubAgentSpawnSpecBuilder {
        SubAgentSpawnSpecBuilder {
            child_conversation_id: None,
            model: model.into(),
            decision_model: None,
            system_prompt_doc: PromiseDocument::None,
            granted_tools: Vec::new(),
            vfs_scope: None,
            detached: false,
        }
    }
}

/// Fluent builder for [`SubAgentSpawnSpec`].
#[derive(Clone, Debug)]
pub struct SubAgentSpawnSpecBuilder {
    child_conversation_id: Option<String>,
    model: ModelId,
    decision_model: Option<ModelId>,
    system_prompt_doc: PromiseDocument,
    granted_tools: Vec<ToolDescriptor>,
    vfs_scope: Option<String>,
    detached: bool,
}

impl SubAgentSpawnSpecBuilder {
    /// Sets an explicit child conversation identifier.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.child_conversation_id = Some(id.into());
        self
    }

    /// Sets the optional decision model identifier for the child sub-agent.
    #[must_use]
    pub fn decision_model(mut self, decision_model: impl Into<ModelId>) -> Self {
        self.decision_model = Some(decision_model.into());
        self
    }

    /// Sets the child system prompt document.
    #[must_use]
    pub fn with_system_prompt(mut self, system_prompt_doc: PromiseDocument) -> Self {
        self.system_prompt_doc = system_prompt_doc;
        self
    }

    /// Sets the granted [`ToolDescriptor`] list for the child sub-agent.
    #[must_use]
    pub fn with_tools(mut self, tools: Vec<ToolDescriptor>) -> Self {
        self.granted_tools = tools;
        self
    }

    /// Sets the child VFS scope.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.vfs_scope = Some(scope.into());
        self
    }

    /// Marks the child sub-agent as detached from parent turn aborts.
    #[must_use]
    pub const fn detached(mut self) -> Self {
        self.detached = true;
        self
    }

    /// Consumes this builder and returns the finished [`SubAgentSpawnSpec`].
    #[must_use]
    pub fn build(self) -> SubAgentSpawnSpec {
        SubAgentSpawnSpec {
            child_conversation_id: self.child_conversation_id,
            model: self.model,
            decision_model: self.decision_model,
            system_prompt_doc: self.system_prompt_doc,
            granted_tools: self.granted_tools,
            vfs_scope: self.vfs_scope,
            detached: self.detached,
        }
    }
}

/// Single durable tool invocation inside a turn stage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolInvocationSpec {
    /// Unique tool call identifier within the turn for stream tagging.
    pub tool_call_id: String,
    /// Canonical durable tool action name.
    pub action_name: String,
    /// Tool input payload.
    pub input: PromisePayload,
    /// Optional explicit per-call deadline override in milliseconds.
    pub deadline_ms: Option<u64>,
}

/// Ordered stage of tool invocations orchestrated by `RunConversationTurn`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ToolStage {
    /// Runs tools one by one and stops immediately on failure, denial, or timeout.
    Sequential {
        /// Ordered tool invocations to execute sequentially.
        calls: Vec<ToolInvocationSpec>,
    },
    /// Schedules all tools first (fan-out) and waits for all siblings together (fan-in).
    Parallel {
        /// Tool invocations to execute concurrently.
        calls: Vec<ToolInvocationSpec>,
    },
}
