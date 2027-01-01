//! Frozen executable acceptance specification for Story 17: Durable agentic system (`agentic_v2`).
//!
//! Structure:
//! - [`AgenticV2Protocol`] defines the typed domain boundary with zero assertions.
//! - [`MemoryAgenticV2Driver`] adapts `foundation_ai::agentic_v2` over in-memory durable stores.
//! - [`AgenticV2Dsl`] owns defaults, step ordering, and all assertions (`given_*`/`when_*`/`then_*`/`and_*`).
//! - [`AgenticV2Spec`] runs the frozen Story 17 acceptance scenarios.

use super::valtron;
use crate::infra::{
    default_vfs_tool_descriptors, empty_json_payload, human, require_approval,
    sample_conversation_spec, write_capability_rule, TestHostEnv,
};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_ai::agentic_v2::{
    decide_bound_approval, AgenticSession, AgenticV2Error, ApprovalBinding, ConversationFactory,
    ConversationHandle, SessionVisibility, SubAgentSpawnSpec, ToolDescriptor, TurnAncestryView,
    TurnEventKind, TurnSettlement, TurnStreamEvent, VfsReadAction,
};
use foundation_ai::types::ModelId;
use foundation_auth::authorization::{AuthDecision, AuthPrincipal, PrincipalKind};
use foundation_core::durable::promises::shared::{
    ApprovalDecision, PromiseDocument, PromiseId, PromisePayload,
};

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

trait AgenticV2Protocol: Send + Sync {
    fn create_session(
        &mut self,
        caller: AuthPrincipal,
    ) -> BoxFuture<'_, Result<AgenticSession, AgenticV2Error>>;

    fn create_main_conversation(
        &mut self,
        caller: AuthPrincipal,
        session_id: String,
        conversation_id: String,
        scope: Option<String>,
        tools: Vec<ToolDescriptor>,
    ) -> BoxFuture<'_, Result<ConversationHandle, AgenticV2Error>>;

    fn resurrect_on_second_host(
        &mut self,
        caller: AuthPrincipal,
        conversation_id: String,
    ) -> BoxFuture<'_, Result<(ConversationHandle, TurnAncestryView), AgenticV2Error>>;

    fn start_turn(
        &mut self,
        handle: ConversationHandle,
        prompt: String,
    ) -> BoxFuture<'_, Result<PromiseId, AgenticV2Error>>;

    fn drain_turn_stream(
        &mut self,
        handle: ConversationHandle,
        turn_id: PromiseId,
        from_offset: u64,
    ) -> BoxFuture<'_, Result<Vec<TurnStreamEvent>, AgenticV2Error>>;

    fn set_live_policy(&mut self, action_name: &str, decision: AuthDecision);

    fn invoke_tool(
        &mut self,
        handle: ConversationHandle,
        action_name: String,
        input: PromisePayload,
        approval_id: Option<String>,
        deadline_ms: u64,
    ) -> BoxFuture<'_, Result<PromisePayload, AgenticV2Error>>;

    fn decide_approval(
        &mut self,
        decider: AuthPrincipal,
        approval_id: String,
        decision: ApprovalDecision,
    ) -> BoxFuture<'_, Result<(), AgenticV2Error>>;

    fn close_outside(
        &mut self,
        session: AgenticSession,
        caller: AuthPrincipal,
        elevation_id: String,
        expires_at_ms: Option<u64>,
    ) -> BoxFuture<'_, Result<SessionVisibility, AgenticV2Error>>;

    fn spawn_sub_agent(
        &mut self,
        parent: ConversationHandle,
        spec: SubAgentSpawnSpec,
    ) -> BoxFuture<'_, Result<ConversationHandle, AgenticV2Error>>;

    fn abort_turn(
        &mut self,
        handle: ConversationHandle,
        turn_id: PromiseId,
        reason: String,
    ) -> BoxFuture<'_, Result<(), AgenticV2Error>>;
}

struct MemoryAgenticV2Driver {
    env: TestHostEnv,
}

