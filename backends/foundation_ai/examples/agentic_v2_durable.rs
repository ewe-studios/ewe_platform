//! End-to-end walkthrough of the durable `agentic_v2` runtime in `foundation_ai`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run --offline -p foundation_ai --no-default-features --features multi,testing --example agentic_v2_durable
//! ```
//!
//! This example shows six capabilities:
//! - Host `AgenticContext` wiring with `ToolActionRegistry`, `register_builtin_agentic_v2_actions`,
//!   `DurableStream<MemoryVfs>`, `MemoryPromiseStore`, `ScopeAuthorizer`, and `MockModelProvider`.
//! - Session creation, conversation creation, and cross-host resurrection from `ConversationId`.
//! - Two parallel `turn_id`-tagged turns on one conversation with isolated `TurnStream` filtering.
//! - Sequential and parallel tool stages that execute exclusively as durable actions.
//! - `RequireApproval` with BLAKE3 `input_hash` binding, `Human` `decide_bound_approval`,
//!   replay rejection, and atomic `Private` session locking (`close_outside`).
//! - Non-escalating `spawn_sub_agent` with typed `ToolDescriptor`s and zero runtime stripping.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use foundation_ai::agentic::testing::{mock_text, MockModelProvider};
use foundation_ai::agentic_v2::{
    decide_bound_approval, register_builtin_agentic_v2_actions, AgenticContext, AgenticKvStore,
    AgenticSession, AgenticStreamStore, AgenticV2Error, BoundApprovalRequest, ConversationFactory,
    ConversationKind, ConversationSpec, MemoryCompactionConfig, MockToolAction, SearchFileAction,
    SessionVisibility, SubAgentSpawnSpec, ToolActionRegistry, ToolDescriptor, TurnDeadlinesConfig,
    TurnEventKind, TurnSettlement, TurnStreamEvent, VfsReadAction, VfsWriteAction,
};
use foundation_ai::types::ModelId;
use foundation_auth::authorization::{
    ActionKind, AuthDecision, AuthPrincipal, Authorizer, CapabilityRule, PrincipalKind,
    ScopeAuthorizer, DEFAULT_MAX_SCOPE_BYTES,
};
use foundation_compact::crypto::Ed25519SignatureVerifier;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionRegistry, ApprovalDecision, ClientConfig, LocalStoreTransport, MemoryPromiseStore,
    PromiseConfig, PromiseDocument, PromiseId, PromisePayload, PromiseTransport,
};
use foundation_core::durable::streams::shared::{
    DurableStream, MemoryVfs, ReadFrom, ReadLimit, ReadRequest, StreamName,
};
use foundation_core::valtron::{valtron, SimulatedClock};
use foundation_db::MemoryStorage;
use serde_json::json;

const BASE_TIME_SECS: u64 = 1_767_254_400;
const APPROVAL_EXPIRY_MS: u64 = (BASE_TIME_SECS + 3_600) * 1_000;

fn human(subject: &str) -> AuthPrincipal {
    AuthPrincipal::new(PrincipalKind::Human, subject)
}

fn build_authorizer() -> Arc<dyn Authorizer> {
    let authorizer = ScopeAuthorizer::default()
        .with_rule(CapabilityRule::new(
            "agentic_v2.",
            vec![ActionKind::Read, ActionKind::Write],
            AuthDecision::Allow,
        ))
        .with_rule(CapabilityRule::new(
            "vfs.read",
            vec![ActionKind::Read],
            AuthDecision::Allow,
        ))
        .with_rule(CapabilityRule::new(
            "search.file",
            vec![ActionKind::Read],
            AuthDecision::Allow,
        ))
        .with_rule(CapabilityRule::new(
            "tool.mock",
            vec![ActionKind::Read],
            AuthDecision::Allow,
        ))
        .with_rule(CapabilityRule::new(
            "vfs.write",
            vec![ActionKind::Write],
            AuthDecision::RequireApproval {
                target_scope: String::from("workspace.alpha"),
                reason: String::from("Human approval is required before writing scoped files"),
                expires_at_ms: APPROVAL_EXPIRY_MS,
            },
        ));
    Arc::new(authorizer)
}

