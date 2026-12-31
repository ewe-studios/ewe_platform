//! End-to-end walkthrough of the durable `agentic_v2` runtime in `foundation_ai`.
//!
//! Run this example with either `OPENROUTER_API_KEY` or `OPENAI_API_KEY`:
//!
//! ```sh
//! OPENROUTER_API_KEY=sk-or-... cargo run -p foundation_ai --no-default-features --features multi --example agentic_v2_durable
//! ```
//!
//! Or with `OpenAI`:
//!
//! ```sh
//! OPENAI_API_KEY=sk-... cargo run -p foundation_ai --no-default-features --features multi --example agentic_v2_durable
//! ```
//!
//! This example shows six capabilities using a real model provider and real local filesystem VFS:
//! - Host `AgenticContext::builder(...)` wiring with `ToolActionRegistry`,
//!   `register_builtin_agentic_v2_actions`, `DurableStream<MemoryVfs>`, `MemoryPromiseStore`,
//!   `ScopeAuthorizer`, a real `ScopedVfsFactory` over a temporary directory, and a real `RouterPreset`.
//! - Session creation, conversation creation with `ConversationSpec::builder(...)`, and cross-host
//!   resurrection from `ConversationId`.
//! - Two parallel `turn_id`-tagged turns on one conversation with isolated `TurnStream` filtering.
//! - Real durable tools (`VfsReadAction`, `SearchFileAction`, `VfsWriteAction`) over a temp workspace.
//! - `RequireApproval` with BLAKE3 `input_hash` binding, `Human` `decide_bound_approval`,
//!   replay rejection, and atomic `Private` session locking (`close_outside`).
//! - Non-escalating `spawn_sub_agent` with `SubAgentSpawnSpec::builder(...)` and zero runtime stripping.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use foundation_ai::agentic_v2::{
    decide_bound_approval, register_builtin_agentic_v2_actions, AgenticContext, AgenticIoFuture,
    AgenticKvStore, AgenticSession, AgenticStreamStore, AgenticV2Error, BoundApprovalRequest,
    ConversationFactory, ConversationSpec, ScopedVfs, ScopedVfsFactory, SearchFileAction,
    SessionVisibility, SubAgentSpawnSpec, ToolActionRegistry, ToolDescriptor, TurnEventKind,
    TurnSettlement, TurnStreamEvent, VfsReadAction, VfsWriteAction,
};
use foundation_ai::backends::openai_provider::{OpenAIConfig, OpenAIProvider};
use foundation_ai::harness::{RouterMix, RouterPreset};
use foundation_ai::types::{ModelId, ProviderRouter};
use foundation_auth::authorization::{
    ActionKind, AuthDecision, AuthPrincipal, Authorizer, CapabilityRule, PrincipalKind,
    ScopeAuthorizer, DEFAULT_MAX_SCOPE_BYTES,
};
use foundation_compact::crypto::Ed25519SignatureVerifier;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    ActionRegistry, ApprovalDecision, LocalStoreTransport, MemoryPromiseStore, PromiseConfig,
    PromiseId, PromisePayload, PromiseTransport,
};
use foundation_core::durable::streams::shared::{
    DurableStream, MemoryVfs, ReadFrom, ReadLimit, ReadRequest, StreamName,
};
use foundation_core::valtron::valtron;
use foundation_db::MemoryStorage;
use serde_json::json;
use tempfile::TempDir;

const OPENROUTER_MODEL: &str = "google/gemma-4-26b-a4b-it:free";
const APPROVAL_WINDOW_MS: u64 = 3_600_000;

/// Real local directory [`ScopedVfs`] restricted strictly to one scope subdirectory.
struct DirScopedVfs {
    root: PathBuf,
}

impl DirScopedVfs {
    fn resolve(&self, relative: &str) -> Result<PathBuf, AgenticV2Error> {
        if relative.is_empty() || relative.starts_with('/') || relative.contains("..") {
            return Err(AgenticV2Error::ScopeDenied {
                reason: format!("path '{relative}' must stay inside the assigned scope root"),
            });
        }
        Ok(self.root.join(relative))
    }
}

impl ScopedVfs for DirScopedVfs {
    fn read_file<'a>(&'a self, path: &'a str) -> AgenticIoFuture<'a, String> {
        Box::pin(async move {
            let target = self.resolve(path)?;
            fs::read_to_string(&target).map_err(|err| AgenticV2Error::Storage {
                reason: format!("read '{}' failed: {err}", target.display()),
            })
        })
    }

