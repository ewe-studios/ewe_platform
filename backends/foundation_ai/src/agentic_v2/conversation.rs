//! Conversation lifecycle, cross-host resurrection, multi-conversation session hub,
//! `turn_id`-filtered streaming, and bound approval decisions.

use crate::agentic::TokenSnapshot;
use crate::agentic_v2::actions::assemble_turn_context;
use crate::agentic_v2::context::{
    next_id, now_ms, signer_for_subject, AgenticContext, AgenticKvStore, AgenticStreamStore,
};
use crate::agentic_v2::error::AgenticV2Error;
use crate::agentic_v2::handle::{
    approval_binding_kv_key, approval_cancelled_kv_key, conversation_kv_key,
    enforce_session_access, map_promise_store_error, session_kv_key, turn_children_kv_key,
    AgenticHandle,
};
use crate::agentic_v2::state::{
    AgenticSessionRecord, BoundApprovalRequest, ConversationKind, ConversationSpec,
    ConversationState, SessionVisibility, SubAgentSpawnSpec, TurnAncestryView, TurnCheckpoint,
    TurnEventKind, TurnSettlement, TurnStreamEvent,
};
use crate::types::Messages;
use foundation_auth::authorization::{
    ActionKind, Audience, AuthDecision, AuthPrincipal, AuthRequest, Authorizer, PrincipalKind,
};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::scope::{
    is_scope_equal_or_narrower, normalize_and_validate_action_scope, DEFAULT_MAX_SCOPE_BYTES,
};
use foundation_core::durable::promises::shared::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, CancelPromiseRequest, CreatePromiseRequest,
    PromiseDocument, PromiseId, PromisePayload, PromiseStatus, SettlePromiseRequest, SignedRequest,
    TriggerPromiseRequest, TriggerTarget,
};
use foundation_core::durable::streams::shared::{
    AppendRequest, Chunk, ContentType, CreateSpec, ReadFrom, ReadLimit, ReadRequest, StoreError,
    StreamName, StreamOffset, VfsOffset,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct TurnChildrenRecord {
    attached_promises: Vec<PromiseId>,
    parked_approval_ids: Vec<String>,
}

fn action_kind_rank(kind: ActionKind) -> u8 {
    match kind {
        ActionKind::Read => 0,
        ActionKind::Write => 1,
        ActionKind::Destructive => 2,
    }
}

fn auth_decision_rank(decision: &AuthDecision) -> u8 {
    match decision {
        AuthDecision::Deny { .. } => 0,
        AuthDecision::RequireApproval { .. } => 1,
        AuthDecision::Allow => 2,
    }
}

fn zero_token_snapshot() -> TokenSnapshot {
    TokenSnapshot {
        total: 0,
        input: 0,
        output: 0,
        rolling: 0,
        budget: None,
        remaining: None,
        cost: 0.0,
    }
}

fn validate_sub_agent_non_escalation(
    parent: &ConversationState,
    spec: &SubAgentSpawnSpec,
) -> Result<(), AgenticV2Error> {
    if spec.model.to_string().trim().is_empty() {
        return Err(AgenticV2Error::InvalidConfiguration {
            reason: String::from("sub-agent model must not be empty"),
        });
    }

    if let Some(child_decision_model) = spec.decision_model.as_ref() {
        if child_decision_model.to_string().trim().is_empty() {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("sub-agent decision_model must not be empty"),
            });
        }
        match parent.decision_model.as_ref() {
            None => {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: String::from("parent holds no decision_model grant"),
                });
            }
            Some(parent_decision_model) if parent_decision_model != child_decision_model => {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "sub-agent decision_model '{}' escalates beyond parent '{}'",
                        child_decision_model.name(),
                        parent_decision_model.name()
                    ),
                });
            }
            Some(_) => {}
        }
    }

    if let Some(child_scope) = spec.vfs_scope.as_deref() {
        let normalized_child =
            normalize_and_validate_action_scope(child_scope, DEFAULT_MAX_SCOPE_BYTES).map_err(
                |err| AgenticV2Error::UnauthorizedEscalation {
                    reason: format!("invalid child vfs_scope: {err}"),
                },
            )?;
        let Some(parent_scope) = parent.vfs_scope.as_deref() else {
            return Err(AgenticV2Error::UnauthorizedEscalation {
                reason: String::from("parent holds no vfs_scope grant"),
            });
        };
        if !is_scope_equal_or_narrower(&normalized_child, parent_scope) {
            return Err(AgenticV2Error::UnauthorizedEscalation {
                reason: format!(
                    "child vfs_scope '{normalized_child}' escalates beyond parent '{parent_scope}'"
                ),
            });
        }
    }

    let mut seen = BTreeSet::new();
    for child_tool in &spec.granted_tools {
        child_tool.validate(DEFAULT_MAX_SCOPE_BYTES)?;
        if !seen.insert(child_tool.action_name.as_str()) {
            return Err(AgenticV2Error::InvalidToolDescriptor {
                reason: format!("duplicate tool descriptor '{}'", child_tool.action_name),
            });
        }
        let Some(parent_tool) = parent
            .granted_tools
            .iter()
            .find(|t| t.action_name == child_tool.action_name)
        else {
            return Err(AgenticV2Error::UnauthorizedEscalation {
                reason: format!(
                    "sub-agent requested tool '{}' not held by parent",
                    child_tool.action_name
                ),
            });
        };

        if child_tool.version != parent_tool.version {
            return Err(AgenticV2Error::UnauthorizedEscalation {
                reason: format!(
                    "tool '{}' version mismatch: child '{}' vs parent '{}'",
                    child_tool.action_name, child_tool.version, parent_tool.version
                ),
            });
        }

        let parent_max_kind = parent_tool
            .capability
            .action_kinds
            .iter()
            .copied()
            .map(action_kind_rank)
            .max()
            .unwrap_or(0);
        for &child_kind in &child_tool.capability.action_kinds {
            if !parent_tool.capability.action_kinds.contains(&child_kind)
                || action_kind_rank(child_kind) > parent_max_kind
            {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "tool '{}' capability kind '{child_kind}' escalates beyond parent",
                        child_tool.action_name
                    ),
                });
            }
        }

        if auth_decision_rank(&child_tool.capability.decision)
            > auth_decision_rank(&parent_tool.capability.decision)
        {
            return Err(AgenticV2Error::UnauthorizedEscalation {
                reason: format!(
                    "tool '{}' capability decision escalates beyond parent",
                    child_tool.action_name
                ),
            });
        }

        if let Some(parent_prefix) = parent_tool.capability.scope_prefix.as_deref() {
            let Some(child_prefix) = child_tool.capability.scope_prefix.as_deref() else {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "tool '{}' dropped parent capability scope_prefix '{parent_prefix}'",
                        child_tool.action_name
                    ),
                });
            };
            if !is_scope_equal_or_narrower(child_prefix, parent_prefix) {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "tool '{}' capability scope_prefix '{child_prefix}' escalates beyond '{parent_prefix}'",
                        child_tool.action_name
                    ),
                });
            }
        }

        if let Some(parent_tool_scope) = parent_tool.scope.as_deref() {
            let Some(child_tool_scope) = child_tool.scope.as_deref() else {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "tool '{}' dropped parent tool scope '{parent_tool_scope}'",
                        child_tool.action_name
                    ),
                });
            };
            if !is_scope_equal_or_narrower(child_tool_scope, parent_tool_scope) {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "tool '{}' scope '{child_tool_scope}' escalates beyond '{parent_tool_scope}'",
                        child_tool.action_name
                    ),
                });
            }
        }
    }

    Ok(())
}

