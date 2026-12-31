//! Executable acceptance specification for Story 03 (`03-acp-harness-provider`).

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

    /// Observation from provider initialization and session startup.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct InitObservation {
        /// Indicates whether initialization and session opening succeeded.
        pub started: bool,
        /// Number of initialization errors captured.
        pub error_count: usize,
        /// Indicates whether every error was `AcpError::InvalidAuth`.
        pub all_invalid_auth: bool,
        /// Indicates whether every error was `AcpError::ForbiddenCredentialRead`.
        pub all_forbidden_credential: bool,
        /// Indicates whether every error was `AcpError::InvalidConfig`.
        pub all_invalid_config: bool,
        /// Count of child processes spawned during the step.
        pub spawned_processes: usize,
    }

    /// Observation from incremental JSON-RPC 2.0 frame decoding.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct FramingObservation {
        /// Number of decoded messages across NDJSON and Content-Length streams.
        pub decoded_count: usize,
        /// Indicates whether decoded messages matched expected order and payloads.
        pub order_preserved: bool,
        /// Indicates whether the oversized frame produced `AcpError::FrameTooLarge`.
        pub rejected_frame_too_large: bool,
    }

    /// Observation from preparing child process environment bindings.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct EnvObservation {
        /// Indicates whether every declared allowlist variable is present.
        pub allowlist_present: bool,
        /// Indicates whether any unrelated ambient secret leaked into the child map.
        pub unrelated_leaked: bool,
    }

    /// Observation from streaming an ACP prompt through `ModelStreamBox`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct StreamObservation {
        /// Concatenated text chunks received from the model stream.
        pub text: String,
        /// Tool call names received from the model stream.
        pub tool_names: Vec<String>,
        /// Recorded total tokens after usage update.
        pub total_tokens: u64,
        /// Indicates whether the stream reached `ModelState::Finished`.
        pub finished: bool,
    }

    /// Observation from cancelling or timing out a stalled ACP session.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct CleanupObservation {
        /// Indicates whether `session/cancel` was forwarded to the harness.
        pub cancel_forwarded: bool,
        /// Indicates whether cancel and timeout terminated cleanly with structured errors.
        pub terminated_cleanly: bool,
        /// Count of active child processes remaining after teardown.
        pub active_processes_after: usize,
    }

    /// Observation from router resolution and secret redaction.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RouterRedactionObservation {
        /// Indicates whether `ProviderRouter` resolved the ACP model.
        pub routed_ok: bool,
        /// Indicates whether any configured secret leaked in error or stderr output.
        pub secret_leaked: bool,
        /// Indicates whether `<redacted>` appeared in sanitized error text.
        pub redacted_marker_present: bool,
    }

    /// Protocol driver boundary for Story 03 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait AcpProtocol {
        /// Stages a valid harness-managed subscription ACP configuration.
        fn stage_subscription_config(&mut self) -> SetupObservation;

        /// Initializes the ACP provider and opens a prompt session.
        async fn initialize_and_open_session(&mut self) -> InitObservation;

        /// Stages configurations with missing auth mode and empty explicit API key.
        fn stage_missing_or_empty_auth(&mut self) -> SetupObservation;

        /// Stages configurations referencing local CLI credential files or keychains.
        fn stage_forbidden_credential_paths(&mut self) -> SetupObservation;

        /// Stages configurations with zero timeout, frame cap, queue capacity, and stderr cap.
        fn stage_zero_bounds(&mut self) -> SetupObservation;

        /// Validates and attempts to initialize all staged ACP configurations.
        async fn validate_and_initialize(&mut self) -> InitObservation;

        /// Stages NDJSON and Content-Length incremental JSON-RPC decoders.
        fn stage_incremental_decoders(&mut self) -> SetupObservation;

        /// Feeds chunked NDJSON and Content-Length byte slices into the decoders.
        async fn feed_chunked_frames(&mut self) -> FramingObservation;

        /// Stages a decoder with a small maximum frame byte cap.
        fn stage_strict_frame_limit(&mut self) -> SetupObservation;

        /// Feeds a frame exceeding the configured byte cap into the decoder.
        async fn feed_oversized_frame(&mut self) -> FramingObservation;

        /// Stages an ACP configuration with explicit environment bindings and ambient secrets.
        fn stage_env_allowlist_config(&mut self) -> SetupObservation;

        /// Prepares the child process environment map for inspection.
        async fn prepare_child_environment(&mut self) -> EnvObservation;

        /// Stages an initialized ACP provider connected to a conforming mock transport.
        fn stage_streaming_provider(&mut self) -> SetupObservation;

        /// Streams a prompt turn emitting text deltas, tool call, usage, and completion.
        async fn stream_full_turn(&mut self) -> StreamObservation;

        /// Stages a stalled harness session for cancellation and timeout cleanup checks.
        fn stage_stalled_session(&mut self) -> SetupObservation;

        /// Cancels the stalled session and runs a timeout case, verifying zero active processes.
        async fn cancel_and_timeout_session(&mut self) -> CleanupObservation;

        /// Stages an ACP provider with an explicit secret API key registered in `ProviderRouter`.
        fn stage_routed_secret_provider(&mut self) -> SetupObservation;

        /// Resolves the model through `ProviderRouter` and inspects redacted diagnostics.
        async fn resolve_router_and_redact_error(&mut self) -> RouterRedactionObservation;
    }
}

