//! Executable acceptance specification for Story 05 (`05-auth-compliance-and-router-presets`).
//!
//! Verifies all eight Story 05 Gherkin scenarios across `AuthPreflightValidator`,
//! `ProtocolRouterBuilder`, and `MultiLayerRouterBuilder` using Valtron async tests.

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) mod protocol {
    use foundation_ai::backends::compliance::ProviderLayer;

    /// Observation returned by setup steps.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SetupObservation {
        /// Indicates whether the scenario precondition is ready.
        pub ready: bool,
    }

    /// Observation from validating compliant descriptors across all three layers.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ThreeLayerApprovalObservation {
        /// Distinct architectural layers approved by preflight.
        pub approved_layers: Vec<ProviderLayer>,
        /// Total number of approved verdicts.
        pub verdict_count: usize,
        /// Confirms zero CLI credential store access was verified.
        pub zero_cli_verified: bool,
    }

    /// Observation from rejecting missing and empty authentication descriptors.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MissingAndEmptyAuthObservation {
        /// Indicates whether missing auth produced `MissingAuthentication`.
        pub missing_rejected: bool,
        /// Indicates whether empty secrets across layers produced `EmptyCredential`.
        pub all_empty_rejected: bool,
    }

    /// Observation from rejecting local CLI credential store and keychain origins.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ForbiddenOriginObservation {
        /// Count of tested local CLI and keychain origins.
        pub tested_count: usize,
        /// Count rejected with `ForbiddenCredentialOrigin`.
        pub rejected_count: usize,
    }

    /// Observation from rejecting mismatched layer and authentication pairs.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MismatchObservation {
        /// Count of tested mismatched pairs.
        pub tested: usize,
        /// Count rejected with `LayerAuthMismatch`.
        pub mismatched: usize,
        /// Count of captured sample mismatched authentication kinds.
        pub samples: usize,
    }

    /// Observation from testing A2A unauthenticated execution vs public discovery opt-in.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct A2aUnauthObservation {
        /// Indicates whether remote task execution rejected `A2aAuthMode::None`.
        pub execution_rejected: bool,
        /// Indicates whether unopted public discovery rejected `A2aAuthMode::None`.
        pub unopted_discovery_rejected: bool,
        /// Indicates whether explicitly opted-in discovery succeeded.
        pub opted_in_discovery_approved: bool,
    }

    /// Observation from checking secret redaction across compliance errors and diagnostics.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SecretRedactionObservation {
        /// Indicates whether any raw secret leaked into `Display` or `Debug` output.
        pub secret_leaked: bool,
        /// Indicates whether sanitized messages contained `<redacted>`.
        pub redaction_marker_present: bool,
    }

    /// Observation from building fail-closed protocol routers in `foundation_ai`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ProtocolRouterObservation {
        /// Indicates whether the compliant ACP + A2A protocol router built cleanly.
        pub valid_built: bool,
        /// Confirms audit approved both ACP and A2A layers.
        pub audit_covers_acp_and_a2a: bool,
        /// Indicates whether invalid ACP and unauthenticated A2A builds failed closed.
        pub invalid_failed_closed: bool,
    }

    /// Observation from auditing and building preset multi-layer routers across all three layers.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MultiLayerRouterObservation {
        /// Indicates whether incomplete `FullThreeLayer` preset rejected fail-closed.
        pub incomplete_preset_rejected: bool,
        /// Indicates whether an unconfigured JS SDK provider rejected fail-closed.
        pub unconfigured_js_rejected: bool,
        /// Indicates whether the complete three-layer router built with an approved audit.
        pub full_three_layer_built: bool,
        /// Count of distinct models resolved across JS SDK, ACP, and A2A layers.
        pub resolved_models: usize,
    }

    /// Protocol driver boundary for Story 05 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait ComplianceRouterProtocol {
        /// Stages explicit valid descriptors across JS SDK, ACP, and A2A layers.
        fn stage_valid_three_layer_descriptors(&mut self) -> SetupObservation;

        /// Runs `AuthPreflightValidator::validate_all` across all three staged descriptors.
        async fn validate_three_layer_descriptors(&mut self) -> ThreeLayerApprovalObservation;

        /// Stages missing authentication and empty secret descriptors.
        fn stage_missing_and_empty_descriptors(&mut self) -> SetupObservation;

        /// Runs `AuthPreflightValidator::validate` on each invalid descriptor.
        async fn validate_missing_and_empty_descriptors(
            &mut self,
        ) -> MissingAndEmptyAuthObservation;

        /// Stages descriptors referencing local CLI credential stores and OS keychains.
        fn stage_forbidden_cli_and_keychain_origins(&mut self) -> SetupObservation;

        /// Runs `AuthPreflightValidator::validate` on every staged forbidden origin.
        async fn validate_forbidden_cli_origins(&mut self) -> ForbiddenOriginObservation;

        /// Stages mismatched `(ProviderLayer, ComplianceAuthKind)` pairs across all layers.
        fn stage_mismatched_layer_auth_pairs(&mut self) -> SetupObservation;

        /// Runs `AuthPreflightValidator::validate` on all mismatched pairs.
        async fn validate_mismatched_layer_auth_pairs(&mut self) -> MismatchObservation;

        /// Stages a remote A2A descriptor configured with `A2aAuthMode::None`.
        fn stage_a2a_unauthenticated_descriptor(&mut self) -> SetupObservation;

        /// Checks preflight for execution, unopted discovery, and opted-in discovery.
        async fn evaluate_a2a_unauthenticated_modes(&mut self) -> A2aUnauthObservation;

        /// Stages provider configurations containing secret keys, bearer tokens, and forbidden paths.
        fn stage_secret_bearing_configurations(&mut self) -> SetupObservation;

        /// Triggers compliance failures and message sanitization to verify zero secret leakage.
        async fn inspect_compliance_error_redaction(&mut self) -> SecretRedactionObservation;

        /// Stages valid and invalid ACP and A2A providers for `ProtocolRouterBuilder`.
        fn stage_protocol_router_providers(&mut self) -> SetupObservation;

        /// Builds valid and invalid protocol routers to verify fail-closed enforcement.
        async fn build_and_verify_protocol_routers(&mut self) -> ProtocolRouterObservation;

        /// Stages JS SDK, ACP, and A2A providers for `MultiLayerRouterBuilder`.
        fn stage_multi_layer_providers(&mut self) -> SetupObservation;

        /// Audits and builds preset routers and resolves models across all three layers.
        async fn audit_build_and_route_multi_layer(&mut self) -> MultiLayerRouterObservation;
    }
}

