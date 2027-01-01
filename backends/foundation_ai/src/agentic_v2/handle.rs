//! Single central capability handle and zero-state scoped sub-handles.

use crate::agentic_v2::actions::builtin_tool_action;
use crate::agentic_v2::context::{
    next_id, now_ms, signer_for_subject, AgenticContext, AgenticStreamStore,
};
use crate::agentic_v2::descriptor::ToolDescriptor;
use crate::agentic_v2::error::AgenticV2Error;
use crate::agentic_v2::state::{
    canonical_payload_bytes, AgenticSessionRecord, ApprovalBinding, BoundApprovalRequest,
    SessionVisibility, TurnDeadlinesConfig,
};
use crate::types::{DecisionRequest, DecisionResponse, ModelId};
use foundation_auth::authorization::{
    ActionKind, Audience, AuthDecision, AuthPrincipal, AuthRequest, Authorizer,
};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::scope::{
    is_scope_equal_or_narrower, normalize_and_validate_action_scope, DEFAULT_MAX_SCOPE_BYTES,
};
use foundation_core::durable::promises::shared::{
    ApprovalRequest, ApprovalStatus, ClientConfig, ConsumeApprovalRequest, CreatePromiseRequest,
    CreateTaskRequest, PromiseDocument, PromiseId, PromisePayload, PromiseStatus,
    PromiseStoreError, PromiseTransport, SettlePromiseRequest, SignedRequest,
};
use foundation_core::durable::streams::shared::{
    AppendRequest, Chunk, ContentType, CreateSpec, StoreError, StreamName,
};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(crate) const APPROVAL_REQUESTS_STREAM: &str = "approval-requests";

pub(crate) fn session_kv_key(session_id: &str) -> String {
    format!("agentic_v2:session:{session_id}")
}

pub(crate) fn conversation_kv_key(conversation_id: &str) -> String {
    format!("agentic_v2:conversation:{conversation_id}")
}

pub(crate) fn approval_binding_kv_key(approval_id: &str) -> String {
    format!("agentic_v2:approval_binding:{approval_id}")
}

pub(crate) fn approval_cancelled_kv_key(approval_id: &str) -> String {
    format!("agentic_v2:approval_cancelled:{approval_id}")
}

pub(crate) fn turn_children_kv_key(turn_id: PromiseId) -> String {
    format!("agentic_v2:turn_children:{turn_id}")
}

/// Checks live session visibility and rejects non-owners while locked to `Private`.
pub(crate) async fn enforce_session_access(
    ctx: &Ctx,
    agentic_ctx: &AgenticContext,
    session_id: &str,
    caller_subject: &str,
) -> Result<SessionVisibility, AgenticV2Error> {
    let key = session_kv_key(session_id);
    let Some(raw) = agentic_ctx.kv.get_json(&key).await? else {
        return Ok(SessionVisibility::Shared);
    };
    let mut record: AgenticSessionRecord =
        serde_json::from_value(raw).map_err(|err| AgenticV2Error::Storage {
            reason: format!("invalid session record for '{session_id}': {err}"),
        })?;
    let current_ms = now_ms(ctx);
    if let SessionVisibility::Private {
        ref owner,
        expires_at_ms,
        ..
    } = record.visibility
    {
        if expires_at_ms.is_some_and(|exp| current_ms >= exp) {
            record.visibility = SessionVisibility::Shared;
            record.revision = record.revision.saturating_add(1);
            record.updated_at_ms = current_ms;
            let serialized =
                serde_json::to_value(&record).map_err(|err| AgenticV2Error::Storage {
                    reason: format!("failed to serialize session record: {err}"),
                })?;
            agentic_ctx.kv.set_json(&key, serialized).await?;
            return Ok(SessionVisibility::Shared);
        }
        if owner != caller_subject {
            return Err(AgenticV2Error::SessionPrivateDenied {
                session_id: session_id.to_owned(),
            });
        }
    }
    Ok(record.visibility)
}

/// Maps a [`PromiseStoreError`] from approval or promise operations into [`AgenticV2Error`].
pub(crate) fn map_promise_store_error(err: PromiseStoreError) -> AgenticV2Error {
    match err {
        PromiseStoreError::ApprovalConsumed(approval_id) => {
            AgenticV2Error::ApprovalAlreadyConsumed { approval_id }
        }
        PromiseStoreError::ApprovalExpired(reason) => AgenticV2Error::RejectedTimeout { reason },
        PromiseStoreError::SelfApprovalForbidden => AgenticV2Error::SelfApprovalForbidden {
            subject: String::from("requester"),
        },
        PromiseStoreError::ApprovalNotFound(id) => AgenticV2Error::ApprovalBindingMismatch {
            reason: format!("approval not found: {id}"),
        },
        PromiseStoreError::ApprovalInvalid { reason } => {
            AgenticV2Error::ApprovalBindingMismatch { reason }
        }
        PromiseStoreError::ApprovalAlreadyDecided(id) => AgenticV2Error::ApprovalBindingMismatch {
            reason: format!("approval already decided: {id}"),
        },
        PromiseStoreError::InvalidScope { reason } => AgenticV2Error::ScopeDenied { reason },
        other => AgenticV2Error::Durable {
            reason: other.to_string(),
        },
    }
}