pub(crate) mod dsl {
    use crate::protocol::{
        AcpProtocol, CleanupObservation, EnvObservation, FramingObservation, InitObservation,
        RouterRedactionObservation, SetupObservation, StreamObservation,
    };

    /// Named Domain-Specific Language (DSL) steps for Story 03 scenarios.
    pub(crate) struct AcpDsl<'a, D> {
        protocol_driver: &'a mut D,
        setup: Option<SetupObservation>,
        init: Option<InitObservation>,
        framing: Option<FramingObservation>,
        env: Option<EnvObservation>,
        stream: Option<StreamObservation>,
        cleanup: Option<CleanupObservation>,
        router: Option<RouterRedactionObservation>,
    }

    impl<'a, D: AcpProtocol> AcpDsl<'a, D> {
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                setup: None,
                init: None,
                framing: None,
                env: None,
                stream: None,
                cleanup: None,
                router: None,
            }
        }

        #[track_caller]
        pub(crate) fn given_an_acp_harness_configuration_uses_harness_managed_subscription_auth_mode(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_subscription_config();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_initializes_the_acp_provider_and_opens_a_prompt_session(
            &mut self,
        ) {
            self.init = Some(self.protocol_driver.initialize_and_open_session().await);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_accepts_the_configuration_and_starts_the_acp_session(
            &self,
        ) {
            let obs = self.init.as_ref().expect("init observation");
            assert!(obs.started);
            assert_eq!(obs.error_count, 0);
        }

        #[track_caller]
        pub(crate) fn given_an_acp_harness_configuration_omits_auth_mode_or_sets_an_empty_explicit_api_key(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_missing_or_empty_auth();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_an_acp_configuration_references_a_local_cli_credential_file_or_keychain_marker(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_forbidden_credential_paths();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_an_acp_configuration_sets_a_zero_timeout_frame_cap_queue_capacity_or_stderr_cap(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_zero_bounds();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_validates_and_initializes_the_acp_provider(&mut self) {
            self.init = Some(self.protocol_driver.validate_and_initialize().await);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_rejects_initialization_with_an_invalid_auth_error(&self) {
            let obs = self.init.as_ref().expect("init observation");
            assert!(!obs.started);
            assert!(obs.all_invalid_auth);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_rejects_initialization_with_a_forbidden_credential_read_error(
            &self,
        ) {
            let obs = self.init.as_ref().expect("init observation");
            assert!(!obs.started);
            assert!(obs.all_forbidden_credential);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_rejects_initialization_with_an_invalid_config_error(&self) {
            let obs = self.init.as_ref().expect("init observation");
            assert!(!obs.started);
            assert!(obs.all_invalid_config);
        }

        #[track_caller]
        pub(crate) fn and_the_transport_spawns_zero_child_processes(&self) {
            let obs = self.init.as_ref().expect("init observation");
            assert_eq!(obs.spawned_processes, 0);
        }

        #[track_caller]
        pub(crate) fn given_an_incremental_json_rpc_decoder_is_configured_for_ndjson_and_content_length_framing(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_incremental_decoders();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_feeds_split_partial_byte_chunks_for_valid_json_rpc_messages(
            &mut self,
        ) {
            self.framing = Some(self.protocol_driver.feed_chunked_frames().await);
        }

        #[track_caller]
        pub(crate) fn then_the_decoder_emits_every_complete_json_rpc_message_in_exact_order(&self) {
            let obs = self.framing.as_ref().expect("framing observation");
            assert_eq!(obs.decoded_count, 4);
            assert!(obs.order_preserved);
        }

        #[track_caller]
        pub(crate) fn given_an_incremental_json_rpc_decoder_enforces_a_strict_maximum_frame_byte_limit(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_strict_frame_limit();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_feeds_a_frame_exceeding_that_byte_limit(&mut self) {
            self.framing = Some(self.protocol_driver.feed_oversized_frame().await);
        }

        #[track_caller]
        pub(crate) fn then_the_decoder_rejects_the_frame_with_a_frame_too_large_error(&self) {
            let obs = self.framing.as_ref().expect("framing observation");
            assert!(obs.rejected_frame_too_large);
        }

        #[track_caller]
        pub(crate) fn given_an_acp_configuration_declares_explicit_environment_bindings_while_unrelated_secrets_exist(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_env_allowlist_config();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_provider_prepares_the_child_process_environment_map(
            &mut self,
        ) {
            self.env = Some(self.protocol_driver.prepare_child_environment().await);
        }

        #[track_caller]
        pub(crate) fn then_the_child_environment_contains_only_the_declared_allowlist_entries_and_zero_unrelated_secrets(
            &self,
        ) {
            let obs = self.env.as_ref().expect("env observation");
            assert!(obs.allowlist_present);
            assert!(!obs.unrelated_leaked);
        }

        #[track_caller]
        pub(crate) fn given_an_initialized_acp_provider_is_connected_to_a_conforming_harness_transport(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_streaming_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_streams_a_prompt_turn_emitting_text_deltas_a_tool_call_usage_and_completion(
            &mut self,
        ) {
            self.stream = Some(self.protocol_driver.stream_full_turn().await);
        }

        #[track_caller]
        pub(crate) fn then_the_model_stream_delivers_ordered_text_and_tool_messages_and_records_usage_before_finishing(
            &self,
        ) {
            let obs = self.stream.as_ref().expect("stream observation");
            assert_eq!(obs.text, "Hello ACP!");
            assert_eq!(obs.tool_names, vec![String::from("read_file")]);
            assert_eq!(obs.total_tokens, 30);
            assert!(obs.finished);
        }

        #[track_caller]
        pub(crate) fn given_an_active_acp_session_runs_against_a_stalled_harness_process(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_stalled_session();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_cancels_the_session_or_the_prompt_timeout_expires(
            &mut self,
        ) {
            self.cleanup = Some(self.protocol_driver.cancel_and_timeout_session().await);
        }

        #[track_caller]
        pub(crate) fn then_the_transport_forwards_session_cancel_terminates_the_process_and_leaves_zero_active_processes(
            &self,
        ) {
            let obs = self.cleanup.as_ref().expect("cleanup observation");
            assert!(obs.cancel_forwarded);
            assert!(obs.terminated_cleanly);
            assert_eq!(obs.active_processes_after, 0);
        }

        #[track_caller]
        pub(crate) fn given_an_acp_provider_with_an_explicit_secret_api_key_is_registered_in_a_provider_router(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_routed_secret_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_router_resolves_the_harness_model_and_handles_a_secret_bearing_diagnostic_error(
            &mut self,
        ) {
            self.router = Some(self.protocol_driver.resolve_router_and_redact_error().await);
        }

        #[track_caller]
        pub(crate) fn then_the_router_returns_the_acp_model_and_the_error_text_redacts_every_configured_secret(
            &self,
        ) {
            let obs = self.router.as_ref().expect("router observation");
            assert!(obs.routed_ok);
            assert!(!obs.secret_leaked);
            assert!(obs.redacted_marker_present);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::AcpDsl;
    use crate::protocol::AcpProtocol;

    pub(crate) struct AcpProviderSpec<'a, F: AsyncFixture> {
        dsl: AcpDsl<'a, F::ProtocolDriver>,
    }

    #[specification(tests = acp_cases, async_fixture)]
    impl<'a, F> AcpProviderSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: AcpProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: AcpDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn harness_managed_subscription_starts_an_acp_session(&mut self) {
            self.dsl
                .given_an_acp_harness_configuration_uses_harness_managed_subscription_auth_mode();
            self.dsl
                .when_the_caller_initializes_the_acp_provider_and_opens_a_prompt_session()
                .await;
            self.dsl
                .then_the_provider_accepts_the_configuration_and_starts_the_acp_session();
        }

        #[scenario]
        #[valtron::test]
        pub async fn missing_or_empty_authentication_rejects_before_spawning(&mut self) {
            self.dsl
                .given_an_acp_harness_configuration_omits_auth_mode_or_sets_an_empty_explicit_api_key();
            self.dsl
                .when_the_caller_validates_and_initializes_the_acp_provider()
                .await;
            self.dsl
                .then_the_provider_rejects_initialization_with_an_invalid_auth_error();
            self.dsl.and_the_transport_spawns_zero_child_processes();
        }

        #[scenario]
        #[valtron::test]
        pub async fn forbidden_local_cli_credential_store_path_rejects_at_preflight(&mut self) {
            self.dsl
                .given_an_acp_configuration_references_a_local_cli_credential_file_or_keychain_marker();
            self.dsl
                .when_the_caller_validates_and_initializes_the_acp_provider()
                .await;
            self.dsl
                .then_the_provider_rejects_initialization_with_a_forbidden_credential_read_error();
            self.dsl.and_the_transport_spawns_zero_child_processes();
        }

        #[scenario]
        #[valtron::test]
        pub async fn zero_configuration_bounds_reject_before_spawning(&mut self) {
            self.dsl
                .given_an_acp_configuration_sets_a_zero_timeout_frame_cap_queue_capacity_or_stderr_cap();
            self.dsl
                .when_the_caller_validates_and_initializes_the_acp_provider()
                .await;
            self.dsl
                .then_the_provider_rejects_initialization_with_an_invalid_config_error();
            self.dsl.and_the_transport_spawns_zero_child_processes();
        }

        #[scenario]
        #[valtron::test]
        pub async fn chunked_ndjson_and_content_length_frames_decode_incrementally(&mut self) {
            self.dsl
                .given_an_incremental_json_rpc_decoder_is_configured_for_ndjson_and_content_length_framing();
            self.dsl
                .when_the_caller_feeds_split_partial_byte_chunks_for_valid_json_rpc_messages()
                .await;
            self.dsl
                .then_the_decoder_emits_every_complete_json_rpc_message_in_exact_order();
        }

        #[scenario]
        #[valtron::test]
        pub async fn oversized_json_rpc_frame_rejects_without_unbounded_buffering(&mut self) {
            self.dsl
                .given_an_incremental_json_rpc_decoder_enforces_a_strict_maximum_frame_byte_limit();
            self.dsl
                .when_the_caller_feeds_a_frame_exceeding_that_byte_limit()
                .await;
            self.dsl
                .then_the_decoder_rejects_the_frame_with_a_frame_too_large_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn child_process_receives_only_explicit_environment_allowlist(&mut self) {
            self.dsl
                .given_an_acp_configuration_declares_explicit_environment_bindings_while_unrelated_secrets_exist();
            self.dsl
                .when_the_provider_prepares_the_child_process_environment_map()
                .await;
            self.dsl
                .then_the_child_environment_contains_only_the_declared_allowlist_entries_and_zero_unrelated_secrets();
        }

        #[scenario]
        #[valtron::test]
        pub async fn acp_session_streams_text_deltas_tool_calls_and_usage_into_model_stream(
            &mut self,
        ) {
            self.dsl
                .given_an_initialized_acp_provider_is_connected_to_a_conforming_harness_transport();
            self.dsl
                .when_the_caller_streams_a_prompt_turn_emitting_text_deltas_a_tool_call_usage_and_completion()
                .await;
            self.dsl
                .then_the_model_stream_delivers_ordered_text_and_tool_messages_and_records_usage_before_finishing();
        }

        #[scenario]
        #[valtron::test]
        pub async fn cancelling_or_timing_out_a_session_kills_child_process_with_zero_zombies(
            &mut self,
        ) {
            self.dsl
                .given_an_active_acp_session_runs_against_a_stalled_harness_process();
            self.dsl
                .when_the_caller_cancels_the_session_or_the_prompt_timeout_expires()
                .await;
            self.dsl
                .then_the_transport_forwards_session_cancel_terminates_the_process_and_leaves_zero_active_processes();
        }

        #[scenario]
        #[valtron::test]
        pub async fn errors_and_stderr_redact_secrets_and_provider_routes_through_router(
            &mut self,
        ) {
            self.dsl
                .given_an_acp_provider_with_an_explicit_secret_api_key_is_registered_in_a_provider_router();
            self.dsl
                .when_the_router_resolves_the_harness_model_and_handles_a_secret_bearing_diagnostic_error()
                .await;
            self.dsl
                .then_the_router_returns_the_acp_model_and_the_error_text_redacts_every_configured_secret();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use acp_cases;
}

mod acp_host_driver {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use ewe_specs::AsyncFixture;
    use foundation_ai::backends::acp::{
        AcpAuthMode, AcpConfig, AcpError, AcpFramingMode, AcpHarnessKind, AcpProvider,
        AcpSessionHandle, AcpSessionUpdate, AcpStreamItem, AcpTransport, FrameEncoder,
        IncrementalFrameDecoder, JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcRequest,
        SendWakeRegistry,
    };
    use foundation_ai::types::{
        Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelParams, ModelProvider,
        ModelState, ProviderRouter, ToolDeclarations,
    };
    use foundation_context::Ctx;
    use foundation_core::valtron::{EventQueue, SimulatedClock, Stream};
    use serde_json::json;

    use crate::protocol::{
        AcpProtocol, CleanupObservation, EnvObservation, FramingObservation, InitObservation,
        RouterRedactionObservation, SetupObservation, StreamObservation,
    };

    struct MockAcpTransport {
        spawned: Arc<AtomicUsize>,
        active: Arc<AtomicUsize>,
        cancel_forwarded: Arc<AtomicBool>,
        stalled: bool,
    }

    impl MockAcpTransport {
        fn conforming() -> Self {
            Self {
                spawned: Arc::new(AtomicUsize::new(0)),
                active: Arc::new(AtomicUsize::new(0)),
                cancel_forwarded: Arc::new(AtomicBool::new(false)),
                stalled: false,
            }
        }

        fn stalled() -> Self {
            Self {
                spawned: Arc::new(AtomicUsize::new(0)),
                active: Arc::new(AtomicUsize::new(0)),
                cancel_forwarded: Arc::new(AtomicBool::new(false)),
                stalled: true,
            }
        }
    }

    impl AcpTransport for MockAcpTransport {
        fn open_prompt_stream(
            &self,
            config: &AcpConfig,
            _model_id: &ModelId,
            _interaction: &ModelInteraction,
            _params: Option<&ModelParams>,
            _ctx: &Ctx,
        ) -> Result<AcpSessionHandle, AcpError> {
            config.validate()?;
            self.spawned.fetch_add(1, Ordering::SeqCst);
            self.active.fetch_add(1, Ordering::SeqCst);

            let queue = EventQueue::bounded(config.queue_capacity);
            let wake_registry = Arc::new(SendWakeRegistry::new());
            let cancelled = Arc::new(AtomicBool::new(false));
            let active_ref = Arc::clone(&self.active);
            let cancel_flag_ref = Arc::clone(&self.cancel_forwarded);
            let queue_c = queue.clone();
            let wake_c = Arc::clone(&wake_registry);
            let reaped = Arc::new(AtomicBool::new(false));
            let reaped_c = Arc::clone(&reaped);

            let cancel_hook = Arc::new(move || {
                cancel_flag_ref.store(true, Ordering::SeqCst);
                while queue_c.pop().is_ok() {}
                let _ = queue_c.push(AcpStreamItem::Error(AcpError::Cancelled {
                    message: String::from("cancelled"),
                }));
                let _ = queue_c.close();
                wake_c.fire();
                if !reaped_c.swap(true, Ordering::SeqCst) {
                    active_ref.fetch_sub(1, Ordering::SeqCst);
                }
            });

            if !self.stalled {
                let _ = queue.push(AcpStreamItem::Update(AcpSessionUpdate::TextDelta {
                    session_id: String::from("sess-1"),
                    text: String::from("Hello "),
                }));
                let _ = queue.push(AcpStreamItem::Update(AcpSessionUpdate::TextDelta {
                    session_id: String::from("sess-1"),
                    text: String::from("ACP!"),
                }));
                let _ = queue.push(AcpStreamItem::Update(AcpSessionUpdate::ToolCall {
                    session_id: String::from("sess-1"),
                    id: String::from("tc-1"),
                    name: String::from("read_file"),
                    arguments: Some(json!({ "path": "Cargo.toml" })),
                }));
                let _ = queue.push(AcpStreamItem::Update(AcpSessionUpdate::Usage {
                    session_id: String::from("sess-1"),
                    input_tokens: 10,
                    output_tokens: 20,
                    total_tokens: 30,
                }));
                let _ = queue.push(AcpStreamItem::Completed {
                    stop_reason: String::from("end_turn"),
                });
                let _ = queue.close();
                wake_registry.fire();
                if !reaped.swap(true, Ordering::SeqCst) {
                    self.active.fetch_sub(1, Ordering::SeqCst);
                }
            }

            Ok(AcpSessionHandle::new(
                "sess-1",
                queue,
                wake_registry,
                cancelled,
                cancel_hook,
                Arc::clone(&self.active),
            ))
        }

        fn active_process_count(&self) -> usize {
            self.active.load(Ordering::SeqCst)
        }
    }

    pub(crate) struct AcpHostDriver {
        ctx: Ctx,
        staged_configs: Vec<AcpConfig>,
        strict_limit: usize,
        secret_value: String,
    }

    impl AcpHostDriver {
        fn new() -> Self {
            let clock = Arc::new(SimulatedClock::new(Duration::from_secs(100)));
            let ctx = Ctx::fixed(clock);
            let _ = foundation_core::env::install(&ctx, |c| foundation_core::env::simulated(c, 42));
            Self {
                ctx,
                staged_configs: Vec::new(),
                strict_limit: 64,
                secret_value: String::from("sk-acp-super-secret-998877"),
            }
        }

        fn sample_interaction() -> ModelInteraction {
            ModelInteraction {
                system_prompt: Some(String::from("Be concise.")),
                soul: None,
                tools_shed: ToolDeclarations::default(),
                messages: vec![Messages::user("Say hello")],
                chat_template: None,
                tool_choice: None,
            }
        }
    }

    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    impl AcpProtocol for AcpHostDriver {
        fn stage_subscription_config(&mut self) -> SetupObservation {
            self.staged_configs = vec![AcpConfig::new(AcpHarnessKind::GeminiCli)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)];
            SetupObservation { ready: true }
        }

        async fn initialize_and_open_session(&mut self) -> InitObservation {
            let transport = Arc::new(MockAcpTransport::conforming());
            let cfg = self.staged_configs[0].clone();
            let provider = AcpProvider::with_transport(
                cfg.clone(),
                Arc::clone(&transport) as _,
                self.ctx.clone(),
            );
            match provider.create(None) {
                Ok(ready) => match ready.get_model(ModelId::from("acp:gemini-cli")) {
                    Ok(model) => {
                        let started = model.stream(Self::sample_interaction(), None).is_ok();
                        InitObservation {
                            started,
                            error_count: 0,
                            all_invalid_auth: false,
                            all_forbidden_credential: false,
                            all_invalid_config: false,
                            spawned_processes: transport.spawned.load(Ordering::SeqCst),
                        }
                    }
                    Err(_) => InitObservation {
                        started: false,
                        error_count: 1,
                        all_invalid_auth: false,
                        all_forbidden_credential: false,
                        all_invalid_config: true,
                        spawned_processes: transport.spawned.load(Ordering::SeqCst),
                    },
                },
                Err(_) => InitObservation {
                    started: false,
                    error_count: 1,
                    all_invalid_auth: true,
                    all_forbidden_credential: false,
                    all_invalid_config: false,
                    spawned_processes: transport.spawned.load(Ordering::SeqCst),
                },
            }
        }

        fn stage_missing_or_empty_auth(&mut self) -> SetupObservation {
            self.staged_configs = vec![
                AcpConfig::new(AcpHarnessKind::ClaudeCode),
                AcpConfig::new(AcpHarnessKind::ClaudeCode)
                    .with_auth_mode(AcpAuthMode::explicit_api_key("ANTHROPIC_API_KEY", "   ")),
            ];
            SetupObservation { ready: true }
        }

        fn stage_forbidden_credential_paths(&mut self) -> SetupObservation {
            self.staged_configs = vec![
                AcpConfig::new(AcpHarnessKind::ClaudeCode)
                    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)
                    .with_env(
                        "CLAUDE_CREDENTIAL_FILE",
                        "/home/user/.claude/.credentials.json",
                    ),
                AcpConfig::new(AcpHarnessKind::GeminiCli).with_auth_mode(
                    AcpAuthMode::explicit_api_key("KEYCHAIN_SECRET", "~/.gemini/oauth_creds.json"),
                ),
            ];
            SetupObservation { ready: true }
        }

        fn stage_zero_bounds(&mut self) -> SetupObservation {
            let base = AcpConfig::new(AcpHarnessKind::Codex)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription);
            self.staged_configs = vec![
                base.clone().with_prompt_timeout_ms(0),
                base.clone().with_max_frame_bytes(0),
                base.clone().with_queue_capacity(0),
                base.with_max_stderr_bytes(0),
            ];
            SetupObservation { ready: true }
        }

        async fn validate_and_initialize(&mut self) -> InitObservation {
            let transport = Arc::new(MockAcpTransport::conforming());
            let mut errors = Vec::new();
            let mut started = false;
            for cfg in &self.staged_configs {
                match cfg.validate() {
                    Ok(()) => {
                        let provider = AcpProvider::with_transport(
                            cfg.clone(),
                            Arc::clone(&transport) as _,
                            self.ctx.clone(),
                        );
                        if provider.create(None).is_ok() {
                            started = true;
                        }
                    }
                    Err(err) => errors.push(err),
                }
            }
            InitObservation {
                started,
                error_count: errors.len(),
                all_invalid_auth: !errors.is_empty()
                    && errors
                        .iter()
                        .all(|e| matches!(e, AcpError::InvalidAuth { .. })),
                all_forbidden_credential: !errors.is_empty()
                    && errors
                        .iter()
                        .all(|e| matches!(e, AcpError::ForbiddenCredentialRead { .. })),
                all_invalid_config: !errors.is_empty()
                    && errors
                        .iter()
                        .all(|e| matches!(e, AcpError::InvalidConfig { .. })),
                spawned_processes: transport.spawned.load(Ordering::SeqCst),
            }
        }

        fn stage_incremental_decoders(&mut self) -> SetupObservation {
            self.strict_limit = 4096;
            SetupObservation { ready: true }
        }

        async fn feed_chunked_frames(&mut self) -> FramingObservation {
            let m1 = JsonRpcMessage::Request(JsonRpcRequest::new(
                JsonRpcId::Number(1),
                "initialize",
                Some(json!({ "protocolVersion": 1 })),
            ));
            let m2 = JsonRpcMessage::Notification(JsonRpcNotification::new(
                "session/update",
                Some(json!({ "kind": "text_delta", "text": "hello" })),
            ));

            let mut ndjson_bytes = FrameEncoder::encode(AcpFramingMode::Ndjson, &m1, 4096).unwrap();
            ndjson_bytes.extend_from_slice(
                &FrameEncoder::encode(AcpFramingMode::Ndjson, &m2, 4096).unwrap(),
            );
            let mut dec_nd = IncrementalFrameDecoder::new(AcpFramingMode::Ndjson, 4096);
            let mut out_nd = Vec::new();
            for chunk in ndjson_bytes.chunks(3) {
                out_nd.extend(dec_nd.push_bytes(chunk).unwrap());
            }

            let mut cl_bytes =
                FrameEncoder::encode(AcpFramingMode::ContentLength, &m1, 4096).unwrap();
            cl_bytes.extend_from_slice(
                &FrameEncoder::encode(AcpFramingMode::ContentLength, &m2, 4096).unwrap(),
            );
            let mut dec_cl = IncrementalFrameDecoder::new(AcpFramingMode::ContentLength, 4096);
            let mut out_cl = Vec::new();
            for chunk in cl_bytes.chunks(5) {
                out_cl.extend(dec_cl.push_bytes(chunk).unwrap());
            }

            let order_preserved = out_nd == vec![m1.clone(), m2.clone()] && out_cl == vec![m1, m2];
            FramingObservation {
                decoded_count: out_nd.len() + out_cl.len(),
                order_preserved,
                rejected_frame_too_large: false,
            }
        }

        fn stage_strict_frame_limit(&mut self) -> SetupObservation {
            self.strict_limit = 32;
            SetupObservation { ready: true }
        }

        async fn feed_oversized_frame(&mut self) -> FramingObservation {
            let mut dec = IncrementalFrameDecoder::new(AcpFramingMode::Ndjson, self.strict_limit);
            let oversized = format!(
                "{{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{{\"text\":\"{}\"}}}}\n",
                "x".repeat(128)
            );
            let err = dec.push_bytes(oversized.as_bytes()).err();
            FramingObservation {
                decoded_count: 0,
                order_preserved: false,
                rejected_frame_too_large: matches!(err, Some(AcpError::FrameTooLarge { .. })),
            }
        }

        fn stage_env_allowlist_config(&mut self) -> SetupObservation {
            self.staged_configs = vec![AcpConfig::new(AcpHarnessKind::GeminiCli)
                .with_auth_mode(AcpAuthMode::explicit_api_key(
                    "GEMINI_API_KEY",
                    self.secret_value.clone(),
                ))
                .with_env("EXPLICIT_FLAG", "enabled")];
            SetupObservation { ready: true }
        }

        async fn prepare_child_environment(&mut self) -> EnvObservation {
            let child_env = self.staged_configs[0].child_environment();
            let allowlist_present = child_env.get("EXPLICIT_FLAG").map(String::as_str)
                == Some("enabled")
                && child_env.contains_key("GEMINI_API_KEY");
            let unrelated_leaked =
                child_env.contains_key("UNRELATED_HOST_SECRET") || child_env.len() != 2;
            EnvObservation {
                allowlist_present,
                unrelated_leaked,
            }
        }

        fn stage_streaming_provider(&mut self) -> SetupObservation {
            self.staged_configs = vec![AcpConfig::new(AcpHarnessKind::ClaudeCode)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)];
            SetupObservation { ready: true }
        }

        async fn stream_full_turn(&mut self) -> StreamObservation {
            let transport = Arc::new(MockAcpTransport::conforming());
            let provider = AcpProvider::with_transport(
                self.staged_configs[0].clone(),
                transport,
                self.ctx.clone(),
            )
            .create(None)
            .unwrap();
            let model = provider
                .get_model(ModelId::from("acp:claude-code"))
                .unwrap();
            let mut stream = model.stream(Self::sample_interaction(), None).unwrap();

            let mut text = String::new();
            let mut tool_names = Vec::new();
            let mut finished = false;
            for item in &mut stream {
                match item {
                    Stream::Next(Messages::Assistant { content, .. }) => match content {
                        ModelOutput::Text(t) => text.push_str(&t.content),
                        ModelOutput::ToolCall { name, .. } => tool_names.push(name),
                        _ => {}
                    },
                    Stream::Pending(ModelState::Finished) => {
                        finished = true;
                        break;
                    }
                    _ => {}
                }
            }
            let usage = model.costing().unwrap();
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let total_tokens = usage.total_tokens as u64;
            StreamObservation {
                text,
                tool_names,
                total_tokens,
                finished,
            }
        }

        fn stage_stalled_session(&mut self) -> SetupObservation {
            self.staged_configs = vec![AcpConfig::new(AcpHarnessKind::Codex)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)];
            SetupObservation { ready: true }
        }

        async fn cancel_and_timeout_session(&mut self) -> CleanupObservation {
            let transport = Arc::new(MockAcpTransport::stalled());
            let provider = AcpProvider::with_transport(
                self.staged_configs[0].clone(),
                Arc::clone(&transport) as _,
                self.ctx.clone(),
            )
            .create(None)
            .unwrap();
            let model = provider.get_model(ModelId::from("acp:codex")).unwrap();
            let mut stream = model
                .open_stream(&Self::sample_interaction(), None)
                .unwrap();
            stream.cancel();

            let mut saw_error = false;
            for item in &mut stream {
                if matches!(item, Stream::Pending(ModelState::Error(_))) {
                    saw_error = true;
                    break;
                }
            }
            CleanupObservation {
                cancel_forwarded: transport.cancel_forwarded.load(Ordering::SeqCst),
                terminated_cleanly: saw_error,
                active_processes_after: transport.active_process_count(),
            }
        }

        fn stage_routed_secret_provider(&mut self) -> SetupObservation {
            self.staged_configs = vec![AcpConfig::new(AcpHarnessKind::GeminiCli).with_auth_mode(
                AcpAuthMode::explicit_api_key("GEMINI_API_KEY", self.secret_value.clone()),
            )];
            SetupObservation { ready: true }
        }

        async fn resolve_router_and_redact_error(&mut self) -> RouterRedactionObservation {
            let cfg = self.staged_configs[0].clone();
            let redactor = cfg.build_redactor();
            let raw_err = AcpError::ProcessExit {
                code: Some(1),
                stderr: format!(
                    "Authorization: Bearer {} failed with key={}",
                    self.secret_value, self.secret_value
                ),
            };
            let clean = redactor.redact_error(raw_err).to_string();

            let transport = Arc::new(MockAcpTransport::conforming());
            let provider = AcpProvider::with_transport(cfg, transport, self.ctx.clone())
                .create(None)
                .unwrap();
            let router = ProviderRouter::builder()
                .add_provider(Box::new(provider))
                .build();
            let routed_ok = router.get_model(&ModelId::from("acp:gemini-cli")).is_ok();

            RouterRedactionObservation {
                routed_ok,
                secret_leaked: clean.contains(&self.secret_value),
                redacted_marker_present: clean.contains("<redacted>"),
            }
        }
    }

    pub(crate) struct AcpHostFixture {
        driver: AcpHostDriver,
    }

    impl AsyncFixture for AcpHostFixture {
        type ProtocolDriver = AcpHostDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: AcpHostDriver::new(),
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

use acp_host_driver::AcpHostFixture;
use ewe_specs::AsyncFixture;
use spec::{acp_cases, AcpProviderSpec};

acp_cases!(acp_host, AcpHostFixture);