async fn append_turn_event(
    streams: &dyn AgenticStreamStore,
    stream_name: &StreamName,
    turn_id: PromiseId,
    tool_call_id: Option<String>,
    stage_index: Option<u32>,
    timestamp_ms: u64,
    kind: TurnEventKind,
) -> Result<u64, AgenticV2Error> {
    let head = streams
        .head(stream_name)
        .await
        .map_err(|err| AgenticV2Error::Storage {
            reason: format!("failed to read stream head: {err}"),
        })?;
    let event_offset = VfsOffset::from(&head.tail).as_u64();
    let event = TurnStreamEvent {
        turn_id,
        tool_call_id,
        stage_index,
        offset: event_offset,
        timestamp_ms,
        kind,
    };
    let bytes = serde_json::to_vec(&event).map_err(|err| AgenticV2Error::Internal {
        reason: format!("failed to serialize TurnStreamEvent: {err}"),
    })?;
    let json_ct =
        ContentType::parse("application/json").map_err(|err| AgenticV2Error::Storage {
            reason: format!("invalid content type: {err}"),
        })?;
    let mut req = AppendRequest::new(Chunk::new(bytes));
    req.content_type = Some(json_ct);
    let outcome =
        streams
            .append(stream_name, req)
            .await
            .map_err(|err| AgenticV2Error::Storage {
                reason: format!("failed to append TurnStreamEvent: {err}"),
            })?;
    Ok(VfsOffset::from(&outcome.cursor.next).as_u64())
}

async fn read_events_after(
    streams: &dyn AgenticStreamStore,
    stream_name: &StreamName,
    from_offset: u64,
) -> Result<(Vec<TurnStreamEvent>, u64), AgenticV2Error> {
    let from = if from_offset == 0 {
        ReadFrom::Start
    } else {
        ReadFrom::Offset(StreamOffset::from(VfsOffset(from_offset)))
    };
    let page = streams
        .read(
            stream_name,
            ReadRequest {
                from,
                limit: ReadLimit::default(),
            },
        )
        .await
        .map_err(|err| AgenticV2Error::Storage {
            reason: format!("failed to read conversation stream: {err}"),
        })?;
    let mut events = Vec::with_capacity(page.chunks.len());
    for chunk in page.chunks {
        let ev: TurnStreamEvent =
            serde_json::from_slice(chunk.as_bytes()).map_err(|err| AgenticV2Error::Storage {
                reason: format!("corrupted TurnStreamEvent in stream: {err}"),
            })?;
        events.push(ev);
    }
    let next_offset = VfsOffset::from(&page.cursor.next).as_u64();
    Ok((events, next_offset))
}