/// Central capability boundary gating every external interaction by a conversation.
///
/// Carries caller principal, agent principal, session identity, and live
/// authorizer. Exposes zero raw filesystem, shell, or network handles.
#[derive(Clone)]
pub struct AgenticHandle {
    /// Triggering caller principal.
    pub caller_principal: AuthPrincipal,
    /// Acting agent principal.
    pub agent_principal: AuthPrincipal,
    /// Owning session identifier.
    pub session_id: String,
    /// Owning conversation identifier.
    pub conversation_id: String,
    /// Live authorizer checked right before every execution.
    pub authorizer: Arc<dyn Authorizer>,
    /// Durable promise transport used to execute all tool and child actions.
    pub promise_transport: Arc<dyn PromiseTransport>,
    /// Durable client configuration paired with `promise_transport`.
    pub client_config: ClientConfig,
    /// Durable stream store for turn output and approval requests.
    pub streams: Arc<dyn AgenticStreamStore>,
    /// Optional validated VFS and tool scope assigned to this conversation.
    pub vfs_scope: Option<String>,
    /// Exact validated tool descriptors granted to this conversation.
    pub granted_tools: Vec<ToolDescriptor>,
    /// Optional decision model identifier granted to this conversation.
    pub decision_model: Option<ModelId>,
    /// Configured deadlines for turns, tools, compaction, and approvals.
    pub deadlines: TurnDeadlinesConfig,
}

impl AgenticHandle {
    /// Finds a granted [`ToolDescriptor`] matching `action_name`.
    fn find_granted_tool(&self, action_name: &str) -> Result<&ToolDescriptor, AgenticV2Error> {
        self.granted_tools
            .iter()
            .find(|tool| tool.action_name == action_name)
            .ok_or_else(|| AgenticV2Error::Unauthorized {
                reason: format!(
                    "tool '{action_name}' is not granted to conversation '{}'",
                    self.conversation_id
                ),
            })
    }

    /// Resolves and validates the effective scope for a tool call.
    fn resolve_effective_scope(
        &self,
        tool: &ToolDescriptor,
        input: &PromisePayload,
    ) -> Result<Option<String>, AgenticV2Error> {
        let requested_scope = match input {
            PromisePayload::Json { value, .. } => value
                .get("scope")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            _ => None,
        };

        let is_vfs_tool = tool.action_name.starts_with("vfs.") || tool.action_name == "search.file";

        if let Some(req_scope) = requested_scope {
            let normalized =
                normalize_and_validate_action_scope(&req_scope, DEFAULT_MAX_SCOPE_BYTES).map_err(
                    |err| AgenticV2Error::ScopeDenied {
                        reason: err.to_string(),
                    },
                )?;
            if let Some(tool_scope) = tool.scope.as_deref() {
                if !is_scope_equal_or_narrower(&normalized, tool_scope) {
                    return Err(AgenticV2Error::ScopeDenied {
                        reason: format!(
                            "requested scope '{normalized}' exceeds tool scope '{tool_scope}'"
                        ),
                    });
                }
            }
            if let Some(conv_scope) = self.vfs_scope.as_deref() {
                if !is_scope_equal_or_narrower(&normalized, conv_scope) {
                    return Err(AgenticV2Error::ScopeDenied {
                        reason: format!(
                            "requested scope '{normalized}' exceeds conversation scope '{conv_scope}'"
                        ),
                    });
                }
            } else if is_vfs_tool && tool.scope.is_none() {
                return Err(AgenticV2Error::ScopeDenied {
                    reason: String::from("conversation has no VFS scope grant"),
                });
            }
            return Ok(Some(normalized));
        }

        if let Some(tool_scope) = tool.scope.as_deref() {
            if let Some(conv_scope) = self.vfs_scope.as_deref() {
                if !is_scope_equal_or_narrower(tool_scope, conv_scope) {
                    return Err(AgenticV2Error::ScopeDenied {
                        reason: format!(
                            "tool scope '{tool_scope}' exceeds conversation scope '{conv_scope}'"
                        ),
                    });
                }
            }
            return Ok(Some(tool_scope.to_owned()));
        }

        if is_vfs_tool && self.vfs_scope.is_none() {
            return Err(AgenticV2Error::ScopeDenied {
                reason: String::from("conversation has no VFS scope grant"),
            });
        }

        Ok(self.vfs_scope.clone())
    }

