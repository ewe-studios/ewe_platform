//! Executable acceptance specification for Story 02 (`02-cloudflare-clef-and-qwen-http-providers`).

#![allow(
    clippy::disallowed_methods,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::too_many_lines
)]

pub mod infra {
    pub mod fixtures {
        pub mod jev_decision;
    }
}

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

    /// Observation from evaluating `noul`, `choice`, and `score` on Cloudflare Clef (HTTP or binding).
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ClefMultiObservation {
        /// Indicates whether the request hit the Cloudflare account model endpoint path.
        pub endpoint_matches: bool,
        /// Indicates whether Bearer authentication was sent.
        pub bearer_auth_sent: bool,
        /// Indicates whether the binding received typed structured input without untyped map coercion.
        pub typed_input_received: bool,
        /// Indicates whether all three requested question identifiers returned verified typed answers.
        pub all_three_verified: bool,
    }

    /// Observation from evaluating a visual `box` question on Cloudflare Clef over HTTP.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ClefHttpBoxObservation {
        /// Indicates whether the returned bounding box is valid and fractional.
        pub valid_box: bool,
        /// Indicates whether the confidence score is finite and in `0..=1`.
        pub valid_confidence: bool,
    }

    /// Observation from failure paths (missing credentials, error envelopes, oversized bodies, binding errors).
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct FailureObservation {
        /// Number of remote requests sent.
        pub remote_calls: usize,
        /// Indicates whether missing account identifier or credentials returned validation or missing credentials errors.
        pub validation_or_missing_credentials: bool,
        /// Indicates whether Cloudflare error envelopes and oversized bodies returned bounded provider errors.
        pub bounded_provider_error: bool,
        /// Indicates whether binding errors and malformed outputs returned typed provider or integrity errors.
        pub typed_binding_or_integrity_error: bool,
        /// Indicates whether zero partial answers were returned.
        pub zero_partial_answers: bool,
    }

    /// Observation from evaluating decisions on a configurable Qwen Jev-compatible HTTP server.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct QwenHttpObservation {
        /// Indicates whether the request was sent to the configured custom endpoint path.
        pub custom_path_matched: bool,
        /// Indicates whether the custom authentication header was sent.
        pub custom_auth_sent: bool,
        /// Indicates whether verified typed answers and usage were returned.
        pub verified_answers_and_usage: bool,
    }

    /// Observation from routing across `TypeSafe` Jev, Cloudflare Clef, and Qwen HTTP providers.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MultiProviderRoutingObservation {
        /// Indicates whether all three provider models resolved to their matching decision models.
        pub all_providers_resolved: bool,
        /// Indicates whether chat routing remained unaffected.
        pub chat_routing_unchanged: bool,
    }

    /// Observation from evaluating a scripted response on `MockDecisionProvider`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MockDecisionObservation {
        /// Indicates whether the mock model recorded the submitted request.
        pub request_recorded: bool,
        /// Indicates whether the mock model returned the verified scripted response.
        pub verified_scripted_response: bool,
    }

    /// Protocol driver boundary for Story 02 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait ClefQwenDecisionProtocol {
        /// Stages a configured Cloudflare Clef HTTP provider with valid account identifier and credentials.
        fn stage_configured_clef_http_provider(&mut self) -> SetupObservation;

        /// Evaluates `noul`, `choice`, and `score` questions on the Cloudflare Clef HTTP model.
        async fn evaluate_clef_http_noul_choice_score(&mut self) -> ClefMultiObservation;

        /// Evaluates a `box` question with a named image asset on the Cloudflare Clef HTTP model.
        async fn evaluate_clef_http_box_question(&mut self) -> ClefHttpBoxObservation;

        /// Stages Cloudflare Clef HTTP providers with missing account identifier or missing credentials.
        fn stage_clef_http_missing_account_or_credentials(&mut self) -> SetupObservation;

        /// Submits a valid decision request against the misconfigured Cloudflare Clef HTTP providers.
        async fn submit_valid_request_to_unconfigured_clef(&mut self) -> FailureObservation;

        /// Stages a remote Cloudflare service returning a failure envelope or oversized error body.
        fn stage_clef_http_error_envelope_or_oversized(&mut self) -> SetupObservation;

        /// Evaluates a valid decision request against the staged failing remote or binding target.
        async fn evaluate_valid_request_against_staged_failure(&mut self) -> FailureObservation;

        /// Stages a Cloudflare Clef binding decision provider backed by a typed AI binding.
        fn stage_clef_binding_provider(&mut self) -> SetupObservation;

        /// Evaluates `noul`, `choice`, and `score` questions through the typed binding model.
        async fn evaluate_clef_binding_noul_choice_score(&mut self) -> ClefMultiObservation;

        /// Stages a Cloudflare Clef binding provider whose binding fails or returns invalid output.
        fn stage_clef_binding_failure_provider(&mut self) -> SetupObservation;

        /// Stages a configured Qwen Jev-compatible HTTP provider with custom base URL, path, and credentials.
        fn stage_configured_qwen_http_provider(&mut self) -> SetupObservation;

        /// Evaluates a multi-question decision request on the Qwen decision model.
        async fn evaluate_qwen_http_multi_question(&mut self) -> QwenHttpObservation;

        /// Stages a decision router registered with `TypeSafe` Jev, Cloudflare Clef HTTP, and Qwen HTTP providers.
        fn stage_multi_provider_decision_router(&mut self) -> SetupObservation;

        /// Resolves each provider's model identifier through the decision router and checks chat isolation.
        fn resolve_all_providers_in_decision_router(&mut self) -> MultiProviderRoutingObservation;

        /// Stages a scripted mock decision provider with a programmed decision response.
        fn stage_scripted_mock_decision_provider(&mut self) -> SetupObservation;

        /// Evaluates a valid decision request on the mock decision model.
        async fn evaluate_on_mock_decision_model(&mut self) -> MockDecisionObservation;
    }
}