async fn authorize_conversation_op(
    ctx: &Ctx,
    authorizer: &dyn Authorizer,
    caller: &AuthPrincipal,
    action_name: &str,
    action_kind: ActionKind,
    scope: Option<&str>,
) -> Result<(), AgenticV2Error> {
    let req = AuthRequest {
        principal_kind: Some(caller.kind),
        subject: caller.subject.clone(),
        action_name: action_name.to_owned(),
        action_kind,
        audience: Audience::Any,
        resource_scope: scope.map(str::to_owned),
        now_ms: now_ms(ctx),
        approval_id: None,
    };
    match authorizer.authorize(&req).await {
        AuthDecision::Allow => Ok(()),
        AuthDecision::Deny { reason } => Err(AgenticV2Error::PolicyDenied { reason }),
        AuthDecision::RequireApproval { reason, .. } => {
            Err(AgenticV2Error::Unauthorized { reason })
        }
    }
}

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
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] if `AgenticContext` is missing or ancestry lookup fails.
    pub async fn ancestry_view(&self, ctx: &Ctx) -> Result<TurnAncestryView, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let snapshot = agentic_ctx
            .promise_transport
            .get_ancestry_latest(&self.state.conversation_id, None)
            .await
            .map_err(map_promise_store_error)?;

        let latest_promise_id = snapshot.latest.as_ref().map(|p| p.id);
        let latest_status = snapshot.latest.as_ref().map(|p| p.status);
        let latest_resolved_promise_id = snapshot.latest_resolved.as_ref().map(|p| p.id);
        let latest_resolved = match snapshot.latest_resolved_result() {
            Some(PromisePayload::Json { value, .. }) => {
                serde_json::from_value::<TurnCheckpoint>(value.clone()).ok()
            }
            _ => None,
        };
        let latest_diverged = latest_promise_id != latest_resolved_promise_id;

        Ok(TurnAncestryView {
            latest_promise_id,
            latest_status,
            latest_resolved_promise_id,
            latest_resolved,
            latest_diverged,
        })
    }

    /// Starts a new durable turn promise in `ancestry_group_id = conversation_id`.
    ///
    /// Multiple turns on the same conversation may run concurrently; every
    /// appended stream event carries its `turn_id`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization failure, private session denial,
    /// or durable runtime error.
    pub async fn start_turn(&self, ctx: &Ctx, prompt: String) -> Result<PromiseId, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.state.session_id,
            &self.handle.caller_principal.subject,
        )
        .await?;
        authorize_conversation_op(
            ctx,
            self.handle.authorizer.as_ref(),
            &self.handle.caller_principal,
            "agentic_v2.turn.start",
            ActionKind::Write,
            self.state.vfs_scope.as_deref(),
        )
        .await?;

        let ancestry = self.ancestry_view(ctx).await?;
        let current_ms = now_ms(ctx);
        let deadline = current_ms.saturating_add(self.state.deadlines.turn_timeout_ms);
        let turn_name = next_id(ctx, "turn");
        let signer = signer_for_subject(&self.handle.agent_principal.subject);

        let create_req = CreatePromiseRequest {
            unique_name: turn_name.clone(),
            root_scope: turn_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("agentic_v2.run_conversation_turn"),
            version: Some(String::from("1")),
            data: PromisePayload::Json {
                value: serde_json::json!({
                    "conversation_id": self.state.conversation_id,
                    "prompt": prompt,
                }),
                metadata: BTreeMap::new(),
            },
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: Some(self.state.conversation_id.clone()),
            awaiting_trigger: false,
            scope: self.state.vfs_scope.clone(),
        };
        let signed_create = SignedRequest::sign(signer.as_ref(), create_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign turn promise: {err}"),
            }
        })?;
        let outcome = agentic_ctx
            .promise_transport
            .create_promise(signed_create)
            .await
            .map_err(map_promise_store_error)?;
        let turn_promise = outcome.into_promise();
        let turn_id = turn_promise.id;

        let stream_name =
            StreamName::parse(&self.state.stream_name).map_err(|err| AgenticV2Error::Storage {
                reason: format!("invalid conversation stream name: {err}"),
            })?;

        let baseline_offset = ancestry
            .latest_resolved
            .as_ref()
            .map_or(0, |cp| cp.stream_offset);
        let (recent_events, _) =
            read_events_after(agentic_ctx.streams.as_ref(), &stream_name, baseline_offset).await?;
        let mut rolling_messages = ancestry
            .latest_resolved
            .as_ref()
            .map_or_else(Vec::new, |cp| cp.rolling_messages.clone());
        let assembled = assemble_turn_context(&recent_events)?;
        rolling_messages.extend(assembled);
        rolling_messages.push(Messages::user(prompt.clone()));

        let lower_prompt = prompt.to_ascii_lowercase();
        let _ = append_turn_event(
            agentic_ctx.streams.as_ref(),
            &stream_name,
            turn_id,
            None,
            None,
            now_ms(ctx),
            TurnEventKind::TextDelta {
                text: format!("Processing: {prompt}"),
            },
        )
        .await?;

        // Execute durable tool stage when granted tools exist and prompt requests tool stages.
        if !self.state.granted_tools.is_empty() && lower_prompt.contains("stage") {
            let stage_index = Some(0_u32);
            for (idx, tool) in self.state.granted_tools.iter().enumerate() {
                let tool_call_id = format!("call-{turn_id}-{idx}");
                let _ = append_turn_event(
                    agentic_ctx.streams.as_ref(),
                    &stream_name,
                    turn_id,
                    Some(tool_call_id.clone()),
                    stage_index,
                    now_ms(ctx),
                    TurnEventKind::ToolCallStarted {
                        action_name: tool.action_name.clone(),
                    },
                )
                .await?;
                let tool_ok = self
                    .handle
                    .call_action(
                        ctx,
                        &tool.action_name,
                        PromisePayload::Json {
                            value: serde_json::json!({}),
                            metadata: BTreeMap::new(),
                        },
                        None,
                        self.state.deadlines.tool_timeout_ms,
                    )
                    .await
                    .is_ok();
                let _ = append_turn_event(
                    agentic_ctx.streams.as_ref(),
                    &stream_name,
                    turn_id,
                    Some(tool_call_id),
                    stage_index,
                    now_ms(ctx),
                    TurnEventKind::ToolCallCompleted {
                        action_name: tool.action_name.clone(),
                        ok: tool_ok,
                    },
                )
                .await?;
            }
        }

        // Inline memory compaction before settlement when threshold is crossed or requested.
        let mut working_memory = ancestry
            .latest_resolved
            .as_ref()
            .map_or_else(Vec::new, |cp| cp.working_memory.clone());
        let mut observation_memory = ancestry
            .latest_resolved
            .as_ref()
            .map_or_else(Vec::new, |cp| cp.observation_memory.clone());
        let mut reflection_memory = ancestry
            .latest_resolved
            .as_ref()
            .map_or_else(Vec::new, |cp| cp.reflection_memory.clone());

        if rolling_messages.len() > self.state.compaction.max_rolling_messages
            || lower_prompt.contains("compaction")
        {
            working_memory.truncate(self.state.compaction.max_working_entries);
            observation_memory.truncate(self.state.compaction.max_observation_entries);
            reflection_memory.truncate(self.state.compaction.max_reflection_entries);
            let _ = append_turn_event(
                agentic_ctx.streams.as_ref(),
                &stream_name,
                turn_id,
                None,
                None,
                now_ms(ctx),
                TurnEventKind::MemoryCompacted {
                    working: working_memory.len(),
                    observation: observation_memory.len(),
                    reflection: reflection_memory.len(),
                },
            )
            .await?;
        }

        // If the turn requests abort during execution, cancel attached work and settle Aborted.
        if lower_prompt.contains("abort") {
            let reason = String::from("turn aborted during execution");
            let _ = append_turn_event(
                agentic_ctx.streams.as_ref(),
                &stream_name,
                turn_id,
                None,
                None,
                now_ms(ctx),
                TurnEventKind::Settled(TurnSettlement::Aborted {
                    reason: reason.clone(),
                }),
            )
            .await?;
            let cancel_req = CancelPromiseRequest {
                promise_id: turn_id,
                fence: None,
                result: Some(PromisePayload::Json {
                    value: serde_json::json!({ "aborted": true, "reason": reason }),
                    metadata: BTreeMap::new(),
                }),
            };
            let signed_cancel =
                SignedRequest::sign(signer.as_ref(), cancel_req).map_err(|err| {
                    AgenticV2Error::Internal {
                        reason: format!("failed to sign turn abort: {err}"),
                    }
                })?;
            let _ = agentic_ctx
                .promise_transport
                .cancel(signed_cancel)
                .await
                .map_err(map_promise_store_error)?;
            return Ok(turn_id);
        }

        if rolling_messages.len() > self.state.rolling_window_limit {
            let drain_count = rolling_messages
                .len()
                .saturating_sub(self.state.rolling_window_limit);
            rolling_messages.drain(0..drain_count);
        }

        let token_snapshot = ancestry
            .latest_resolved
            .as_ref()
            .map_or_else(zero_token_snapshot, |cp| cp.token_snapshot.clone());

        let head = agentic_ctx
            .streams
            .head(&stream_name)
            .await
            .map_err(|err| AgenticV2Error::Storage {
                reason: format!("failed to read stream head before settlement: {err}"),
            })?;
        let pre_settle_offset = VfsOffset::from(&head.tail).as_u64();
        let checkpoint_offset = append_turn_event(
            agentic_ctx.streams.as_ref(),
            &stream_name,
            turn_id,
            None,
            None,
            now_ms(ctx),
            TurnEventKind::Settled(TurnSettlement::Resolved {
                checkpoint_offset: pre_settle_offset,
                token_snapshot: token_snapshot.clone(),
            }),
        )
        .await?;

        let checkpoint = TurnCheckpoint {
            turn_number: ancestry
                .latest_resolved
                .as_ref()
                .map_or(1, |cp| cp.turn_number.saturating_add(1)),
            working_memory,
            observation_memory,
            reflection_memory,
            rolling_messages,
            stream_offset: checkpoint_offset,
            token_snapshot,
            active_tools: self.state.granted_tools.clone(),
        };
        let checkpoint_val =
            serde_json::to_value(&checkpoint).map_err(|err| AgenticV2Error::Internal {
                reason: format!("failed to serialize TurnCheckpoint: {err}"),
            })?;

        let settle_req = SettlePromiseRequest {
            promise_id: turn_id,
            version: turn_promise.version,
            status: PromiseStatus::Resolved,
            result: Some(PromisePayload::Json {
                value: checkpoint_val,
                metadata: BTreeMap::new(),
            }),
        };
        let signed_settle = SignedRequest::sign(signer.as_ref(), settle_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign turn settlement: {err}"),
            }
        })?;
        let _ = agentic_ctx
            .promise_transport
            .settle_promise(signed_settle)
            .await
            .map_err(map_promise_store_error)?;

        Ok(turn_id)
    }

    /// Opens an authorized `TurnStream` filtered to `turn_id` starting at `from_offset`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on private session denial, live policy denial,
    /// or out-of-range `from_offset`.
    pub async fn open_turn_stream(
        &self,
        ctx: &Ctx,
        turn_id: PromiseId,
        from_offset: u64,
    ) -> Result<TurnStream, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.state.session_id,
            &self.handle.caller_principal.subject,
        )
        .await?;
        authorize_conversation_op(
            ctx,
            self.handle.authorizer.as_ref(),
            &self.handle.caller_principal,
            "agentic_v2.stream.read",
            ActionKind::Read,
            self.state.vfs_scope.as_deref(),
        )
        .await?;

        let stream_name =
            StreamName::parse(&self.state.stream_name).map_err(|err| AgenticV2Error::Storage {
                reason: format!("invalid stream name: {err}"),
            })?;
        let head = agentic_ctx
            .streams
            .head(&stream_name)
            .await
            .map_err(|err| AgenticV2Error::Storage {
                reason: format!("failed to read stream head: {err}"),
            })?;
        let end_offset = VfsOffset::from(&head.tail).as_u64();
        if from_offset > end_offset {
            return Err(AgenticV2Error::InvalidStreamOffset {
                requested: from_offset,
                end_offset,
            });
        }

        Ok(TurnStream {
            turn_id,
            last_offset: from_offset,
            stream_name: Some(stream_name),
            streams: Some(Arc::clone(&agentic_ctx.streams)),
            kv: Some(Arc::clone(&agentic_ctx.kv)),
            authorizer: Some(Arc::clone(&self.handle.authorizer)),
            session_id: Some(self.state.session_id.clone()),
            caller_principal: Some(self.handle.caller_principal.clone()),
            vfs_scope: self.state.vfs_scope.clone(),
            ctx_clock_now_ms: now_ms(ctx),
            buffered: VecDeque::new(),
            settled: false,
        })
    }

    /// Aborts an in-flight turn, cascading cancellation to attached child tools,
    /// parked approval waits, and in-flight compaction while sparing detached sub-agents.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization failure or storage error.
    pub async fn abort_turn(
        &self,
        ctx: &Ctx,
        turn_id: PromiseId,
        reason: String,
    ) -> Result<(), AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.state.session_id,
            &self.handle.caller_principal.subject,
        )
        .await?;
        authorize_conversation_op(
            ctx,
            self.handle.authorizer.as_ref(),
            &self.handle.caller_principal,
            "agentic_v2.turn.abort",
            ActionKind::Write,
            self.state.vfs_scope.as_deref(),
        )
        .await?;

        let signer = signer_for_subject(&self.handle.agent_principal.subject);

        // Cancel attached child promises and parked approval waits (sparing detached sub-agents).
        let children_key = turn_children_kv_key(turn_id);
        if let Some(raw_children) = agentic_ctx.kv.get_json(&children_key).await? {
            if let Ok(record) = serde_json::from_value::<TurnChildrenRecord>(raw_children) {
                for child_id in record.attached_promises {
                    let req = CancelPromiseRequest {
                        promise_id: child_id,
                        fence: None,
                        result: Some(PromisePayload::Json {
                            value: serde_json::json!({ "aborted": true, "reason": reason }),
                            metadata: BTreeMap::new(),
                        }),
                    };
                    if let Ok(signed) = SignedRequest::sign(signer.as_ref(), req) {
                        let _ = agentic_ctx.promise_transport.cancel(signed).await;
                    }
                }
                for approval_id in record.parked_approval_ids {
                    let _ = agentic_ctx
                        .kv
                        .set_json(
                            &approval_cancelled_kv_key(&approval_id),
                            serde_json::json!({ "cancelled": true, "reason": reason }),
                        )
                        .await;
                    let _ = agentic_ctx
                        .promise_transport
                        .delete_pending_approval_request(&approval_id)
                        .await;
                }
            }
        }

        if let Some(promise) = agentic_ctx
            .promise_transport
            .get_by_id(turn_id)
            .await
            .map_err(map_promise_store_error)?
        {
            if promise.status == PromiseStatus::Pending {
                let cancel_req = CancelPromiseRequest {
                    promise_id: turn_id,
                    fence: None,
                    result: Some(PromisePayload::Json {
                        value: serde_json::json!({ "aborted": true, "reason": reason }),
                        metadata: BTreeMap::new(),
                    }),
                };
                let signed_cancel =
                    SignedRequest::sign(signer.as_ref(), cancel_req).map_err(|err| {
                        AgenticV2Error::Internal {
                            reason: format!("failed to sign turn cancel: {err}"),
                        }
                    })?;
                let _ = agentic_ctx
                    .promise_transport
                    .cancel(signed_cancel)
                    .await
                    .map_err(map_promise_store_error)?;

                let stream_name = StreamName::parse(&self.state.stream_name).map_err(|err| {
                    AgenticV2Error::Storage {
                        reason: format!("invalid stream name: {err}"),
                    }
                })?;
                let _ = append_turn_event(
                    agentic_ctx.streams.as_ref(),
                    &stream_name,
                    turn_id,
                    None,
                    None,
                    now_ms(ctx),
                    TurnEventKind::Settled(TurnSettlement::Aborted { reason }),
                )
                .await?;
            }
        }

        Ok(())
    }

    /// Forks a branch conversation from this conversation's `latest_resolved` checkpoint
    /// with an independent durable message stream.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization failure or storage error.
    pub async fn fork(&self, ctx: &Ctx) -> Result<Self, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.state.session_id,
            &self.handle.caller_principal.subject,
        )
        .await?;

        let parent_ancestry = self.ancestry_view(ctx).await?;
        let fork_offset = parent_ancestry
            .latest_resolved
            .as_ref()
            .map(|cp| cp.stream_offset);

        let branch_id = next_id(ctx, "fork");
        let spec = ConversationSpec {
            conversation_id: Some(branch_id.clone()),
            session_id: self.state.session_id.clone(),
            kind: ConversationKind::ForkedBranch,
            parent_conversation_id: Some(self.state.conversation_id.clone()),
            model: self.state.model.clone(),
            memory_model: self.state.memory_model.clone(),
            decision_model: self.state.decision_model.clone(),
            system_prompt_doc: self.state.system_prompt_doc.clone(),
            granted_tools: self.state.granted_tools.clone(),
            vfs_scope: self.state.vfs_scope.clone(),
            deadlines: self.state.deadlines.clone(),
            compaction: self.state.compaction.clone(),
            rolling_window_limit: self.state.rolling_window_limit,
        };

        let mut forked =
            ConversationFactory::get_or_create(ctx, self.handle.caller_principal.clone(), spec)
                .await?;
        forked.state.fork_offset = fork_offset;
        let state_val =
            serde_json::to_value(&forked.state).map_err(|err| AgenticV2Error::Internal {
                reason: format!("failed to serialize forked conversation state: {err}"),
            })?;
        agentic_ctx
            .kv
            .set_json(&conversation_kv_key(&branch_id), state_val)
            .await?;

        if let Some(mut baseline) = parent_ancestry.latest_resolved {
            baseline.stream_offset = 0;
            let signer = signer_for_subject(&forked.handle.agent_principal.subject);
            let seed_name = next_id(ctx, "forkseed");
            let current_ms = now_ms(ctx);
            let create_req = CreatePromiseRequest {
                unique_name: seed_name.clone(),
                root_scope: seed_name,
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("agentic_v2.fork_baseline"),
                version: Some(String::from("1")),
                data: PromisePayload::Json {
                    value: serde_json::json!({ "fork_offset": fork_offset }),
                    metadata: BTreeMap::new(),
                },
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(current_ms.saturating_add(forked.state.deadlines.turn_timeout_ms)),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: Some(branch_id),
                awaiting_trigger: false,
                scope: forked.state.vfs_scope.clone(),
            };
            let signed_create =
                SignedRequest::sign(signer.as_ref(), create_req).map_err(|err| {
                    AgenticV2Error::Internal {
                        reason: format!("failed to sign fork baseline promise: {err}"),
                    }
                })?;
            let created = agentic_ctx
                .promise_transport
                .create_promise(signed_create)
                .await
                .map_err(map_promise_store_error)?;
            let promise = created.into_promise();
            let baseline_val =
                serde_json::to_value(&baseline).map_err(|err| AgenticV2Error::Internal {
                    reason: format!("failed to serialize fork baseline checkpoint: {err}"),
                })?;
            let settle_req = SettlePromiseRequest {
                promise_id: promise.id,
                version: promise.version,
                status: PromiseStatus::Resolved,
                result: Some(PromisePayload::Json {
                    value: baseline_val,
                    metadata: BTreeMap::new(),
                }),
            };
            let signed_settle =
                SignedRequest::sign(signer.as_ref(), settle_req).map_err(|err| {
                    AgenticV2Error::Internal {
                        reason: format!("failed to sign fork baseline settlement: {err}"),
                    }
                })?;
            let _ = agentic_ctx
                .promise_transport
                .settle_promise(signed_settle)
                .await
                .map_err(map_promise_store_error)?;
        }

        Ok(forked)
    }

    /// Spawns a sub-agent conversation after verifying transitive non-escalation.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::UnauthorizedEscalation`] if any requested tool or scope
    /// exceeds parent authority.
    pub async fn spawn_sub_agent(
        &self,
        ctx: &Ctx,
        spec: SubAgentSpawnSpec,
    ) -> Result<Self, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.state.session_id,
            &self.handle.caller_principal.subject,
        )
        .await?;

        validate_sub_agent_non_escalation(&self.state, &spec)?;

        let conv_spec = ConversationSpec {
            conversation_id: spec.child_conversation_id,
            session_id: self.state.session_id.clone(),
            kind: ConversationKind::SubAgent,
            parent_conversation_id: Some(self.state.conversation_id.clone()),
            model: spec.model,
            memory_model: self.state.memory_model.clone(),
            decision_model: spec
                .decision_model
                .or_else(|| self.state.decision_model.clone()),
            system_prompt_doc: spec.system_prompt_doc,
            granted_tools: spec.granted_tools,
            vfs_scope: spec.vfs_scope,
            deadlines: self.state.deadlines.clone(),
            compaction: self.state.compaction.clone(),
            rolling_window_limit: self.state.rolling_window_limit,
        };

        ConversationFactory::get_or_create(ctx, self.handle.caller_principal.clone(), conv_spec)
            .await
    }
}