    /// Runs live pre-execution authorization and bound approval verification.
    async fn authorize_action(
        &self,
        ctx: &Ctx,
        agentic_ctx: &AgenticContext,
        tool: &ToolDescriptor,
        effective_scope: Option<&str>,
        input: &PromisePayload,
        approval_id: Option<&str>,
    ) -> Result<(), AgenticV2Error> {
        let current_ms = now_ms(ctx);
        let action_kind = tool
            .capability
            .action_kinds
            .first()
            .copied()
            .unwrap_or(ActionKind::Write);

        let auth_req = AuthRequest {
            principal_kind: Some(self.caller_principal.kind),
            subject: self.caller_principal.subject.clone(),
            action_name: tool.action_name.clone(),
            action_kind,
            audience: Audience::Any,
            resource_scope: effective_scope.map(str::to_owned),
            now_ms: current_ms,
            approval_id: approval_id.map(str::to_owned),
        };

        if let Some(aid) = approval_id {
            let cancel_key = approval_cancelled_kv_key(aid);
            if agentic_ctx.kv.get_json(&cancel_key).await?.is_some() {
                return Err(AgenticV2Error::Aborted {
                    reason: format!("approval '{aid}' was cancelled"),
                });
            }

            let approval_req = self
                .promise_transport
                .get_approval_request(aid)
                .await
                .map_err(map_promise_store_error)?
                .ok_or_else(|| AgenticV2Error::ApprovalBindingMismatch {
                    reason: format!("approval '{aid}' does not exist"),
                })?;

            match approval_req.status {
                ApprovalStatus::Consumed => {
                    return Err(AgenticV2Error::ApprovalAlreadyConsumed {
                        approval_id: aid.to_owned(),
                    });
                }
                ApprovalStatus::Denied => {
                    return Err(AgenticV2Error::PolicyDenied {
                        reason: approval_req
                            .decision_reason
                            .unwrap_or_else(|| String::from("approval was denied")),
                    });
                }
                ApprovalStatus::Expired => {
                    return Err(AgenticV2Error::RejectedTimeout {
                        reason: format!("approval '{aid}' expired"),
                    });
                }
                ApprovalStatus::Pending => {
                    return Err(AgenticV2Error::Unauthorized {
                        reason: format!("approval '{aid}' is still pending"),
                    });
                }
                ApprovalStatus::Approved => {}
            }

            if approval_req.decided_by_subject.as_deref()
                == Some(self.caller_principal.subject.as_str())
            {
                return Err(AgenticV2Error::SelfApprovalForbidden {
                    subject: self.caller_principal.subject.clone(),
                });
            }

            let binding_key = approval_binding_kv_key(aid);
            if let Some(raw_binding) = agentic_ctx.kv.get_json(&binding_key).await? {
                let bound: BoundApprovalRequest =
                    serde_json::from_value(raw_binding).map_err(|err| AgenticV2Error::Storage {
                        reason: format!("corrupted bound approval '{aid}': {err}"),
                    })?;
                let canonical = canonical_payload_bytes(input)?;
                let input_hash = ApprovalBinding::compute_input_hash(&canonical);
                let expected = ApprovalBinding {
                    conversation_id: self.conversation_id.clone(),
                    caller_principal: self.caller_principal.clone(),
                    agent_principal: self.agent_principal.clone(),
                    action_name: tool.action_name.clone(),
                    target_scope: effective_scope
                        .unwrap_or(&bound.binding.target_scope)
                        .to_owned(),
                    input_hash,
                };
                bound.binding.verify_match(&expected)?;
            }

            // Live policy re-check on resume: explicit Deny still blocks; RequireApproval
            // does not loop because a valid approval_id is present.
            match self.authorizer.authorize(&auth_req).await {
                AuthDecision::Deny { reason } => {
                    return Err(AgenticV2Error::PolicyDenied { reason });
                }
                AuthDecision::Allow | AuthDecision::RequireApproval { .. } => {}
            }

            let consume_scope = effective_scope
                .map(str::to_owned)
                .or_else(|| approval_req.granted_scope.clone())
                .unwrap_or_else(|| approval_req.target_scope.clone());

            self.promise_transport
                .consume_approval(ConsumeApprovalRequest {
                    approval_id: aid.to_owned(),
                    requester_kind: approval_req.requester_kind,
                    requester_subject: approval_req.requester_subject,
                    action_name: approval_req.action_name,
                    requested_scope: consume_scope,
                    now_ms: current_ms,
                })
                .await
                .map_err(map_promise_store_error)?;

            return Ok(());
        }

        match self.authorizer.authorize(&auth_req).await {
            AuthDecision::Allow => Ok(()),
            AuthDecision::Deny { reason } => Err(AgenticV2Error::PolicyDenied { reason }),
            AuthDecision::RequireApproval {
                target_scope,
                reason,
                expires_at_ms,
            } => {
                let bound = self
                    .publish_bound_approval(
                        ctx,
                        agentic_ctx,
                        tool,
                        &target_scope,
                        &reason,
                        expires_at_ms,
                        input,
                    )
                    .await?;
                Err(AgenticV2Error::Unauthorized {
                    reason: format!(
                        "approval required (approval_id={}): {}",
                        bound.approval_id, bound.reason
                    ),
                })
            }
        }
    }