pub(crate) mod dsl {
    use crate::protocol::{
        ClefHttpBoxObservation, ClefMultiObservation, ClefQwenDecisionProtocol, FailureObservation,
        MockDecisionObservation, MultiProviderRoutingObservation, QwenHttpObservation,
        SetupObservation,
    };

    /// Named Domain-Specific Language (DSL) steps for Story 02 scenarios.
    pub(crate) struct ClefQwenDecisionDsl<'a, D> {
        protocol_driver: &'a mut D,
        setup: Option<SetupObservation>,
        clef_multi: Option<ClefMultiObservation>,
        clef_box: Option<ClefHttpBoxObservation>,
        failure: Option<FailureObservation>,
        qwen_http: Option<QwenHttpObservation>,
        routing: Option<MultiProviderRoutingObservation>,
        mock_obs: Option<MockDecisionObservation>,
    }

    impl<'a, D: ClefQwenDecisionProtocol> ClefQwenDecisionDsl<'a, D> {
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                setup: None,
                clef_multi: None,
                clef_box: None,
                failure: None,
                qwen_http: None,
                routing: None,
                mock_obs: None,
            }
        }

        #[track_caller]
        pub(crate) fn given_a_configured_cloudflare_clef_http_decision_provider_with_valid_account_identifier_and_credentials(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_configured_clef_http_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_noul_choice_and_score_questions_on_the_cloudflare_clef_model(
            &mut self,
        ) {
            self.clef_multi = Some(
                self.protocol_driver
                    .evaluate_clef_http_noul_choice_score()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_provider_sends_the_request_to_the_cloudflare_account_model_endpoint_with_bearer_authentication(
            &self,
        ) {
            let obs = self.clef_multi.as_ref().expect("clef multi observation");
            assert!(obs.endpoint_matches);
            assert!(obs.bearer_auth_sent);
        }

        #[track_caller]
        pub(crate) fn and_the_response_contains_verified_typed_answers_for_all_three_requested_question_identifiers(
            &self,
        ) {
            let obs = self.clef_multi.as_ref().expect("clef multi observation");
            assert!(obs.all_three_verified);
        }

        pub(crate) async fn when_i_evaluate_a_box_question_with_a_named_image_asset_on_the_cloudflare_clef_model(
            &mut self,
        ) {
            self.clef_box = Some(self.protocol_driver.evaluate_clef_http_box_question().await);
        }

        #[track_caller]
        pub(crate) fn then_the_response_returns_a_valid_fractional_bounding_box_and_confidence_score(
            &self,
        ) {
            let obs = self.clef_box.as_ref().expect("clef box observation");
            assert!(obs.valid_box);
            assert!(obs.valid_confidence);
        }

        #[track_caller]
        pub(crate) fn given_a_cloudflare_clef_http_decision_provider_with_a_missing_account_identifier_or_missing_credentials(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_clef_http_missing_account_or_credentials();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_submit_a_valid_decision_request(&mut self) {
            self.failure = Some(
                self.protocol_driver
                    .submit_valid_request_to_unconfigured_clef()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_validation_or_missing_credentials_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.validation_or_missing_credentials);
        }

        #[track_caller]
        pub(crate) fn and_no_remote_request_is_sent(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert_eq!(obs.remote_calls, 0);
        }

        #[track_caller]
        pub(crate) fn given_a_configured_cloudflare_clef_http_decision_provider(&mut self) {
            let obs = self.protocol_driver.stage_configured_clef_http_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_remote_cloudflare_service_returns_a_failure_envelope_or_an_oversized_error_body(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_clef_http_error_envelope_or_oversized();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_valid_decision_request(&mut self) {
            self.failure = Some(
                self.protocol_driver
                    .evaluate_valid_request_against_staged_failure()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_bounded_provider_error_and_zero_partial_answers(
            &self,
        ) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.bounded_provider_error);
            assert!(obs.zero_partial_answers);
        }

        #[track_caller]
        pub(crate) fn given_a_cloudflare_clef_binding_decision_provider_backed_by_a_typed_ai_binding(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_clef_binding_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_noul_choice_and_score_questions_through_the_binding_model(
            &mut self,
        ) {
            self.clef_multi = Some(
                self.protocol_driver
                    .evaluate_clef_binding_noul_choice_score()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_binding_receives_typed_structured_input_with_no_untyped_map_coercion(
            &self,
        ) {
            let obs = self.clef_multi.as_ref().expect("clef multi observation");
            assert!(obs.typed_input_received);
        }

        #[track_caller]
        pub(crate) fn given_a_cloudflare_clef_binding_decision_provider_whose_binding_fails_or_returns_invalid_output(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_clef_binding_failure_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_typed_provider_or_response_integrity_error_and_zero_partial_answers(
            &self,
        ) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.typed_binding_or_integrity_error);
            assert!(obs.zero_partial_answers);
        }

        #[track_caller]
        pub(crate) fn given_a_configured_qwen_jev_compatible_http_decision_provider_with_custom_base_address_endpoint_path_and_credentials(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_configured_qwen_http_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_multi_question_decision_request_on_the_qwen_decision_model(
            &mut self,
        ) {
            self.qwen_http = Some(
                self.protocol_driver
                    .evaluate_qwen_http_multi_question()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_provider_sends_the_request_to_the_configured_custom_endpoint_path(
            &self,
        ) {
            let obs = self.qwen_http.as_ref().expect("qwen http observation");
            assert!(obs.custom_path_matched);
            assert!(obs.custom_auth_sent);
        }

        #[track_caller]
        pub(crate) fn and_the_response_contains_verified_typed_answers_and_usage(&self) {
            let obs = self.qwen_http.as_ref().expect("qwen http observation");
            assert!(obs.verified_answers_and_usage);
        }

        #[track_caller]
        pub(crate) fn given_a_decision_router_registered_with_typesafe_jev_cloudflare_clef_http_and_qwen_http_decision_providers(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_multi_provider_decision_router();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) fn when_i_resolve_each_providers_model_identifier_through_the_decision_router(
            &mut self,
        ) {
            self.routing = Some(
                self.protocol_driver
                    .resolve_all_providers_in_decision_router(),
            );
        }

        #[track_caller]
        pub(crate) fn then_the_router_returns_the_matching_decision_model_for_each_provider_without_altering_chat_routing(
            &self,
        ) {
            let obs = self.routing.as_ref().expect("routing observation");
            assert!(obs.all_providers_resolved);
            assert!(obs.chat_routing_unchanged);
        }

        #[track_caller]
        pub(crate) fn given_a_scripted_mock_decision_provider_with_a_programmed_decision_response(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_scripted_mock_decision_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_valid_decision_request_on_the_mock_decision_model(
            &mut self,
        ) {
            self.mock_obs = Some(self.protocol_driver.evaluate_on_mock_decision_model().await);
        }

        #[track_caller]
        pub(crate) fn then_the_mock_model_records_the_request_and_returns_the_verified_scripted_response(
            &self,
        ) {
            let obs = self.mock_obs.as_ref().expect("mock decision observation");
            assert!(obs.request_recorded);
            assert!(obs.verified_scripted_response);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::ClefQwenDecisionDsl;
    use crate::protocol::ClefQwenDecisionProtocol;

    pub(crate) struct ClefQwenDecisionSpec<'a, F: AsyncFixture> {
        dsl: ClefQwenDecisionDsl<'a, F::ProtocolDriver>,
    }

    #[allow(clippy::unused_async)]
    #[specification(tests = clef_qwen_decision_cases, async_fixture)]
    impl<'a, F> ClefQwenDecisionSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: ClefQwenDecisionProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: ClefQwenDecisionDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_noul_choice_and_score_questions_on_cloudflare_clef_over_http(
            &mut self,
        ) {
            self.dsl
                .given_a_configured_cloudflare_clef_http_decision_provider_with_valid_account_identifier_and_credentials();
            self.dsl
                .when_i_evaluate_noul_choice_and_score_questions_on_the_cloudflare_clef_model()
                .await;
            self.dsl
                .then_the_provider_sends_the_request_to_the_cloudflare_account_model_endpoint_with_bearer_authentication();
            self.dsl
                .and_the_response_contains_verified_typed_answers_for_all_three_requested_question_identifiers();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_visual_box_question_on_cloudflare_clef_over_http(&mut self) {
            self.dsl
                .given_a_configured_cloudflare_clef_http_decision_provider_with_valid_account_identifier_and_credentials();
            self.dsl
                .when_i_evaluate_a_box_question_with_a_named_image_asset_on_the_cloudflare_clef_model()
                .await;
            self.dsl
                .then_the_response_returns_a_valid_fractional_bounding_box_and_confidence_score();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_cloudflare_clef_http_evaluation_when_account_identifier_or_credentials_missing(
            &mut self,
        ) {
            self.dsl
                .given_a_cloudflare_clef_http_decision_provider_with_a_missing_account_identifier_or_missing_credentials();
            self.dsl.when_i_submit_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_validation_or_missing_credentials_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn fail_atomically_when_cloudflare_clef_http_returns_error_envelope_or_oversized_body(
            &mut self,
        ) {
            self.dsl
                .given_a_configured_cloudflare_clef_http_decision_provider();
            self.dsl
                .and_the_remote_cloudflare_service_returns_a_failure_envelope_or_an_oversized_error_body();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_bounded_provider_error_and_zero_partial_answers();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_noul_choice_and_score_questions_through_typed_cloudflare_ai_binding(
            &mut self,
        ) {
            self.dsl
                .given_a_cloudflare_clef_binding_decision_provider_backed_by_a_typed_ai_binding();
            self.dsl
                .when_i_evaluate_noul_choice_and_score_questions_through_the_binding_model()
                .await;
            self.dsl
                .then_the_binding_receives_typed_structured_input_with_no_untyped_map_coercion();
            self.dsl
                .and_the_response_contains_verified_typed_answers_for_all_three_requested_question_identifiers();
        }

        #[scenario]
        #[valtron::test]
        pub async fn fail_atomically_when_cloudflare_ai_binding_returns_error_or_malformed_response(
            &mut self,
        ) {
            self.dsl
                .given_a_cloudflare_clef_binding_decision_provider_whose_binding_fails_or_returns_invalid_output();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_typed_provider_or_response_integrity_error_and_zero_partial_answers();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_decisions_on_configurable_qwen_jev_compatible_http_server(&mut self) {
            self.dsl
                .given_a_configured_qwen_jev_compatible_http_decision_provider_with_custom_base_address_endpoint_path_and_credentials();
            self.dsl
                .when_i_evaluate_a_multi_question_decision_request_on_the_qwen_decision_model()
                .await;
            self.dsl
                .then_the_provider_sends_the_request_to_the_configured_custom_endpoint_path();
            self.dsl
                .and_the_response_contains_verified_typed_answers_and_usage();
        }

        #[scenario]
        #[valtron::test]
        pub async fn route_requests_across_typesafe_jev_cloudflare_clef_and_qwen_http_providers_in_one_decision_router(
            &mut self,
        ) {
            self.dsl
                .given_a_decision_router_registered_with_typesafe_jev_cloudflare_clef_http_and_qwen_http_decision_providers();
            self.dsl
                .when_i_resolve_each_providers_model_identifier_through_the_decision_router();
            self.dsl
                .then_the_router_returns_the_matching_decision_model_for_each_provider_without_altering_chat_routing();
        }

        #[scenario]
        #[valtron::test]
        pub async fn deterministic_mock_decision_provider_evaluates_scripted_responses_offline(
            &mut self,
        ) {
            self.dsl
                .given_a_scripted_mock_decision_provider_with_a_programmed_decision_response();
            self.dsl
                .when_i_evaluate_a_valid_decision_request_on_the_mock_decision_model()
                .await;
            self.dsl
                .then_the_mock_model_records_the_request_and_returns_the_verified_scripted_response(
                );
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use clef_qwen_decision_cases;
}

mod clef_qwen_native_driver {
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    use ewe_specs::AsyncFixture;
    use foundation_ai::backends::jev_provider::{
        JevConfig, JevDecisionProvider, JEV_DEFAULT_MODEL,
    };
    use foundation_ai::backends::qwen_jev_provider::{QwenJevConfig, QwenJevProvider};
    use foundation_ai::backends::workers_ai_decision::{
        BindingClefProvider, ClefBindingInput, DecisionAiBinding, WorkersAiClefConfig,
        WorkersAiClefProvider,
    };
    use foundation_ai::types::{
        CostStatus, DecisionAnswer, DecisionError, DecisionModel, DecisionProvider,
        DecisionProviderLimits, DecisionQuestion, DecisionRequest, DecisionResponse,
        DecisionRouter, DecisionState, MockDecisionProvider, ModelId, ProviderRouter, UsageCosting,
        UsageReport,
    };

    use crate::infra::fixtures::jev_decision::{
        deterministic_ctx, header_value, json_response, local_http_client, sample_png_asset,
        simple_noul_request, MockJevServer,
    };
    use crate::protocol::{
        ClefHttpBoxObservation, ClefMultiObservation, ClefQwenDecisionProtocol, FailureObservation,
        MockDecisionObservation, MultiProviderRoutingObservation, QwenHttpObservation,
        SetupObservation,
    };

    #[derive(Clone, Copy)]
    enum FailureScenarioMode {
        None,
        ClefHttpErrorOrOversized,
        ClefBindingErrorOrMalformed,
    }

    struct RecordingClefBinding {
        recorded: Arc<Mutex<Vec<(String, ClefBindingInput)>>>,
        response: Result<String, String>,
    }

    impl RecordingClefBinding {
        fn ok(response: impl Into<String>) -> Self {
            Self {
                recorded: Arc::new(Mutex::new(Vec::new())),
                response: Ok(response.into()),
            }
        }

        fn err(message: impl Into<String>) -> Self {
            Self {
                recorded: Arc::new(Mutex::new(Vec::new())),
                response: Err(message.into()),
            }
        }
    }

    #[async_trait::async_trait]
    impl DecisionAiBinding for RecordingClefBinding {
        async fn run_decision(
            &self,
            model: &str,
            input: ClefBindingInput,
        ) -> Result<String, String> {
            self.recorded
                .lock()
                .expect("lock recorded binding inputs")
                .push((model.to_string(), input));
            self.response.clone()
        }
    }

    pub(crate) struct ClefQwenNativeDriver {
        clef_account_id: Option<String>,
        clef_api_token: Option<String>,
        binding_model_name: Option<String>,
        qwen_endpoint_path: Option<String>,
        qwen_api_key: Option<String>,
        failure_mode: FailureScenarioMode,
        router: Option<DecisionRouter>,
        chat_router: Option<ProviderRouter>,
        mock_provider: Option<MockDecisionProvider>,
    }

    impl ClefQwenNativeDriver {
        pub(crate) fn new() -> Self {
            Self {
                clef_account_id: None,
                clef_api_token: None,
                binding_model_name: None,
                qwen_endpoint_path: None,
                qwen_api_key: None,
                failure_mode: FailureScenarioMode::None,
                router: None,
                chat_router: None,
                mock_provider: None,
            }
        }

        fn multi_question_request() -> DecisionRequest {
            let mut questions = BTreeMap::new();
            questions.insert(
                "is_billing".to_string(),
                DecisionQuestion::noul(
                    "Is this ticket about billing?",
                    Some("Mentions invoice, charge, or refund."),
                    Some("Unrelated to billing."),
                ),
            );
            let mut choice_criteria = BTreeMap::new();
            choice_criteria.insert("billing".to_string(), Some("Billing desk".to_string()));
            choice_criteria.insert("support".to_string(), Some("General support".to_string()));
            questions.insert(
                "queue".to_string(),
                DecisionQuestion::choice("Choose the best queue.", choice_criteria),
            );
            questions.insert(
                "urgency".to_string(),
                DecisionQuestion::score(
                    "Rate ticket urgency.",
                    vec!["low".to_string(), "medium".to_string(), "high".to_string()],
                ),
            );
            DecisionRequest::new(
                DecisionState::text("Customer was billed twice for invoice #4209."),
                questions,
            )
        }

        fn box_request() -> DecisionRequest {
            let mut questions = BTreeMap::new();
            questions.insert(
                "submit_btn".to_string(),
                DecisionQuestion::bounding_box("Locate the submit button in screenshot."),
            );
            DecisionRequest::new(
                DecisionState::text("Checkout screen with screenshot attached."),
                questions,
            )
            .with_asset("screenshot", sample_png_asset())
        }
    }

    impl ClefQwenDecisionProtocol for ClefQwenNativeDriver {
        fn stage_configured_clef_http_provider(&mut self) -> SetupObservation {
            self.clef_account_id = Some(String::from("acct-clef-123"));
            self.clef_api_token = Some(String::from("cf-secret-token"));
            SetupObservation { ready: true }
        }

        async fn evaluate_clef_http_noul_choice_score(&mut self) -> ClefMultiObservation {
            let payload = serde_json::to_vec(&serde_json::json!({
                "success": true,
                "errors": [],
                "messages": [],
                "result": {
                    "is_billing": { "noul": { "true": 0.94, "false": 0.06 } },
                    "queue": { "choice": { "billing": 0.92, "support": 0.08 } },
                    "urgency": { "score": { "0": 0.05, "1": 0.15, "2": 0.80 } }
                }
            }))
            .expect("serialize clef response");

            let server = MockJevServer::start(move |_| json_response(200, "OK", &payload));
            let limits = DecisionProviderLimits::default();
            let base_url = format!("{}/client/v4", server.base_url());
            let client = local_http_client(server.base_url(), &limits);
            let account_id = self
                .clef_account_id
                .clone()
                .unwrap_or_else(|| String::from("acct-clef-123"));
            let api_token = self
                .clef_api_token
                .clone()
                .unwrap_or_else(|| String::from("cf-secret-token"));
            let config = WorkersAiClefConfig::new()
                .with_account_id(account_id)
                .with_api_token(api_token)
                .with_base_url(base_url)
                .with_limits(limits);

            let provider = WorkersAiClefProvider::with_http_client_and_config(
                client,
                config,
                deterministic_ctx(),
            )
            .create(None)
            .expect("create clef provider");

            let model = provider
                .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                .expect("get clef model");

            let response = model
                .decide(Self::multi_question_request())
                .await
                .expect("clef decision succeeds");

            let captured = server.requests();
            let endpoint_matches = captured.first().is_some_and(|req| {
                req.path == "/client/v4/accounts/acct-clef-123/ai/run/@cf/cloudflare/clef-flash"
            });
            let bearer_auth_sent = captured
                .first()
                .and_then(|req| req.authorization.as_deref())
                == Some("Bearer cf-secret-token");

            let all_three_verified = response.answers.len() == 3
                && matches!(
                    response.answers.get("is_billing"),
                    Some(DecisionAnswer::Noul { probability }) if (*probability - 0.94).abs() < 1e-6
                )
                && matches!(
                    response.answers.get("queue"),
                    Some(DecisionAnswer::Choice { choice, .. }) if choice == "billing"
                )
                && matches!(
                    response.answers.get("urgency"),
                    Some(DecisionAnswer::Score { score, .. }) if (*score - 1.75).abs() < 1e-6
                );

            ClefMultiObservation {
                endpoint_matches,
                bearer_auth_sent,
                typed_input_received: false,
                all_three_verified,
            }
        }

        async fn evaluate_clef_http_box_question(&mut self) -> ClefHttpBoxObservation {
            let payload = serde_json::to_vec(&serde_json::json!({
                "success": true,
                "errors": [],
                "messages": [],
                "result": {
                    "submit_btn": {
                        "box": {
                            "left": 0.15,
                            "top": 0.25,
                            "right": 0.65,
                            "bottom": 0.55,
                            "confidence": 0.91
                        }
                    }
                }
            }))
            .expect("serialize clef box response");

            let server = MockJevServer::start(move |_| json_response(200, "OK", &payload));
            let limits = DecisionProviderLimits::default();
            let base_url = format!("{}/client/v4", server.base_url());
            let client = local_http_client(server.base_url(), &limits);
            let account_id = self
                .clef_account_id
                .clone()
                .unwrap_or_else(|| String::from("acct-clef-123"));
            let api_token = self
                .clef_api_token
                .clone()
                .unwrap_or_else(|| String::from("cf-secret-token"));
            let config = WorkersAiClefConfig::new()
                .with_account_id(account_id)
                .with_api_token(api_token)
                .with_base_url(base_url)
                .with_limits(limits);

            let provider = WorkersAiClefProvider::with_http_client_and_config(
                client,
                config,
                deterministic_ctx(),
            )
            .create(None)
            .expect("create clef provider");

            let model = provider
                .get_model(ModelId::Name("@cf/cloudflare/clef".to_string(), None))
                .expect("get clef model");

            let response = model
                .decide(Self::box_request())
                .await
                .expect("clef box decision succeeds");

            match response.answers.get("submit_btn") {
                Some(DecisionAnswer::Box { bbox, confidence }) => ClefHttpBoxObservation {
                    valid_box: bbox.validate().is_ok(),
                    valid_confidence: confidence
                        .is_none_or(|c| c.is_finite() && (0.0..=1.0).contains(&c)),
                },
                _ => ClefHttpBoxObservation {
                    valid_box: false,
                    valid_confidence: false,
                },
            }
        }

        fn stage_clef_http_missing_account_or_credentials(&mut self) -> SetupObservation {
            self.clef_account_id = None;
            self.clef_api_token = None;
            SetupObservation { ready: true }
        }

        async fn submit_valid_request_to_unconfigured_clef(&mut self) -> FailureObservation {
            let server = MockJevServer::start(|_| json_response(200, "OK", b"{}"));
            let limits = DecisionProviderLimits::default();
            let base_url = format!("{}/client/v4", server.base_url());

            // Case 1: missing account_id
            let client_a = local_http_client(server.base_url(), &limits);
            let cfg_no_account = WorkersAiClefConfig::new()
                .with_api_token("cf-secret-token")
                .with_base_url(base_url.clone())
                .with_limits(limits.clone());
            let prov_a = WorkersAiClefProvider::with_http_client_and_config(
                client_a,
                cfg_no_account,
                deterministic_ctx(),
            )
            .create(None)
            .expect("create clef provider without account");
            let res_a = prov_a
                .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                .expect("get model")
                .decide(simple_noul_request())
                .await;

            // Case 2: missing credentials
            let client_b = local_http_client(server.base_url(), &limits);
            let cfg_no_token = WorkersAiClefConfig::new()
                .with_account_id("acct-clef-123")
                .with_base_url(base_url)
                .with_limits(limits);
            let prov_b = WorkersAiClefProvider::with_http_client_and_config(
                client_b,
                cfg_no_token,
                deterministic_ctx(),
            )
            .create(None)
            .expect("create clef provider without token");
            let res_b = prov_b
                .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                .expect("get model")
                .decide(simple_noul_request())
                .await;

            FailureObservation {
                remote_calls: server.calls(),
                validation_or_missing_credentials: matches!(
                    res_a,
                    Err(DecisionError::Validation(_))
                ) && matches!(
                    res_b,
                    Err(DecisionError::MissingCredentials(_))
                ),
                bounded_provider_error: false,
                typed_binding_or_integrity_error: false,
                zero_partial_answers: res_a.is_err() && res_b.is_err(),
            }
        }

        fn stage_clef_http_error_envelope_or_oversized(&mut self) -> SetupObservation {
            self.failure_mode = FailureScenarioMode::ClefHttpErrorOrOversized;
            SetupObservation { ready: true }
        }

        fn stage_clef_binding_failure_provider(&mut self) -> SetupObservation {
            self.failure_mode = FailureScenarioMode::ClefBindingErrorOrMalformed;
            SetupObservation { ready: true }
        }

        async fn evaluate_valid_request_against_staged_failure(&mut self) -> FailureObservation {
            match self.failure_mode {
                FailureScenarioMode::ClefHttpErrorOrOversized => {
                    let limits = DecisionProviderLimits::default().with_max_error_body_bytes(64);

                    // Case 1: Cloudflare success: false envelope
                    let envelope_err = serde_json::to_vec(&serde_json::json!({
                        "success": false,
                        "errors": [{ "code": 7003, "message": "Could not route to model" }],
                        "messages": [],
                        "result": null
                    }))
                    .expect("serialize envelope error");
                    let server_a =
                        MockJevServer::start(move |_| json_response(200, "OK", &envelope_err));
                    let client_a = local_http_client(server_a.base_url(), &limits);
                    let cfg_a = WorkersAiClefConfig::new()
                        .with_account_id("acct-clef-123")
                        .with_api_token("cf-secret-token")
                        .with_base_url(format!("{}/client/v4", server_a.base_url()))
                        .with_limits(limits.clone());
                    let res_a = WorkersAiClefProvider::with_http_client_and_config(
                        client_a,
                        cfg_a,
                        deterministic_ctx(),
                    )
                    .create(None)
                    .expect("create provider")
                    .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                    .expect("get model")
                    .decide(simple_noul_request())
                    .await;

                    // Case 2: Oversized HTTP 500 error body
                    let huge_body = vec![b'E'; 1024];
                    let server_b = MockJevServer::start(move |_| {
                        json_response(500, "Internal Server Error", &huge_body)
                    });
                    let client_b = local_http_client(server_b.base_url(), &limits);
                    let cfg_b = WorkersAiClefConfig::new()
                        .with_account_id("acct-clef-123")
                        .with_api_token("cf-secret-token")
                        .with_base_url(format!("{}/client/v4", server_b.base_url()))
                        .with_limits(limits.clone());
                    let res_b = WorkersAiClefProvider::with_http_client_and_config(
                        client_b,
                        cfg_b,
                        deterministic_ctx(),
                    )
                    .create(None)
                    .expect("create provider")
                    .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                    .expect("get model")
                    .decide(simple_noul_request())
                    .await;

                    let bounded_a = matches!(
                        &res_a,
                        Err(DecisionError::RemoteHttp { body, .. })
                            if body.len() <= limits.max_error_body_bytes
                    );
                    let bounded_b = matches!(
                        &res_b,
                        Err(DecisionError::RemoteHttp { status: 500, body })
                            if body.len() <= limits.max_error_body_bytes
                    );

                    FailureObservation {
                        remote_calls: server_a.calls() + server_b.calls(),
                        validation_or_missing_credentials: false,
                        bounded_provider_error: bounded_a && bounded_b,
                        typed_binding_or_integrity_error: false,
                        zero_partial_answers: res_a.is_err() && res_b.is_err(),
                    }
                }
                FailureScenarioMode::ClefBindingErrorOrMalformed => {
                    // Case 1: Binding returns Err
                    let binding_err = Arc::new(RecordingClefBinding::err("AI binding unavailable"));
                    let prov_a = BindingClefProvider::new(binding_err)
                        .create(None)
                        .expect("create binding provider");
                    let res_a = prov_a
                        .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                        .expect("get binding model")
                        .decide(simple_noul_request())
                        .await;

                    // Case 2: Binding returns malformed JSON
                    let binding_bad = Arc::new(RecordingClefBinding::ok("{not-valid-json"));
                    let prov_b = BindingClefProvider::new(binding_bad)
                        .create(None)
                        .expect("create binding provider");
                    let res_b = prov_b
                        .get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None))
                        .expect("get binding model")
                        .decide(simple_noul_request())
                        .await;

                    FailureObservation {
                        remote_calls: 0,
                        validation_or_missing_credentials: false,
                        bounded_provider_error: false,
                        typed_binding_or_integrity_error: matches!(
                            res_a,
                            Err(DecisionError::Transport(_))
                        ) && matches!(
                            res_b,
                            Err(DecisionError::ResponseIntegrity(_))
                        ),
                        zero_partial_answers: res_a.is_err() && res_b.is_err(),
                    }
                }
                FailureScenarioMode::None => FailureObservation {
                    remote_calls: 0,
                    validation_or_missing_credentials: false,
                    bounded_provider_error: false,
                    typed_binding_or_integrity_error: false,
                    zero_partial_answers: false,
                },
            }
        }

        fn stage_clef_binding_provider(&mut self) -> SetupObservation {
            self.binding_model_name = Some(String::from("@cf/cloudflare/clef-flash"));
            SetupObservation { ready: true }
        }

        async fn evaluate_clef_binding_noul_choice_score(&mut self) -> ClefMultiObservation {
            let binding_json = serde_json::json!({
                "is_billing": { "noul": { "true": 0.91, "false": 0.09 } },
                "queue": { "choice": { "billing": 0.88, "support": 0.12 } },
                "urgency": { "score": { "0": 0.10, "1": 0.20, "2": 0.70 } }
            })
            .to_string();
            let binding = Arc::new(RecordingClefBinding::ok(binding_json));
            let recorded = Arc::clone(&binding.recorded);

            let binding_model_name = self
                .binding_model_name
                .clone()
                .unwrap_or_else(|| String::from("@cf/cloudflare/clef-flash"));
            let provider = BindingClefProvider::new(binding)
                .create(None)
                .expect("create binding provider");
            let model = provider
                .get_model(ModelId::Name(binding_model_name, None))
                .expect("get binding model");

            let response = model
                .decide(Self::multi_question_request())
                .await
                .expect("binding decision succeeds");

            let entries = recorded.lock().expect("lock recorded").clone();
            let serialized = entries
                .first()
                .and_then(|(_, input)| serde_json::to_value(input).ok());
            let typed_input_received = entries.len() == 1
                && entries[0].0 == "@cf/cloudflare/clef-flash"
                && entries[0].1.questions.len() == 3
                && serialized.as_ref().is_some_and(|val| {
                    val["state"].is_string()
                        && val.get("assets").is_none()
                        && val["questions"].is_object()
                        && val["questions"]["is_billing"]["type"] == "noul"
                        && val["questions"]["queue"]["type"] == "choice"
                        && val["questions"]["queue"]["criteria"].is_object()
                        && val["questions"]["urgency"]["type"] == "score"
                        && val["questions"]["urgency"]["criteria"].is_array()
                });
            let all_three_verified = response.answers.len() == 3
                && matches!(
                    response.answers.get("is_billing"),
                    Some(DecisionAnswer::Noul { .. })
                )
                && matches!(
                    response.answers.get("queue"),
                    Some(DecisionAnswer::Choice { choice, .. }) if choice == "billing"
                )
                && matches!(
                    response.answers.get("urgency"),
                    Some(DecisionAnswer::Score { .. })
                );

            ClefMultiObservation {
                endpoint_matches: false,
                bearer_auth_sent: false,
                typed_input_received,
                all_three_verified,
            }
        }

        fn stage_configured_qwen_http_provider(&mut self) -> SetupObservation {
            self.qwen_endpoint_path = Some(String::from("/api/v2/decide"));
            self.qwen_api_key = Some(String::from("qwen-key-999"));
            SetupObservation { ready: true }
        }

        async fn evaluate_qwen_http_multi_question(&mut self) -> QwenHttpObservation {
            let payload = serde_json::to_vec(&serde_json::json!({
                "model": "qwen3-decision-8b",
                "answers": {
                    "is_billing": { "type": "noul", "noul": 0.96 },
                    "queue": {
                        "type": "choice",
                        "choice": "billing",
                        "confidence": 0.95,
                        "probabilities": { "billing": 0.95, "support": 0.05 }
                    },
                    "urgency": {
                        "type": "score",
                        "score": 1.85,
                        "confidence": 0.85,
                        "legend": { "0": "low", "1": "medium", "2": "high" },
                        "probabilities": { "0": 0.05, "1": 0.10, "2": 0.85 }
                    }
                },
                "usage": {
                    "input_tokens": 42,
                    "output_tokens": 12,
                    "total_tokens": 54
                }
            }))
            .expect("serialize qwen response");

            let custom_header_seen = Arc::new(Mutex::new(None::<String>));
            let custom_header_clone = Arc::clone(&custom_header_seen);
            let server = MockJevServer::start(move |req| {
                *custom_header_clone.lock().expect("lock header") =
                    header_value(req, "x-qwen-api-key");
                json_response(200, "OK", &payload)
            });

            let limits = DecisionProviderLimits::default();
            let client = local_http_client(server.base_url(), &limits);
            let endpoint_path = self
                .qwen_endpoint_path
                .clone()
                .unwrap_or_else(|| String::from("/api/v2/decide"));
            let api_key = self
                .qwen_api_key
                .clone()
                .unwrap_or_else(|| String::from("qwen-key-999"));
            let config = QwenJevConfig::new()
                .with_base_url(server.base_url())
                .with_endpoint_path(endpoint_path)
                .with_api_key(api_key)
                .with_auth_header("X-Qwen-Api-Key")
                .with_auth_scheme(None)
                .with_models(vec!["qwen3-decision-8b".to_string()])
                .with_limits(limits);

            let provider =
                QwenJevProvider::with_http_client_and_config(client, config, deterministic_ctx())
                    .create(None)
                    .expect("create qwen provider");

            let model = provider
                .get_model(ModelId::Name("qwen3-decision-8b".to_string(), None))
                .expect("get qwen model");

            let response = model
                .decide(Self::multi_question_request())
                .await
                .expect("qwen decision succeeds");

            let captured = server.requests();
            let custom_path_matched = captured
                .first()
                .is_some_and(|req| req.path == "/api/v2/decide");
            let custom_auth_sent =
                custom_header_seen.lock().expect("lock header").as_deref() == Some("qwen-key-999");
            let verified_answers_and_usage = response.model == "qwen3-decision-8b"
                && response.answers.len() == 3
                && response.usage.total_tokens >= 54.0;

            QwenHttpObservation {
                custom_path_matched,
                custom_auth_sent,
                verified_answers_and_usage,
            }
        }

        fn stage_multi_provider_decision_router(&mut self) -> SetupObservation {
            let jev_provider = JevDecisionProvider::with_config(
                JevConfig::new().with_api_key("jev-key"),
                deterministic_ctx(),
            )
            .create(None)
            .expect("create jev provider");

            let clef_provider = WorkersAiClefProvider::with_config(
                WorkersAiClefConfig::new()
                    .with_account_id("acct-clef-123")
                    .with_api_token("cf-token"),
                deterministic_ctx(),
            )
            .create(None)
            .expect("create clef provider");

            let qwen_provider = QwenJevProvider::with_config(
                QwenJevConfig::new()
                    .with_base_url("https://qwen.internal.example")
                    .with_api_key("qwen-key")
                    .with_models(vec!["qwen3-decision-8b".to_string()]),
                deterministic_ctx(),
            )
            .create(None)
            .expect("create qwen provider");

            let mut router = DecisionRouter::new();
            router.register(jev_provider);
            router.register(clef_provider);
            router.register(qwen_provider);

            self.router = Some(router);
            self.chat_router = Some(ProviderRouter::builder().build());
            SetupObservation { ready: true }
        }

        fn resolve_all_providers_in_decision_router(&mut self) -> MultiProviderRoutingObservation {
            let router = self.router.as_ref().expect("staged decision router");
            let chat_router = self.chat_router.as_ref().expect("staged chat router");

            let jev_model = router.get_model(ModelId::Name(JEV_DEFAULT_MODEL.to_string(), None));
            let clef_model =
                router.get_model(ModelId::Name("@cf/cloudflare/clef-flash".to_string(), None));
            let qwen_model = router.get_model(ModelId::Name("qwen3-decision-8b".to_string(), None));

            let all_providers_resolved = jev_model
                .as_ref()
                .is_ok_and(|m| m.spec().name == JEV_DEFAULT_MODEL)
                && clef_model
                    .as_ref()
                    .is_ok_and(|m| m.spec().name == "@cf/cloudflare/clef-flash")
                && qwen_model
                    .as_ref()
                    .is_ok_and(|m| m.spec().name == "qwen3-decision-8b");

            let chat_routing_unchanged = chat_router
                .get_model(&ModelId::Name(
                    "@cf/cloudflare/clef-flash".to_string(),
                    None,
                ))
                .is_err()
                && chat_router
                    .get_model(&ModelId::Name("qwen3-decision-8b".to_string(), None))
                    .is_err();

            MultiProviderRoutingObservation {
                all_providers_resolved,
                chat_routing_unchanged,
            }
        }

        fn stage_scripted_mock_decision_provider(&mut self) -> SetupObservation {
            let mut answers = BTreeMap::new();
            answers.insert(
                "is_billing".to_string(),
                DecisionAnswer::Noul { probability: 0.87 },
            );
            let scripted = DecisionResponse {
                model: "mock-decision-1".to_string(),
                answers,
                usage: UsageReport {
                    input: 10.0,
                    output: 4.0,
                    cache_read: 0.0,
                    cache_write: 0.0,
                    total_tokens: 14.0,
                    cost: UsageCosting::zero(CostStatus::Unknown),
                },
            };

            let provider = MockDecisionProvider::new()
                .with_response(Ok(scripted))
                .create(None)
                .expect("create mock decision provider");
            self.mock_provider = Some(provider);
            SetupObservation { ready: true }
        }

        async fn evaluate_on_mock_decision_model(&mut self) -> MockDecisionObservation {
            let provider = self
                .mock_provider
                .as_ref()
                .expect("staged mock decision provider");
            let model = provider
                .get_model(ModelId::Name("mock-decision-1".to_string(), None))
                .expect("get mock model");
            let request = simple_noul_request();
            let response = model
                .decide(request.clone())
                .await
                .expect("mock decision succeeds");

            let recorded = provider.recorded_requests();
            let request_recorded = recorded.len() == 1 && recorded[0] == request;
            let verified_scripted_response = response.model == "mock-decision-1"
                && matches!(
                    response.answers.get("is_billing"),
                    Some(DecisionAnswer::Noul { probability }) if (*probability - 0.87).abs() < 1e-6
                );

            MockDecisionObservation {
                request_recorded,
                verified_scripted_response,
            }
        }
    }

    pub(crate) struct ClefQwenNativeFixture {
        driver: ClefQwenNativeDriver,
    }

    impl AsyncFixture for ClefQwenNativeFixture {
        type ProtocolDriver = ClefQwenNativeDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: ClefQwenNativeDriver::new(),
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

use clef_qwen_native_driver::ClefQwenNativeFixture;
use ewe_specs::AsyncFixture;
use spec::{clef_qwen_decision_cases, ClefQwenDecisionSpec};

clef_qwen_decision_cases!(native, ClefQwenNativeFixture);