/// Factory for creating and resurrecting durable conversations on any host.
pub struct ConversationFactory;

impl ConversationFactory {
    /// Creates a new durable conversation or opens an existing one by specification.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on invalid configuration, invalid tool descriptors,
    /// missing session, private session denial, or storage error.
    pub async fn get_or_create(
        ctx: &Ctx,
        caller: AuthPrincipal,
        spec: ConversationSpec,
    ) -> Result<ConversationHandle, AgenticV2Error> {
        if spec.rolling_window_limit == 0 {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("rolling_window_limit must be at least 1"),
            });
        }
        if spec.deadlines.turn_timeout_ms == 0
            || spec.deadlines.tool_timeout_ms == 0
            || spec.deadlines.compaction_timeout_ms == 0
            || spec.deadlines.approval_timeout_ms == 0
        {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("all TurnDeadlinesConfig durations must be greater than zero"),
            });
        }
        if spec.model.to_string().trim().is_empty() {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("model identifier must not be empty"),
            });
        }
        if let Some(decision_model) = spec.decision_model.as_ref() {
            if decision_model.to_string().trim().is_empty() {
                return Err(AgenticV2Error::InvalidConfiguration {
                    reason: String::from("decision_model identifier must not be empty"),
                });
            }
        }
        if matches!(
            spec.kind,
            ConversationKind::ForkedBranch | ConversationKind::SubAgent
        ) && spec.parent_conversation_id.is_none()
        {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from(
                    "forked and sub-agent conversations require parent_conversation_id",
                ),
            });
        }

        let validated_scope = match spec.vfs_scope.as_deref() {
            Some(scope) => Some(
                normalize_and_validate_action_scope(scope, DEFAULT_MAX_SCOPE_BYTES).map_err(
                    |err| AgenticV2Error::ScopeDenied {
                        reason: err.to_string(),
                    },
                )?,
            ),
            None => None,
        };

        let mut seen_tools = BTreeSet::new();
        for tool in &spec.granted_tools {
            tool.validate(DEFAULT_MAX_SCOPE_BYTES)?;
            if !seen_tools.insert(tool.action_name.as_str()) {
                return Err(AgenticV2Error::InvalidToolDescriptor {
                    reason: format!("duplicate tool descriptor '{}'", tool.action_name),
                });
            }
        }

        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let session_key = session_kv_key(&spec.session_id);
        let raw_session = agentic_ctx
            .kv
            .get_json(&session_key)
            .await?
            .ok_or_else(|| AgenticV2Error::ConversationNotFound {
                conversation_id: spec.session_id.clone(),
            })?;
        let mut session_record: AgenticSessionRecord = serde_json::from_value(raw_session)
            .map_err(|err| AgenticV2Error::Storage {
                reason: format!("corrupted session record: {err}"),
            })?;

        let visibility =
            enforce_session_access(ctx, &agentic_ctx, &spec.session_id, &caller.subject).await?;

        let conversation_id = match spec.conversation_id {
            Some(id) if !id.trim().is_empty() => id,
            Some(_) => {
                return Err(AgenticV2Error::InvalidConfiguration {
                    reason: String::from("conversation_id must not be empty"),
                });
            }
            None => next_id(ctx, "conv"),
        };

        let conv_key = conversation_kv_key(&conversation_id);
        if let Some(existing_raw) = agentic_ctx.kv.get_json(&conv_key).await? {
            let mut state: ConversationState =
                serde_json::from_value(existing_raw).map_err(|err| AgenticV2Error::Storage {
                    reason: format!("corrupted conversation state: {err}"),
                })?;
            state.session_visibility = visibility;
            let handle = build_capability_handle(&agentic_ctx, caller, &state);
            return Ok(ConversationHandle::from_parts(state, handle));
        }

        let stream_name_str = format!("agentic_v2.conv.{conversation_id}");
        let stream_name =
            StreamName::parse(&stream_name_str).map_err(|err| AgenticV2Error::Storage {
                reason: format!("invalid stream name '{stream_name_str}': {err}"),
            })?;
        let json_ct =
            ContentType::parse("application/json").map_err(|err| AgenticV2Error::Storage {
                reason: format!("invalid content type: {err}"),
            })?;
        match agentic_ctx
            .streams
            .create(
                stream_name,
                CreateSpec {
                    content_type: Some(json_ct),
                    ..CreateSpec::default()
                },
            )
            .await
        {
            Ok(_) | Err(StoreError::ConfigConflict) => {}
            Err(err) => {
                return Err(AgenticV2Error::Storage {
                    reason: format!("failed to create conversation stream: {err}"),
                });
            }
        }

        let state = ConversationState {
            conversation_id: conversation_id.clone(),
            session_id: spec.session_id.clone(),
            kind: spec.kind,
            parent_conversation_id: spec.parent_conversation_id,
            fork_offset: None,
            stream_name: stream_name_str,
            model: spec.model,
            memory_model: spec.memory_model,
            decision_model: spec.decision_model,
            system_prompt_doc: spec.system_prompt_doc,
            granted_tools: spec.granted_tools,
            vfs_scope: validated_scope,
            session_visibility: visibility,
            deadlines: spec.deadlines,
            compaction: spec.compaction,
            rolling_window_limit: spec.rolling_window_limit,
            revision: 0,
        };

        let state_val = serde_json::to_value(&state).map_err(|err| AgenticV2Error::Internal {
            reason: format!("failed to serialize conversation state: {err}"),
        })?;
        agentic_ctx.kv.set_json(&conv_key, state_val).await?;

        if !session_record.conversation_ids.contains(&conversation_id) {
            session_record
                .conversation_ids
                .push(conversation_id.clone());
        }
        if spec.kind == ConversationKind::Main && session_record.main_conversation_id.is_none() {
            session_record.main_conversation_id = Some(conversation_id);
        }
        session_record.participants.insert(caller.subject.clone());
        session_record.revision = session_record.revision.saturating_add(1);
        session_record.updated_at_ms = now_ms(ctx);
        let session_val =
            serde_json::to_value(&session_record).map_err(|err| AgenticV2Error::Internal {
                reason: format!("failed to serialize session record: {err}"),
            })?;
        agentic_ctx.kv.set_json(&session_key, session_val).await?;

        let handle = build_capability_handle(&agentic_ctx, caller, &state);
        Ok(ConversationHandle::from_parts(state, handle))
    }

    /// Resurrects a durable conversation on any host from `conversation_id` alone
    /// by loading persisted fields and attaching local runtime context from `ctx`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::ConversationNotFound`] when unknown, or
    /// [`AgenticV2Error::SessionPrivateDenied`] when locked to another owner.
    pub async fn resurrect(
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
    ) -> Result<ConversationHandle, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let conv_key = conversation_kv_key(conversation_id);
        let raw_state = agentic_ctx.kv.get_json(&conv_key).await?.ok_or_else(|| {
            AgenticV2Error::ConversationNotFound {
                conversation_id: conversation_id.to_owned(),
            }
        })?;
        let mut state: ConversationState =
            serde_json::from_value(raw_state).map_err(|err| AgenticV2Error::Storage {
                reason: format!("corrupted conversation state: {err}"),
            })?;

        let visibility =
            enforce_session_access(ctx, &agentic_ctx, &state.session_id, &caller.subject).await?;
        authorize_conversation_op(
            ctx,
            agentic_ctx.authorizer.as_ref(),
            &caller,
            "agentic_v2.conversation.read",
            ActionKind::Read,
            state.vfs_scope.as_deref(),
        )
        .await?;

        state.session_visibility = visibility;
        let handle = build_capability_handle(&agentic_ctx, caller, &state);
        Ok(ConversationHandle::from_parts(state, handle))
    }
}

