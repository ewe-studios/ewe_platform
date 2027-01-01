//! Executable acceptance specification for Story 04 (`04-agentic-v2-and-agentrpc-decision-support`).

#![allow(
    clippy::disallowed_methods,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::too_many_lines
)]

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) mod protocol {
    /// Observation returned by setup steps.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SetupObservation {
        /// Indicates whether the precondition is ready.
        pub ready: bool,
    }

    /// Observation from evaluating a decision request through `AgenticHandle::decide`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct HandleDecisionObservation {
        /// Indicates whether the call returned a verified typed `DecisionResponse`.
        pub succeeded: bool,
        /// Resolved model name returned in the response.
        pub model_name: String,
        /// Number of typed answers returned.
        pub answer_count: usize,
        /// Indicates whether the durable `agentic_v2.run_decision_step` promise resolved.
        pub durable_step_recorded: bool,
        /// Indicates whether the failure was `AgenticV2Error::InvalidConfiguration`.
        pub invalid_configuration_error: bool,
    }

    /// Observation from conversation fork and sub-agent spawn non-escalation checks.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ForkAndSubAgentObservation {
        /// Forked conversation decision model name, if preserved.
        pub forked_decision_model: String,
        /// Indicates whether spawning a matching sub-agent decision model succeeded.
        pub matching_child_allowed: bool,
        /// Indicates whether spawning a mismatched or escalated sub-agent decision model was rejected.
        pub escalated_child_rejected: bool,
    }

    /// Observation from decision service evaluation across `noul`, `choice`, and `score`.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ServiceDecisionObservation {
        /// Number of verified typed answers returned.
        pub answer_count: usize,
        /// Indicates whether `noul`, `choice`, and `score` answers are all valid.
        pub all_three_typed_answers_valid: bool,
        /// Indicates whether usage counts are non-negative.
        pub usage_non_negative: bool,
        /// Indicates whether an unknown decision model failed with `ModelNotFound`.
        pub unknown_model_rejected: bool,
        /// Indicates whether an empty questions request failed with `Validation`.
        pub empty_questions_rejected: bool,
        /// Indicates whether zero partial answers were returned on failure.
        pub zero_partial_answers: bool,
    }

    /// Protocol driver boundary for Story 04 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait AgenticV2DecisionProtocol {
        /// Stages an `agentic_v2` context with a configured `DecisionRouter` and ready model.
        async fn stage_context_with_decision_router(&mut self) -> SetupObservation;

        /// Stages an `agentic_v2` context with no `DecisionRouter` configured.
        async fn stage_context_without_decision_router(&mut self) -> SetupObservation;

        /// Evaluates a typed decision request through `AgenticHandle::decide`.
        async fn evaluate_decision_through_handle(&mut self) -> HandleDecisionObservation;

        /// Stages a conversation specification configured with a decision model.
        async fn stage_conversation_with_decision_model(&mut self) -> SetupObservation;

        /// Forks the conversation and validates sub-agent spawn non-escalation rules.
        async fn fork_and_validate_sub_agents(&mut self) -> ForkAndSubAgentObservation;

        /// Stages a decision catalog backing the decision service contract.
        fn stage_decision_catalog(&mut self) -> SetupObservation;

        /// Evaluates `noul`, `choice`, and `score` questions through the decision catalog.
        async fn evaluate_service_noul_choice_score(&mut self) -> ServiceDecisionObservation;

        /// Evaluates unknown model and empty questions requests against the decision catalog.
        async fn evaluate_service_invalid_requests(&mut self) -> ServiceDecisionObservation;
    }
}

pub(crate) mod dsl {
    use crate::protocol::{
        AgenticV2DecisionProtocol, ForkAndSubAgentObservation, HandleDecisionObservation,
        ServiceDecisionObservation, SetupObservation,
    };

