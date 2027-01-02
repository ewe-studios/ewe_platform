//! Integration tests for `foundation_ai_agentrpc::v2::AgentRpcV2Service`
//! proving `v2` compiles and runs cleanly without `foundation_sandbox`.

#![allow(clippy::disallowed_methods)]

use foundation_ai::agentic_v2::{
    AgenticContext, AgenticKvStore, AgenticStreamStore, ConversationKind, ConversationSpec,
    MemoryCompactionConfig, SessionVisibility, SubAgentSpawnSpec, ToolActionRegistry,
    ToolDescriptor, TurnDeadlinesConfig, TurnEventKind, VfsReadAction, VfsWriteAction,
};
use foundation_ai::types::{ModelId, ProviderRouter};
use foundation_ai_agentrpc::error::AgentRpcError;
use foundation_ai_agentrpc::v2::AgentRpcV2Service;
use foundation_auth::authorization::{
    AllowAllAuthorizer, AuthPrincipal, Authorizer, PrincipalKind,
};
use foundation_compact::crypto::{
    ActorPublicKey, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    ApprovalDecision, ApprovalStatus, ClientConfig, LocalStoreTransport, MemoryPromiseStore,
    PromiseConfig, PromiseDocument, PromiseTransport,
};
use foundation_core::durable::streams::shared::{DurableStream, MemoryVfs};
use foundation_db::MemoryStorage;
use std::sync::Arc;

struct AcceptAllVerifier;

impl SignatureVerifier for AcceptAllVerifier {
    fn verify(
        &self,
        _public_key: &ActorPublicKey,
        _message: &[u8],
        _signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        Ok(())
    }
}

fn human(subject: &str) -> AuthPrincipal {
    AuthPrincipal::new(PrincipalKind::Human, subject)
}

fn build_service() -> (Ctx, AgentRpcV2Service) {
    let ctx = Ctx::host();
    let store = Arc::new(MemoryPromiseStore::new(
        &ctx,
        Arc::new(AcceptAllVerifier),
        PromiseConfig::default(),
    ));
    let promise_transport: Arc<dyn PromiseTransport> = Arc::new(LocalStoreTransport::new(store));
    let streams: Arc<dyn AgenticStreamStore> =
        Arc::new(DurableStream::new(Arc::new(MemoryVfs::new()), &ctx));
    let router = Arc::new(ProviderRouter::builder().build());
    let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
    let authorizer: Arc<dyn Authorizer> = Arc::new(AllowAllAuthorizer);
    let tools = Arc::new(ToolActionRegistry::new());
    let agentic_ctx = AgenticContext {
        promise_transport,
        client_config: ClientConfig::default(),
        streams,
        router,
        decision_router: None,
        kv,
        authorizer,
        tools,
        vfs_factory: None,
    };
    (ctx, AgentRpcV2Service::new(agentic_ctx))
}

fn sample_spec(session_id: &str, conv_id: &str) -> ConversationSpec {
    let mut read_desc = ToolDescriptor::from_action(&VfsReadAction::new());
    read_desc.scope = Some(String::from("workspace"));
    let mut write_desc = ToolDescriptor::from_action(&VfsWriteAction::new());
    write_desc.scope = Some(String::from("workspace"));
    ConversationSpec {
        conversation_id: Some(conv_id.to_owned()),
        session_id: session_id.to_owned(),
        kind: ConversationKind::Main,
        parent_conversation_id: None,
        model: ModelId::from("mock-model"),
        memory_model: None,
        decision_model: None,
        system_prompt_doc: PromiseDocument::None,
        granted_tools: vec![read_desc, write_desc],
        vfs_scope: Some(String::from("workspace")),
        deadlines: TurnDeadlinesConfig::default(),
        compaction: MemoryCompactionConfig::default(),
        rolling_window_limit: 10,
    }
}