    fn write_file<'a>(&'a self, path: &'a str, content: String) -> AgenticIoFuture<'a, ()> {
        Box::pin(async move {
            let target = self.resolve(path)?;
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|err| AgenticV2Error::Storage {
                    reason: format!("create_dir_all '{}' failed: {err}", parent.display()),
                })?;
            }
            fs::write(&target, content).map_err(|err| AgenticV2Error::Storage {
                reason: format!("write '{}' failed: {err}", target.display()),
            })
        })
    }
}

/// Real [`ScopedVfsFactory`] mapping each dot-delimited scope to a directory under `base_dir`.
struct TempDirScopedVfsFactory {
    base_dir: PathBuf,
}

impl ScopedVfsFactory for TempDirScopedVfsFactory {
    fn open_scoped(&self, scope: &str) -> Result<Arc<dyn ScopedVfs>, AgenticV2Error> {
        if scope.is_empty() || scope.contains("..") || scope.contains('/') {
            return Err(AgenticV2Error::ScopeDenied {
                reason: format!("invalid scope directory name '{scope}'"),
            });
        }
        let dir = self.base_dir.join(scope);
        fs::create_dir_all(&dir).map_err(|err| AgenticV2Error::Storage {
            reason: format!(
                "failed to create scope directory '{}': {err}",
                dir.display()
            ),
        })?;
        Ok(Arc::new(DirScopedVfs { root: dir }))
    }
}

fn human(subject: &str) -> AuthPrincipal {
    AuthPrincipal::new(PrincipalKind::Human, subject)
}

fn build_router_from_env(ctx: &Ctx) -> Result<Option<(Arc<ProviderRouter>, ModelId)>, String> {
    if let Ok(api_key) = std::env::var("OPENROUTER_API_KEY") {
        if !api_key.trim().is_empty() {
            let provider =
                OpenAIProvider::with_config(OpenAIConfig::openrouter(&api_key), ctx.clone());
            let preset = RouterMix::new().primary(provider, OPENROUTER_MODEL).build();
            let model = preset
                .primary_model
                .unwrap_or_else(|| ModelId::from(OPENROUTER_MODEL));
            return Ok(Some((Arc::new(preset.router), model)));
        }
    }

    if let Ok(api_key) = std::env::var("OPENAI_API_KEY") {
        if !api_key.trim().is_empty() {
            let preset = RouterPreset::openai_chat(&api_key, ctx.clone())
                .map_err(|err| format!("failed to construct OpenAI router preset: {err:?}"))?;
            let model = preset
                .primary_model
                .unwrap_or_else(|| ModelId::from("gpt-4o"));
            return Ok(Some((Arc::new(preset.router), model)));
        }
    }

    Ok(None)
}

fn build_authorizer(approval_expiry_ms: u64) -> Arc<dyn Authorizer> {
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
            "vfs.write",
            vec![ActionKind::Write],
            AuthDecision::RequireApproval {
                target_scope: String::from("workspace.alpha"),
                reason: String::from("Human approval is required before writing scoped files"),
                expires_at_ms: approval_expiry_ms,
            },
        ));
    Arc::new(authorizer)
}

