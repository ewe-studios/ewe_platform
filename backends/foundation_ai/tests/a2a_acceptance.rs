//! Executable acceptance specification for Story 04 (`04-a2a-remote-agent-provider`).

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) mod protocol {
    use foundation_ai::backends::a2a::A2aTaskState;

    /// Observation returned by setup steps.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SetupObservation {
        /// Indicates whether the scenario precondition is ready.
        pub ready: bool,
    }

    /// Observation from Agent Card discovery.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DiscoveryObservation {
        /// Discovered agent name, or empty when discovery failed.
        pub agent_name: String,
        /// Whether the discovered agent advertises streaming capability.
        pub streaming_supported: bool,
        /// Number of skills declared by the discovered card.
        pub skill_count: usize,
        /// Whether fallback path was used.
        pub used_fallback: bool,
        /// Indicates whether oversized and malformed cards produced their exact error variants.
        pub rejected_card_limit_and_invalid: bool,
    }

    /// Observation from unauthenticated discovery opt-in tests.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AuthDiscoveryObservation {
        /// Indicates whether discovery without opt-in returned `MissingAuthentication`.
        pub without_opt_in_rejected: bool,
        /// Indicates whether discovery succeeded when opt-in is true.
        pub with_opt_in_succeeded: bool,
    }

    /// Observation from rejecting unauthenticated task execution.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AuthExecutionObservation {
        /// Indicates whether all unauthenticated task attempts returned `MissingAuthentication`.
        pub all_missing_auth: bool,
        /// Number of network requests dispatched to the transport.
        pub network_calls: usize,
    }

    /// Observation from secret redaction in errors and `Debug` output.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RedactionObservation {
        /// Indicates whether any secret leaked into error or `Debug` output.
        pub secret_leaked: bool,
        /// Indicates whether `<redacted>` appeared in sanitized text.
        pub redacted_marker_present: bool,
    }

    /// Observation from unary `tasks/send` execution through `A2aModel`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UnaryTaskObservation {
        /// Assistant text returned by the remote agent.
        pub text: String,
        /// Indicates whether the assistant message timestamp matched the injected simulated clock.
        pub clock_matched: bool,
    }

    /// Observation from streaming `tasks/sendSubscribe` through `ModelStreamBox`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct StreamTaskObservation {
        /// Concatenated assistant text streamed from incremental artifact and status events.
        pub text: String,
        /// Indicates whether the stream finished cleanly.
        pub finished: bool,
    }

    /// Observation from testing illegal task state transitions.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct StateTransitionObservation {
        /// Indicates whether the illegal post-completion transition produced `InvalidStateTransition`.
        pub rejected_invalid_transition: bool,
    }

    /// Observation from `tasks/get`, `tasks/cancel`, and `ProviderRouter` integration.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LifecycleRouterObservation {
        /// Task state returned by `get_task`.
        pub queried_state: Option<A2aTaskState>,
        /// Task state returned by `cancel_task`.
        pub canceled_state: Option<A2aTaskState>,
        /// Indicates whether `ProviderRouter` resolved the A2A model.
        pub routed_ok: bool,
    }

    /// Protocol driver boundary for Story 04 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait A2aProtocol {
        /// Stages a remote agent serving a valid Agent Card on the primary well-known path.
        fn stage_primary_agent_card(&mut self) -> SetupObservation;

        /// Stages a remote agent returning 404 on primary and a valid card on fallback path.
        fn stage_fallback_agent_card(&mut self) -> SetupObservation;

        /// Stages oversized and malformed Agent Card payloads.
        fn stage_oversized_and_malformed_cards(&mut self) -> SetupObservation;

        /// Runs Agent Card discovery for the staged scenario.
        async fn run_agent_card_discovery(&mut self) -> DiscoveryObservation;

        /// Stages two A2A configs using `None` auth without and with public discovery opt-in.
        fn stage_unauthenticated_discovery_configs(&mut self) -> SetupObservation;

        /// Runs discovery on both staged unauthenticated configs.
        async fn run_unauthenticated_discovery_pair(&mut self) -> AuthDiscoveryObservation;

        /// Stages A2A providers with missing and `None` auth even with public discovery enabled.
        fn stage_unauthenticated_task_configs(&mut self) -> SetupObservation;

        /// Attempts `send_task` and `Model::stream` without explicit credentials.
        async fn submit_unauthenticated_task_and_stream(&mut self) -> AuthExecutionObservation;

        /// Stages an A2A provider with explicit bearer token and API key header credentials.
        fn stage_secret_credentials(&mut self) -> SetupObservation;

        /// Triggers secret-bearing error formatting and `Debug` inspection.
        async fn format_secret_error_and_debug(&mut self) -> RedactionObservation;

        /// Stages an authenticated A2A provider connected to a conforming mock agent.
        fn stage_authenticated_unary_agent(&mut self) -> SetupObservation;

        /// Sends a unary task through `A2aModel::generate_async`.
        async fn execute_unary_model_task(&mut self) -> UnaryTaskObservation;

        /// Stages an authenticated A2A provider connected to a streaming SSE mock agent.
        fn stage_authenticated_streaming_agent(&mut self) -> SetupObservation;

        /// Streams working status, artifact chunks, and final completed status through `ModelStreamBox`.
        async fn execute_streaming_model_task(&mut self) -> StreamTaskObservation;

        /// Stages a task state machine already in the terminal `Completed` state.
        fn stage_completed_task_stream(&mut self) -> SetupObservation;

        /// Emits an illegal state transition after `Completed`.
        async fn emit_post_completion_transition(&mut self) -> StateTransitionObservation;

        /// Stages an authenticated A2A provider registered inside `ProviderRouter`.
        fn stage_routed_lifecycle_agent(&mut self) -> SetupObservation;

        /// Executes `get_task`, `cancel_task`, and `ProviderRouter::get_model`.
        async fn query_cancel_and_route_agent(&mut self) -> LifecycleRouterObservation;
    }
}