pub(crate) mod dsl {
    use foundation_ai::backends::compliance::ProviderLayer;

    use crate::protocol::{
        A2aUnauthObservation, ComplianceRouterProtocol, ForbiddenOriginObservation,
        MismatchObservation, MissingAndEmptyAuthObservation, MultiLayerRouterObservation,
        ProtocolRouterObservation, SecretRedactionObservation, SetupObservation,
        ThreeLayerApprovalObservation,
    };

    /// Story 05 Domain-Specific Language (DSL) owning scenario assertions.
    pub(crate) struct ComplianceRouterDsl<'a, D> {
        driver: &'a mut D,
        setup: Option<SetupObservation>,
        approval: Option<ThreeLayerApprovalObservation>,
        missing_empty: Option<MissingAndEmptyAuthObservation>,
        forbidden: Option<ForbiddenOriginObservation>,
        mismatch: Option<MismatchObservation>,
        a2a_unauth: Option<A2aUnauthObservation>,
        redaction: Option<SecretRedactionObservation>,
        acp_a2a_router: Option<ProtocolRouterObservation>,
        multi_layer: Option<MultiLayerRouterObservation>,
    }

    impl<'a, D: ComplianceRouterProtocol> ComplianceRouterDsl<'a, D> {
        pub fn new(driver: &'a mut D) -> Self {
            Self {
                driver,
                setup: None,
                approval: None,
                missing_empty: None,
                forbidden: None,
                mismatch: None,
                a2a_unauth: None,
                redaction: None,
                acp_a2a_router: None,
                multi_layer: None,
            }
        }

        pub fn given_explicit_authentication_descriptors_for_js_sdk_acp_harness_and_a2a_remote_agent_layers(
            &mut self,
        ) {
            let obs = self.driver.stage_valid_three_layer_descriptors();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_validates_all_three_descriptors_through_the_authentication_preflight_validator(
            &mut self,
        ) {
            self.approval = Some(self.driver.validate_three_layer_descriptors().await);
        }

        pub fn then_preflight_validation_approves_every_layer_with_zero_cli_credential_store_access(
            &self,
        ) {
            let obs = self.approval.as_ref().expect("approval observation");
            assert_eq!(obs.verdict_count, 3);
            assert!(obs.zero_cli_verified);
            assert_eq!(
                obs.approved_layers,
                vec![
                    ProviderLayer::JsSdk,
                    ProviderLayer::AcpHarness,
                    ProviderLayer::A2aRemoteAgent,
                ]
            );
        }

        pub fn given_provider_descriptors_with_missing_authentication_and_empty_secret_values(
            &mut self,
        ) {
            let obs = self.driver.stage_missing_and_empty_descriptors();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_runs_authentication_preflight_validation_on_each_invalid_descriptor(
            &mut self,
        ) {
            self.missing_empty = Some(self.driver.validate_missing_and_empty_descriptors().await);
        }

        pub fn then_preflight_validation_rejects_missing_and_empty_credentials_before_registration(
            &self,
        ) {
            let obs = self
                .missing_empty
                .as_ref()
                .expect("missing/empty observation");
            assert!(obs.missing_rejected);
            assert!(obs.all_empty_rejected);
        }

        pub fn given_provider_descriptors_referencing_local_cli_credential_files_and_operating_system_keychains(
            &mut self,
        ) {
            let obs = self.driver.stage_forbidden_cli_and_keychain_origins();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_runs_authentication_preflight_validation_on_those_credential_origins(
            &mut self,
        ) {
            self.forbidden = Some(self.driver.validate_forbidden_cli_origins().await);
        }

        pub fn then_preflight_validation_rejects_every_local_cli_store_and_keychain_origin_with_a_forbidden_origin_error(
            &self,
        ) {
            let obs = self.forbidden.as_ref().expect("forbidden observation");
            assert!(obs.tested_count >= 5);
            assert_eq!(obs.rejected_count, obs.tested_count);
        }

        pub fn given_provider_descriptors_pairing_each_architectural_layer_with_an_authentication_kind_from_another_layer(
            &mut self,
        ) {
            let obs = self.driver.stage_mismatched_layer_auth_pairs();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_validates_the_mismatched_layer_and_authentication_descriptors(
            &mut self,
        ) {
            self.mismatch = Some(self.driver.validate_mismatched_layer_auth_pairs().await);
        }

        pub fn then_preflight_validation_rejects_every_mismatched_pair_with_a_layer_auth_mismatch_error(
            &self,
        ) {
            let obs = self.mismatch.as_ref().expect("mismatch observation");
            assert!(obs.tested >= 6);
            assert_eq!(obs.mismatched, obs.tested);
            assert!(obs.samples >= 6);
        }

        pub fn given_a_remote_a2a_agent_descriptor_using_unauthenticated_public_discovery_mode(
            &mut self,
        ) {
            let obs = self.driver.stage_a2a_unauthenticated_descriptor();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_checks_preflight_validation_for_execution_unopted_discovery_and_opted_in_discovery(
            &mut self,
        ) {
            self.a2a_unauth = Some(self.driver.evaluate_a2a_unauthenticated_modes().await);
        }

        pub fn then_execution_and_unopted_discovery_fail_while_opted_in_public_discovery_succeeds(
            &self,
        ) {
            let obs = self.a2a_unauth.as_ref().expect("a2a unauth observation");
            assert!(obs.execution_rejected);
            assert!(obs.unopted_discovery_rejected);
            assert!(obs.opted_in_discovery_approved);
        }

        pub fn given_provider_configurations_carrying_secret_keys_bearer_tokens_and_forbidden_path_secrets(
            &mut self,
        ) {
            let obs = self.driver.stage_secret_bearing_configurations();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_preflight_validation_and_message_sanitization_report_failures_for_those_configurations(
            &mut self,
        ) {
            self.redaction = Some(self.driver.inspect_compliance_error_redaction().await);
        }

        pub fn then_no_compliance_error_display_or_debug_output_contains_any_raw_secret_value(
            &self,
        ) {
            let obs = self.redaction.as_ref().expect("redaction observation");
            assert!(!obs.secret_leaked);
            assert!(obs.redaction_marker_present);
        }

        pub fn given_valid_and_invalid_acp_harness_and_remote_a2a_agent_providers_for_a_protocol_router(
            &mut self,
        ) {
            let obs = self.driver.stage_protocol_router_providers();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_builds_protocol_routers_with_and_without_valid_explicit_authentication(
            &mut self,
        ) {
            self.acp_a2a_router = Some(self.driver.build_and_verify_protocol_routers().await);
        }

        pub fn then_the_valid_protocol_router_builds_with_an_approved_audit_report_and_invalid_providers_fail_closed(
            &self,
        ) {
            let obs = self
                .acp_a2a_router
                .as_ref()
                .expect("protocol router observation");
            assert!(obs.valid_built);
            assert!(obs.audit_covers_acp_and_a2a);
            assert!(obs.invalid_failed_closed);
        }

        pub fn given_official_js_sdk_providers_an_acp_harness_provider_and_a_remote_a2a_agent_provider(
            &mut self,
        ) {
            let obs = self.driver.stage_multi_layer_providers();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_caller_audits_and_builds_preset_routers_and_resolves_models_across_all_three_layers(
            &mut self,
        ) {
            self.multi_layer = Some(self.driver.audit_build_and_route_multi_layer().await);
        }

        pub fn then_incomplete_presets_reject_fail_closed_and_the_full_three_layer_router_resolves_every_layer_cleanly(
            &self,
        ) {
            let obs = self.multi_layer.as_ref().expect("multi-layer observation");
            assert!(obs.incomplete_preset_rejected);
            assert!(obs.unconfigured_js_rejected);
            assert!(obs.full_three_layer_built);
            assert_eq!(obs.resolved_models, 5);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::ComplianceRouterDsl;
    use crate::protocol::ComplianceRouterProtocol;

    pub(crate) struct ComplianceRouterSpec<'a, F: AsyncFixture> {
        dsl: ComplianceRouterDsl<'a, F::ProtocolDriver>,
    }

    #[specification(tests = compliance_router_cases, async_fixture)]
    impl<'a, F> ComplianceRouterSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: ComplianceRouterProtocol,
    {
        pub fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: ComplianceRouterDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn explicit_authentication_preflight_approves_valid_credentials_across_all_three_layers(
            &mut self,
        ) {
            self.dsl
                .given_explicit_authentication_descriptors_for_js_sdk_acp_harness_and_a2a_remote_agent_layers();
            self.dsl
                .when_the_caller_validates_all_three_descriptors_through_the_authentication_preflight_validator()
                .await;
            self.dsl
                .then_preflight_validation_approves_every_layer_with_zero_cli_credential_store_access();
        }

        #[scenario]
        #[valtron::test]
        pub async fn missing_or_empty_authentication_fails_preflight_before_registration(
            &mut self,
        ) {
            self.dsl
                .given_provider_descriptors_with_missing_authentication_and_empty_secret_values();
            self.dsl
                .when_the_caller_runs_authentication_preflight_validation_on_each_invalid_descriptor()
                .await;
            self.dsl
                .then_preflight_validation_rejects_missing_and_empty_credentials_before_registration();
        }

        #[scenario]
        #[valtron::test]
        pub async fn local_cli_credential_store_and_keychain_origins_reject_with_forbidden_origin_error(
            &mut self,
        ) {
            self.dsl
                .given_provider_descriptors_referencing_local_cli_credential_files_and_operating_system_keychains();
            self.dsl
                .when_the_caller_runs_authentication_preflight_validation_on_those_credential_origins()
                .await;
            self.dsl
                .then_preflight_validation_rejects_every_local_cli_store_and_keychain_origin_with_a_forbidden_origin_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn mismatched_provider_layer_and_authentication_kind_reject_during_preflight(
            &mut self,
        ) {
            self.dsl
                .given_provider_descriptors_pairing_each_architectural_layer_with_an_authentication_kind_from_another_layer();
            self.dsl
                .when_the_caller_validates_the_mismatched_layer_and_authentication_descriptors()
                .await;
            self.dsl
                .then_preflight_validation_rejects_every_mismatched_pair_with_a_layer_auth_mismatch_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn unauthenticated_remote_agent_execution_rejects_while_public_discovery_requires_opt_in(
            &mut self,
        ) {
            self.dsl
                .given_a_remote_a2a_agent_descriptor_using_unauthenticated_public_discovery_mode();
            self.dsl
                .when_the_caller_checks_preflight_validation_for_execution_unopted_discovery_and_opted_in_discovery()
                .await;
            self.dsl
                .then_execution_and_unopted_discovery_fail_while_opted_in_public_discovery_succeeds(
                );
        }

        #[scenario]
        #[valtron::test]
        pub async fn compliance_validation_errors_redact_all_secret_values(&mut self) {
            self.dsl
                .given_provider_configurations_carrying_secret_keys_bearer_tokens_and_forbidden_path_secrets();
            self.dsl
                .when_preflight_validation_and_message_sanitization_report_failures_for_those_configurations()
                .await;
            self.dsl
                .then_no_compliance_error_display_or_debug_output_contains_any_raw_secret_value();
        }

        #[scenario]
        #[valtron::test]
        pub async fn protocol_router_builder_registers_validated_acp_and_a2a_providers_fail_closed(
            &mut self,
        ) {
            self.dsl
                .given_valid_and_invalid_acp_harness_and_remote_a2a_agent_providers_for_a_protocol_router();
            self.dsl
                .when_the_caller_builds_protocol_routers_with_and_without_valid_explicit_authentication()
                .await;
            self.dsl
                .then_the_valid_protocol_router_builds_with_an_approved_audit_report_and_invalid_providers_fail_closed();
        }

        #[scenario]
        #[valtron::test]
        pub async fn multi_layer_router_builder_enforces_preset_coverage_and_routes_across_all_three_layers(
            &mut self,
        ) {
            self.dsl
                .given_official_js_sdk_providers_an_acp_harness_provider_and_a_remote_a2a_agent_provider();
            self.dsl
                .when_the_caller_audits_and_builds_preset_routers_and_resolves_models_across_all_three_layers()
                .await;
            self.dsl
                .then_incomplete_presets_reject_fail_closed_and_the_full_three_layer_router_resolves_every_layer_cleanly();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use compliance_router_cases;
}

mod compliance_router_host_driver {
    use std::sync::Arc;

    use ewe_specs::AsyncFixture;
    use foundation_ai::backends::a2a::{
        A2aAuthMode, A2aConfig, A2aError, A2aMessage, A2aProvider, A2aTask, A2aTaskState,
        A2aTaskStatus, A2aTaskStream, A2aTransport, AgentCapabilities, AgentCard,
    };
    use foundation_ai::backends::acp::{
        AcpAuthMode, AcpConfig, AcpHarnessKind, AcpProvider, SendWakeRegistry,
    };
    use foundation_core::valtron::EventQueue;

    struct StubA2aTransport;

    #[async_trait::async_trait]
    impl A2aTransport for StubA2aTransport {
        async fn fetch_agent_card(&self, config: &A2aConfig) -> Result<AgentCard, A2aError> {
            Ok(AgentCard {
                name: String::from("stub-agent"),
                description: String::new(),
                url: config.base_url.clone(),
                version: String::from("1.0.0"),
                capabilities: AgentCapabilities {
                    streaming: true,
                    push_notifications: false,
                    state_transition_history: false,
                },
                authentication: None,
                default_input_modes: Vec::new(),
                default_output_modes: Vec::new(),
                skills: Vec::new(),
            })
        }

        async fn send_task(
            &self,
            _config: &A2aConfig,
            task_id: &str,
            _message: &A2aMessage,
        ) -> Result<A2aTask, A2aError> {
            Ok(A2aTask {
                id: task_id.to_string(),
                session_id: None,
                status: A2aTaskStatus {
                    state: A2aTaskState::Completed,
                    message: Some(A2aMessage::agent_text("stub reply")),
                    timestamp: None,
                },
                artifacts: Vec::new(),
                history: Vec::new(),
            })
        }

        async fn stream_task(
            &self,
            config: &A2aConfig,
            _task_id: &str,
            _message: &A2aMessage,
        ) -> Result<A2aTaskStream, A2aError> {
            let queue = EventQueue::bounded(config.queue_capacity);
            let _ = queue.close();
            Ok(A2aTaskStream::from_queue(
                queue,
                Arc::new(SendWakeRegistry::new()),
                config,
            ))
        }

        fn open_task_stream(
            &self,
            config: &A2aConfig,
            _task_id: &str,
            _message: &A2aMessage,
        ) -> Result<A2aTaskStream, A2aError> {
            let queue = EventQueue::bounded(config.queue_capacity);
            let _ = queue.close();
            Ok(A2aTaskStream::from_queue(
                queue,
                Arc::new(SendWakeRegistry::new()),
                config,
            ))
        }

        async fn get_task(&self, _config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError> {
            Ok(A2aTask {
                id: task_id.to_string(),
                session_id: None,
                status: A2aTaskStatus {
                    state: A2aTaskState::Completed,
                    message: None,
                    timestamp: None,
                },
                artifacts: Vec::new(),
                history: Vec::new(),
            })
        }

        async fn cancel_task(
            &self,
            _config: &A2aConfig,
            task_id: &str,
        ) -> Result<A2aTask, A2aError> {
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
    use foundation_ai::backends::compliance::{
        sanitize_compliance_message, AuthPreflightValidator, ComplianceAuthDescriptor,
        ComplianceAuthKind, ComplianceError, CompliancePolicy, ProtocolRouterBuilder,
        ProviderLayer,
    };
    use foundation_ai::types::ModelId;
    use foundation_ai_js_providers::{
        descriptor_from_js_auth, AbortToken, AnthropicJsConfig, AnthropicJsProvider, AuthMode,
        EdgeAdapterExecutor, EdgeExecutionBridge, EdgeWorkerBackend, GeminiJsConfig,
        GeminiJsProvider, HttpRequest, HttpResponse, JsProviderRuntime, MultiLayerRouterBuilder,
        NetworkTransport, OpenAiJsConfig, OpenAiJsProvider, RuntimeConfig, StaticDnsResolver,
        StructuredError,
    };
    use foundation_context::Ctx;

    struct NoopTransport;

    #[async_trait::async_trait]
    impl NetworkTransport for NoopTransport {
        async fn send(
            &self,
            _request: HttpRequest,
            _abort: AbortToken,
        ) -> Result<HttpResponse, StructuredError> {
            Err(StructuredError::network_transport("noop transport"))
        }
    }

    struct NoopEdgeExecutor;

    #[async_trait::async_trait]
    impl EdgeAdapterExecutor for NoopEdgeExecutor {
        async fn execute(&self, _bridge: EdgeExecutionBridge) -> Result<(), StructuredError> {
            Ok(())
        }
    }

    use crate::protocol::{
        A2aUnauthObservation, ComplianceRouterProtocol, ForbiddenOriginObservation,
        MismatchObservation, MissingAndEmptyAuthObservation, MultiLayerRouterObservation,
        ProtocolRouterObservation, SecretRedactionObservation, SetupObservation,
        ThreeLayerApprovalObservation,
    };

    pub(crate) struct ComplianceRouterHostDriver {
        policy: CompliancePolicy,
        ctx: Ctx,
        staged_descriptors: Vec<ComplianceAuthDescriptor>,
        staged_secrets: Vec<String>,
        staged_a2a_base_url: String,
    }

    impl ComplianceRouterHostDriver {
        pub fn new() -> Self {
            Self {
                policy: CompliancePolicy::default(),
                ctx: Ctx::host(),
                staged_descriptors: Vec::new(),
                staged_secrets: Vec::new(),
                staged_a2a_base_url: String::from("https://agent.example.test"),
            }
        }

        fn build_edge_runtime(&self) -> Arc<JsProviderRuntime> {
            let cfg = RuntimeConfig::default();
            let backend = Arc::new(EdgeWorkerBackend::new(
                cfg.clone(),
                Arc::new(StaticDnsResolver::new()),
                Arc::new(NoopTransport),
                Arc::new(NoopEdgeExecutor),
            ));
            Arc::new(JsProviderRuntime::new(cfg, backend, self.ctx.clone()).expect("edge runtime"))
        }
    }

    #[allow(clippy::unused_async_trait_impl)]
    impl ComplianceRouterProtocol for ComplianceRouterHostDriver {
        fn stage_valid_three_layer_descriptors(&mut self) -> SetupObservation {
            let js_desc = descriptor_from_js_auth(
                "anthropic",
                &AuthMode::api_key("sk-ant-valid-explicit-001"),
                &self.policy,
            );
            let acp_cfg = AcpConfig::new(AcpHarnessKind::ClaudeCode)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription);
            let acp_desc = ComplianceAuthDescriptor::from_acp_config(&acp_cfg, &self.policy);
            let a2a_cfg = A2aConfig::new(&self.staged_a2a_base_url)
                .with_auth_mode(A2aAuthMode::bearer_token("tok-a2a-valid-explicit-001"));
            let a2a_desc =
                ComplianceAuthDescriptor::from_a2a_config("a2a:reviewer", &a2a_cfg, &self.policy);
            self.staged_descriptors = vec![js_desc, acp_desc, a2a_desc];
            SetupObservation { ready: true }
        }

        async fn validate_three_layer_descriptors(&mut self) -> ThreeLayerApprovalObservation {
            let validator = AuthPreflightValidator::new(self.policy.clone());
            let report = validator
                .validate_all(&self.staged_descriptors)
                .expect("all three valid descriptors must pass");
            ThreeLayerApprovalObservation {
                approved_layers: report.layers_covered(),
                verdict_count: report.provider_count(),
                zero_cli_verified: report.zero_cli_token_extraction_verified,
            }
        }

        fn stage_missing_and_empty_descriptors(&mut self) -> SetupObservation {
            self.staged_descriptors = vec![
                ComplianceAuthDescriptor::new(
                    "anthropic-missing",
                    ProviderLayer::JsSdk,
                    ComplianceAuthKind::Missing,
                ),
                descriptor_from_js_auth("openai-empty", &AuthMode::api_key("   "), &self.policy),
                ComplianceAuthDescriptor::new(
                    "acp:codex",
                    ProviderLayer::AcpHarness,
                    ComplianceAuthKind::AcpExplicitApiKey,
                )
                .with_header_or_env_name("OPENAI_API_KEY")
                .with_secret_inspection("", &self.policy),
                ComplianceAuthDescriptor::new(
                    "a2a:empty-token",
                    ProviderLayer::A2aRemoteAgent,
                    ComplianceAuthKind::A2aBearerToken,
                )
                .with_secret_inspection("   ", &self.policy),
            ];
            SetupObservation { ready: true }
        }

        async fn validate_missing_and_empty_descriptors(
            &mut self,
        ) -> MissingAndEmptyAuthObservation {
            let validator = AuthPreflightValidator::new(self.policy.clone());
            let missing_rejected = matches!(
                validator.validate(&self.staged_descriptors[0]),
                Err(ComplianceError::MissingAuthentication { .. })
            );
            let all_empty_rejected = self.staged_descriptors[1..].iter().all(|d| {
                matches!(
                    validator.validate(d),
                    Err(ComplianceError::EmptyCredential { .. })
                )
            });
            MissingAndEmptyAuthObservation {
                missing_rejected,
                all_empty_rejected,
            }
        }

        fn stage_forbidden_cli_and_keychain_origins(&mut self) -> SetupObservation {
            self.staged_descriptors = vec![
                ComplianceAuthDescriptor::new(
                    "anthropic-cli-scrape",
                    ProviderLayer::JsSdk,
                    ComplianceAuthKind::JsApiKey,
                )
                .with_non_empty_secret(true)
                .with_credential_origin("~/.claude/.credentials.json"),
                ComplianceAuthDescriptor::new(
                    "openai-codex-scrape",
                    ProviderLayer::JsSdk,
                    ComplianceAuthKind::JsBearerToken,
                )
                .with_non_empty_secret(true)
                .with_credential_origin("/Users/dev/.codex/auth.json"),
                ComplianceAuthDescriptor::new(
                    "gemini-oauth-scrape",
                    ProviderLayer::JsSdk,
                    ComplianceAuthKind::JsBearerToken,
                )
                .with_non_empty_secret(true)
                .with_credential_origin("~/.gemini/oauth_creds.json"),
                ComplianceAuthDescriptor::new(
                    "acp:keychain",
                    ProviderLayer::AcpHarness,
                    ComplianceAuthKind::AcpExplicitApiKey,
                )
                .with_non_empty_secret(true)
                .with_credential_origin("keychain://claude-code-token"),
                ComplianceAuthDescriptor::new(
                    "a2a:creds-file",
                    ProviderLayer::A2aRemoteAgent,
                    ComplianceAuthKind::A2aApiKeyHeader,
                )
                .with_non_empty_secret(true)
                .with_credential_origin("/etc/app/credentials.json"),
            ];
            SetupObservation { ready: true }
        }

        async fn validate_forbidden_cli_origins(&mut self) -> ForbiddenOriginObservation {
            let validator = AuthPreflightValidator::new(self.policy.clone());
            let tested_count = self.staged_descriptors.len();
            let rejected_count = self
                .staged_descriptors
                .iter()
                .filter(|d| {
                    matches!(
                        validator.validate(d),
                        Err(ComplianceError::ForbiddenCredentialOrigin { .. })
                    )
                })
                .count();
            ForbiddenOriginObservation {
                tested_count,
                rejected_count,
            }
        }

        fn stage_mismatched_layer_auth_pairs(&mut self) -> SetupObservation {
            self.staged_descriptors = vec![
                ComplianceAuthDescriptor::new(
                    "js-with-acp",
                    ProviderLayer::JsSdk,
                    ComplianceAuthKind::AcpHarnessManagedSubscription,
                ),
                ComplianceAuthDescriptor::new(
                    "js-with-a2a",
                    ProviderLayer::JsSdk,
                    ComplianceAuthKind::A2aBearerToken,
                )
                .with_non_empty_secret(true),
                ComplianceAuthDescriptor::new(
                    "acp-with-js",
                    ProviderLayer::AcpHarness,
                    ComplianceAuthKind::JsApiKey,
                )
                .with_non_empty_secret(true),
                ComplianceAuthDescriptor::new(
                    "acp-with-a2a",
                    ProviderLayer::AcpHarness,
                    ComplianceAuthKind::A2aApiKeyHeader,
                )
                .with_non_empty_secret(true),
                ComplianceAuthDescriptor::new(
                    "a2a-with-js",
                    ProviderLayer::A2aRemoteAgent,
                    ComplianceAuthKind::JsCloudCredentials,
                )
                .with_non_empty_secret(true),
                ComplianceAuthDescriptor::new(
                    "a2a-with-acp",
                    ProviderLayer::A2aRemoteAgent,
                    ComplianceAuthKind::AcpExplicitApiKey,
                )
                .with_non_empty_secret(true),
            ];
            SetupObservation { ready: true }
        }

        async fn validate_mismatched_layer_auth_pairs(&mut self) -> MismatchObservation {
            let validator = AuthPreflightValidator::new(self.policy.clone());
            let tested_count = self.staged_descriptors.len();
            let mut sample_kinds = Vec::new();
            let mut mismatched_count = 0;
            for desc in &self.staged_descriptors {
                if let Err(ComplianceError::LayerAuthMismatch { auth_kind, .. }) =
                    validator.validate(desc)
                {
                    mismatched_count += 1;
                    sample_kinds.push(auth_kind);
                }
            }
            MismatchObservation {
                tested: tested_count,
                mismatched: mismatched_count,
                samples: sample_kinds.len(),
            }
        }

        fn stage_a2a_unauthenticated_descriptor(&mut self) -> SetupObservation {
            let unopted_cfg = A2aConfig::new(&self.staged_a2a_base_url)
                .with_auth_mode(A2aAuthMode::None)
                .with_allow_unauthenticated_discovery(false);
            let opted_cfg = A2aConfig::new(&self.staged_a2a_base_url)
                .with_auth_mode(A2aAuthMode::None)
                .with_allow_unauthenticated_discovery(true);
            self.staged_descriptors = vec![
                ComplianceAuthDescriptor::from_a2a_config("a2a:exec", &opted_cfg, &self.policy)
                    .with_discovery_only(false),
                ComplianceAuthDescriptor::from_a2a_config(
                    "a2a:unopted",
                    &unopted_cfg,
                    &self.policy,
                )
                .with_discovery_only(true),
                ComplianceAuthDescriptor::from_a2a_config("a2a:opted", &opted_cfg, &self.policy)
                    .with_discovery_only(true),
            ];
            SetupObservation { ready: true }
        }

        async fn evaluate_a2a_unauthenticated_modes(&mut self) -> A2aUnauthObservation {
            let validator = AuthPreflightValidator::new(self.policy.clone());
            let execution_rejected = matches!(
                validator.validate(&self.staged_descriptors[0]),
                Err(ComplianceError::DisallowedUnauthenticatedExecution { .. })
            );
            let unopted_discovery_rejected = matches!(
                validator.validate(&self.staged_descriptors[1]),
                Err(ComplianceError::DisallowedUnauthenticatedExecution { .. })
            );
            let opted_in_discovery_approved =
                validator.validate(&self.staged_descriptors[2]).is_ok();
            A2aUnauthObservation {
                execution_rejected,
                unopted_discovery_rejected,
                opted_in_discovery_approved,
            }
        }

        fn stage_secret_bearing_configurations(&mut self) -> SetupObservation {
            let secret_key = String::from("sk-super-secret-compliance-key-9911");
            let secret_bearer = String::from("tok-super-secret-bearer-8822");
            let secret_path = format!("/home/user/.claude/.credentials.json#{secret_key}");
            self.staged_secrets = vec![secret_key.clone(), secret_bearer.clone()];
            self.staged_descriptors = vec![
                descriptor_from_js_auth(
                    "anthropic-secret-path",
                    &AuthMode::api_key(secret_path),
                    &self.policy,
                ),
                ComplianceAuthDescriptor::new(
                    "a2a:secret-mismatch",
                    ProviderLayer::A2aRemoteAgent,
                    ComplianceAuthKind::JsBearerToken,
                )
                .with_secret_inspection(&secret_bearer, &self.policy),
            ];
            SetupObservation { ready: true }
        }

        async fn inspect_compliance_error_redaction(&mut self) -> SecretRedactionObservation {
            let validator = AuthPreflightValidator::new(self.policy.clone());
            let mut outputs = Vec::new();
            for desc in &self.staged_descriptors {
                if let Err(err) = validator.validate(desc) {
                    outputs.push(err.to_string());
                    outputs.push(format!("{err:?}"));
                }
            }
            let secret_refs: Vec<&str> = self.staged_secrets.iter().map(String::as_str).collect();
            let raw_diag = format!(
                "upstream rejected Authorization: Bearer {} for key {}",
                self.staged_secrets[1], self.staged_secrets[0]
            );
            let sanitized = sanitize_compliance_message(
                &raw_diag,
                &secret_refs,
                self.policy.min_redaction_secret_len,
            );
            outputs.push(sanitized.clone());

            let secret_leaked = self
                .staged_secrets
                .iter()
                .any(|secret| outputs.iter().any(|out| out.contains(secret.as_str())));
            let redaction_marker_present = sanitized.contains("<redacted>");
            SecretRedactionObservation {
                secret_leaked,
                redaction_marker_present,
            }
        }

        fn stage_protocol_router_providers(&mut self) -> SetupObservation {
            self.staged_a2a_base_url = String::from("https://remote-agent.example.test");
            SetupObservation { ready: true }
        }

        async fn build_and_verify_protocol_routers(&mut self) -> ProtocolRouterObservation {
            let valid_acp = AcpProvider::new(
                AcpConfig::new(AcpHarnessKind::ClaudeCode)
                    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
                self.ctx.clone(),
            );
            let valid_a2a = A2aProvider::with_transport(
                A2aConfig::new(&self.staged_a2a_base_url)
                    .with_auth_mode(A2aAuthMode::bearer_token("tok-proto-router-valid-1")),
                Arc::new(StubA2aTransport),
                self.ctx.clone(),
            );

            let built = ProtocolRouterBuilder::acp_and_a2a()
                .with_policy(self.policy.clone())
                .with_acp_provider(valid_acp)
                .with_a2a_provider(valid_a2a)
                .build();
            let (valid_built, audit_covers_acp_and_a2a) = match built {
                Ok(b) => (
                    b.router.provider_count() == 2,
                    b.audit.has_layer(ProviderLayer::AcpHarness)
                        && b.audit.has_layer(ProviderLayer::A2aRemoteAgent),
                ),
                Err(_) => (false, false),
            };

            let invalid_acp =
                AcpProvider::new(AcpConfig::new(AcpHarnessKind::GeminiCli), self.ctx.clone());
            let unauth_a2a = A2aProvider::with_transport(
                A2aConfig::new(&self.staged_a2a_base_url)
                    .with_auth_mode(A2aAuthMode::None)
                    .with_allow_unauthenticated_discovery(true),
                Arc::new(StubA2aTransport),
                self.ctx.clone(),
            );
            let invalid_failed_closed = ProtocolRouterBuilder::acp_only()
                .with_acp_provider(invalid_acp)
                .build()
                .is_err()
                && ProtocolRouterBuilder::a2a_only()
                    .with_a2a_provider(unauth_a2a)
                    .build()
                    .is_err();

            ProtocolRouterObservation {
                valid_built,
                audit_covers_acp_and_a2a,
                invalid_failed_closed,
            }
        }

        fn stage_multi_layer_providers(&mut self) -> SetupObservation {
            self.staged_a2a_base_url = String::from("https://three-layer.example.test");
            SetupObservation { ready: true }
        }

        async fn audit_build_and_route_multi_layer(&mut self) -> MultiLayerRouterObservation {
            let runtime = self.build_edge_runtime();
            let anth = AnthropicJsProvider::new(
                Arc::clone(&runtime),
                self.ctx.clone(),
                AnthropicJsConfig::api_key("sk-ant-multi-001"),
            )
            .expect("anthropic provider");
            let openai = OpenAiJsProvider::new(
                Arc::clone(&runtime),
                self.ctx.clone(),
                OpenAiJsConfig::api_key("sk-openai-multi-001"),
            )
            .expect("openai provider");
            let gemini = GeminiJsProvider::new(
                Arc::clone(&runtime),
                self.ctx.clone(),
                GeminiJsConfig::api_key("gem-multi-001"),
            )
            .expect("gemini provider");

            // 1. Incomplete FullThreeLayer preset fails closed when ACP/A2A are absent.
            let incomplete_preset_rejected = matches!(
                MultiLayerRouterBuilder::full_three_layer()
                    .with_anthropic_js(anth.clone())
                    .build(),
                Err(ComplianceError::PresetRequirementUnmet {
                    required_layer: ProviderLayer::AcpHarness,
                    ..
                })
            );

            // 2. Unconfigured JS SDK provider fails closed with MissingAuthentication.
            let unconfigured =
                AnthropicJsProvider::unconfigured(Arc::clone(&runtime), self.ctx.clone());
            let unconfigured_js_rejected = matches!(
                MultiLayerRouterBuilder::official_cloud_sdks()
                    .with_anthropic_js(unconfigured)
                    .build(),
                Err(ComplianceError::MissingAuthentication {
                    layer: ProviderLayer::JsSdk,
                    ..
                })
            );

            // 3. Complete FullThreeLayer build wires all three layers into one ProviderRouter.
            let acp = AcpProvider::new(
                AcpConfig::new(AcpHarnessKind::Codex)
                    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
                self.ctx.clone(),
            );
            let a2a = A2aProvider::with_transport(
                A2aConfig::new(&self.staged_a2a_base_url)
                    .with_auth_mode(A2aAuthMode::bearer_token("tok-a2a-multi-001")),
                Arc::new(StubA2aTransport),
                self.ctx.clone(),
            );

            let built = MultiLayerRouterBuilder::full_three_layer()
                .with_policy(self.policy.clone())
                .with_anthropic_js(anth)
                .with_openai_js(openai)
                .with_gemini_js(gemini)
                .with_acp_provider(acp)
                .with_a2a_provider(a2a)
                .build();

            let (full_three_layer_built, resolved_models) = match built {
                Ok(b) => {
                    let audit_ok = b.audit.is_approved()
                        && b.audit.provider_count() == 5
                        && b.audit.has_layer(ProviderLayer::JsSdk)
                        && b.audit.has_layer(ProviderLayer::AcpHarness)
                        && b.audit.has_layer(ProviderLayer::A2aRemoteAgent);
                    let candidates = [
                        "claude-sonnet-4-6",
                        "gpt-4.1",
                        "gemini-2.5-flash",
                        "acp:codex",
                        "a2a:remote-agent",
                    ];
                    let resolved = candidates
                        .iter()
                        .filter(|id| b.router.get_model(&ModelId::from(**id)).is_ok())
                        .count();
                    (audit_ok, resolved)
                }
                Err(_) => (false, 0),
            };

            MultiLayerRouterObservation {
                incomplete_preset_rejected,
                unconfigured_js_rejected,
                full_three_layer_built,
                resolved_models,
            }
        }
    }

    pub(crate) struct ComplianceRouterHostFixture {
        driver: ComplianceRouterHostDriver,
    }

    impl AsyncFixture for ComplianceRouterHostFixture {
        type ProtocolDriver = ComplianceRouterHostDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: ComplianceRouterHostDriver::new(),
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

use compliance_router_host_driver::ComplianceRouterHostFixture;
use ewe_specs::AsyncFixture;
use spec::{compliance_router_cases, ComplianceRouterSpec};

compliance_router_cases!(compliance_router_host, ComplianceRouterHostFixture);