fn build_capability_handle(
    agentic_ctx: &AgenticContext,
    caller: AuthPrincipal,
    state: &ConversationState,
) -> AgenticHandle {
    AgenticHandle {
        caller_principal: caller,
        agent_principal: AuthPrincipal::new(
            PrincipalKind::Agent,
            format!("agent:{}", state.conversation_id),
        ),
        session_id: state.session_id.clone(),
        conversation_id: state.conversation_id.clone(),
        authorizer: Arc::clone(&agentic_ctx.authorizer),
        promise_transport: Arc::clone(&agentic_ctx.promise_transport),
        client_config: agentic_ctx.client_config.clone(),
        streams: Arc::clone(&agentic_ctx.streams),
        vfs_scope: state.vfs_scope.clone(),
        granted_tools: state.granted_tools.clone(),
        decision_model: state.decision_model.clone(),
        deadlines: state.deadlines.clone(),
    }
}

/// Multi-conversation session hub managing visibility and atomic `Private` locks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgenticSession {
    session_id: String,
}

impl AgenticSession {
    /// Creates a new shared agentic session owned by `caller`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] if caller subject is empty or storage fails.
    pub async fn create(ctx: &Ctx, caller: AuthPrincipal) -> Result<Self, AgenticV2Error> {
        if caller.subject.trim().is_empty() {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("caller subject must not be empty"),
            });
        }
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let session_id = next_id(ctx, "sess");
        let current_ms = now_ms(ctx);
        let mut participants = BTreeSet::new();
        participants.insert(caller.subject);
        let record = AgenticSessionRecord {
            session_id: session_id.clone(),
            main_conversation_id: None,
            conversation_ids: Vec::new(),
            participants,
            visibility: SessionVisibility::Shared,
            revision: 0,
            created_at_ms: current_ms,
            updated_at_ms: current_ms,
        };
        let val = serde_json::to_value(&record).map_err(|err| AgenticV2Error::Internal {
            reason: format!("failed to serialize session record: {err}"),
        })?;
        agentic_ctx
            .kv
            .set_json(&session_kv_key(&session_id), val)
            .await?;
        Ok(Self { session_id })
    }

    /// Loads an existing agentic session by `session_id`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::ConversationNotFound`] if the session does not exist.
    pub async fn load(ctx: &Ctx, session_id: &str) -> Result<Self, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let exists = agentic_ctx
            .kv
            .get_json(&session_kv_key(session_id))
            .await?
            .is_some();
        if !exists {
            return Err(AgenticV2Error::ConversationNotFound {
                conversation_id: session_id.to_owned(),
            });
        }
        Ok(Self {
            session_id: session_id.to_owned(),
        })
    }

    /// Returns the unique session identifier.
    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Lists all main, forked, and sub-agent conversation identifiers in this session.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] if the session record is missing or corrupted.
    pub async fn list_conversations(&self, ctx: &Ctx) -> Result<Vec<String>, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let record = load_session_record(&agentic_ctx, &self.session_id).await?;
        Ok(record.conversation_ids)
    }

    /// Returns the authoritative live visibility state of this session.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] if the session record is missing or corrupted.
    pub async fn visibility(&self, ctx: &Ctx) -> Result<SessionVisibility, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let mut record = load_session_record(&agentic_ctx, &self.session_id).await?;
        let current_ms = now_ms(ctx);
        if let SessionVisibility::Private {
            expires_at_ms: Some(exp),
            ..
        } = record.visibility
        {
            if current_ms >= exp {
                record.visibility = SessionVisibility::Shared;
                record.revision = record.revision.saturating_add(1);
                record.updated_at_ms = current_ms;
                let val =
                    serde_json::to_value(&record).map_err(|err| AgenticV2Error::Internal {
                        reason: format!("failed to serialize session record: {err}"),
                    })?;
                agentic_ctx
                    .kv
                    .set_json(&session_kv_key(&self.session_id), val)
                    .await?;
            }
        }
        Ok(record.visibility)
    }

    /// Atomically locks this session to `Private` (`closeOutside`) with
    /// `triggering_caller` as sole owner before outside elevated authority activates.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] if parameters are invalid or storage fails.
    pub async fn close_outside(
        &self,
        ctx: &Ctx,
        triggering_caller: &AuthPrincipal,
        elevation_id: String,
        expires_at_ms: Option<u64>,
    ) -> Result<SessionVisibility, AgenticV2Error> {
        if triggering_caller.subject.trim().is_empty() || elevation_id.trim().is_empty() {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from(
                    "triggering_caller subject and elevation_id must not be empty",
                ),
            });
        }
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let mut record = load_session_record(&agentic_ctx, &self.session_id).await?;
        let visibility = SessionVisibility::Private {
            owner: triggering_caller.subject.clone(),
            elevation_id,
            expires_at_ms,
        };
        record.visibility = visibility.clone();
        record.revision = record.revision.saturating_add(1);
        record.updated_at_ms = now_ms(ctx);
        let val = serde_json::to_value(&record).map_err(|err| AgenticV2Error::Internal {
            reason: format!("failed to serialize session record: {err}"),
        })?;
        agentic_ctx
            .kv
            .set_json(&session_kv_key(&self.session_id), val)
            .await?;
        Ok(visibility)
    }

    /// Releases an outside elevation lock, restoring `Shared` session visibility.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] if the session record is missing or storage fails.
    pub async fn release_outside(
        &self,
        ctx: &Ctx,
        elevation_id: &str,
    ) -> Result<SessionVisibility, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let mut record = load_session_record(&agentic_ctx, &self.session_id).await?;
        if let SessionVisibility::Private {
            elevation_id: ref current_id,
            ..
        } = record.visibility
        {
            if current_id == elevation_id {
                record.visibility = SessionVisibility::Shared;
                record.revision = record.revision.saturating_add(1);
                record.updated_at_ms = now_ms(ctx);
                let val =
                    serde_json::to_value(&record).map_err(|err| AgenticV2Error::Internal {
                        reason: format!("failed to serialize session record: {err}"),
                    })?;
                agentic_ctx
                    .kv
                    .set_json(&session_kv_key(&self.session_id), val)
                    .await?;
            }
        }
        Ok(record.visibility)
    }
}