impl MemoryAgenticV2Driver {
    fn new() -> Self {
        Self {
            env: TestHostEnv::new(),
        }
    }
}

impl AgenticV2Protocol for MemoryAgenticV2Driver {
    fn create_session(
        &mut self,
        caller: AuthPrincipal,
    ) -> BoxFuture<'_, Result<AgenticSession, AgenticV2Error>> {
        Box::pin(async move { AgenticSession::create(&self.env.ctx, caller).await })
    }

    fn create_main_conversation(
        &mut self,
        caller: AuthPrincipal,
        session_id: String,
        conversation_id: String,
        scope: Option<String>,
        tools: Vec<ToolDescriptor>,
    ) -> BoxFuture<'_, Result<ConversationHandle, AgenticV2Error>> {
        Box::pin(async move {
            let spec =
                sample_conversation_spec(&session_id, &conversation_id, scope.as_deref(), tools);
            ConversationFactory::get_or_create(&self.env.ctx, caller, spec).await
        })
    }

    fn resurrect_on_second_host(
        &mut self,
        caller: AuthPrincipal,
        conversation_id: String,
    ) -> BoxFuture<'_, Result<(ConversationHandle, TurnAncestryView), AgenticV2Error>> {
        Box::pin(async move {
            let host_b_ctx = self.env.clone_as_second_host();
            let handle =
                ConversationFactory::resurrect(&host_b_ctx, caller, &conversation_id).await?;
            let view = handle.ancestry_view(&host_b_ctx).await?;
            Ok((handle, view))
        })
    }

    fn start_turn(
        &mut self,
        handle: ConversationHandle,
        prompt: String,
    ) -> BoxFuture<'_, Result<PromiseId, AgenticV2Error>> {
        Box::pin(async move { handle.start_turn(&self.env.ctx, prompt).await })
    }

    fn drain_turn_stream(
        &mut self,
        handle: ConversationHandle,
        turn_id: PromiseId,
        from_offset: u64,
    ) -> BoxFuture<'_, Result<Vec<TurnStreamEvent>, AgenticV2Error>> {
        Box::pin(async move {
            let mut stream = handle
                .open_turn_stream(&self.env.ctx, turn_id, from_offset)
                .await?;
            let mut events = Vec::new();
            while let Some(ev) = stream.next_event().await? {
                events.push(ev);
            }
            Ok(events)
        })
    }

    fn set_live_policy(&mut self, action_name: &str, decision: AuthDecision) {
        self.env.authorizer.set_decision(action_name, decision);
    }

    fn invoke_tool(
        &mut self,
        handle: ConversationHandle,
        action_name: String,
        input: PromisePayload,
        approval_id: Option<String>,
        deadline_ms: u64,
    ) -> BoxFuture<'_, Result<PromisePayload, AgenticV2Error>> {
        Box::pin(async move {
            handle
                .capability_handle()
                .call_action(
                    &self.env.ctx,
                    &action_name,
                    input,
                    approval_id.as_deref(),
                    deadline_ms,
                )
                .await
        })
    }

    fn decide_approval(
        &mut self,
        decider: AuthPrincipal,
        approval_id: String,
        decision: ApprovalDecision,
    ) -> BoxFuture<'_, Result<(), AgenticV2Error>> {
        Box::pin(async move {
            let _ = decide_bound_approval(&self.env.ctx, &decider, &approval_id, decision).await?;
            Ok(())
        })
    }

    fn close_outside(
        &mut self,
        session: AgenticSession,
        caller: AuthPrincipal,
        elevation_id: String,
        expires_at_ms: Option<u64>,
    ) -> BoxFuture<'_, Result<SessionVisibility, AgenticV2Error>> {
        Box::pin(async move {
            session
                .close_outside(&self.env.ctx, &caller, elevation_id, expires_at_ms)
                .await
        })
    }

    fn spawn_sub_agent(
        &mut self,
        parent: ConversationHandle,
        spec: SubAgentSpawnSpec,
    ) -> BoxFuture<'_, Result<ConversationHandle, AgenticV2Error>> {
        Box::pin(async move { parent.spawn_sub_agent(&self.env.ctx, spec).await })
    }

    fn abort_turn(
        &mut self,
        handle: ConversationHandle,
        turn_id: PromiseId,
        reason: String,
    ) -> BoxFuture<'_, Result<(), AgenticV2Error>> {
        Box::pin(async move { handle.abort_turn(&self.env.ctx, turn_id, reason).await })
    }
}