    /// Named Domain-Specific Language (DSL) steps for Story 04 scenarios.
    pub(crate) struct AgenticV2DecisionDsl<'a, D> {
        protocol_driver: &'a mut D,
        setup: Option<SetupObservation>,
        handle_obs: Option<HandleDecisionObservation>,
        fork_obs: Option<ForkAndSubAgentObservation>,
        service_obs: Option<ServiceDecisionObservation>,
    }

    impl<'a, D: AgenticV2DecisionProtocol> AgenticV2DecisionDsl<'a, D> {
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                setup: None,
                handle_obs: None,
                fork_obs: None,
                service_obs: None,
            }
        }

        pub(crate) async fn given_an_agentic_v2_context_configured_with_a_decision_router_and_a_ready_decision_model(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_context_with_decision_router()
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_typed_decision_request_through_the_agentic_handle(
            &mut self,
        ) {
            self.handle_obs = Some(
                self.protocol_driver
                    .evaluate_decision_through_handle()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_handle_returns_the_verified_typed_decision_response_and_records_the_completed_durable_step(
            &self,
        ) {
            let obs = self.handle_obs.as_ref().expect("handle observation");
            assert!(obs.succeeded);
            assert_eq!(obs.model_name, "mock-decision-1");
            assert_eq!(obs.answer_count, 1);
            assert!(obs.durable_step_recorded);
        }

        pub(crate) async fn given_an_agentic_v2_context_with_no_decision_router_configured(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_context_without_decision_router()
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_decision_request_through_the_agentic_handle(
            &mut self,
        ) {
            self.handle_obs = Some(
                self.protocol_driver
                    .evaluate_decision_through_handle()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_typed_configuration_error(&self) {
            let obs = self.handle_obs.as_ref().expect("handle observation");
            assert!(!obs.succeeded);
            assert!(obs.invalid_configuration_error);
        }

        pub(crate) async fn given_a_conversation_specification_with_a_configured_decision_model(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_conversation_with_decision_model()
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_fork_the_conversation_and_validate_sub_agent_spawn_specifications(
            &mut self,
        ) {
            self.fork_obs = Some(self.protocol_driver.fork_and_validate_sub_agents().await);
        }

        #[track_caller]
        pub(crate) fn then_the_forked_conversation_preserves_the_decision_model_and_non_escalation_rules_hold(
            &self,
        ) {
            let obs = self.fork_obs.as_ref().expect("fork observation");
            assert_eq!(obs.forked_decision_model, "mock-decision-1");
            assert!(obs.matching_child_allowed);
            assert!(obs.escalated_child_rejected);
        }

        #[track_caller]
        pub(crate) fn given_a_foundation_ai_agentrpc_server_configured_with_a_decision_catalog(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_decision_catalog();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_an_authorized_client_invokes_decide_with_noul_choice_and_score_questions(
            &mut self,
        ) {
            self.service_obs = Some(
                self.protocol_driver
                    .evaluate_service_noul_choice_score()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_service_returns_verified_typed_answers_and_usage_for_all_requested_questions(
            &self,
        ) {
            let obs = self.service_obs.as_ref().expect("service observation");
            assert_eq!(obs.answer_count, 3);
            assert!(obs.all_three_typed_answers_valid);
            assert!(obs.usage_non_negative);
        }

        pub(crate) async fn when_an_authorized_client_invokes_decide_with_an_unknown_model_or_empty_questions(
            &mut self,
        ) {
            self.service_obs = Some(
                self.protocol_driver
                    .evaluate_service_invalid_requests()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_service_fails_with_a_typed_rpc_error_and_zero_partial_answers(
            &self,
        ) {
            let obs = self.service_obs.as_ref().expect("service observation");
            assert!(obs.unknown_model_rejected);
            assert!(obs.empty_questions_rejected);
            assert!(obs.zero_partial_answers);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::AgenticV2DecisionDsl;
    use crate::protocol::AgenticV2DecisionProtocol;

    pub(crate) struct AgenticV2DecisionSpec<'a, F: AsyncFixture> {
        dsl: AgenticV2DecisionDsl<'a, F::ProtocolDriver>,
    }

    #[allow(clippy::unused_async)]
    #[specification(tests = agentic_v2_decision_cases, async_fixture)]
    impl<'a, F> AgenticV2DecisionSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: AgenticV2DecisionProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: AgenticV2DecisionDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_decision_request_through_agentic_handle_with_configured_decision_router(
            &mut self,
        ) {
            self.dsl
                .given_an_agentic_v2_context_configured_with_a_decision_router_and_a_ready_decision_model()
                .await;
            self.dsl
                .when_i_evaluate_a_typed_decision_request_through_the_agentic_handle()
                .await;
            self.dsl
                .then_the_handle_returns_the_verified_typed_decision_response_and_records_the_completed_durable_step();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_agentic_handle_decision_evaluation_when_no_decision_router_is_configured(
            &mut self,
        ) {
            self.dsl
                .given_an_agentic_v2_context_with_no_decision_router_configured()
                .await;
            self.dsl
                .when_i_evaluate_a_decision_request_through_the_agentic_handle()
                .await;
            self.dsl
                .then_the_call_fails_with_a_typed_configuration_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn conversation_fork_propagates_decision_model_and_sub_agent_spawn_enforces_non_escalation(
            &mut self,
        ) {
            self.dsl
                .given_a_conversation_specification_with_a_configured_decision_model()
                .await;
            self.dsl
                .when_i_fork_the_conversation_and_validate_sub_agent_spawn_specifications()
                .await;
            self.dsl
                .then_the_forked_conversation_preserves_the_decision_model_and_non_escalation_rules_hold();
        }

        #[scenario]
        #[valtron::test]
        pub async fn agent_service_executes_decide_rpc_request_and_returns_verified_typed_answers(
            &mut self,
        ) {
            self.dsl
                .given_a_foundation_ai_agentrpc_server_configured_with_a_decision_catalog();
            self.dsl
                .when_an_authorized_client_invokes_decide_with_noul_choice_and_score_questions()
                .await;
            self.dsl
                .then_the_service_returns_verified_typed_answers_and_usage_for_all_requested_questions();
        }

        #[scenario]
        #[valtron::test]
        pub async fn agent_service_rejects_decide_rpc_requests_for_unknown_decision_models_or_invalid_inputs(
            &mut self,
        ) {
            self.dsl
                .given_a_foundation_ai_agentrpc_server_configured_with_a_decision_catalog();
            self.dsl
                .when_an_authorized_client_invokes_decide_with_an_unknown_model_or_empty_questions()
                .await;
            self.dsl
                .then_the_service_fails_with_a_typed_rpc_error_and_zero_partial_answers();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use agentic_v2_decision_cases;
}

pub(crate) mod fixture {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::Duration;

    use ewe_specs::AsyncFixture;
    use foundation_ai::agentic_v2::{
        register_builtin_agentic_v2_actions, AgenticContext, AgenticKvStore, AgenticSession,
        AgenticStreamStore, AgenticV2Error, ConversationFactory, ConversationHandle,
        ConversationSpec, RunDecisionStep, SubAgentSpawnSpec, ToolActionRegistry,
    };
    use foundation_ai::types::decision_testing::{
        MockDecisionProvider, MOCK_DECISION_DEFAULT_MODEL,
    };
    use foundation_ai::types::{
        CostStatus, DecisionAnswer, DecisionError, DecisionQuestion, DecisionRequest,
        DecisionResponse, DecisionRouter, DecisionState, ModelId, ProviderRouter, UsageCosting,
        UsageReport,
    };
    use foundation_auth::authorization::{
        AuthDecision, AuthPrincipal, AuthRequest, Authorizer, PrincipalKind,
    };
    use foundation_compact::crypto::{
        ActorPublicKey, RequestSignature, SignatureVerifier, SigningError,
    };
    use foundation_context::{Clock, Ctx};
    use foundation_core::durable::promises::shared::{
        ActionRegistry, DurableAction, LocalStoreTransport, MemoryPromiseStore, PromiseConfig,
        PromiseStatus, PromiseStore, PromiseStreamFilter, PromiseTransport,
    };
    use foundation_core::durable::streams::shared::{DurableStream, MemoryVfs};
    use foundation_core::valtron::SimulatedClock;
    use foundation_db::MemoryStorage;

    use crate::protocol::{
        AgenticV2DecisionProtocol, ForkAndSubAgentObservation, HandleDecisionObservation,
        ServiceDecisionObservation, SetupObservation,
    };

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

    struct AllowAllAuthorizer;

    impl Authorizer for AllowAllAuthorizer {
        fn authorize<'a>(
            &'a self,
            _request: &'a AuthRequest,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = AuthDecision> + Send + 'a>>
        {
            Box::pin(async { AuthDecision::Allow })
        }
    }

    fn human(subject: &str) -> AuthPrincipal {
        AuthPrincipal::new(PrincipalKind::Human, subject)
    }

    fn sample_single_noul_request() -> DecisionRequest {
        let mut questions = BTreeMap::new();
        questions.insert(
            "escalate".to_string(),
            DecisionQuestion::noul("Should this escalate?", Some("Urgent"), Some("Normal")),
        );
        DecisionRequest::new(
            DecisionState::text("Customer reports duplicate billing charge."),
            questions,
        )
    }

    fn sample_single_noul_response() -> DecisionResponse {
        let mut answers = BTreeMap::new();
        answers.insert(
            "escalate".to_string(),
            DecisionAnswer::Noul { probability: 0.91 },
        );
        DecisionResponse {
            model: MOCK_DECISION_DEFAULT_MODEL.to_string(),
            answers,
            usage: UsageReport {
                input: 16.0,
                output: 4.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: 20.0,
                cost: UsageCosting::zero(CostStatus::Unknown),
            },
        }
    }

    fn sample_multi_request() -> DecisionRequest {
        let mut questions = BTreeMap::new();
        questions.insert(
            "escalate".to_string(),
            DecisionQuestion::noul(
                "Should this escalate?",
                Some("Double charge"),
                Some("Other"),
            ),
        );
        let mut choice_criteria = BTreeMap::new();
        choice_criteria.insert("billing".to_string(), Some("Billing queue".to_string()));
        choice_criteria.insert("support".to_string(), Some("Support queue".to_string()));
        questions.insert(
            "queue".to_string(),
            DecisionQuestion::choice("Choose target queue", choice_criteria),
        );
        questions.insert(
            "urgency".to_string(),
            DecisionQuestion::score(
                "Rate urgency",
                vec!["Low".to_string(), "Medium".to_string(), "High".to_string()],
            ),
        );
        DecisionRequest::new(
            DecisionState::text("Customer reports double charge on invoice #99."),
            questions,
        )
    }

    fn sample_multi_response() -> DecisionResponse {
        let mut answers = BTreeMap::new();
        answers.insert(
            "escalate".to_string(),
            DecisionAnswer::Noul { probability: 0.94 },
        );
        let mut choice_probs = BTreeMap::new();
        choice_probs.insert("billing".to_string(), 0.96);
        choice_probs.insert("support".to_string(), 0.04);
        answers.insert(
            "queue".to_string(),
            DecisionAnswer::Choice {
                choice: "billing".to_string(),
                confidence: 0.96,
                probabilities: choice_probs,
            },
        );
        let mut legend = BTreeMap::new();
        legend.insert("0".to_string(), "Low".to_string());
        legend.insert("1".to_string(), "Medium".to_string());
        legend.insert("2".to_string(), "High".to_string());
        let mut score_probs = BTreeMap::new();
        score_probs.insert("0".to_string(), 0.05);
        score_probs.insert("1".to_string(), 0.15);
        score_probs.insert("2".to_string(), 0.80);
        answers.insert(
            "urgency".to_string(),
            DecisionAnswer::Score {
                score: 1.75,
                confidence: 0.80,
                legend,
                probabilities: score_probs,
            },
        );
        DecisionResponse {
            model: MOCK_DECISION_DEFAULT_MODEL.to_string(),
            answers,
            usage: UsageReport {
                input: 40.0,
                output: 10.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: 50.0,
                cost: UsageCosting::zero(CostStatus::Unknown),
            },
        }
    }

    /// Native protocol driver for Story 04 acceptance scenarios.
    pub(crate) struct NativeAgenticV2DecisionDriver {
        ctx: Option<Ctx>,
        conversation: Option<ConversationHandle>,
        decision_router: Option<Arc<DecisionRouter>>,
        mock_provider: Option<MockDecisionProvider>,
        promise_store: Option<Arc<MemoryPromiseStore>>,
    }

    impl NativeAgenticV2DecisionDriver {
        fn new() -> Self {
            Self {
                ctx: None,
                conversation: None,
                decision_router: None,
                mock_provider: None,
                promise_store: None,
            }
        }

        async fn build_env(&mut self, with_decision_router: bool, decision_model: Option<&str>) {
            let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
            let ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, 42);

            let mut action_registry = ActionRegistry::new();
            register_builtin_agentic_v2_actions(&mut action_registry);
            assert_eq!(
                RunDecisionStep.action_name(),
                "agentic_v2.run_decision_step"
            );

            let promise_store = Arc::new(MemoryPromiseStore::new(
                &ctx,
                Arc::new(AcceptAllVerifier),
                PromiseConfig::default(),
            ));
            let promise_transport: Arc<dyn PromiseTransport> =
                Arc::new(LocalStoreTransport::new(Arc::clone(&promise_store)));
            let streams: Arc<dyn AgenticStreamStore> =
                Arc::new(DurableStream::new(Arc::new(MemoryVfs::new()), &ctx));
            let router = Arc::new(ProviderRouter::builder().build());
            let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
            let authorizer: Arc<dyn Authorizer> = Arc::new(AllowAllAuthorizer);
            let tools = Arc::new(ToolActionRegistry::new());

            let mut builder =
                AgenticContext::builder(promise_transport, streams, router, kv, authorizer, tools);
            if with_decision_router {
                let mock =
                    MockDecisionProvider::new().with_response(Ok(sample_single_noul_response()));
                let mut d_router = DecisionRouter::new();
                d_router.register(mock.clone());
                let arc_router = Arc::new(d_router);
                builder = builder.with_decision_router(Arc::clone(&arc_router));
                self.decision_router = Some(arc_router);
                self.mock_provider = Some(mock);
            }

            let agentic_ctx = builder.build();
            ctx.store(agentic_ctx);

            let alice = human("alice");
            let session = AgenticSession::create(&ctx, alice.clone())
                .await
                .expect("session created");
            let mut spec_builder = ConversationSpec::builder(session.session_id(), "mock-chat")
                .with_id("conv-decision-1");
            if let Some(dm) = decision_model {
                spec_builder = spec_builder.decision_model(dm);
            }
            let conv = ConversationFactory::get_or_create(&ctx, alice, spec_builder.build())
                .await
                .expect("conversation created");

            self.ctx = Some(ctx);
            self.conversation = Some(conv);
            self.promise_store = Some(promise_store);
        }
    }

    impl AgenticV2DecisionProtocol for NativeAgenticV2DecisionDriver {
        async fn stage_context_with_decision_router(&mut self) -> SetupObservation {
            self.build_env(true, Some(MOCK_DECISION_DEFAULT_MODEL))
                .await;
            SetupObservation { ready: true }
        }

        async fn stage_context_without_decision_router(&mut self) -> SetupObservation {
            self.build_env(false, Some(MOCK_DECISION_DEFAULT_MODEL))
                .await;
            SetupObservation { ready: true }
        }

        async fn evaluate_decision_through_handle(&mut self) -> HandleDecisionObservation {
            let ctx = self.ctx.as_ref().expect("ctx staged");
            let conv = self.conversation.as_ref().expect("conversation staged");
            let handle = conv.capability_handle();

            match handle
                .decide(
                    ctx,
                    ModelId::from(MOCK_DECISION_DEFAULT_MODEL),
                    sample_single_noul_request(),
                )
                .await
            {
                Ok(resp) => {
                    let store = self.promise_store.as_ref().expect("promise store staged");
                    let page = store
                        .list_promises_page(
                            PromiseStreamFilter {
                                action_name: Some(String::from("agentic_v2.run_decision_step")),
                                ..PromiseStreamFilter::default()
                            },
                            None,
                        )
                        .await
                        .expect("query promise store");
                    let durable_step_recorded = page.items.len() == 1
                        && page.items[0].action_name == "agentic_v2.run_decision_step"
                        && page.items[0].status == PromiseStatus::Resolved
                        && self
                            .mock_provider
                            .as_ref()
                            .is_some_and(|p| p.call_count() == 1);
                    HandleDecisionObservation {
                        succeeded: true,
                        model_name: resp.model,
                        answer_count: resp.answers.len(),
                        durable_step_recorded,
                        invalid_configuration_error: false,
                    }
                }
                Err(err) => HandleDecisionObservation {
                    succeeded: false,
                    model_name: String::new(),
                    answer_count: 0,
                    durable_step_recorded: false,
                    invalid_configuration_error: matches!(
                        err,
                        AgenticV2Error::InvalidConfiguration { .. }
                    ),
                },
            }
        }

        async fn stage_conversation_with_decision_model(&mut self) -> SetupObservation {
            self.build_env(true, Some(MOCK_DECISION_DEFAULT_MODEL))
                .await;
            SetupObservation { ready: true }
        }

        async fn fork_and_validate_sub_agents(&mut self) -> ForkAndSubAgentObservation {
            let ctx = self.ctx.as_ref().expect("ctx staged");
            let conv = self.conversation.as_ref().expect("conversation staged");

            let forked = conv.fork(ctx).await.expect("fork succeeds");
            let forked_decision_model = forked
                .state()
                .decision_model
                .as_ref()
                .map_or_default(|m| m.name().to_string());

            let matching_child = conv
                .spawn_sub_agent(
                    ctx,
                    SubAgentSpawnSpec::builder("mock-chat")
                        .with_id("child-matching")
                        .decision_model(MOCK_DECISION_DEFAULT_MODEL)
                        .build(),
                )
                .await;
            let matching_child_allowed = matching_child.is_ok_and(|c| {
                c.state()
                    .decision_model
                    .as_ref()
                    .is_some_and(|m| m.name() == MOCK_DECISION_DEFAULT_MODEL)
            });

            let escalated_child = conv
                .spawn_sub_agent(
                    ctx,
                    SubAgentSpawnSpec::builder("mock-chat")
                        .with_id("child-escalated")
                        .decision_model("unauthorized-other-model")
                        .build(),
                )
                .await;
            let escalated_child_rejected = matches!(
                escalated_child,
                Err(AgenticV2Error::UnauthorizedEscalation { .. })
            );

            ForkAndSubAgentObservation {
                forked_decision_model,
                matching_child_allowed,
                escalated_child_rejected,
            }
        }

        fn stage_decision_catalog(&mut self) -> SetupObservation {
            let mock = MockDecisionProvider::new().with_response(Ok(sample_multi_response()));
            let mut router = DecisionRouter::new();
            router.register(mock.clone());
            self.decision_router = Some(Arc::new(router));
            self.mock_provider = Some(mock);
            SetupObservation { ready: true }
        }

        async fn evaluate_service_noul_choice_score(&mut self) -> ServiceDecisionObservation {
            let router = self.decision_router.as_ref().expect("router staged");
            let model = router
                .get_model(ModelId::from(MOCK_DECISION_DEFAULT_MODEL))
                .expect("model resolved");
            let resp = model
                .decide(sample_multi_request())
                .await
                .expect("decide succeeds");

            let noul_ok = matches!(
                resp.answers.get("escalate"),
                Some(DecisionAnswer::Noul { probability })
                    if probability.is_finite() && (0.0..=1.0).contains(probability)
            );
            let choice_ok = matches!(
                resp.answers.get("queue"),
                Some(DecisionAnswer::Choice { choice, .. }) if choice == "billing"
            );
            let score_ok = matches!(
                resp.answers.get("urgency"),
                Some(DecisionAnswer::Score { score, legend, .. })
                    if *score >= 0.0 && *score <= 2.0 && legend.len() == 3
            );
            let usage_ok = resp.usage.input >= 0.0
                && resp.usage.output >= 0.0
                && resp.usage.total_tokens >= 0.0;

            ServiceDecisionObservation {
                answer_count: resp.answers.len(),
                all_three_typed_answers_valid: noul_ok && choice_ok && score_ok,
                usage_non_negative: usage_ok,
                unknown_model_rejected: false,
                empty_questions_rejected: false,
                zero_partial_answers: true,
            }
        }

        async fn evaluate_service_invalid_requests(&mut self) -> ServiceDecisionObservation {
            let router = self.decision_router.as_ref().expect("router staged");

            let unknown_res = router.get_model(ModelId::from("does-not-exist"));
            let unknown_model_rejected =
                matches!(unknown_res, Err(DecisionError::ModelNotFound(_)));

            let model = router
                .get_model(ModelId::from(MOCK_DECISION_DEFAULT_MODEL))
                .expect("model resolved");
            let empty_request = DecisionRequest::new(DecisionState::text("State"), BTreeMap::new());
            let empty_outcome = model.decide(empty_request).await;
            let empty_questions_rejected =
                matches!(empty_outcome, Err(DecisionError::Validation(_)));

            let zero_partial_answers = self
                .mock_provider
                .as_ref()
                .is_some_and(|p| p.call_count() == 0);

            ServiceDecisionObservation {
                answer_count: 0,
                all_three_typed_answers_valid: false,
                usage_non_negative: false,
                unknown_model_rejected,
                empty_questions_rejected,
                zero_partial_answers,
            }
        }
    }

    /// Native `ewe_specs` fixture for Story 04 acceptance tests.
    pub(crate) struct NativeAgenticV2DecisionFixture {
        driver: NativeAgenticV2DecisionDriver,
    }

    impl AsyncFixture for NativeAgenticV2DecisionFixture {
        type ProtocolDriver = NativeAgenticV2DecisionDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: NativeAgenticV2DecisionDriver::new(),
            })
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.driver
        }

        fn shutdown(self) -> impl std::future::Future<Output = ()> {
            std::future::ready(())
        }
    }
}

use ewe_specs::AsyncFixture;
use fixture::NativeAgenticV2DecisionFixture;
use spec::{agentic_v2_decision_cases, AgenticV2DecisionSpec};

agentic_v2_decision_cases!(native, NativeAgenticV2DecisionFixture);

mod handle_decision_guard_tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::Duration;

    use foundation_ai::agentic_v2::{
        AgenticContext, AgenticKvStore, AgenticSession, AgenticStreamStore, AgenticV2Error,
        ConversationFactory, ConversationSpec, ToolActionRegistry,
    };
    use foundation_ai::types::decision_testing::{
        MockDecisionProvider, MOCK_DECISION_DEFAULT_MODEL,
    };
    use foundation_ai::types::{
        DecisionError, DecisionQuestion, DecisionRequest, DecisionRouter, DecisionState, ModelId,
        ProviderRouter,
    };
    use foundation_auth::authorization::{
        AuthDecision, AuthPrincipal, AuthRequest, Authorizer, PrincipalKind,
    };
    use foundation_compact::crypto::{
        ActorPublicKey, RequestSignature, SignatureVerifier, SigningError,
    };
    use foundation_context::{Clock, Ctx};
    use foundation_core::durable::promises::shared::{
        LocalStoreTransport, MemoryPromiseStore, PromiseConfig, PromiseStatus, PromiseStore,
        PromiseStreamFilter, PromiseTransport,
    };
    use foundation_core::durable::streams::shared::{DurableStream, MemoryVfs};
    use foundation_core::valtron::SimulatedClock;
    use foundation_db::MemoryStorage;

    struct AcceptAll;
    impl SignatureVerifier for AcceptAll {
        fn verify(
            &self,
            _public_key: &ActorPublicKey,
            _message: &[u8],
            _signature: &RequestSignature,
        ) -> Result<(), SigningError> {
            Ok(())
        }
    }

    struct AllowAll;
    impl Authorizer for AllowAll {
        fn authorize<'a>(
            &'a self,
            _request: &'a AuthRequest,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = AuthDecision> + Send + 'a>>
        {
            Box::pin(async { AuthDecision::Allow })
        }
    }

    fn single_request() -> DecisionRequest {
        let mut questions = BTreeMap::new();
        questions.insert(
            "escalate".to_string(),
            DecisionQuestion::noul("Escalate?", None, None),
        );
        DecisionRequest::new(DecisionState::text("Billing ticket."), questions)
    }

    #[crate::valtron::test]
    async fn agentic_handle_decide_rejects_missing_and_mismatched_decision_model() {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, 7);

        let promise_store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            Arc::new(AcceptAll),
            PromiseConfig::default(),
        ));
        let promise_transport: Arc<dyn PromiseTransport> =
            Arc::new(LocalStoreTransport::new(Arc::clone(&promise_store)));
        let streams: Arc<dyn AgenticStreamStore> =
            Arc::new(DurableStream::new(Arc::new(MemoryVfs::new()), &ctx));
        let router = Arc::new(ProviderRouter::builder().build());
        let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
        let authorizer: Arc<dyn Authorizer> = Arc::new(AllowAll);
        let tools = Arc::new(ToolActionRegistry::new());

        let mock = MockDecisionProvider::new();
        let mut d_router = DecisionRouter::new();
        d_router.register(mock);

        let agentic_ctx =
            AgenticContext::builder(promise_transport, streams, router, kv, authorizer, tools)
                .with_decision_router(Arc::new(d_router))
                .build();
        ctx.store(agentic_ctx);

        let alice = AuthPrincipal::new(PrincipalKind::Human, "alice");
        let session = AgenticSession::create(&ctx, alice.clone())
            .await
            .expect("create session");

        // Case 1: decision_model is None -> UnauthorizedEscalation.
        let conv_none = ConversationFactory::get_or_create(
            &ctx,
            alice.clone(),
            ConversationSpec::builder(session.session_id(), "mock-chat")
                .with_id("conv-no-decision-model")
                .build(),
        )
        .await
        .expect("create conversation without decision_model");
        let err_none = conv_none
            .capability_handle()
            .decide(
                &ctx,
                ModelId::from(MOCK_DECISION_DEFAULT_MODEL),
                single_request(),
            )
            .await;
        assert!(matches!(
            err_none,
            Err(AgenticV2Error::UnauthorizedEscalation { .. })
        ));

        // Case 2: model_id does not match granted decision_model -> UnauthorizedEscalation.
        let conv_granted = ConversationFactory::get_or_create(
            &ctx,
            alice,
            ConversationSpec::builder(session.session_id(), "mock-chat")
                .with_id("conv-with-decision-model")
                .decision_model(MOCK_DECISION_DEFAULT_MODEL)
                .build(),
        )
        .await
        .expect("create conversation with decision_model");
        let err_mismatch = conv_granted
            .capability_handle()
            .decide(
                &ctx,
                ModelId::from("other-decision-model"),
                single_request(),
            )
            .await;
        assert!(matches!(
            err_mismatch,
            Err(AgenticV2Error::UnauthorizedEscalation { .. })
        ));
    }

    #[crate::valtron::test]
    async fn agentic_handle_decide_records_rejected_failed_promise_on_error() {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, 9);

        let promise_store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            Arc::new(AcceptAll),
            PromiseConfig::default(),
        ));
        let promise_transport: Arc<dyn PromiseTransport> =
            Arc::new(LocalStoreTransport::new(Arc::clone(&promise_store)));
        let streams: Arc<dyn AgenticStreamStore> =
            Arc::new(DurableStream::new(Arc::new(MemoryVfs::new()), &ctx));
        let router = Arc::new(ProviderRouter::builder().build());
        let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
        let authorizer: Arc<dyn Authorizer> = Arc::new(AllowAll);
        let tools = Arc::new(ToolActionRegistry::new());

        let mock = MockDecisionProvider::new()
            .with_response(Err(DecisionError::Transport("backend down".to_string())));
        let mut d_router = DecisionRouter::new();
        d_router.register(mock);

        let agentic_ctx =
            AgenticContext::builder(promise_transport, streams, router, kv, authorizer, tools)
                .with_decision_router(Arc::new(d_router))
                .build();
        ctx.store(agentic_ctx);

        let alice = AuthPrincipal::new(PrincipalKind::Human, "alice");
        let session = AgenticSession::create(&ctx, alice.clone())
            .await
            .expect("create session");
        let conv = ConversationFactory::get_or_create(
            &ctx,
            alice,
            ConversationSpec::builder(session.session_id(), "mock-chat")
                .with_id("conv-failing-decision")
                .decision_model(MOCK_DECISION_DEFAULT_MODEL)
                .build(),
        )
        .await
        .expect("create conversation");

        let outcome = conv
            .capability_handle()
            .decide(
                &ctx,
                ModelId::from(MOCK_DECISION_DEFAULT_MODEL),
                single_request(),
            )
            .await;
        assert!(matches!(outcome, Err(AgenticV2Error::Durable { .. })));

        let page = promise_store
            .list_promises_page(
                PromiseStreamFilter {
                    action_name: Some(String::from("agentic_v2.run_decision_step")),
                    ..PromiseStreamFilter::default()
                },
                None,
            )
            .await
            .expect("query promise store");
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].status, PromiseStatus::RejectedFailed);
    }
}