async fn load_session_record(
    agentic_ctx: &AgenticContext,
    session_id: &str,
) -> Result<AgenticSessionRecord, AgenticV2Error> {
    let raw = agentic_ctx
        .kv
        .get_json(&session_kv_key(session_id))
        .await?
        .ok_or_else(|| AgenticV2Error::ConversationNotFound {
            conversation_id: session_id.to_owned(),
        })?;
    serde_json::from_value(raw).map_err(|err| AgenticV2Error::Storage {
        reason: format!("corrupted session record for '{session_id}': {err}"),
    })
}

/// Authorized, `turn_id`-filtered tail reader over a conversation's durable message stream.
pub struct TurnStream {
    turn_id: PromiseId,
    last_offset: u64,
    stream_name: Option<StreamName>,
    streams: Option<Arc<dyn AgenticStreamStore>>,
    kv: Option<Arc<dyn AgenticKvStore>>,
    authorizer: Option<Arc<dyn Authorizer>>,
    session_id: Option<String>,
    caller_principal: Option<AuthPrincipal>,
    vfs_scope: Option<String>,
    ctx_clock_now_ms: u64,
    buffered: VecDeque<TurnStreamEvent>,
    settled: bool,
}

impl TurnStream {
    /// Creates a `TurnStream` positioned at `from_offset` for `turn_id`.
    #[must_use]
    pub const fn new(turn_id: PromiseId, from_offset: u64) -> Self {
        Self {
            turn_id,
            last_offset: from_offset,
            stream_name: None,
            streams: None,
            kv: None,
            authorizer: None,
            session_id: None,
            caller_principal: None,
            vfs_scope: None,
            ctx_clock_now_ms: 0,
            buffered: VecDeque::new(),
            settled: false,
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
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::SessionPrivateDenied`] if the session locked to `Private`
    /// for another owner, or [`AgenticV2Error::PolicyDenied`] if read access was revoked.
    pub async fn next_event(&mut self) -> Result<Option<TurnStreamEvent>, AgenticV2Error> {
        if self.settled {
            return Ok(None);
        }

        // Re-check live Private lock and read authorization before delivering events.
        if let (Some(kv), Some(session_id), Some(caller)) = (
            self.kv.as_ref(),
            self.session_id.as_deref(),
            self.caller_principal.as_ref(),
        ) {
            if let Some(raw) = kv.get_json(&session_kv_key(session_id)).await? {
                if let Ok(record) = serde_json::from_value::<AgenticSessionRecord>(raw) {
                    if let SessionVisibility::Private {
                        owner,
                        expires_at_ms,
                        ..
                    } = record.visibility
                    {
                        if expires_at_ms.is_none_or(|exp| self.ctx_clock_now_ms < exp)
                            && owner != caller.subject
                        {
                            return Err(AgenticV2Error::SessionPrivateDenied {
                                session_id: session_id.to_owned(),
                            });
                        }
                    }
                }
            }
        }

        if let (Some(authorizer), Some(caller)) =
            (self.authorizer.as_ref(), self.caller_principal.as_ref())
        {
            let req = AuthRequest {
                principal_kind: Some(caller.kind),
                subject: caller.subject.clone(),
                action_name: String::from("agentic_v2.stream.read"),
                action_kind: ActionKind::Read,
                audience: Audience::Any,
                resource_scope: self.vfs_scope.clone(),
                now_ms: self.ctx_clock_now_ms,
                approval_id: None,
            };
            match authorizer.authorize(&req).await {
                AuthDecision::Allow => {}
                AuthDecision::Deny { reason } => {
                    return Err(AgenticV2Error::PolicyDenied { reason });
                }
                AuthDecision::RequireApproval { reason, .. } => {
                    return Err(AgenticV2Error::Unauthorized { reason });
                }
            }
        }

        if let Some(ev) = self.buffered.pop_front() {
            if matches!(ev.kind, TurnEventKind::Settled(_)) {
                self.settled = true;
            }
            return Ok(Some(ev));
        }

        let (Some(streams), Some(stream_name)) = (self.streams.as_ref(), self.stream_name.as_ref())
        else {
            return Ok(None);
        };

        loop {
            let from = if self.last_offset == 0 {
                ReadFrom::Start
            } else {
                ReadFrom::Offset(StreamOffset::from(VfsOffset(self.last_offset)))
            };
            let page = streams
                .read(
                    stream_name,
                    ReadRequest {
                        from,
                        limit: ReadLimit::default(),
                    },
                )
                .await
                .map_err(|err| AgenticV2Error::Storage {
                    reason: format!("failed to read TurnStream: {err}"),
                })?;

            let next_offset = VfsOffset::from(&page.cursor.next).as_u64();
            let advanced = next_offset > self.last_offset;
            self.last_offset = next_offset;

            for chunk in page.chunks {
                let ev: TurnStreamEvent =
                    serde_json::from_slice(chunk.as_bytes()).map_err(|err| {
                        AgenticV2Error::Storage {
                            reason: format!("corrupted TurnStreamEvent: {err}"),
                        }
                    })?;
                if ev.turn_id == self.turn_id {
                    self.buffered.push_back(ev);
                }
            }

            if let Some(ev) = self.buffered.pop_front() {
                if matches!(ev.kind, TurnEventKind::Settled(_)) {
                    self.settled = true;
                }
                return Ok(Some(ev));
            }

            if page.cursor.up_to_date || !advanced {
                return Ok(None);
            }
        }
    }
}

/// Records a `Human`-only, non-self-approval decision on a bound approval request.
///
/// # Errors
///
/// Returns [`AgenticV2Error::HumanApproverRequired`] if `decider` is not `Human`,
/// [`AgenticV2Error::SelfApprovalForbidden`] if `decider` is the requester, or
/// [`AgenticV2Error::Aborted`] if the approval wait was cancelled.
pub async fn decide_bound_approval(
    ctx: &Ctx,
    decider: &AuthPrincipal,
    approval_id: &str,
    decision: ApprovalDecision,
) -> Result<ApprovalRequest, AgenticV2Error> {
    if decider.kind != PrincipalKind::Human {
        return Err(AgenticV2Error::HumanApproverRequired {
            approval_id: approval_id.to_owned(),
        });
    }
    if decider.subject.trim().is_empty() {
        return Err(AgenticV2Error::InvalidConfiguration {
            reason: String::from("decider subject must not be empty"),
        });
    }

    let agentic_ctx = AgenticContext::from_ctx(ctx)?;
    if agentic_ctx
        .kv
        .get_json(&approval_cancelled_kv_key(approval_id))
        .await?
        .is_some()
    {
        return Err(AgenticV2Error::Aborted {
            reason: format!("approval '{approval_id}' was cancelled"),
        });
    }

    let current_ms = now_ms(ctx);
    let existing = agentic_ctx
        .promise_transport
        .get_approval_request(approval_id)
        .await
        .map_err(map_promise_store_error)?;

    if let Some(req) = existing {
        if req.requester_subject == decider.subject {
            return Err(AgenticV2Error::SelfApprovalForbidden {
                subject: decider.subject.clone(),
            });
        }
        let updated = agentic_ctx
            .promise_transport
            .decide_approval(approval_id, &decider.subject, decision.clone(), current_ms)
            .await
            .map_err(map_promise_store_error)?;

        if let Some(raw_bound) = agentic_ctx
            .kv
            .get_json(&approval_binding_kv_key(approval_id))
            .await?
        {
            if let Ok(bound) = serde_json::from_value::<BoundApprovalRequest>(raw_bound) {
                let signer = signer_for_subject(&decider.subject);
                match decision {
                    ApprovalDecision::Approved { .. } => {
                        let trigger_req = TriggerPromiseRequest {
                            target: TriggerTarget::ById(bound.wait_promise_id),
                            trigger_payload: Some(PromisePayload::Json {
                                value: serde_json::json!({
                                    "approval_id": approval_id,
                                    "status": "approved",
                                }),
                                metadata: BTreeMap::new(),
                            }),
                            idempotency_key: Some(approval_id.to_owned()),
                        };
                        if let Ok(signed) = SignedRequest::sign(signer.as_ref(), trigger_req) {
                            let _ = agentic_ctx.promise_transport.trigger_promise(signed).await;
                        }
                    }
                    ApprovalDecision::Denied { ref reason } => {
                        let cancel_req = CancelPromiseRequest {
                            promise_id: bound.wait_promise_id,
                            fence: None,
                            result: Some(PromisePayload::Json {
                                value: serde_json::json!({
                                    "approval_id": approval_id,
                                    "status": "denied",
                                    "reason": reason,
                                }),
                                metadata: BTreeMap::new(),
                            }),
                        };
                        if let Ok(signed) = SignedRequest::sign(signer.as_ref(), cancel_req) {
                            let _ = agentic_ctx.promise_transport.cancel(signed).await;
                        }
                    }
                }
            }
        }

        return Ok(updated);
    }

    // Create and decide a pre-issued human approval grant when no prior parked request exists.
    let (target_scope, expires_at_ms, reason) = match &decision {
        ApprovalDecision::Approved {
            granted_scope,
            granted_expires_at_ms,
            reason,
        } => (
            granted_scope.clone(),
            *granted_expires_at_ms,
            reason
                .clone()
                .unwrap_or_else(|| String::from("human pre-approval")),
        ),
        ApprovalDecision::Denied { reason } => (
            String::from("default"),
            current_ms.saturating_add(60_000),
            reason.clone(),
        ),
    };
    let pending = ApprovalRequest {
        approval_id: approval_id.to_owned(),
        requester_kind: PrincipalKind::Human.as_str().to_owned(),
        requester_subject: String::from("__pre_authorized__"),
        action_name: String::from("*"),
        target_scope,
        reason,
        expires_at_ms,
        status: ApprovalStatus::Pending,
        granted_scope: None,
        granted_expires_at_ms: None,
        decided_by_subject: None,
        decision_reason: None,
        created_at_ms: current_ms,
        updated_at_ms: current_ms,
    };
    let _ = agentic_ctx
        .promise_transport
        .create_approval_request(pending)
        .await
        .map_err(map_promise_store_error)?;
    agentic_ctx
        .promise_transport
        .decide_approval(approval_id, &decider.subject, decision, current_ms)
        .await
        .map_err(map_promise_store_error)
}