fn build_tool_registry() -> Result<Arc<ToolActionRegistry>, AgenticV2Error> {
    let registry = ToolActionRegistry::new();
    let _ = registry.register(Arc::new(VfsReadAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
    let _ = registry.register(Arc::new(VfsWriteAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
    let _ = registry.register(Arc::new(SearchFileAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
    let _ = registry.register(Arc::new(MockToolAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
    Ok(Arc::new(registry))
}

fn scoped_descriptor(
    action: &dyn foundation_ai::agentic_v2::ToolActionDescriptor,
    scope: &str,
) -> ToolDescriptor {
    let mut desc = ToolDescriptor::from_action(action);
    desc.scope = Some(scope.to_owned());
    desc
}

async fn drain_turn(
    handle: &foundation_ai::agentic_v2::ConversationHandle,
    ctx: &Ctx,
    turn_id: PromiseId,
) -> Result<Vec<TurnStreamEvent>, AgenticV2Error> {
    let mut stream = handle.open_turn_stream(ctx, turn_id, 0).await?;
    let mut events = Vec::new();
    while let Some(event) = stream.next_event().await? {
        events.push(event);
    }
    Ok(events)
}

#[allow(clippy::too_many_lines)]
async fn run() -> Result<(), AgenticV2Error> {
    // 1. Build deterministic Host A context with real durable stores and live authorization.
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_secs(BASE_TIME_SECS));
    let host_a_ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, 42);

    let mut worker_action_registry = ActionRegistry::new();
    register_builtin_agentic_v2_actions(&mut worker_action_registry);

    let tools = build_tool_registry()?;
    let promise_store = Arc::new(MemoryPromiseStore::new(
        &host_a_ctx,
        Arc::new(Ed25519SignatureVerifier::new()),
        PromiseConfig::default(),
    ));
    let promise_transport: Arc<dyn PromiseTransport> =
        Arc::new(LocalStoreTransport::new(promise_store));
    let streams: Arc<dyn AgenticStreamStore> =
        Arc::new(DurableStream::new(Arc::new(MemoryVfs::new()), &host_a_ctx));

    let mut mock_provider = MockModelProvider::new();
    mock_provider.on_any(vec![mock_text("Durable model step complete.")]);
    let router = Arc::new(mock_provider.into_router());
    let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
    let authorizer = build_authorizer();

    let shared_agentic_ctx = AgenticContext {
        promise_transport,
        client_config: ClientConfig::default(),
        streams: Arc::clone(&streams),
        router,
        kv,
        authorizer,
        tools: Arc::clone(&tools),
        vfs_factory: None,
    };
    host_a_ctx.store(shared_agentic_ctx.clone());

    println!(
        "[1/6] Wired AgenticContext with {} tool descriptors and built-in durable actions",
        tools.list_descriptors().len()
    );

    // 2. Create a session and main conversation on Host A, then resurrect it on Host B.
    let alice = human("alice");
    let bob = human("bob");
    let carol = human("carol");

    let session = AgenticSession::create(&host_a_ctx, alice.clone()).await?;
    let conv_id = "conv-durable-demo";
    let main_spec = ConversationSpec {
        conversation_id: Some(String::from(conv_id)),
        session_id: session.session_id().to_owned(),
        kind: ConversationKind::Main,
        parent_conversation_id: None,
        model: ModelId::from("mock"),
        memory_model: None,
        system_prompt_doc: PromiseDocument::None,
        granted_tools: vec![
            scoped_descriptor(&VfsReadAction::new(), "workspace.alpha"),
            scoped_descriptor(&SearchFileAction::new(), "workspace.alpha"),
            scoped_descriptor(&MockToolAction::new(), "workspace.alpha"),
            scoped_descriptor(&VfsWriteAction::new(), "workspace.alpha"),
        ],
        vfs_scope: Some(String::from("workspace.alpha")),
        deadlines: TurnDeadlinesConfig::default(),
        compaction: MemoryCompactionConfig::default(),
        rolling_window_limit: 10,
    };
    let main_conv =
        ConversationFactory::get_or_create(&host_a_ctx, alice.clone(), main_spec).await?;
    let initial_turn = main_conv
        .start_turn(&host_a_ctx, String::from("Initialize workspace context"))
        .await?;
    let initial_events = drain_turn(&main_conv, &host_a_ctx, initial_turn).await?;
    assert!(initial_events.iter().any(|ev| matches!(
        ev.kind,
        TurnEventKind::Settled(TurnSettlement::Resolved { .. })
    )));

    let host_b_ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, 99);
    host_b_ctx.store(shared_agentic_ctx);
    let resurrected = ConversationFactory::resurrect(&host_b_ctx, alice.clone(), conv_id).await?;
    let ancestry = resurrected.ancestry_view(&host_b_ctx).await?;
    assert_eq!(resurrected.state().conversation_id, conv_id);
    assert!(ancestry.latest_resolved.is_some());
    assert!(!ancestry.latest_diverged);
    println!(
        "[2/6] Resurrected '{}' on Host B (session={}, latest_diverged={})",
        resurrected.state().conversation_id,
        session.session_id(),
        ancestry.latest_diverged
    );

    // 3. Run two parallel turn_id-tagged turns and confirm zero interleaved events.
    let turn_a = main_conv
        .start_turn(&host_a_ctx, String::from("Review architecture notes"))
        .await?;
    let turn_b = main_conv
        .start_turn(&host_a_ctx, String::from("Audit release checklist"))
        .await?;
    assert_ne!(turn_a, turn_b);

    let first_turn_events = drain_turn(&main_conv, &host_a_ctx, turn_a).await?;
    let second_turn_events = drain_turn(&main_conv, &host_a_ctx, turn_b).await?;
    assert_ne!(first_turn_events.len(), 0);
    assert_ne!(second_turn_events.len(), 0);
    assert!(first_turn_events.iter().all(|ev| ev.turn_id == turn_a));
    assert!(second_turn_events.iter().all(|ev| ev.turn_id == turn_b));
    println!(
        "[3/6] Parallel turns isolated: turn_a={} ({} events), turn_b={} ({} events)",
        turn_a,
        first_turn_events.len(),
        turn_b,
        second_turn_events.len()
    );

    // 4. Execute sequential and parallel durable tool stages on a read-only conversation.
    let stage_spec = ConversationSpec {
        conversation_id: Some(String::from("conv-tool-stages")),
        session_id: session.session_id().to_owned(),
        kind: ConversationKind::Main,
        parent_conversation_id: None,
        model: ModelId::from("mock"),
        memory_model: None,
        system_prompt_doc: PromiseDocument::None,
        granted_tools: vec![
            scoped_descriptor(&VfsReadAction::new(), "workspace.alpha"),
            scoped_descriptor(&SearchFileAction::new(), "workspace.alpha"),
            scoped_descriptor(&MockToolAction::new(), "workspace.alpha"),
        ],
        vfs_scope: Some(String::from("workspace.alpha")),
        deadlines: TurnDeadlinesConfig::default(),
        compaction: MemoryCompactionConfig::default(),
        rolling_window_limit: 10,
    };
    let stage_conv =
        ConversationFactory::get_or_create(&host_a_ctx, alice.clone(), stage_spec).await?;
    let stage_turn = stage_conv
        .start_turn(
            &host_a_ctx,
            String::from("Run sequential and parallel durable tool stage"),
        )
        .await?;
    let stage_events = drain_turn(&stage_conv, &host_a_ctx, stage_turn).await?;
    let completed_tools: Vec<&str> = stage_events
        .iter()
        .filter_map(|ev| match &ev.kind {
            TurnEventKind::ToolCallCompleted { action_name, ok } => {
                assert!(*ok, "durable tool '{action_name}' must succeed");
                assert!(ev.tool_call_id.as_deref().is_some_and(|id| !id.is_empty()));
                assert!(ev.stage_index.is_some());
                Some(action_name.as_str())
            }
            _ => None,
        })
        .collect();
    assert_eq!(completed_tools.len(), 3);
    println!(
        "[4/6] Durable tool stages completed {} actions: {:?}",
        completed_tools.len(),
        completed_tools
    );

    // 5. Trigger RequireApproval, inspect BLAKE3 binding, approve as Carol, verify replay
    // rejection, and lock the session Private for Alice.
    let write_payload = PromisePayload::Json {
        value: json!({ "path": "release-notes.md", "content": "Story 18 verified." }),
        metadata: BTreeMap::new(),
    };
    let pending_err = main_conv
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.write",
            write_payload.clone(),
            None,
            30_000,
        )
        .await
        .expect_err("vfs.write must pause for human approval");
    assert!(
        matches!(pending_err, AgenticV2Error::Unauthorized { .. }),
        "expected Unauthorized approval pause, got: {pending_err:?}"
    );

    let approval_stream =
        StreamName::parse("approval-requests").map_err(|err| AgenticV2Error::Storage {
            reason: err.to_string(),
        })?;
    let approval_page = streams
        .read(
            &approval_stream,
            ReadRequest {
                from: ReadFrom::Start,
                limit: ReadLimit::default(),
            },
        )
        .await
        .map_err(|err| AgenticV2Error::Storage {
            reason: err.to_string(),
        })?;
    let approval_chunk = approval_page
        .chunks
        .first()
        .ok_or_else(|| AgenticV2Error::Storage {
            reason: String::from("approval-requests stream is empty"),
        })?;
    let bound: BoundApprovalRequest =
        serde_json::from_slice(approval_chunk.as_bytes()).map_err(|err| {
            AgenticV2Error::Storage {
                reason: format!("failed to decode approval stream entry: {err}"),
            }
        })?;
    assert_eq!(bound.binding.input_hash.len(), 64);

    let decided = decide_bound_approval(
        &host_a_ctx,
        &carol,
        &bound.approval_id,
        ApprovalDecision::Approved {
            granted_scope: String::from("workspace.alpha"),
            granted_expires_at_ms: APPROVAL_EXPIRY_MS,
            reason: Some(String::from("Verified release notes update")),
        },
    )
    .await?;
    let resumed_result = main_conv
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.write",
            write_payload.clone(),
            Some(&bound.approval_id),
            30_000,
        )
        .await?;
    let replay_err = main_conv
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.write",
            write_payload,
            Some(&bound.approval_id),
            30_000,
        )
        .await
        .expect_err("replayed approval must be rejected");
    assert!(matches!(
        replay_err,
        AgenticV2Error::ApprovalAlreadyConsumed { .. }
    ));

    let visibility = session
        .close_outside(
            &host_a_ctx,
            &alice,
            String::from("elev-private-lock-1"),
            Some(APPROVAL_EXPIRY_MS),
        )
        .await?;
    assert!(matches!(
        visibility,
        SessionVisibility::Private { ref owner, .. } if owner == "alice"
    ));

    let Err(non_owner_err) = ConversationFactory::resurrect(&host_b_ctx, bob, conv_id).await else {
        panic!("non-owner bob must be denied on Private session");
    };
    assert!(matches!(
        non_owner_err,
        AgenticV2Error::SessionPrivateDenied { .. }
    ));
    println!(
        "[5/6] Approval '{}' (blake3={}...) approved by {:?}, resumed={:?}, replay rejected, session locked Private for alice",
        bound.approval_id,
        &bound.binding.input_hash[..12],
        decided.decided_by_subject,
        matches!(resumed_result, PromisePayload::Json { .. })
    );

    // 6. Spawn a scoped sub-agent with exact typed ToolDescriptors and reject escalation.
    let sub_agent_spec = SubAgentSpawnSpec {
        child_conversation_id: Some(String::from("conv-subagent-readonly")),
        model: ModelId::from("mock"),
        system_prompt_doc: PromiseDocument::None,
        granted_tools: vec![scoped_descriptor(&VfsReadAction::new(), "workspace.alpha")],
        vfs_scope: Some(String::from("workspace.alpha")),
        detached: false,
    };
    let sub_agent = main_conv
        .spawn_sub_agent(&host_a_ctx, sub_agent_spec)
        .await?;
    assert_eq!(sub_agent.state().granted_tools.len(), 1);
    assert_eq!(sub_agent.state().granted_tools[0].action_name, "vfs.read");

    let mut escalated_tool = scoped_descriptor(&VfsReadAction::new(), "workspace.alpha");
    escalated_tool.capability =
        CapabilityRule::new("vfs.read", vec![ActionKind::Write], AuthDecision::Allow);
    let Err(escalation_err) = main_conv
        .spawn_sub_agent(
            &host_a_ctx,
            SubAgentSpawnSpec {
                child_conversation_id: Some(String::from("conv-subagent-escalated")),
                model: ModelId::from("mock"),
                system_prompt_doc: PromiseDocument::None,
                granted_tools: vec![escalated_tool],
                vfs_scope: Some(String::from("workspace.alpha")),
                detached: false,
            },
        )
        .await
    else {
        panic!("escalated sub-agent must be rejected");
    };
    assert!(matches!(
        escalation_err,
        AgenticV2Error::UnauthorizedEscalation { .. }
    ));

    let answer_only = main_conv
        .spawn_sub_agent(
            &host_a_ctx,
            SubAgentSpawnSpec {
                child_conversation_id: Some(String::from("conv-subagent-answer-only")),
                model: ModelId::from("mock"),
                system_prompt_doc: PromiseDocument::None,
                granted_tools: Vec::new(),
                vfs_scope: None,
                detached: false,
            },
        )
        .await?;
    let answer_only_err = answer_only
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.read",
            PromisePayload::Json {
                value: json!({}),
                metadata: BTreeMap::new(),
            },
            None,
            30_000,
        )
        .await
        .expect_err("answer-only sub-agent must not call ungranted tools");
    assert!(matches!(
        answer_only_err,
        AgenticV2Error::Unauthorized { .. }
    ));
    println!(
        "[6/6] Sub-agent '{}' granted {} exact tool; escalated spawn rejected; answer-only tool call denied",
        sub_agent.state().conversation_id,
        sub_agent.state().granted_tools.len()
    );

    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = Box::pin(run()).await {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}