    /// Creates a triggerable wait promise, persists a bound approval request,
    /// and publishes it to the `"approval-requests"` durable stream.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn publish_bound_approval(
        &self,
        ctx: &Ctx,
        agentic_ctx: &AgenticContext,
        tool: &ToolDescriptor,
        target_scope: &str,
        reason: &str,
        expires_at_ms: u64,
        input: &PromisePayload,
    ) -> Result<BoundApprovalRequest, AgenticV2Error> {
        let current_ms = now_ms(ctx);
        let canonical = canonical_payload_bytes(input)?;
        let input_hash = ApprovalBinding::compute_input_hash(&canonical);
        let approval_id = next_id(ctx, "appr");
        let wait_name = next_id(ctx, "apprwait");
        let signer = signer_for_subject(&self.agent_principal.subject);

        let wait_req = CreatePromiseRequest {
            unique_name: wait_name.clone(),
            root_scope: wait_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("agentic_v2.approval_wait"),
            version: Some(String::from("1")),
            data: PromisePayload::Json {
                value: serde_json::json!({
                    "approval_id": approval_id,
                    "conversation_id": self.conversation_id,
                    "action_name": tool.action_name,
                }),
                metadata: BTreeMap::new(),
            },
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(expires_at_ms),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: true,
            scope: Some(target_scope.to_owned()),
        };

        let signed_wait = SignedRequest::sign(signer.as_ref(), wait_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign approval wait promise: {err}"),
            }
        })?;
        let wait_outcome = self
            .promise_transport
            .create_promise(signed_wait)
            .await
            .map_err(map_promise_store_error)?;
        let wait_promise_id = wait_outcome.promise().id;

        let req = ApprovalRequest {
            approval_id: approval_id.clone(),
            requester_kind: self.caller_principal.kind.as_str().to_owned(),
            requester_subject: self.caller_principal.subject.clone(),
            action_name: tool.action_name.clone(),
            target_scope: target_scope.to_owned(),
            reason: reason.to_owned(),
            expires_at_ms,
            status: ApprovalStatus::Pending,
            granted_scope: None,
            granted_expires_at_ms: None,
            decided_by_subject: None,
            decision_reason: None,
            created_at_ms: current_ms,
            updated_at_ms: current_ms,
        };
        let _ = self
            .promise_transport
            .create_approval_request(req)
            .await
            .map_err(map_promise_store_error)?;

        let bound = BoundApprovalRequest {
            approval_id: approval_id.clone(),
            wait_promise_id,
            binding: ApprovalBinding {
                conversation_id: self.conversation_id.clone(),
                caller_principal: self.caller_principal.clone(),
                agent_principal: self.agent_principal.clone(),
                action_name: tool.action_name.clone(),
                target_scope: target_scope.to_owned(),
                input_hash,
            },
            expires_at_ms,
            reason: reason.to_owned(),
        };

        let binding_val = serde_json::to_value(&bound).map_err(|err| AgenticV2Error::Internal {
            reason: format!("failed to serialize bound approval: {err}"),
        })?;
        agentic_ctx
            .kv
            .set_json(&approval_binding_kv_key(&approval_id), binding_val)
            .await?;

        let stream_name =
            StreamName::parse(APPROVAL_REQUESTS_STREAM).map_err(|err| AgenticV2Error::Storage {
                reason: format!("invalid approval stream name: {err}"),
            })?;
        let json_ct =
            ContentType::parse("application/json").map_err(|err| AgenticV2Error::Storage {
                reason: format!("invalid content type: {err}"),
            })?;
        match self
            .streams
            .create(
                stream_name.clone(),
                CreateSpec {
                    content_type: Some(json_ct.clone()),
                    ..CreateSpec::default()
                },
            )
            .await
        {
            Ok(_) | Err(StoreError::ConfigConflict) => {}
            Err(err) => {
                return Err(AgenticV2Error::Storage {
                    reason: format!("failed to create approval-requests stream: {err}"),
                });
            }
        }
        let payload_bytes = serde_json::to_vec(&bound).map_err(|err| AgenticV2Error::Internal {
            reason: format!("failed to encode bound approval event: {err}"),
        })?;
        let mut append_req = AppendRequest::new(Chunk::new(payload_bytes));
        append_req.content_type = Some(json_ct);
        let _ = self
            .streams
            .append(&stream_name, append_req)
            .await
            .map_err(|err| AgenticV2Error::Storage {
                reason: format!("failed to publish bound approval: {err}"),
            })?;

        Ok(bound)
    }

    /// Authorizes and runs a durable action to completion within `deadline_ms`.
    ///
    /// Runs live authorization right before execution. Passing `approval_id`
    /// attaches a verified approval on resume without looping.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial, scope violation,
    /// approval mismatch, deadline timeout, or action failure.
    pub async fn call_action(
        &self,
        ctx: &Ctx,
        action_name: &str,
        input: PromisePayload,
        approval_id: Option<&str>,
        deadline_ms: u64,
    ) -> Result<PromisePayload, AgenticV2Error> {
        if deadline_ms == 0 {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("deadline_ms must be greater than zero"),
            });
        }
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.session_id,
            &self.caller_principal.subject,
        )
        .await?;

        let tool = self.find_granted_tool(action_name)?.clone();
        let effective_scope = self.resolve_effective_scope(&tool, &input)?;
        self.authorize_action(
            ctx,
            &agentic_ctx,
            &tool,
            effective_scope.as_deref(),
            &input,
            approval_id,
        )
        .await?;

        let current_ms = now_ms(ctx);
        let deadline = current_ms.saturating_add(deadline_ms);
        let promise_name = next_id(ctx, "tool");
        let signer = signer_for_subject(&self.agent_principal.subject);

        let create_req = CreatePromiseRequest {
            unique_name: promise_name.clone(),
            root_scope: promise_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: tool.action_name.clone(),
            version: Some(tool.version.clone()),
            data: input.clone(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: effective_scope.clone(),
        };
        let signed_create = SignedRequest::sign(signer.as_ref(), create_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign tool promise: {err}"),
            }
        })?;
        let created = self
            .promise_transport
            .create_promise(signed_create)
            .await
            .map_err(map_promise_store_error)?;
        let promise = created.into_promise();

        let action_result = self
            .execute_registered_or_builtin_tool(
                &agentic_ctx,
                &tool.action_name,
                effective_scope.as_deref(),
                input,
            )
            .await;

        let after_ms = now_ms(ctx);
        if after_ms >= deadline {
            let _ = self.promise_transport.expire_deadline(promise.id).await;
            return Err(AgenticV2Error::RejectedTimeout {
                reason: format!(
                    "tool '{}' exceeded deadline of {deadline_ms}ms",
                    tool.action_name
                ),
            });
        }

        let (status, result_payload) = match &action_result {
            Ok(out) => (PromiseStatus::Resolved, Some(out.clone())),
            Err(err_payload) => (PromiseStatus::RejectedFailed, Some(err_payload.clone())),
        };
        let settle_req = SettlePromiseRequest {
            promise_id: promise.id,
            version: promise.version.clone(),
            status,
            result: result_payload,
        };
        let signed_settle = SignedRequest::sign(signer.as_ref(), settle_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign tool settlement: {err}"),
            }
        })?;
        let _ = self
            .promise_transport
            .settle_promise(signed_settle)
            .await
            .map_err(map_promise_store_error)?;

        action_result.map_err(|err_payload| AgenticV2Error::Durable {
            reason: format!("tool '{}' failed: {err_payload:?}", tool.action_name),
        })
    }

    async fn execute_registered_or_builtin_tool(
        &self,
        agentic_ctx: &AgenticContext,
        action_name: &str,
        effective_scope: Option<&str>,
        input: PromisePayload,
    ) -> Result<PromisePayload, PromisePayload> {
        if let Some(registered) = agentic_ctx.tools.action(action_name) {
            return registered.run(input).await;
        }

        if let (Some(factory), Some(scope)) = (&agentic_ctx.vfs_factory, effective_scope) {
            if action_name == "vfs.read" || action_name == "vfs.write" {
                if let PromisePayload::Json { value, .. } = &input {
                    if let Some(path) = value.get("path").and_then(serde_json::Value::as_str) {
                        let vfs =
                            factory
                                .open_scoped(scope)
                                .map_err(|err| PromisePayload::Json {
                                    value: serde_json::json!({ "error": err.to_string() }),
                                    metadata: BTreeMap::new(),
                                })?;
                        if action_name == "vfs.read" {
                            let content =
                                vfs.read_file(path)
                                    .await
                                    .map_err(|err| PromisePayload::Json {
                                        value: serde_json::json!({ "error": err.to_string() }),
                                        metadata: BTreeMap::new(),
                                    })?;
                            return Ok(PromisePayload::Json {
                                value: serde_json::json!({
                                    "action": "vfs.read",
                                    "scope": scope,
                                    "path": path,
                                    "content": content,
                                }),
                                metadata: BTreeMap::new(),
                            });
                        }
                        if action_name == "vfs.write" {
                            let content = value
                                .get("content")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or_default()
                                .to_owned();
                            vfs.write_file(path, content).await.map_err(|err| {
                                PromisePayload::Json {
                                    value: serde_json::json!({ "error": err.to_string() }),
                                    metadata: BTreeMap::new(),
                                }
                            })?;
                            return Ok(PromisePayload::Json {
                                value: serde_json::json!({
                                    "action": "vfs.write",
                                    "scope": scope,
                                    "path": path,
                                    "written": true,
                                }),
                                metadata: BTreeMap::new(),
                            });
                        }
                    }
                }
            }
        }

        if let Some(builtin) = builtin_tool_action(action_name) {
            return builtin.run(input).await;
        }

        Err(PromisePayload::Json {
            value: serde_json::json!({
                "error": format!("durable tool action '{action_name}' is not registered")
            }),
            metadata: BTreeMap::new(),
        })
    }

    /// Authorizes and schedules an attached durable child action, returning its promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial, scope violation, or scheduling error.
    pub async fn spawn_action(
        &self,
        ctx: &Ctx,
        action_name: &str,
        input: PromisePayload,
        deadline_ms: u64,
    ) -> Result<PromiseId, AgenticV2Error> {
        if deadline_ms == 0 {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("deadline_ms must be greater than zero"),
            });
        }
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.session_id,
            &self.caller_principal.subject,
        )
        .await?;

        let tool = self.find_granted_tool(action_name)?.clone();
        let effective_scope = self.resolve_effective_scope(&tool, &input)?;
        self.authorize_action(
            ctx,
            &agentic_ctx,
            &tool,
            effective_scope.as_deref(),
            &input,
            None,
        )
        .await?;

        let current_ms = now_ms(ctx);
        let deadline = current_ms.saturating_add(deadline_ms);
        let task_name = next_id(ctx, "spawn");
        let signer = signer_for_subject(&self.agent_principal.subject);

        let create_req = CreateTaskRequest {
            unique_name: task_name.clone(),
            root_scope: task_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: tool.action_name.clone(),
            version: tool.version.clone(),
            data: input,
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: effective_scope,
        };
        let signed_task = SignedRequest::sign(signer.as_ref(), create_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign child task request: {err}"),
            }
        })?;
        let outcome = self
            .promise_transport
            .create_task(signed_task)
            .await
            .map_err(map_promise_store_error)?;
        Ok(outcome.promise().id)
    }

    /// Evaluates a System One decision request through the configured [`crate::types::DecisionRouter`]
    /// and records a completed durable `agentic_v2.run_decision_step` promise.
    ///
    /// Authorizes [`ActionKind::Read`] access and verifies router presence before
    /// invoking [`crate::types::DecisionModel::decide`].
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::PolicyDenied`] or [`AgenticV2Error::Unauthorized`] on
    /// authorization failure, [`AgenticV2Error::InvalidConfiguration`] when no decision router
    /// is configured or the model cannot be resolved, or [`AgenticV2Error::Durable`] on
    /// decision evaluation failure.
    #[tracing::instrument(
        skip(self, ctx, request),
        fields(
            conversation_id = %self.conversation_id,
            model = %model_id.name(),
            question_count = request.questions.len()
        )
    )]
    pub async fn decide(
        &self,
        ctx: &Ctx,
        model_id: ModelId,
        request: DecisionRequest,
    ) -> Result<DecisionResponse, AgenticV2Error> {
        let agentic_ctx = AgenticContext::from_ctx(ctx)?;
        let _ = enforce_session_access(
            ctx,
            &agentic_ctx,
            &self.session_id,
            &self.caller_principal.subject,
        )
        .await?;

        match self.decision_model.as_ref() {
            None => {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "conversation '{}' holds no decision_model grant",
                        self.conversation_id
                    ),
                });
            }
            Some(allowed) if allowed != &model_id => {
                return Err(AgenticV2Error::UnauthorizedEscalation {
                    reason: format!(
                        "requested decision model '{}' does not match granted '{}'",
                        model_id.name(),
                        allowed.name()
                    ),
                });
            }
            Some(_) => {}
        }

        let current_ms = now_ms(ctx);
        let auth_req = AuthRequest {
            principal_kind: Some(self.caller_principal.kind),
            subject: self.caller_principal.subject.clone(),
            action_name: String::from("agentic_v2.run_decision_step"),
            action_kind: ActionKind::Read,
            audience: Audience::Any,
            resource_scope: self.vfs_scope.clone(),
            now_ms: current_ms,
            approval_id: None,
        };
        match self.authorizer.authorize(&auth_req).await {
            AuthDecision::Allow => {}
            AuthDecision::Deny { reason } => {
                return Err(AgenticV2Error::PolicyDenied { reason });
            }
            AuthDecision::RequireApproval { reason, .. } => {
                return Err(AgenticV2Error::Unauthorized { reason });
            }
        }

        let Some(router) = agentic_ctx.decision_router() else {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("no decision_router configured on AgenticContext"),
            });
        };

        let model = router.get_model(model_id.clone()).map_err(|err| {
            AgenticV2Error::InvalidConfiguration {
                reason: err.to_string(),
            }
        })?;

        let timeout_ms = self.deadlines.tool_timeout_ms;
        if timeout_ms == 0 {
            return Err(AgenticV2Error::InvalidConfiguration {
                reason: String::from("tool_timeout_ms must be greater than zero"),
            });
        }
        let deadline = current_ms.saturating_add(timeout_ms);
        let promise_name = next_id(ctx, "decision");
        let signer = signer_for_subject(&self.agent_principal.subject);

        let create_req = CreatePromiseRequest {
            unique_name: promise_name.clone(),
            root_scope: promise_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("agentic_v2.run_decision_step"),
            version: Some(String::from("1")),
            data: PromisePayload::Json {
                value: serde_json::json!({
                    "conversation_id": self.conversation_id,
                    "model": model_id.name(),
                    "question_count": request.questions.len(),
                }),
                metadata: BTreeMap::new(),
            },
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: self.vfs_scope.clone(),
        };
        let signed_create = SignedRequest::sign(signer.as_ref(), create_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign decision step promise: {err}"),
            }
        })?;
        let created = self
            .promise_transport
            .create_promise(signed_create)
            .await
            .map_err(map_promise_store_error)?;
        let promise = created.into_promise();

        let maybe_timer = ctx
            .env()
            .and_then(|env| env.timer())
            .or_else(|| ctx.try_timer().ok());
        let maybe_deadline_instant = ctx
            .clock()
            .now()
            .checked_add(std::time::Duration::from_millis(timeout_ms));

        let timed_outcome = match (maybe_timer, maybe_deadline_instant) {
            (Some(timer), Some(target_instant)) => {
                futures_lite::future::or(async { Ok(model.decide(request).await) }, async {
                    timer.sleep_until(ctx.clone(), target_instant).await;
                    Err(())
                })
                .await
            }
            _ => Ok(model.decide(request).await),
        };

        let timed_out = timed_outcome.is_err() || now_ms(ctx) >= deadline;
        if timed_out {
            let expired = self
                .promise_transport
                .expire_deadline(promise.id)
                .await
                .is_ok();
            if !expired {
                let settle_req = SettlePromiseRequest {
                    promise_id: promise.id,
                    version: promise.version,
                    status: PromiseStatus::RejectedTimeout,
                    result: Some(PromisePayload::Json {
                        value: serde_json::json!({
                            "error": format!(
                                "decision model '{}' exceeded deadline of {timeout_ms}ms",
                                model_id.name()
                            ),
                        }),
                        metadata: BTreeMap::new(),
                    }),
                };
                if let Ok(signed_settle) = SignedRequest::sign(signer.as_ref(), settle_req) {
                    let _ = self.promise_transport.settle_promise(signed_settle).await;
                }
            }
            return Err(AgenticV2Error::RejectedTimeout {
                reason: format!(
                    "decision model '{}' exceeded deadline of {timeout_ms}ms",
                    model_id.name()
                ),
            });
        }

        let Ok(decision_result) = timed_outcome else {
            unreachable!("timed_out branch handled above");
        };

        let (status, result_payload) = match &decision_result {
            Ok(resp) => (
                PromiseStatus::Resolved,
                Some(PromisePayload::Json {
                    value: serde_json::json!({
                        "model": resp.model,
                        "answer_count": resp.answers.len(),
                    }),
                    metadata: BTreeMap::new(),
                }),
            ),
            Err(err) => (
                PromiseStatus::RejectedFailed,
                Some(PromisePayload::Json {
                    value: serde_json::json!({
                        "error": err.to_string(),
                    }),
                    metadata: BTreeMap::new(),
                }),
            ),
        };
        let settle_req = SettlePromiseRequest {
            promise_id: promise.id,
            version: promise.version,
            status,
            result: result_payload,
        };
        let signed_settle = SignedRequest::sign(signer.as_ref(), settle_req).map_err(|err| {
            AgenticV2Error::Internal {
                reason: format!("failed to sign decision step settlement: {err}"),
            }
        })?;
        let _ = self
            .promise_transport
            .settle_promise(signed_settle)
            .await
            .map_err(map_promise_store_error)?;

        decision_result.map_err(|err| AgenticV2Error::Durable {
            reason: err.to_string(),
        })
    }

    /// Returns a thin zero-state scoped VFS sub-handle.
    #[must_use]
    pub const fn vfs(&self) -> ScopedVfsHandle<'_> {
        ScopedVfsHandle(self)
    }

    /// Returns a thin zero-state scoped document sub-handle.
    #[must_use]
    pub const fn documents(&self) -> ScopedDocumentHandle<'_> {
        ScopedDocumentHandle(self)
    }

    /// Returns a thin zero-state scoped memory sub-handle.
    #[must_use]
    pub const fn memory(&self) -> ScopedMemoryHandle<'_> {
        ScopedMemoryHandle(self)
    }

    /// Returns a thin zero-state scoped tools sub-handle.
    #[must_use]
    pub const fn tools(&self) -> ScopedToolsHandle<'_> {
        ScopedToolsHandle(self)
    }
}

/// Thin zero-state VFS facade delegating every call through [`AgenticHandle`].
pub struct ScopedVfsHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedVfsHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Reads a file within the conversation's assigned VFS scope as a durable action.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on scope denial, authorization denial, or execution failure.
    pub async fn read(
        &self,
        ctx: &Ctx,
        scope: &str,
        path: &str,
    ) -> Result<PromisePayload, AgenticV2Error> {
        let payload = PromisePayload::Json {
            value: serde_json::json!({
                "scope": scope,
                "path": path,
            }),
            metadata: BTreeMap::new(),
        };
        self.0
            .call_action(
                ctx,
                "vfs.read",
                payload,
                None,
                TurnDeadlinesConfig::default().tool_timeout_ms,
            )
            .await
    }

    /// Writes a file within the conversation's assigned VFS scope as a durable action.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on scope denial, authorization denial, or execution failure.
    pub async fn write(
        &self,
        ctx: &Ctx,
        scope: &str,
        path: &str,
        content: String,
    ) -> Result<PromisePayload, AgenticV2Error> {
        let payload = PromisePayload::Json {
            value: serde_json::json!({
                "scope": scope,
                "path": path,
                "content": content,
            }),
            metadata: BTreeMap::new(),
        };
        self.0
            .call_action(
                ctx,
                "vfs.write",
                payload,
                None,
                TurnDeadlinesConfig::default().tool_timeout_ms,
            )
            .await
    }

    /// Edits a file within the conversation's assigned VFS scope as a durable action.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on scope denial, authorization denial, or execution failure.
    pub async fn edit(
        &self,
        ctx: &Ctx,
        scope: &str,
        file_path: &str,
        patch: PromisePayload,
    ) -> Result<PromisePayload, AgenticV2Error> {
        let patch_val = match patch {
            PromisePayload::Json { value, .. } => value,
            other => serde_json::to_value(other).unwrap_or(serde_json::Value::Null),
        };
        let payload = PromisePayload::Json {
            value: serde_json::json!({
                "scope": scope,
                "path": file_path,
                "patch": patch_val,
            }),
            metadata: BTreeMap::new(),
        };
        self.0
            .call_action(
                ctx,
                "vfs.edit",
                payload,
                None,
                TurnDeadlinesConfig::default().tool_timeout_ms,
            )
            .await
    }
}

/// Thin zero-state document facade delegating every call through [`AgenticHandle`].
pub struct ScopedDocumentHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedDocumentHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Reads a scoped document reference through the capability handle.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial or execution failure.
    pub async fn read(
        &self,
        ctx: &Ctx,
        document_id: &str,
    ) -> Result<PromisePayload, AgenticV2Error> {
        let payload = PromisePayload::Json {
            value: serde_json::json!({
                "document_id": document_id,
            }),
            metadata: BTreeMap::new(),
        };
        self.0
            .call_action(
                ctx,
                "search.context",
                payload,
                None,
                TurnDeadlinesConfig::default().tool_timeout_ms,
            )
            .await
    }
}

/// Thin zero-state memory facade delegating every call through [`AgenticHandle`].
pub struct ScopedMemoryHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedMemoryHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Reads or updates conversation memory through the durable memory action.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial or execution failure.
    pub async fn query(
        &self,
        ctx: &Ctx,
        query: PromisePayload,
    ) -> Result<PromisePayload, AgenticV2Error> {
        self.0
            .call_action(
                ctx,
                "memory.access",
                query,
                None,
                TurnDeadlinesConfig::default().tool_timeout_ms,
            )
            .await
    }
}

/// Thin zero-state tool invocation facade delegating every call through [`AgenticHandle`].
pub struct ScopedToolsHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedToolsHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Returns the exact validated tool descriptors granted to this conversation.
    #[must_use]
    pub fn granted(&self) -> &'a [ToolDescriptor] {
        &self.0.granted_tools
    }

    /// Invokes a granted durable tool by canonical `action_name`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial, scope denial, or execution failure.
    pub async fn invoke(
        &self,
        ctx: &Ctx,
        action_name: &str,
        input: PromisePayload,
        approval_id: Option<&str>,
        deadline_ms: u64,
    ) -> Result<PromisePayload, AgenticV2Error> {
        self.0
            .call_action(ctx, action_name, input, approval_id, deadline_ms)
            .await
    }
}