fn build_tool_registry() -> Result<Arc<ToolActionRegistry>, AgenticV2Error> {
    let registry = ToolActionRegistry::new();
    let _ = registry.register(Arc::new(VfsReadAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
    let _ = registry.register(Arc::new(VfsWriteAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
    let _ = registry.register(Arc::new(SearchFileAction::new()), DEFAULT_MAX_SCOPE_BYTES)?;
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
async fn run() -> Result<(), String> {
    // 1. Build the real host context and real model provider router from environment credentials.
    let host_a_ctx = Ctx::host();
    let Some((router, model_id)) = build_router_from_env(&host_a_ctx)? else {
        println!(
            "Skipping live agentic_v2_durable run: set OPENROUTER_API_KEY or OPENAI_API_KEY to run against a real model provider."
        );
        return Ok(());
    };

    let now_ms = u64::try_from(unix_millis(host_a_ctx.clock().wall_now())).unwrap_or(0);
    let approval_expiry_ms = now_ms + APPROVAL_WINDOW_MS;

    // Prepare a real temporary workspace directory for scoped durable VFS tools.
    let workspace_dir = TempDir::new().map_err(|err| format!("create temp dir failed: {err}"))?;
    let alpha_dir = workspace_dir.path().join("workspace.alpha");
    fs::create_dir_all(&alpha_dir).map_err(|err| format!("create scope dir failed: {err}"))?;
    fs::write(
        alpha_dir.join("README.md"),
        "# Alpha Workspace\nDurable agentic_v2 workspace fixture.\n",
    )
    .map_err(|err| format!("write README.md failed: {err}"))?;

    let vfs_factory: Arc<dyn ScopedVfsFactory> = Arc::new(TempDirScopedVfsFactory {
        base_dir: workspace_dir.path().to_path_buf(),
    });

    let mut worker_action_registry = ActionRegistry::new();
    register_builtin_agentic_v2_actions(&mut worker_action_registry);

    let tools = build_tool_registry().map_err(|err| format!("{err:?}"))?;
    let promise_store = Arc::new(MemoryPromiseStore::new(
        &host_a_ctx,
        Arc::new(Ed25519SignatureVerifier::new()),
        PromiseConfig::default(),
    ));
    let promise_transport: Arc<dyn PromiseTransport> =
        Arc::new(LocalStoreTransport::new(promise_store));
    let streams: Arc<dyn AgenticStreamStore> =
        Arc::new(DurableStream::new(Arc::new(MemoryVfs::new()), &host_a_ctx));
    let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
    let authorizer = build_authorizer(approval_expiry_ms);

    let shared_agentic_ctx = AgenticContext::builder(
        promise_transport,
        Arc::clone(&streams),
        router,
        kv,
        authorizer,
        Arc::clone(&tools),
    )
    .with_vfs_factory(vfs_factory)
    .build();
    host_a_ctx.store(shared_agentic_ctx.clone());

    println!(
        "[1/6] Wired AgenticContext with model '{}' and {} real durable tools in {}",
        model_id,
        tools.list_descriptors().len(),
        alpha_dir.display()
    );

    // 2. Create a session and main conversation on Host A, then resurrect it on Host B.
    let alice = human("alice");
    let bob = human("bob");
    let carol = human("carol");

    let session = AgenticSession::create(&host_a_ctx, alice.clone())
        .await
        .map_err(|err| format!("{err:?}"))?;
    let conv_id = "conv-durable-demo";
    let main_spec = ConversationSpec::builder(session.session_id(), model_id.clone())
        .with_id(conv_id)
        .with_scope("workspace.alpha")
        .with_tools(vec![
            scoped_descriptor(&VfsReadAction::new(), "workspace.alpha"),
            scoped_descriptor(&SearchFileAction::new(), "workspace.alpha"),
            scoped_descriptor(&VfsWriteAction::new(), "workspace.alpha"),
        ])
        .build();
    let main_conv = ConversationFactory::get_or_create(&host_a_ctx, alice.clone(), main_spec)
        .await
        .map_err(|err| format!("{err:?}"))?;
    let initial_turn = main_conv
        .start_turn(
            &host_a_ctx,
            String::from("Acknowledge workspace initialization in one brief sentence."),
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    let initial_events = drain_turn(&main_conv, &host_a_ctx, initial_turn)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert!(initial_events.iter().any(|ev| matches!(
        ev.kind,
        TurnEventKind::Settled(TurnSettlement::Resolved { .. })
    )));

    let host_b_ctx = Ctx::host();
    host_b_ctx.store(shared_agentic_ctx);
    let resurrected = ConversationFactory::resurrect(&host_b_ctx, alice.clone(), conv_id)
        .await
        .map_err(|err| format!("{err:?}"))?;
    let ancestry = resurrected
        .ancestry_view(&host_b_ctx)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_eq!(resurrected.state().conversation_id, conv_id);
    assert!(ancestry.latest_resolved.is_some());
    println!(
        "[2/6] Resurrected '{}' on Host B (session={}, latest_diverged={})",
        resurrected.state().conversation_id,
        session.session_id(),
        ancestry.latest_diverged
    );

    // 3. Run two parallel turn_id-tagged turns and confirm zero interleaved events.
    let turn_a = main_conv
        .start_turn(
            &host_a_ctx,
            String::from("Summarize why durable promises help agent workflows in one sentence."),
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    let turn_b = main_conv
        .start_turn(
            &host_a_ctx,
            String::from("Summarize why scoped tool approvals help safety in one sentence."),
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_ne!(turn_a, turn_b);

    let first_turn_events = drain_turn(&main_conv, &host_a_ctx, turn_a)
        .await
        .map_err(|err| format!("{err:?}"))?;
    let second_turn_events = drain_turn(&main_conv, &host_a_ctx, turn_b)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert!(first_turn_events.iter().all(|ev| ev.turn_id == turn_a));
    assert!(second_turn_events.iter().all(|ev| ev.turn_id == turn_b));
    println!(
        "[3/6] Parallel turns isolated: turn_a={} ({} events), turn_b={} ({} events)",
        turn_a,
        first_turn_events.len(),
        turn_b,
        second_turn_events.len()
    );

    // 4. Execute real durable VFS read and search actions via the capability handle.
    let read_result = main_conv
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.read",
            PromisePayload::Json {
                value: json!({ "path": "README.md" }),
                metadata: BTreeMap::new(),
            },
            None,
            30_000,
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    let search_result = main_conv
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "search.file",
            PromisePayload::Json {
                value: json!({ "query": "Alpha" }),
                metadata: BTreeMap::new(),
            },
            None,
            30_000,
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    println!(
        "[4/6] Real durable tools completed: vfs.read={:?} search.file={:?}",
        matches!(read_result, PromisePayload::Json { .. }),
        matches!(search_result, PromisePayload::Json { .. })
    );

    // 5. Trigger RequireApproval on vfs.write, approve as Carol, verify replay rejection,
    // and lock the session Private for Alice.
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
    assert!(matches!(pending_err, AgenticV2Error::Unauthorized { .. }));

    let approval_stream =
        StreamName::parse("approval-requests").map_err(|err| format!("{err:?}"))?;
    let approval_page = streams
        .read(
            &approval_stream,
            ReadRequest {
                from: ReadFrom::Start,
                limit: ReadLimit::default(),
            },
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    let approval_chunk = approval_page
        .chunks
        .first()
        .ok_or_else(|| String::from("approval-requests stream is empty"))?;
    let bound: BoundApprovalRequest = serde_json::from_slice(approval_chunk.as_bytes())
        .map_err(|err| format!("failed to decode approval stream entry: {err}"))?;
    assert_eq!(bound.binding.input_hash.len(), 64);

    let decided = decide_bound_approval(
        &host_a_ctx,
        &carol,
        &bound.approval_id,
        ApprovalDecision::Approved {
            granted_scope: String::from("workspace.alpha"),
            granted_expires_at_ms: approval_expiry_ms,
            reason: Some(String::from("Verified release notes update")),
        },
    )
    .await
    .map_err(|err| format!("{err:?}"))?;
    let resumed_result = main_conv
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.write",
            write_payload.clone(),
            Some(&bound.approval_id),
            30_000,
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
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
            Some(approval_expiry_ms),
        )
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert!(matches!(
        visibility,
        SessionVisibility::Private { ref owner, .. } if owner == "alice"
    ));

    let Err(non_owner_err) = ConversationFactory::resurrect(&host_b_ctx, bob, conv_id).await else {
        return Err(String::from(
            "non-owner bob must be denied on Private session",
        ));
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

    // 6. Spawn a scoped sub-agent with SubAgentSpawnSpec::builder(...) and reject escalation.
    let sub_agent_spec = SubAgentSpawnSpec::builder(model_id.clone())
        .with_id("conv-subagent-readonly")
        .with_scope("workspace.alpha")
        .with_tools(vec![scoped_descriptor(
            &VfsReadAction::new(),
            "workspace.alpha",
        )])
        .build();
    let sub_agent = main_conv
        .spawn_sub_agent(&host_a_ctx, sub_agent_spec)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_eq!(sub_agent.state().granted_tools.len(), 1);
    assert_eq!(sub_agent.state().granted_tools[0].action_name, "vfs.read");

    let mut escalated_tool = scoped_descriptor(&VfsReadAction::new(), "workspace.alpha");
    escalated_tool.capability =
        CapabilityRule::new("vfs.read", vec![ActionKind::Write], AuthDecision::Allow);
    let escalated_spec = SubAgentSpawnSpec::builder(model_id.clone())
        .with_id("conv-subagent-escalated")
        .with_scope("workspace.alpha")
        .with_tools(vec![escalated_tool])
        .build();
    let Err(escalation_err) = main_conv.spawn_sub_agent(&host_a_ctx, escalated_spec).await else {
        return Err(String::from("escalated sub-agent must be rejected"));
    };
    assert!(matches!(
        escalation_err,
        AgenticV2Error::UnauthorizedEscalation { .. }
    ));

    let answer_only_spec = SubAgentSpawnSpec::builder(model_id)
        .with_id("conv-subagent-answer-only")
        .build();
    let answer_only = main_conv
        .spawn_sub_agent(&host_a_ctx, answer_only_spec)
        .await
        .map_err(|err| format!("{err:?}"))?;
    let answer_only_err = answer_only
        .capability_handle()
        .call_action(
            &host_a_ctx,
            "vfs.read",
            PromisePayload::Json {
                value: json!({ "path": "README.md" }),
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
        eprintln!("{err}");
        std::process::exit(1);
    }
}