#[test]
fn v2_service_lifecycle_turn_stream_fork_subagent_and_private_lock() {
    futures_lite::future::block_on(async {
        let (ctx, service) = build_service();
        let alice = human("alice");
        let bob = human("bob");

        let session = service
            .create_session(&ctx, alice.clone())
            .await
            .expect("session created");
        let conv = service
            .create_conversation(
                &ctx,
                alice.clone(),
                sample_spec(session.session_id(), "conv-rpc-1"),
            )
            .await
            .expect("conversation created");
        assert_eq!(conv.state().conversation_id, "conv-rpc-1");

        let (turn_id, mut stream) = service
            .start_turn_stream(
                &ctx,
                alice.clone(),
                "conv-rpc-1",
                String::from("hello v2"),
                Some(0),
            )
            .await
            .expect("turn stream opened");
        let mut events = Vec::new();
        while let Some(ev) = stream.next_event().await.expect("next_event") {
            events.push(ev);
        }
        assert!(events.iter().all(|ev| ev.turn_id == turn_id));
        assert!(events
            .iter()
            .any(|ev| matches!(ev.kind, TurnEventKind::Settled(_))));

        // Cross-host resurrection from conversation_id alone.
        let (resurrected_state, ancestry) = service
            .resurrect_conversation(&ctx, alice.clone(), "conv-rpc-1")
            .await
            .expect("resurrect succeeded");
        assert_eq!(resurrected_state.conversation_id, "conv-rpc-1");
        assert!(ancestry.latest_resolved.is_some());
        assert!(!ancestry.latest_diverged);

        // Fork inherits parent latest_resolved baseline on an independent stream.
        let forked = service
            .fork_conversation(&ctx, alice.clone(), "conv-rpc-1")
            .await
            .expect("fork succeeded");
        assert_eq!(forked.state().kind, ConversationKind::ForkedBranch);
        assert_eq!(
            forked.state().parent_conversation_id.as_deref(),
            Some("conv-rpc-1")
        );

        // Sub-agent spawn with narrowed scope succeeds; empty tools -> answer-only.
        let child = service
            .spawn_sub_agent(
                &ctx,
                alice.clone(),
                "conv-rpc-1",
                SubAgentSpawnSpec {
                    child_conversation_id: Some(String::from("conv-rpc-child")),
                    model: ModelId::from("mock-model"),
                    decision_model: None,
                    system_prompt_doc: PromiseDocument::None,
                    granted_tools: Vec::new(),
                    vfs_scope: Some(String::from("workspace.alpha")),
                    detached: true,
                },
            )
            .await
            .expect("sub-agent spawned");
        assert_eq!(child.state().granted_tools.len(), 0);

        // close_outside locks session Private and blocks non-owner bob.
        let locked = service
            .close_outside(
                &ctx,
                session.session_id(),
                &alice,
                String::from("elev-1"),
                None,
            )
            .await
            .expect("close_outside succeeded");
        assert!(matches!(locked, SessionVisibility::Private { ref owner, .. } if owner == "alice"));

        let bob_err = service
            .resurrect_conversation(&ctx, bob.clone(), "conv-rpc-1")
            .await
            .expect_err("bob must be denied while Private");
        assert!(matches!(bob_err, AgentRpcError::Auth(_)));

        // release_outside restores Shared access for bob.
        let released = service
            .release_outside(&ctx, session.session_id(), "elev-1")
            .await
            .expect("release_outside succeeded");
        assert_eq!(released, SessionVisibility::Shared);
        let _ = service
            .resurrect_conversation(&ctx, bob, "conv-rpc-1")
            .await
            .expect("bob can access after release_outside");
    });
}

#[test]
fn v2_service_decide_approval_enforces_human_only_and_abort_turn() {
    futures_lite::future::block_on(async {
        let (ctx, service) = build_service();
        let alice = human("alice");
        let carol = human("carol");
        let agent = AuthPrincipal::new(PrincipalKind::Agent, "agent-1");

        let non_human_err = service
            .decide_approval(
                &ctx,
                agent,
                "appr-rpc-1",
                ApprovalDecision::Approved {
                    granted_scope: String::from("workspace"),
                    granted_expires_at_ms: 1_900_000_000_000,
                    reason: Some(String::from("should fail")),
                },
            )
            .await
            .expect_err("non-human approver must be rejected");
        assert!(matches!(non_human_err, AgentRpcError::Auth(_)));

        let approved = service
            .decide_approval(
                &ctx,
                carol,
                "appr-rpc-1",
                ApprovalDecision::Approved {
                    granted_scope: String::from("workspace"),
                    granted_expires_at_ms: 1_900_000_000_000,
                    reason: Some(String::from("approved")),
                },
            )
            .await
            .expect("human approval succeeded");
        assert_eq!(approved.status, ApprovalStatus::Approved);

        let session = service
            .create_session(&ctx, alice.clone())
            .await
            .expect("session created");
        let _ = service
            .create_conversation(
                &ctx,
                alice.clone(),
                sample_spec(session.session_id(), "conv-rpc-abort"),
            )
            .await
            .expect("conversation created");
        let turn_id = service
            .start_turn(
                &ctx,
                alice.clone(),
                "conv-rpc-abort",
                String::from("run and abort"),
            )
            .await
            .expect("turn started");
        service
            .abort_turn(
                &ctx,
                alice.clone(),
                "conv-rpc-abort",
                turn_id,
                String::from("cancelled by caller"),
            )
            .await
            .expect("abort_turn succeeded");
        let mut stream = service
            .open_turn_stream(&ctx, alice, "conv-rpc-abort", turn_id, 0)
            .await
            .expect("open_turn_stream succeeded");
        let mut saw_settled = false;
        while let Some(ev) = stream.next_event().await.expect("next_event") {
            if matches!(ev.kind, TurnEventKind::Settled(_)) {
                saw_settled = true;
            }
        }
        assert!(saw_settled);
    });
}