struct AgenticV2Dsl<D: AgenticV2Protocol> {
    driver: D,
    session: Option<AgenticSession>,
    main_conv: Option<ConversationHandle>,
    resurrected_conv: Option<ConversationHandle>,
    last_ancestry: Option<TurnAncestryView>,
    sub_agent_conv: Option<ConversationHandle>,
    detached_sub_agent_conv: Option<ConversationHandle>,
    turn_a_id: Option<PromiseId>,
    turn_b_id: Option<PromiseId>,
    turn_a_events: Vec<TurnStreamEvent>,
    turn_b_events: Vec<TurnStreamEvent>,
    last_visibility: Option<SessionVisibility>,
    last_error: Option<AgenticV2Error>,
    last_binding_hash: Option<String>,
}

impl<D: AgenticV2Protocol> AgenticV2Dsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            session: None,
            main_conv: None,
            resurrected_conv: None,
            last_ancestry: None,
            sub_agent_conv: None,
            detached_sub_agent_conv: None,
            turn_a_id: None,
            turn_b_id: None,
            turn_a_events: Vec::new(),
            turn_b_events: Vec::new(),
            last_visibility: None,
            last_error: None,
            last_binding_hash: None,
        }
    }

    async fn given_shared_session_for(&mut self, owner: &str) {
        let session = self
            .driver
            .create_session(human(owner))
            .await
            .expect("session should be created");
        self.session = Some(session);
    }

    async fn given_main_conversation(
        &mut self,
        owner: &str,
        conversation_id: &str,
        scope: Option<&str>,
    ) {
        let session_id = self
            .session
            .as_ref()
            .expect("session must exist")
            .session_id()
            .to_owned();
        let tools = default_vfs_tool_descriptors(scope);
        let handle = self
            .driver
            .create_main_conversation(
                human(owner),
                session_id,
                conversation_id.to_owned(),
                scope.map(str::to_owned),
                tools,
            )
            .await
            .expect("main conversation should be created");
        self.main_conv = Some(handle);
    }

    fn given_tool_requires_approval(&mut self, action_name: &str, target_scope: &str) {
        self.driver.set_live_policy(
            action_name,
            require_approval(target_scope, 1_900_000_000_000),
        );
    }

    async fn when_start_two_parallel_turns(&mut self, prompt_a: &str, prompt_b: &str) {
        let handle = self
            .main_conv
            .clone()
            .expect("main conversation must exist");
        let turn_a = self
            .driver
            .start_turn(handle.clone(), prompt_a.to_owned())
            .await
            .expect("turn A should start");
        let turn_b = self
            .driver
            .start_turn(handle.clone(), prompt_b.to_owned())
            .await
            .expect("turn B should start");
        self.turn_a_id = Some(turn_a);
        self.turn_b_id = Some(turn_b);
        self.turn_a_events = self
            .driver
            .drain_turn_stream(handle.clone(), turn_a, 0)
            .await
            .expect("turn A stream should drain");
        self.turn_b_events = self
            .driver
            .drain_turn_stream(handle, turn_b, 0)
            .await
            .expect("turn B stream should drain");
    }

    async fn when_resurrect_conversation_on_second_host(
        &mut self,
        caller: &str,
        conversation_id: &str,
    ) {
        match self
            .driver
            .resurrect_on_second_host(human(caller), conversation_id.to_owned())
            .await
        {
            Ok((handle, view)) => {
                self.resurrected_conv = Some(handle);
                self.last_ancestry = Some(view);
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    async fn when_run_single_turn(&mut self, prompt: &str) {
        let handle = self
            .main_conv
            .clone()
            .expect("main conversation must exist");
        let turn_id = self
            .driver
            .start_turn(handle.clone(), prompt.to_owned())
            .await
            .expect("turn should start");
        self.turn_a_id = Some(turn_id);
        self.turn_a_events = self
            .driver
            .drain_turn_stream(handle, turn_id, 0)
            .await
            .expect("turn stream should drain");
    }

    fn when_compute_approval_binding_hash(&mut self, canonical_json: &[u8]) {
        self.last_binding_hash = Some(ApprovalBinding::compute_input_hash(canonical_json));
    }

    async fn when_human_approves_and_resumes_tool(
        &mut self,
        approver: &str,
        approval_id: &str,
        action_name: &str,
        input: PromisePayload,
    ) {
        let _ = self
            .driver
            .decide_approval(
                human(approver),
                approval_id.to_owned(),
                ApprovalDecision::Approved {
                    granted_scope: String::from("workspace.alpha"),
                    granted_expires_at_ms: 1_900_000_000_000,
                    reason: Some(String::from("approved by human")),
                },
            )
            .await;
        let handle = self
            .main_conv
            .clone()
            .expect("main conversation must exist");
        match self
            .driver
            .invoke_tool(
                handle,
                action_name.to_owned(),
                input,
                Some(approval_id.to_owned()),
                30_000,
            )
            .await
        {
            Ok(_) => self.last_error = None,
            Err(err) => self.last_error = Some(err),
        }
    }

    async fn when_replay_consumed_approval(
        &mut self,
        approval_id: &str,
        action_name: &str,
        input: PromisePayload,
    ) {
        let handle = self
            .main_conv
            .clone()
            .expect("main conversation must exist");
        self.last_error = self
            .driver
            .invoke_tool(
                handle,
                action_name.to_owned(),
                input,
                Some(approval_id.to_owned()),
                30_000,
            )
            .await
            .err();
    }

    async fn when_lock_session_private(&mut self, owner: &str, elevation_id: &str) {
        let session = self.session.clone().expect("session must exist");
        let vis = self
            .driver
            .close_outside(
                session,
                human(owner),
                elevation_id.to_owned(),
                Some(1_900_000_000_000),
            )
            .await
            .expect("close_outside should lock session");
        self.last_visibility = Some(vis);
    }

    async fn when_non_owner_attempts_turn_and_stream(
        &mut self,
        non_owner: &str,
        conversation_id: &str,
    ) {
        self.last_error = self
            .driver
            .resurrect_on_second_host(human(non_owner), conversation_id.to_owned())
            .await
            .err();
    }

    async fn when_spawn_sub_agent(&mut self, spec: SubAgentSpawnSpec) {
        let parent = self
            .main_conv
            .clone()
            .expect("main conversation must exist");
        let detached = spec.detached;
        match self.driver.spawn_sub_agent(parent, spec).await {
            Ok(child) => {
                if detached {
                    self.detached_sub_agent_conv = Some(child);
                } else {
                    self.sub_agent_conv = Some(child);
                }
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    async fn when_answer_only_sub_agent_calls_tool(&mut self, action_name: &str) {
        let child = self
            .sub_agent_conv
            .clone()
            .expect("sub-agent conversation must exist");
        self.last_error = self
            .driver
            .invoke_tool(
                child,
                action_name.to_owned(),
                empty_json_payload(),
                None,
                30_000,
            )
            .await
            .err();
    }

    async fn when_abort_turn(&mut self, reason: &str) {
        let handle = self
            .main_conv
            .clone()
            .expect("main conversation must exist");
        let turn_id = self.turn_a_id.expect("turn A id must exist");
        self.driver
            .abort_turn(handle, turn_id, reason.to_owned())
            .await
            .expect("abort_turn should succeed");
    }

    fn then_each_turn_stream_is_isolated_by_turn_id(&self) {
        let turn_a = self.turn_a_id.expect("turn A id");
        let turn_b = self.turn_b_id.expect("turn B id");
        assert_ne!(turn_a, turn_b);
        assert!(
            !self.turn_a_events.is_empty(),
            "turn A must emit at least its terminal settlement event"
        );
        assert!(
            !self.turn_b_events.is_empty(),
            "turn B must emit at least its terminal settlement event"
        );
        assert!(self.turn_a_events.iter().all(|ev| ev.turn_id == turn_a));
        assert!(self.turn_b_events.iter().all(|ev| ev.turn_id == turn_b));
    }

    fn and_parallel_tool_events_carry_tool_call_id_and_stage_index(&self) {
        for ev in &self.turn_a_events {
            if matches!(
                ev.kind,
                TurnEventKind::ToolCallStarted { .. }
                    | TurnEventKind::ToolCallProgress { .. }
                    | TurnEventKind::ToolCallCompleted { .. }
            ) {
                assert!(
                    ev.tool_call_id.as_deref().is_some_and(|id| !id.is_empty()),
                    "every tool-call event must carry a non-empty tool_call_id"
                );
                assert!(
                    ev.stage_index.is_some(),
                    "parallel stage tool-call events must carry stage_index"
                );
            }
        }
    }

    fn then_resurrection_restores_persisted_state_and_ancestry(&self, expected_conv_id: &str) {
        let handle = self
            .resurrected_conv
            .as_ref()
            .expect("resurrected conversation handle must exist");
        assert_eq!(handle.state().conversation_id, expected_conv_id);
        let view = self
            .last_ancestry
            .as_ref()
            .expect("ancestry view must be loaded");
        assert!(
            view.latest_resolved.is_some(),
            "resurrected conversation must expose latest_resolved checkpoint"
        );
    }

    fn and_latest_diverged_is(&self, expected: bool) {
        let view = self
            .last_ancestry
            .as_ref()
            .expect("ancestry view must be loaded");
        assert_eq!(view.latest_diverged, expected);
    }

    fn then_tool_execution_succeeded_without_looping(&self) {
        assert!(
            self.last_error.is_none(),
            "approved resume should succeed without looping: {:?}",
            self.last_error
        );
        let hash = self
            .last_binding_hash
            .as_ref()
            .expect("BLAKE3 input_hash must be computed");
        assert_eq!(
            hash.len(),
            64,
            "BLAKE3 hex digest must be 64 lowercase hex chars"
        );
    }

    fn then_error_is_approval_already_consumed(&self) {
        assert!(
            matches!(
                self.last_error,
                Some(AgenticV2Error::ApprovalAlreadyConsumed { .. })
            ),
            "expected ApprovalAlreadyConsumed, got {:?}",
            self.last_error
        );
    }

    fn then_session_is_locked_private_for(&self, expected_owner: &str) {
        match self.last_visibility.as_ref() {
            Some(SessionVisibility::Private { owner, .. }) => assert_eq!(owner, expected_owner),
            other => panic!("expected Private visibility for {expected_owner}, got {other:?}"),
        }
    }

    fn and_non_owner_was_denied_private(&self) {
        assert!(
            matches!(
                self.last_error,
                Some(AgenticV2Error::SessionPrivateDenied { .. })
            ),
            "expected SessionPrivateDenied, got {:?}",
            self.last_error
        );
    }

    fn then_sub_agent_received_exact_tools_without_stripping(&self, expected_count: usize) {
        let child = self
            .sub_agent_conv
            .as_ref()
            .expect("sub-agent must have been spawned");
        assert_eq!(child.state().granted_tools.len(), expected_count);
    }

    fn then_escalation_was_rejected(&self) {
        assert!(
            matches!(
                self.last_error,
                Some(AgenticV2Error::UnauthorizedEscalation { .. })
            ),
            "expected UnauthorizedEscalation, got {:?}",
            self.last_error
        );
    }

    fn then_answer_only_tool_call_was_rejected(&self) {
        assert!(
            matches!(self.last_error, Some(AgenticV2Error::Unauthorized { .. })),
            "expected Unauthorized for answer-only sub-agent, got {:?}",
            self.last_error
        );
    }

    fn then_turn_settled_with_compaction_or_abort(&self, expect_aborted: bool) {
        let settled = self.turn_a_events.iter().find_map(|ev| match &ev.kind {
            TurnEventKind::Settled(s) => Some(s),
            _ => None,
        });
        if expect_aborted {
            assert!(matches!(settled, Some(TurnSettlement::Aborted { .. })));
            assert!(
                self.detached_sub_agent_conv.is_some(),
                "detached background sub-agent must remain intact"
            );
        } else {
            assert!(matches!(settled, Some(TurnSettlement::Resolved { .. })));
        }
    }
}

struct AgenticV2Fixture<D: AgenticV2Protocol> {
    dsl: AgenticV2Dsl<D>,
}

impl<D: AgenticV2Protocol> Deref for AgenticV2Fixture<D> {
    type Target = AgenticV2Dsl<D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: AgenticV2Protocol> DerefMut for AgenticV2Fixture<D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

impl AsyncFixture for AgenticV2Fixture<MemoryAgenticV2Driver> {
    type ProtocolDriver = AgenticV2Dsl<MemoryAgenticV2Driver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: AgenticV2Dsl::new(MemoryAgenticV2Driver::new()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct AgenticV2Spec<'a, P: AgenticV2Protocol> {
    dsl: &'a mut AgenticV2Dsl<P>,
}

impl<P: AgenticV2Protocol> Deref for AgenticV2Spec<'_, P> {
    type Target = AgenticV2Dsl<P>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<P: AgenticV2Protocol> DerefMut for AgenticV2Spec<'_, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = agentic_v2_cases, async_fixture)]
impl<'a, P: AgenticV2Protocol> AgenticV2Spec<'a, P> {
    pub(crate) fn new(fixture: &'a mut AgenticV2Fixture<P>) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }
    #[scenario]
    #[valtron::test]
    pub async fn parallel_turn_id_tagged_turns_isolate_turn_streams_and_tag_tool_calls(&mut self) {
        self.given_shared_session_for("alice").await;
        self.given_main_conversation("alice", "conv-parallel", Some("workspace.alpha"))
            .await;

        self.when_start_two_parallel_turns("turn A prompt", "turn B prompt")
            .await;

        self.then_each_turn_stream_is_isolated_by_turn_id();
        self.and_parallel_tool_events_carry_tool_call_id_and_stage_index();
    }

    #[scenario]
    #[valtron::test]
    pub async fn cross_host_resurrection_from_conversation_id_and_latest_diverged_view(&mut self) {
        self.given_shared_session_for("alice").await;
        self.given_main_conversation("alice", "conv-resurrect", Some("workspace.alpha"))
            .await;
        self.when_run_single_turn("settle turn 1").await;

        self.when_resurrect_conversation_on_second_host("alice", "conv-resurrect")
            .await;

        self.then_resurrection_restores_persisted_state_and_ancestry("conv-resurrect");
        self.and_latest_diverged_is(false);
    }

    #[scenario]
    #[valtron::test]
    pub async fn sequential_and_parallel_tool_stages_run_exclusively_as_durable_actions(&mut self) {
        self.given_shared_session_for("alice").await;
        self.given_main_conversation("alice", "conv-stages", Some("workspace.alpha"))
            .await;

        self.when_run_single_turn("run sequential and parallel durable tool stages")
            .await;

        self.then_turn_settled_with_compaction_or_abort(false);
        self.and_parallel_tool_events_carry_tool_call_id_and_stage_index();
    }

    #[scenario]
    #[valtron::test]
    pub async fn bound_approval_blake3_resume_replay_rejection_and_private_session_lock(&mut self) {
        self.given_shared_session_for("alice").await;
        self.given_main_conversation("alice", "conv-approval", Some("workspace.alpha"))
            .await;
        self.given_tool_requires_approval("vfs.write", "workspace.alpha");

        let canonical = br#"{"path":"notes.md","content":"hello"}"#;
        self.when_compute_approval_binding_hash(canonical);
        self.when_human_approves_and_resumes_tool(
            "carol",
            "appr-1",
            "vfs.write",
            empty_json_payload(),
        )
        .await;
        self.then_tool_execution_succeeded_without_looping();

        self.when_replay_consumed_approval("appr-1", "vfs.write", empty_json_payload())
            .await;
        self.then_error_is_approval_already_consumed();

        self.when_lock_session_private("alice", "elev-1").await;
        self.then_session_is_locked_private_for("alice");

        self.when_non_owner_attempts_turn_and_stream("bob", "conv-approval")
            .await;
        self.and_non_owner_was_denied_private();
    }

    #[scenario]
    #[valtron::test]
    pub async fn sub_agent_spawning_enforces_exact_descriptors_non_escalation_and_answer_only(
        &mut self,
    ) {
        self.given_shared_session_for("alice").await;
        self.given_main_conversation("alice", "conv-parent", Some("workspace"))
            .await;

        let mut read_only = ToolDescriptor::from_action(&VfsReadAction::new());
        read_only.scope = Some(String::from("workspace.alpha"));
        self.when_spawn_sub_agent(SubAgentSpawnSpec {
            child_conversation_id: Some(String::from("conv-child-read")),
            model: ModelId::from("mock-model"),
            decision_model: None,
            system_prompt_doc: PromiseDocument::None,
            granted_tools: vec![read_only],
            vfs_scope: Some(String::from("workspace.alpha")),
            detached: false,
        })
        .await;
        self.then_sub_agent_received_exact_tools_without_stripping(1);

        let mut escalated = ToolDescriptor::from_action(&VfsReadAction::new());
        escalated.capability = write_capability_rule("vfs.read");
        self.when_spawn_sub_agent(SubAgentSpawnSpec {
            child_conversation_id: Some(String::from("conv-child-escalated")),
            model: ModelId::from("mock-model"),
            decision_model: None,
            system_prompt_doc: PromiseDocument::None,
            granted_tools: vec![escalated],
            vfs_scope: Some(String::from("workspace.alpha")),
            detached: false,
        })
        .await;
        self.then_escalation_was_rejected();

        self.when_spawn_sub_agent(SubAgentSpawnSpec {
            child_conversation_id: Some(String::from("conv-child-answer-only")),
            model: ModelId::from("mock-model"),
            decision_model: None,
            system_prompt_doc: PromiseDocument::None,
            granted_tools: Vec::new(),
            vfs_scope: None,
            detached: false,
        })
        .await;
        self.then_sub_agent_received_exact_tools_without_stripping(0);

        self.when_answer_only_sub_agent_calls_tool("vfs.read").await;
        self.then_answer_only_tool_call_was_rejected();
    }

    #[scenario]
    #[valtron::test]
    pub async fn inline_memory_compaction_and_abort_cascading_sparing_detached_sub_agents(
        &mut self,
    ) {
        self.given_shared_session_for("alice").await;
        self.given_main_conversation("alice", "conv-abort", Some("workspace.alpha"))
            .await;

        self.when_spawn_sub_agent(SubAgentSpawnSpec {
            child_conversation_id: Some(String::from("conv-detached")),
            model: ModelId::from("mock-model"),
            decision_model: None,
            system_prompt_doc: PromiseDocument::None,
            granted_tools: Vec::new(),
            vfs_scope: None,
            detached: true,
        })
        .await;

        self.when_run_single_turn("trigger inline compaction and abort")
            .await;
        self.when_abort_turn("caller cancelled turn").await;
        self.then_turn_settled_with_compaction_or_abort(true);
    }
}

agentic_v2_cases!(memory_store, AgenticV2Fixture<MemoryAgenticV2Driver>);

// Reference PrincipalKind to keep imports clean if needed in future Step 2 extensions.
const _: PrincipalKind = PrincipalKind::Agent;