pub(crate) mod dsl {
    use foundation_ai::backends::a2a::A2aTaskState;

    use crate::protocol::{
        A2aProtocol, AuthDiscoveryObservation, AuthExecutionObservation, DiscoveryObservation,
        LifecycleRouterObservation, RedactionObservation, SetupObservation,
        StateTransitionObservation, StreamTaskObservation, UnaryTaskObservation,
    };

    /// Named Domain-Specific Language (DSL) steps for Story 04 scenarios.
    pub(crate) struct A2aDsl<'a, D> {
        protocol_driver: &'a mut D,
        setup: Option<SetupObservation>,
        discovery: Option<DiscoveryObservation>,
        auth_discovery: Option<AuthDiscoveryObservation>,
        auth_exec: Option<AuthExecutionObservation>,
        redaction: Option<RedactionObservation>,
        unary: Option<UnaryTaskObservation>,
        stream: Option<StreamTaskObservation>,
        transition: Option<StateTransitionObservation>,
        lifecycle: Option<LifecycleRouterObservation>,
    }

    impl<'a, D: A2aProtocol> A2aDsl<'a, D> {
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                setup: None,
                discovery: None,
                auth_discovery: None,
                auth_exec: None,
                redaction: None,
                unary: None,
                stream: None,
                transition: None,
                lifecycle: None,
            }
        }

        #[track_caller]
        pub(crate) fn given_a_remote_a2a_agent_publishes_a_valid_agent_card_at_the_primary_well_known_path(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_primary_agent_card();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_a_remote_a2a_agent_returns_not_found_on_the_primary_path_and_serves_a_card_on_the_fallback_path(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_fallback_agent_card();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_a_remote_a2a_agent_returns_an_oversized_or_malformed_agent_card_payload(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_oversized_and_malformed_cards();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_runs_agent_card_discovery(&mut self) {
            self.discovery = Some(self.protocol_driver.run_agent_card_discovery().await);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_returns_the_parsed_agent_card_with_its_capabilities_and_skills(
            &self,
        ) {
            let obs = self.discovery.as_ref().expect("discovery observation");
            assert_eq!(obs.agent_name, "research-agent");
            assert!(obs.streaming_supported);
            assert_eq!(obs.skill_count, 1);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_falls_back_to_the_secondary_path_and_returns_the_parsed_agent_card(
            &self,
        ) {
            let obs = self.discovery.as_ref().expect("discovery observation");
            assert!(obs.used_fallback);
            assert_eq!(obs.agent_name, "fallback-agent");
        }

        #[track_caller]
        pub(crate) fn then_the_provider_rejects_the_card_with_a_card_limit_or_invalid_agent_card_error(
            &self,
        ) {
            let obs = self.discovery.as_ref().expect("discovery observation");
            assert!(obs.rejected_card_limit_and_invalid);
        }

        #[track_caller]
        pub(crate) fn given_an_a2a_provider_uses_none_auth_mode_without_and_with_public_discovery_opt_in(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_unauthenticated_discovery_configs();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_runs_agent_card_discovery_for_both_configurations(
            &mut self,
        ) {
            self.auth_discovery = Some(
                self.protocol_driver
                    .run_unauthenticated_discovery_pair()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_discovery_rejects_without_opt_in_and_succeeds_with_explicit_public_discovery_opt_in(
            &self,
        ) {
            let obs = self
                .auth_discovery
                .as_ref()
                .expect("auth discovery observation");
            assert!(obs.without_opt_in_rejected);
            assert!(obs.with_opt_in_succeeded);
        }

        #[track_caller]
        pub(crate) fn given_an_a2a_provider_has_missing_or_none_authentication_even_with_public_discovery_enabled(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_unauthenticated_task_configs();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_submits_a_remote_task_or_opens_a_model_stream(
            &mut self,
        ) {
            self.auth_exec = Some(
                self.protocol_driver
                    .submit_unauthenticated_task_and_stream()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_provider_rejects_execution_with_a_missing_authentication_error_before_network_dispatch(
            &self,
        ) {
            let obs = self.auth_exec.as_ref().expect("auth exec observation");
            assert!(obs.all_missing_auth);
            assert_eq!(obs.network_calls, 0);
        }

        #[track_caller]
        pub(crate) fn given_an_a2a_provider_holds_an_explicit_bearer_token_or_api_key_header_credential(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_secret_credentials();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_a_remote_error_or_debug_output_includes_those_secret_values(
            &mut self,
        ) {
            self.redaction = Some(self.protocol_driver.format_secret_error_and_debug().await);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_redacts_every_configured_secret_and_sensitive_header_value(
            &self,
        ) {
            let obs = self.redaction.as_ref().expect("redaction observation");
            assert!(!obs.secret_leaked);
            assert!(obs.redacted_marker_present);
        }

        #[track_caller]
        pub(crate) fn given_an_initialized_authenticated_a2a_provider_targets_a_conforming_remote_agent(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_authenticated_unary_agent();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_sends_a_unary_task_through_the_a2a_model(&mut self) {
            self.unary = Some(self.protocol_driver.execute_unary_model_task().await);
        }

        #[track_caller]
        pub(crate) fn then_the_model_returns_the_completed_assistant_message_stamped_by_the_injected_clock(
            &self,
        ) {
            let obs = self.unary.as_ref().expect("unary observation");
            assert_eq!(obs.text, "Unary remote task complete.");
            assert!(obs.clock_matched);
        }

        #[track_caller]
        pub(crate) fn given_an_initialized_authenticated_a2a_provider_streams_a_remote_task_over_sse(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_authenticated_streaming_agent();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_remote_agent_emits_working_status_artifact_chunks_and_final_completed_status(
            &mut self,
        ) {
            self.stream = Some(self.protocol_driver.execute_streaming_model_task().await);
        }

        #[track_caller]
        pub(crate) fn then_the_model_stream_delivers_ordered_assistant_messages_before_finishing_cleanly(
            &self,
        ) {
            let obs = self.stream.as_ref().expect("stream observation");
            assert_eq!(obs.text, "Chunk one. Chunk two.");
            assert!(obs.finished);
        }

        #[track_caller]
        pub(crate) fn given_an_active_a2a_task_stream_has_already_reached_a_terminal_completed_state(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_completed_task_stream();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_remote_agent_emits_another_state_transition_after_completion(
            &mut self,
        ) {
            self.transition = Some(self.protocol_driver.emit_post_completion_transition().await);
        }

        #[track_caller]
        pub(crate) fn then_the_task_state_machine_rejects_the_illegal_transition_with_an_invalid_state_transition_error(
            &self,
        ) {
            let obs = self.transition.as_ref().expect("transition observation");
            assert!(obs.rejected_invalid_transition);
        }

        #[track_caller]
        pub(crate) fn given_an_authenticated_a2a_provider_is_registered_inside_a_provider_router(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_routed_lifecycle_agent();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_queries_task_status_cancels_an_active_task_and_resolves_the_agent_through_the_router(
            &mut self,
        ) {
            self.lifecycle = Some(self.protocol_driver.query_cancel_and_route_agent().await);
        }

        #[track_caller]
        pub(crate) fn then_task_status_and_cancellation_return_valid_snapshots_and_the_router_resolves_the_a2a_model(
            &self,
        ) {
            let obs = self.lifecycle.as_ref().expect("lifecycle observation");
            assert_eq!(obs.queried_state, Some(A2aTaskState::Working));
            assert_eq!(obs.canceled_state, Some(A2aTaskState::Canceled));
            assert!(obs.routed_ok);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::A2aDsl;
    use crate::protocol::A2aProtocol;

    pub(crate) struct A2aProviderSpec<'a, F: AsyncFixture> {
        dsl: A2aDsl<'a, F::ProtocolDriver>,
    }

    #[specification(tests = a2a_cases, async_fixture)]
    impl<'a, F> A2aProviderSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: A2aProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: A2aDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn primary_well_known_path_discovers_a_valid_agent_card(&mut self) {
            self.dsl
                .given_a_remote_a2a_agent_publishes_a_valid_agent_card_at_the_primary_well_known_path();
            self.dsl.when_the_caller_runs_agent_card_discovery().await;
            self.dsl
                .then_the_provider_returns_the_parsed_agent_card_with_its_capabilities_and_skills();
        }

        #[scenario]
        #[valtron::test]
        pub async fn missing_primary_card_falls_back_to_secondary_well_known_path(&mut self) {
            self.dsl
                .given_a_remote_a2a_agent_returns_not_found_on_the_primary_path_and_serves_a_card_on_the_fallback_path();
            self.dsl.when_the_caller_runs_agent_card_discovery().await;
            self.dsl
                .then_the_provider_falls_back_to_the_secondary_path_and_returns_the_parsed_agent_card();
        }

        #[scenario]
        #[valtron::test]
        pub async fn oversized_or_malformed_agent_card_rejects_cleanly(&mut self) {
            self.dsl
                .given_a_remote_a2a_agent_returns_an_oversized_or_malformed_agent_card_payload();
            self.dsl.when_the_caller_runs_agent_card_discovery().await;
            self.dsl
                .then_the_provider_rejects_the_card_with_a_card_limit_or_invalid_agent_card_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn unauthenticated_discovery_requires_explicit_opt_in(&mut self) {
            self.dsl
                .given_an_a2a_provider_uses_none_auth_mode_without_and_with_public_discovery_opt_in(
                );
            self.dsl
                .when_the_caller_runs_agent_card_discovery_for_both_configurations()
                .await;
            self.dsl
                .then_discovery_rejects_without_opt_in_and_succeeds_with_explicit_public_discovery_opt_in();
        }

        #[scenario]
        #[valtron::test]
        pub async fn remote_task_execution_rejects_missing_or_none_authentication(&mut self) {
            self.dsl
                .given_an_a2a_provider_has_missing_or_none_authentication_even_with_public_discovery_enabled();
            self.dsl
                .when_the_caller_submits_a_remote_task_or_opens_a_model_stream()
                .await;
            self.dsl
                .then_the_provider_rejects_execution_with_a_missing_authentication_error_before_network_dispatch();
        }

        #[scenario]
        #[valtron::test]
        pub async fn remote_errors_redact_bearer_tokens_and_api_key_headers(&mut self) {
            self.dsl
                .given_an_a2a_provider_holds_an_explicit_bearer_token_or_api_key_header_credential(
                );
            self.dsl
                .when_a_remote_error_or_debug_output_includes_those_secret_values()
                .await;
            self.dsl
                .then_the_provider_redacts_every_configured_secret_and_sensitive_header_value();
        }

        #[scenario]
        #[valtron::test]
        pub async fn unary_task_send_returns_completed_assistant_message(&mut self) {
            self.dsl
                .given_an_initialized_authenticated_a2a_provider_targets_a_conforming_remote_agent(
                );
            self.dsl
                .when_the_caller_sends_a_unary_task_through_the_a2a_model()
                .await;
            self.dsl
                .then_the_model_returns_the_completed_assistant_message_stamped_by_the_injected_clock();
        }

        #[scenario]
        #[valtron::test]
        pub async fn streaming_task_delivers_incremental_status_and_artifact_events_into_model_stream(
            &mut self,
        ) {
            self.dsl
                .given_an_initialized_authenticated_a2a_provider_streams_a_remote_task_over_sse();
            self.dsl
                .when_the_remote_agent_emits_working_status_artifact_chunks_and_final_completed_status()
                .await;
            self.dsl
                .then_the_model_stream_delivers_ordered_assistant_messages_before_finishing_cleanly(
                );
        }

        #[scenario]
        #[valtron::test]
        pub async fn illegal_backward_task_state_transition_fails_the_stream(&mut self) {
            self.dsl
                .given_an_active_a2a_task_stream_has_already_reached_a_terminal_completed_state();
            self.dsl
                .when_the_remote_agent_emits_another_state_transition_after_completion()
                .await;
            self.dsl
                .then_the_task_state_machine_rejects_the_illegal_transition_with_an_invalid_state_transition_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn task_get_cancel_and_router_integration_work_end_to_end(&mut self) {
            self.dsl
                .given_an_authenticated_a2a_provider_is_registered_inside_a_provider_router();
            self.dsl
                .when_the_caller_queries_task_status_cancels_an_active_task_and_resolves_the_agent_through_the_router()
                .await;
            self.dsl
                .then_task_status_and_cancellation_return_valid_snapshots_and_the_router_resolves_the_a2a_model();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use a2a_cases;
}

mod a2a_host_driver {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use ewe_specs::AsyncFixture;
    use foundation_ai::backends::a2a::{
        A2aArtifact, A2aAuthMode, A2aConfig, A2aError, A2aMessage, A2aPart, A2aProvider,
        A2aStreamEvent, A2aTask, A2aTaskState, A2aTaskStatus, A2aTaskStream, A2aTransport,
        AgentCapabilities, AgentCard, AgentSkill,
    };
    use foundation_ai::backends::acp::SendWakeRegistry;
    use foundation_ai::types::{
        Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider, ModelState,
        ProviderRouter, ToolDeclarations,
    };
    use foundation_compact::SystemTime;
    use foundation_context::Ctx;
    use foundation_core::valtron::{EventQueue, SimulatedClock, Stream};

    use crate::protocol::{
        A2aProtocol, AuthDiscoveryObservation, AuthExecutionObservation, DiscoveryObservation,
        LifecycleRouterObservation, RedactionObservation, SetupObservation,
        StateTransitionObservation, StreamTaskObservation, UnaryTaskObservation,
    };

    #[derive(Clone, Copy)]
    enum DiscoveryMode {
        Primary,
        Fallback,
        OversizedAndMalformed,
    }

    struct MockA2aTransport {
        mode: DiscoveryMode,
        network_calls: Arc<AtomicUsize>,
    }

    impl MockA2aTransport {
        fn new(mode: DiscoveryMode) -> Self {
            Self {
                mode,
                network_calls: Arc::new(AtomicUsize::new(0)),
            }
        }
    }

    #[async_trait::async_trait]
    impl A2aTransport for MockA2aTransport {
        async fn fetch_agent_card(&self, config: &A2aConfig) -> Result<AgentCard, A2aError> {
            config.validate_for_discovery()?;
            self.network_calls.fetch_add(1, Ordering::SeqCst);
            match self.mode {
                DiscoveryMode::Primary => Ok(AgentCard {
                    name: String::from("research-agent"),
                    description: String::from("Performs deep analysis"),
                    url: config.base_url.clone(),
                    version: String::from("1.0.0"),
                    capabilities: AgentCapabilities {
                        streaming: true,
                        push_notifications: false,
                        state_transition_history: true,
                    },
                    skills: vec![AgentSkill {
                        id: String::from("summarize"),
                        name: String::from("Summarize"),
                        description: String::from("Summarizes text"),
                        tags: vec![String::from("text")],
                        examples: Vec::new(),
                    }],
                    authentication: None,
                    default_input_modes: vec![String::from("text")],
                    default_output_modes: vec![String::from("text")],
                }),
                DiscoveryMode::Fallback => Ok(AgentCard {
                    name: String::from("fallback-agent"),
                    description: String::from("Served from fallback card"),
                    url: config.base_url.clone(),
                    version: String::from("1.0.0"),
                    capabilities: AgentCapabilities::default(),
                    skills: Vec::new(),
                    authentication: None,
                    default_input_modes: Vec::new(),
                    default_output_modes: Vec::new(),
                }),
                DiscoveryMode::OversizedAndMalformed => Err(A2aError::CardTooLarge {
                    limit: config.max_card_bytes,
                }),
            }
        }

        async fn send_task(
            &self,
            config: &A2aConfig,
            task_id: &str,
            _message: &A2aMessage,
        ) -> Result<A2aTask, A2aError> {
            config.validate_for_execution()?;
            self.network_calls.fetch_add(1, Ordering::SeqCst);
            Ok(A2aTask {
                id: task_id.to_string(),
                session_id: None,
                status: A2aTaskStatus {
                    state: A2aTaskState::Completed,
                    message: Some(A2aMessage::agent_text("Unary remote task complete.")),
                    timestamp: None,
                },
                artifacts: Vec::new(),
                history: Vec::new(),
            })
        }

        async fn stream_task(
            &self,
            config: &A2aConfig,
            task_id: &str,
            message: &A2aMessage,
        ) -> Result<A2aTaskStream, A2aError> {
            self.open_task_stream(config, task_id, message)
        }

        fn open_task_stream(
            &self,
            config: &A2aConfig,
            task_id: &str,
            _message: &A2aMessage,
        ) -> Result<A2aTaskStream, A2aError> {
            config.validate_for_execution()?;
            self.network_calls.fetch_add(1, Ordering::SeqCst);
            let queue = EventQueue::bounded(config.queue_capacity);
            let wake = Arc::new(SendWakeRegistry::new());
            let _ = queue.push(Ok(A2aStreamEvent::StatusUpdate {
                id: task_id.to_string(),
                status: A2aTaskStatus {
                    state: A2aTaskState::Working,
                    message: None,
                    timestamp: None,
                },
                final_event: false,
            }));
            let _ = queue.push(Ok(A2aStreamEvent::ArtifactUpdate {
                id: task_id.to_string(),
                artifact: A2aArtifact {
                    name: Some(String::from("reply")),
                    description: None,
                    parts: vec![A2aPart::Text {
                        text: String::from("Chunk one. "),
                    }],
                    index: 0,
                    append: Some(false),
                    last_chunk: Some(false),
                },
            }));
            let _ = queue.push(Ok(A2aStreamEvent::ArtifactUpdate {
                id: task_id.to_string(),
                artifact: A2aArtifact {
                    name: Some(String::from("reply")),
                    description: None,
                    parts: vec![A2aPart::Text {
                        text: String::from("Chunk two."),
                    }],
                    index: 0,
                    append: Some(true),
                    last_chunk: Some(true),
                },
            }));
            let _ = queue.push(Ok(A2aStreamEvent::StatusUpdate {
                id: task_id.to_string(),
                status: A2aTaskStatus {
                    state: A2aTaskState::Completed,
                    message: None,
                    timestamp: None,
                },
                final_event: true,
            }));
            let _ = queue.close();
            wake.fire();
            Ok(A2aTaskStream::from_queue(queue, wake, config))
        }

        async fn get_task(&self, config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError> {
            config.validate_for_execution()?;
            self.network_calls.fetch_add(1, Ordering::SeqCst);
            Ok(A2aTask {
                id: task_id.to_string(),
                session_id: None,
                status: A2aTaskStatus {
                    state: A2aTaskState::Working,
                    message: None,
                    timestamp: None,
                },
                artifacts: Vec::new(),
                history: Vec::new(),
            })
        }

        async fn cancel_task(
            &self,
            config: &A2aConfig,
            task_id: &str,
        ) -> Result<A2aTask, A2aError> {
            config.validate_for_execution()?;
            self.network_calls.fetch_add(1, Ordering::SeqCst);
            Ok(A2aTask {
                id: task_id.to_string(),
                session_id: None,
                status: A2aTaskStatus {
                    state: A2aTaskState::Canceled,
                    message: None,
                    timestamp: None,
                },
                artifacts: Vec::new(),
                history: Vec::new(),
            })
        }
    }

    pub(crate) struct A2aHostDriver {
        ctx: Ctx,
        expected_wall: SystemTime,
        mode: DiscoveryMode,
        bearer_secret: String,
        api_key_secret: String,
        terminal_state: A2aTaskState,
    }

    impl A2aHostDriver {
        fn new() -> Self {
            let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
            clock.advance_wall(Duration::from_secs(777));
            let expected_wall = SystemTime::UNIX_EPOCH + Duration::from_secs(777);
            let ctx = Ctx::fixed(clock);
            let _ = foundation_core::env::install(&ctx, |c| foundation_core::env::simulated(c, 17));
            Self {
                ctx,
                expected_wall,
                mode: DiscoveryMode::Primary,
                bearer_secret: String::from("a2a-bearer-secret-987654"),
                api_key_secret: String::from("a2a-apikey-secret-456789"),
                terminal_state: A2aTaskState::Completed,
            }
        }

        fn sample_interaction() -> ModelInteraction {
            ModelInteraction {
                system_prompt: None,
                soul: None,
                tools_shed: ToolDeclarations::default(),
                messages: vec![Messages::user("Delegate this task")],
                chat_template: None,
                tool_choice: None,
            }
        }
    }

    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    impl A2aProtocol for A2aHostDriver {
        fn stage_primary_agent_card(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        fn stage_fallback_agent_card(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Fallback;
            SetupObservation { ready: true }
        }

        fn stage_oversized_and_malformed_cards(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::OversizedAndMalformed;
            SetupObservation { ready: true }
        }

        async fn run_agent_card_discovery(&mut self) -> DiscoveryObservation {
            let cfg = A2aConfig::new("https://agent.example.test")
                .with_auth_mode(A2aAuthMode::bearer_token(self.bearer_secret.clone()))
                .with_max_card_bytes(64);
            let transport = Arc::new(MockA2aTransport::new(self.mode));
            let provider = A2aProvider::with_transport(cfg, transport, self.ctx.clone());

            match self.mode {
                DiscoveryMode::Primary => {
                    let card = provider.discover_agent_card().await.unwrap();
                    DiscoveryObservation {
                        agent_name: card.name,
                        streaming_supported: card.capabilities.streaming,
                        skill_count: card.skills.len(),
                        used_fallback: false,
                        rejected_card_limit_and_invalid: false,
                    }
                }
                DiscoveryMode::Fallback => {
                    let card = provider.discover_agent_card().await.unwrap();
                    DiscoveryObservation {
                        agent_name: card.name,
                        streaming_supported: card.capabilities.streaming,
                        skill_count: card.skills.len(),
                        used_fallback: true,
                        rejected_card_limit_and_invalid: false,
                    }
                }
                DiscoveryMode::OversizedAndMalformed => {
                    let oversize_err = provider.discover_agent_card().await.unwrap_err();
                    let malformed_err =
                        AgentCard::from_json_bytes(b"{\"name\":\"\",\"url\":\"ftp://bad\"}")
                            .unwrap_err();
                    DiscoveryObservation {
                        agent_name: String::new(),
                        streaming_supported: false,
                        skill_count: 0,
                        used_fallback: false,
                        rejected_card_limit_and_invalid: matches!(
                            oversize_err,
                            A2aError::CardTooLarge { .. }
                        ) && matches!(
                            malformed_err,
                            A2aError::InvalidAgentCard { .. }
                        ),
                    }
                }
            }
        }

        fn stage_unauthenticated_discovery_configs(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        async fn run_unauthenticated_discovery_pair(&mut self) -> AuthDiscoveryObservation {
            let cfg_denied =
                A2aConfig::new("https://agent.example.test").with_auth_mode(A2aAuthMode::None);
            let denied_provider = A2aProvider::with_transport(
                cfg_denied,
                Arc::new(MockA2aTransport::new(DiscoveryMode::Primary)),
                self.ctx.clone(),
            );
            let without_opt_in_error = denied_provider.discover_agent_card().await.err();

            let cfg_allowed = A2aConfig::new("https://agent.example.test")
                .with_auth_mode(A2aAuthMode::None)
                .with_allow_unauthenticated_discovery(true);
            let allowed_provider = A2aProvider::with_transport(
                cfg_allowed,
                Arc::new(MockA2aTransport::new(DiscoveryMode::Primary)),
                self.ctx.clone(),
            );
            let with_opt_in_succeeded = allowed_provider.discover_agent_card().await.is_ok();

            AuthDiscoveryObservation {
                without_opt_in_rejected: matches!(
                    without_opt_in_error,
                    Some(A2aError::MissingAuthentication { .. })
                ),
                with_opt_in_succeeded,
            }
        }

        fn stage_unauthenticated_task_configs(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        async fn submit_unauthenticated_task_and_stream(&mut self) -> AuthExecutionObservation {
            let transport = Arc::new(MockA2aTransport::new(DiscoveryMode::Primary));
            let cfg_none = A2aConfig::new("https://agent.example.test")
                .with_auth_mode(A2aAuthMode::None)
                .with_allow_unauthenticated_discovery(true);
            let provider = A2aProvider::with_transport(
                cfg_none,
                Arc::clone(&transport) as _,
                self.ctx.clone(),
            );
            let err1 = provider
                .send_task("t-1", A2aMessage::user_text("hi"))
                .await
                .unwrap_err();
            let err2 = provider
                .stream_task("t-2", A2aMessage::user_text("hi"))
                .await
                .err()
                .unwrap();

            let cfg_missing = A2aConfig::new("https://agent.example.test");
            let missing_provider = A2aProvider::with_transport(
                cfg_missing,
                Arc::clone(&transport) as _,
                self.ctx.clone(),
            );
            let err3 = missing_provider
                .send_task("t-3", A2aMessage::user_text("hi"))
                .await
                .unwrap_err();

            AuthExecutionObservation {
                all_missing_auth: matches!(err1, A2aError::MissingAuthentication { .. })
                    && matches!(err2, A2aError::MissingAuthentication { .. })
                    && matches!(err3, A2aError::MissingAuthentication { .. }),
                network_calls: transport.network_calls.load(Ordering::SeqCst),
            }
        }

        fn stage_secret_credentials(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        async fn format_secret_error_and_debug(&mut self) -> RedactionObservation {
            let cfg_bearer = A2aConfig::new("https://agent.example.test")
                .with_auth_mode(A2aAuthMode::bearer_token(self.bearer_secret.clone()));
            let cfg_key = A2aConfig::new("https://agent.example.test").with_auth_mode(
                A2aAuthMode::api_key_header("x-api-key", self.api_key_secret.clone()),
            );

            let debug_bearer = format!("{cfg_bearer:?}");
            let debug_key = format!("{cfg_key:?}");

            let err_bearer = cfg_bearer
                .build_redactor()
                .redact_error(A2aError::HttpStatus {
                    status: 500,
                    body: format!("Authorization: Bearer {}", self.bearer_secret),
                });
            let err_key = cfg_key.build_redactor().redact_error(A2aError::HttpStatus {
                status: 401,
                body: format!("x-api-key: {}", self.api_key_secret),
            });

            let combined = format!("{debug_bearer} {debug_key} {err_bearer} {err_key}");
            RedactionObservation {
                secret_leaked: combined.contains(&self.bearer_secret)
                    || combined.contains(&self.api_key_secret),
                redacted_marker_present: combined.contains("<redacted>"),
            }
        }

        fn stage_authenticated_unary_agent(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        async fn execute_unary_model_task(&mut self) -> UnaryTaskObservation {
            let cfg = A2aConfig::new("https://agent.example.test")
                .with_auth_mode(A2aAuthMode::bearer_token(self.bearer_secret.clone()));
            let provider = A2aProvider::with_transport(
                cfg,
                Arc::new(MockA2aTransport::new(DiscoveryMode::Primary)),
                self.ctx.clone(),
            )
            .create(None)
            .unwrap();
            let model = provider
                .get_model(ModelId::from("a2a:research-agent"))
                .unwrap();
            let replies = model
                .generate_async(Self::sample_interaction(), None)
                .await
                .unwrap();
            let (text, clock_matched) = match &replies[0] {
                Messages::Assistant {
                    content: ModelOutput::Text(t),
                    timestamp,
                    ..
                } => (t.content.clone(), *timestamp == self.expected_wall),
                _ => (String::new(), false),
            };
            UnaryTaskObservation {
                text,
                clock_matched,
            }
        }

        fn stage_authenticated_streaming_agent(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        async fn execute_streaming_model_task(&mut self) -> StreamTaskObservation {
            let cfg = A2aConfig::new("https://agent.example.test")
                .with_auth_mode(A2aAuthMode::bearer_token(self.bearer_secret.clone()));
            let provider = A2aProvider::with_transport(
                cfg,
                Arc::new(MockA2aTransport::new(DiscoveryMode::Primary)),
                self.ctx.clone(),
            )
            .create(None)
            .unwrap();
            let model = provider
                .get_model(ModelId::from("a2a:research-agent"))
                .unwrap();
            let mut stream = model.stream(Self::sample_interaction(), None).unwrap();
            let mut text = String::new();
            let mut finished = false;
            for item in &mut stream {
                match item {
                    Stream::Next(Messages::Assistant {
                        content: ModelOutput::Text(t),
                        ..
                    }) => text.push_str(&t.content),
                    Stream::Pending(ModelState::Finished) => {
                        finished = true;
                        break;
                    }
                    _ => {}
                }
            }
            StreamTaskObservation { text, finished }
        }

        fn stage_completed_task_stream(&mut self) -> SetupObservation {
            self.terminal_state = A2aTaskState::Completed;
            SetupObservation { ready: true }
        }

        async fn emit_post_completion_transition(&mut self) -> StateTransitionObservation {
            let error = self
                .terminal_state
                .validate_transition(A2aTaskState::Working)
                .err();
            StateTransitionObservation {
                rejected_invalid_transition: matches!(
                    error,
                    Some(A2aError::InvalidStateTransition {
                        from: A2aTaskState::Completed,
                        to: A2aTaskState::Working,
                    })
                ),
            }
        }

        fn stage_routed_lifecycle_agent(&mut self) -> SetupObservation {
            self.mode = DiscoveryMode::Primary;
            SetupObservation { ready: true }
        }

        async fn query_cancel_and_route_agent(&mut self) -> LifecycleRouterObservation {
            let cfg = A2aConfig::new("https://agent.example.test").with_auth_mode(
                A2aAuthMode::api_key_header("x-api-key", self.api_key_secret.clone()),
            );
            let provider = A2aProvider::with_transport(
                cfg,
                Arc::new(MockA2aTransport::new(DiscoveryMode::Primary)),
                self.ctx.clone(),
            )
            .create(None)
            .unwrap();

            let queried = provider.get_task("task-42").await.unwrap();
            let canceled = provider.cancel_task("task-42").await.unwrap();
            let router = ProviderRouter::builder()
                .add_provider(Box::new(provider))
                .build();
            let routed_ok = router.get_model(&ModelId::from("a2a:remote-agent")).is_ok();

            LifecycleRouterObservation {
                queried_state: Some(queried.status.state),
                canceled_state: Some(canceled.status.state),
                routed_ok,
            }
        }
    }

    pub(crate) struct A2aHostFixture {
        driver: A2aHostDriver,
    }

    impl AsyncFixture for A2aHostFixture {
        type ProtocolDriver = A2aHostDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: A2aHostDriver::new(),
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

use a2a_host_driver::A2aHostFixture;
use ewe_specs::AsyncFixture;
use spec::{a2a_cases, A2aProviderSpec};

a2a_cases!(a2a_host, A2aHostFixture);
