//! Executable acceptance specification for Story 01 (`01-jev-decision-provider`).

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

    /// Observation from model catalog discovery and selection.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DiscoveryObservation {
        /// Indicates whether the provider returned at least one model descriptor.
        pub catalog_non_empty: bool,
        /// Resolved model identifier name.
        pub selected_model_name: String,
        /// Indicates whether the descriptor reports the `TypeSafe` Jev provider identity.
        pub provider_identity_matches: bool,
    }

    /// Observation from routing a decision model through `DecisionRouter`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RoutingObservation {
        /// Resolved decision model name.
        pub decision_model_name: String,
        /// Indicates whether the chat router still resolves its registered chat model.
        pub chat_router_resolves_chat: bool,
        /// Indicates whether the chat router rejects the Jev decision model.
        pub chat_router_rejects_jev: bool,
    }

    /// Observation from looking up an unknown model identifier.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UnknownLookupObservation {
        /// Indicates whether the provider returned `DecisionError::ModelNotFound`.
        pub provider_not_found: bool,
        /// Indicates whether the router returned `DecisionError::ModelNotFound`.
        pub router_not_found: bool,
    }

    /// Observation from evaluating `noul`, `choice`, and `score` together.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MultiQuestionObservation {
        /// Number of remote requests sent.
        pub remote_calls: usize,
        /// Resolved model identifier returned by the response.
        pub model_name: String,
        /// Number of answers returned in the response.
        pub answer_count: usize,
        /// Indicates whether exact three requested question keys are present with matching types.
        pub exact_three_typed_answers: bool,
        /// Indicates whether the `noul` probability is finite and in `0..=1`.
        pub noul_valid: bool,
        /// Indicates whether the `choice` answer is valid and sums to 1 within tolerance.
        pub choice_valid: bool,
        /// Indicates whether the `score` answer has valid score, confidence, legend, and sum.
        pub score_valid: bool,
        /// Indicates whether token usage values are non-negative.
        pub usage_non_negative: bool,
    }

    /// Observation from evaluating a single-question or image-mode decision request.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SingleAnswerObservation {
        /// Indicates whether the `TypeSafe-Danger-Zone-Images: true` header was sent.
        pub image_mode_enabled: bool,
        /// Indicates whether the expected typed `choice` answer matched.
        pub choice_answer_valid: bool,
        /// Indicates whether the expected typed `box` answer satisfied coordinate bounds.
        pub box_answer_valid: bool,
        /// Indicates whether the expected typed `noul` answer matched.
        pub noul_answer_valid: bool,
    }

    /// Observation from local validation or remote error failure paths.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct FailureObservation {
        /// Total remote HTTP requests transmitted across all checked cases.
        pub remote_calls: usize,
        /// Indicates whether every case failed with `DecisionError::MissingCredentials`.
        pub all_missing_credentials: bool,
        /// Indicates whether every case failed with `DecisionError::Validation`.
        pub all_validation_errors: bool,
        /// Indicates whether the remote error body length stayed within the configured byte cap.
        pub provider_error_capped: bool,
        /// Indicates whether the remote response mapped to `DecisionError::Authentication`.
        pub authentication_error: bool,
        /// Indicates whether timeout and oversized success body returned transport or size-limit errors.
        pub transport_or_size_limit_error: bool,
        /// Indicates whether every malformed or invalid remote payload returned `DecisionError::ResponseIntegrity`.
        pub all_response_integrity_errors: bool,
        /// Indicates whether zero partial answers were returned.
        pub no_partial_answers: bool,
    }

    /// Protocol driver boundary for Story 01 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait JevDecisionProtocol {
        /// Stages a configured Jev decision provider with valid credentials.
        fn stage_configured_provider(&mut self) -> SetupObservation;

        /// Discovers available decision models and selects the configured Jev model.
        fn discover_and_select_jev_model(&mut self) -> DiscoveryObservation;

        /// Stages a `DecisionRouter` with a registered Jev decision provider.
        fn stage_decision_router(&mut self) -> SetupObservation;

        /// Resolves the configured Jev decision model through `DecisionRouter`.
        fn resolve_jev_model_through_router(&mut self) -> RoutingObservation;

        /// Stages an isolated chat `ProviderRouter` alongside a `DecisionRouter`.
        fn stage_chat_and_decision_routers(&mut self) -> SetupObservation;

        /// Resolves the Jev model through `DecisionRouter` and verifies chat router isolation.
        fn resolve_decision_and_check_chat_router(&mut self) -> RoutingObservation;

        /// Requests an unknown decision model identifier from both provider and router.
        fn lookup_unknown_model_identifier(&mut self) -> UnknownLookupObservation;

        /// Stages a Jev decision provider configured with no credentials.
        fn stage_provider_without_credentials(&mut self) -> SetupObservation;

        /// Submits a valid decision request to a model without credentials.
        async fn submit_valid_request_without_credentials(&mut self) -> FailureObservation;

        /// Stages a ready Jev decision model.
        fn stage_ready_decision_model(&mut self) -> SetupObservation;

        /// Stages a customer billing complaint application state.
        fn stage_billing_complaint_state(&mut self) -> SetupObservation;

        /// Evaluates `noul`, `choice`, and `score` questions together in one pass.
        async fn evaluate_noul_choice_and_score(&mut self) -> MultiQuestionObservation;

        /// Stages a structured key-value application state.
        fn stage_structured_state(&mut self) -> SetupObservation;

        /// Evaluates a `choice` question against the staged structured state.
        async fn evaluate_choice_against_structured_state(&mut self) -> SingleAnswerObservation;

        /// Stages a named non-empty image asset referenced by the state and `box` question.
        fn stage_image_asset_for_box(&mut self) -> SetupObservation;

        /// Evaluates the staged `box` localization question.
        async fn evaluate_box_question(&mut self) -> SingleAnswerObservation;

        /// Stages a named non-empty image asset referenced by the state for a `noul` question.
        fn stage_image_asset_for_noul(&mut self) -> SetupObservation;

        /// Evaluates a `noul` question against the staged image-bearing state.
        async fn evaluate_noul_against_image_state(&mut self) -> SingleAnswerObservation;

        /// Evaluates requests with empty questions, blank keys, blank instructions, or blank text state.
        async fn evaluate_empty_or_blank_requests(&mut self) -> FailureObservation;

        /// Evaluates `choice` questions with zero options or more than 255 options.
        async fn evaluate_choice_out_of_range(&mut self) -> FailureObservation;

        /// Evaluates `score` questions with fewer than 2 levels or more than 10 levels.
        async fn evaluate_score_out_of_range(&mut self) -> FailureObservation;

        /// Evaluates requests with unsupported image formats or zero-byte payloads.
        async fn evaluate_unsupported_or_empty_image(&mut self) -> FailureObservation;

        /// Evaluates a `box` question with no attached image assets.
        async fn evaluate_box_without_image(&mut self) -> FailureObservation;

        /// Stages malformed and empty endpoint addresses for provider configuration.
        fn stage_invalid_endpoint_configs(&mut self) -> SetupObservation;

        /// Attempts to configure the Jev provider with each staged invalid endpoint.
        fn configure_staged_providers(&mut self) -> FailureObservation;

        /// Stages a remote error response with a body exceeding the configured error-body cap.
        fn stage_remote_oversized_error_mode(&mut self) -> SetupObservation;

        /// Stages a remote unauthorized response.
        fn stage_remote_unauthorized_mode(&mut self) -> SetupObservation;

        /// Stages a remote timeout and an oversized success body response.
        fn stage_remote_timeout_and_oversized_success_mode(&mut self) -> SetupObservation;

        /// Stages malformed output and answer integrity violation payloads.
        fn stage_remote_integrity_violation_mode(&mut self) -> SetupObservation;

        /// Evaluates a valid decision request against the staged remote failure mode.
        async fn evaluate_valid_request_against_staged_remote(&mut self) -> FailureObservation;
    }
}

pub(crate) mod dsl {
    use crate::protocol::{
        DiscoveryObservation, FailureObservation, JevDecisionProtocol, MultiQuestionObservation,
        RoutingObservation, SetupObservation, SingleAnswerObservation, UnknownLookupObservation,
    };

    /// Named Domain-Specific Language (DSL) steps for Story 01 scenarios.
    pub(crate) struct JevDecisionDsl<'a, D> {
        protocol_driver: &'a mut D,
        setup: Option<SetupObservation>,
        discovery: Option<DiscoveryObservation>,
        routing: Option<RoutingObservation>,
        unknown: Option<UnknownLookupObservation>,
        multi: Option<MultiQuestionObservation>,
        single: Option<SingleAnswerObservation>,
        failure: Option<FailureObservation>,
    }

    impl<'a, D: JevDecisionProtocol> JevDecisionDsl<'a, D> {
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                setup: None,
                discovery: None,
                routing: None,
                unknown: None,
                multi: None,
                single: None,
                failure: None,
            }
        }

        #[track_caller]
        pub(crate) fn given_a_configured_type_safe_jev_decision_provider_with_valid_credentials(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_configured_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) fn when_i_discover_available_decision_models_and_request_the_configured_jev_decision_model(
            &mut self,
        ) {
            self.discovery = Some(self.protocol_driver.discover_and_select_jev_model());
        }

        #[track_caller]
        pub(crate) fn then_i_receive_a_non_empty_list_of_decision_model_descriptors(&self) {
            let obs = self.discovery.as_ref().expect("discovery observation");
            assert!(obs.catalog_non_empty);
        }

        #[track_caller]
        pub(crate) fn and_i_receive_a_ready_decision_model_for_that_model_identifier(&self) {
            let obs = self.discovery.as_ref().expect("discovery observation");
            assert_eq!(obs.selected_model_name, "jev-latest");
        }

        #[track_caller]
        pub(crate) fn and_its_descriptor_reports_the_type_safe_jev_provider_identity(&self) {
            let obs = self.discovery.as_ref().expect("discovery observation");
            assert!(obs.provider_identity_matches);
        }

        #[track_caller]
        pub(crate) fn given_a_decision_router_with_a_registered_type_safe_jev_decision_provider(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_decision_router();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) fn when_i_resolve_the_configured_jev_decision_model_through_the_router(
            &mut self,
        ) {
            self.routing = Some(self.protocol_driver.resolve_jev_model_through_router());
        }

        #[track_caller]
        pub(crate) fn then_the_router_returns_the_matching_decision_model(&self) {
            let obs = self.routing.as_ref().expect("routing observation");
            assert_eq!(obs.decision_model_name, "jev-latest");
        }

        #[track_caller]
        pub(crate) fn given_a_chat_router_with_a_registered_chat_provider_and_a_decision_router_with_a_registered_type_safe_jev_decision_provider(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_chat_and_decision_routers();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) fn when_i_resolve_the_configured_jev_decision_model_through_the_decision_router(
            &mut self,
        ) {
            self.routing = Some(
                self.protocol_driver
                    .resolve_decision_and_check_chat_router(),
            );
        }

        #[track_caller]
        pub(crate) fn then_the_decision_router_returns_the_jev_decision_model(&self) {
            let obs = self.routing.as_ref().expect("routing observation");
            assert_eq!(obs.decision_model_name, "jev-latest");
        }

        #[track_caller]
        pub(crate) fn and_the_chat_router_still_resolves_only_its_registered_chat_model(&self) {
            let obs = self.routing.as_ref().expect("routing observation");
            assert!(obs.chat_router_resolves_chat);
            assert!(obs.chat_router_rejects_jev);
        }

        pub(crate) fn when_i_request_an_unknown_decision_model_identifier_from_the_provider_and_the_router(
            &mut self,
        ) {
            self.unknown = Some(self.protocol_driver.lookup_unknown_model_identifier());
        }

        #[track_caller]
        pub(crate) fn then_both_lookups_fail_with_a_model_not_found_error(&self) {
            let obs = self.unknown.as_ref().expect("unknown lookup observation");
            assert!(obs.provider_not_found);
            assert!(obs.router_not_found);
        }

        #[track_caller]
        pub(crate) fn given_a_type_safe_jev_decision_provider_configured_with_no_credentials(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_provider_without_credentials();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_submit_a_valid_decision_request_to_a_selected_model(&mut self) {
            self.failure = Some(
                self.protocol_driver
                    .submit_valid_request_without_credentials()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_missing_credentials_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.all_missing_credentials);
        }

        #[track_caller]
        pub(crate) fn and_no_remote_request_is_sent(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert_eq!(obs.remote_calls, 0);
        }

        #[track_caller]
        pub(crate) fn given_a_ready_type_safe_jev_decision_model(&mut self) {
            let obs = self.protocol_driver.stage_ready_decision_model();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_an_application_state_describing_a_customer_billing_complaint(&mut self) {
            let obs = self.protocol_driver.stage_billing_complaint_state();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_noul_question_a_choice_question_and_a_score_question_together(
            &mut self,
        ) {
            self.multi = Some(self.protocol_driver.evaluate_noul_choice_and_score().await);
        }

        #[track_caller]
        pub(crate) fn then_the_response_contains_typed_answers_for_exactly_those_three_requested_question_identifiers(
            &self,
        ) {
            let obs = self.multi.as_ref().expect("multi-question observation");
            assert_eq!(obs.remote_calls, 1);
            assert_eq!(obs.answer_count, 3);
            assert!(obs.exact_three_typed_answers);
        }

        #[track_caller]
        pub(crate) fn and_the_noul_answer_provides_a_finite_probability_of_true_between_0_and_1(
            &self,
        ) {
            let obs = self.multi.as_ref().expect("multi-question observation");
            assert!(obs.noul_valid);
        }

        #[track_caller]
        pub(crate) fn and_the_choice_answer_provides_a_winning_choice_from_the_requested_options_a_finite_confidence_score_in_0_to_1_and_option_probabilities_summing_to_1_within_tolerance(
            &self,
        ) {
            let obs = self.multi.as_ref().expect("multi-question observation");
            assert!(obs.choice_valid);
        }

        #[track_caller]
        pub(crate) fn and_the_score_answer_provides_a_finite_weighted_score_within_0_to_n_minus_1_a_finite_confidence_score_in_0_to_1_a_0_based_legend_and_level_probabilities_summing_to_1_within_tolerance(
            &self,
        ) {
            let obs = self.multi.as_ref().expect("multi-question observation");
            assert!(obs.score_valid);
        }

        #[track_caller]
        pub(crate) fn and_the_response_reports_non_negative_token_usage_and_the_resolved_model_identifier(
            &self,
        ) {
            let obs = self.multi.as_ref().expect("multi-question observation");
            assert!(obs.usage_non_negative);
            assert_eq!(obs.model_name, "jev-latest");
        }

        #[track_caller]
        pub(crate) fn and_a_structured_key_value_application_state(&mut self) {
            let obs = self.protocol_driver.stage_structured_state();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_choice_question_against_the_structured_state(
            &mut self,
        ) {
            self.single = Some(
                self.protocol_driver
                    .evaluate_choice_against_structured_state()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_response_returns_the_typed_choice_answer_for_that_question_identifier(
            &self,
        ) {
            let obs = self.single.as_ref().expect("single answer observation");
            assert!(obs.choice_answer_valid);
        }

        #[track_caller]
        pub(crate) fn and_a_named_non_empty_image_asset_in_a_supported_format_referenced_by_the_state_and_box_question(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_image_asset_for_box();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_the_box_question(&mut self) {
            self.single = Some(self.protocol_driver.evaluate_box_question().await);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_enables_image_evaluation_mode_automatically_on_the_remote_request(
            &self,
        ) {
            let obs = self.single.as_ref().expect("single answer observation");
            assert!(obs.image_mode_enabled);
        }

        #[track_caller]
        pub(crate) fn and_the_response_returns_a_box_answer_with_finite_fractional_coordinates_satisfying_left_less_than_right_and_top_less_than_bottom_in_0_to_1_and_a_finite_confidence_score(
            &self,
        ) {
            let obs = self.single.as_ref().expect("single answer observation");
            assert!(obs.box_answer_valid);
        }

        #[track_caller]
        pub(crate) fn and_a_named_non_empty_image_asset_in_a_supported_format_referenced_by_the_state(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_image_asset_for_noul();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_noul_question_against_that_state(&mut self) {
            self.single = Some(
                self.protocol_driver
                    .evaluate_noul_against_image_state()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn and_the_response_returns_the_typed_noul_answer(&self) {
            let obs = self.single.as_ref().expect("single answer observation");
            assert!(obs.noul_answer_valid);
        }

        pub(crate) async fn when_i_evaluate_a_request_with_an_empty_questions_map_or_a_blank_question_key_or_blank_instructions_or_blank_text_state(
            &mut self,
        ) {
            self.failure = Some(
                self.protocol_driver
                    .evaluate_empty_or_blank_requests()
                    .await,
            );
        }

        pub(crate) async fn when_i_evaluate_a_choice_question_with_an_out_of_range_criteria_count(
            &mut self,
        ) {
            self.failure = Some(self.protocol_driver.evaluate_choice_out_of_range().await);
        }

        pub(crate) async fn when_i_evaluate_a_score_question_with_an_out_of_range_rubric_level_count(
            &mut self,
        ) {
            self.failure = Some(self.protocol_driver.evaluate_score_out_of_range().await);
        }

        pub(crate) async fn when_i_evaluate_a_request_containing_an_image_asset_with_an_unsupported_format_or_zero_bytes(
            &mut self,
        ) {
            self.failure = Some(
                self.protocol_driver
                    .evaluate_unsupported_or_empty_image()
                    .await,
            );
        }

        pub(crate) async fn when_i_evaluate_a_box_question_with_no_attached_image_assets_or_an_empty_assets_map(
            &mut self,
        ) {
            self.failure = Some(self.protocol_driver.evaluate_box_without_image().await);
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_validation_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.all_validation_errors);
        }

        #[track_caller]
        pub(crate) fn given_a_type_safe_jev_decision_provider_configuration_with_a_malformed_or_empty_endpoint_address(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_invalid_endpoint_configs();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) fn when_i_configure_the_provider(&mut self) {
            self.failure = Some(self.protocol_driver.configure_staged_providers());
        }

        #[track_caller]
        pub(crate) fn then_configuration_fails_with_a_validation_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.all_validation_errors);
        }

        #[track_caller]
        pub(crate) fn and_the_remote_service_responds_with_an_error_status_and_a_body_exceeding_the_configured_error_body_limit(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_remote_oversized_error_mode();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_remote_service_responds_with_an_unauthorized_status(&mut self) {
            let obs = self.protocol_driver.stage_remote_unauthorized_mode();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_remote_service_exceeds_the_configured_timeout_or_sends_a_success_body_exceeding_the_configured_success_body_limit(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_remote_timeout_and_oversized_success_mode();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_remote_service_returns_malformed_output_omits_a_requested_question_includes_an_extra_question_returns_a_wrong_answer_type_returns_a_non_finite_or_out_of_range_probability_returns_an_invalid_choice_winner_or_returns_an_inverted_box(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_remote_integrity_violation_mode();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_valid_decision_request(&mut self) {
            self.failure = Some(
                self.protocol_driver
                    .evaluate_valid_request_against_staged_remote()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_provider_error_containing_at_most_the_configured_error_body_limit(
            &self,
        ) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.provider_error_capped);
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_an_authentication_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.authentication_error);
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_transport_or_size_limit_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.transport_or_size_limit_error);
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_response_integrity_error(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.all_response_integrity_errors);
        }

        #[track_caller]
        pub(crate) fn and_no_partial_answers_are_returned(&self) {
            let obs = self.failure.as_ref().expect("failure observation");
            assert!(obs.no_partial_answers);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::JevDecisionDsl;
    use crate::protocol::JevDecisionProtocol;

    pub(crate) struct JevDecisionSpec<'a, F: AsyncFixture> {
        dsl: JevDecisionDsl<'a, F::ProtocolDriver>,
    }

    #[allow(clippy::unused_async)]
    #[specification(tests = jev_decision_cases, async_fixture)]
    impl<'a, F> JevDecisionSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: JevDecisionProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: JevDecisionDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn caller_discovers_and_selects_a_jev_decision_model_from_a_configured_provider(
            &mut self,
        ) {
            self.dsl
                .given_a_configured_type_safe_jev_decision_provider_with_valid_credentials();
            self.dsl
                .when_i_discover_available_decision_models_and_request_the_configured_jev_decision_model();
            self.dsl
                .then_i_receive_a_non_empty_list_of_decision_model_descriptors();
            self.dsl
                .and_i_receive_a_ready_decision_model_for_that_model_identifier();
            self.dsl
                .and_its_descriptor_reports_the_type_safe_jev_provider_identity();
        }

        #[scenario]
        #[valtron::test]
        pub async fn caller_routes_a_decision_model_identifier_through_the_decision_router(
            &mut self,
        ) {
            self.dsl
                .given_a_decision_router_with_a_registered_type_safe_jev_decision_provider();
            self.dsl
                .when_i_resolve_the_configured_jev_decision_model_through_the_router();
            self.dsl
                .then_the_router_returns_the_matching_decision_model();
        }

        #[scenario]
        #[valtron::test]
        pub async fn decision_router_keeps_chat_model_routing_unchanged(&mut self) {
            self.dsl
                .given_a_chat_router_with_a_registered_chat_provider_and_a_decision_router_with_a_registered_type_safe_jev_decision_provider();
            self.dsl
                .when_i_resolve_the_configured_jev_decision_model_through_the_decision_router();
            self.dsl
                .then_the_decision_router_returns_the_jev_decision_model();
            self.dsl
                .and_the_chat_router_still_resolves_only_its_registered_chat_model();
        }

        #[scenario]
        #[valtron::test]
        pub async fn provider_and_router_reject_lookup_of_an_unknown_model_identifier(&mut self) {
            self.dsl
                .given_a_decision_router_with_a_registered_type_safe_jev_decision_provider();
            self.dsl
                .when_i_request_an_unknown_decision_model_identifier_from_the_provider_and_the_router();
            self.dsl
                .then_both_lookups_fail_with_a_model_not_found_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn provider_rejects_decision_evaluation_when_credentials_are_missing(&mut self) {
            self.dsl
                .given_a_type_safe_jev_decision_provider_configured_with_no_credentials();
            self.dsl
                .when_i_submit_a_valid_decision_request_to_a_selected_model()
                .await;
            self.dsl
                .then_the_call_fails_with_a_missing_credentials_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_noul_choice_and_score_questions_in_one_pass(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_an_application_state_describing_a_customer_billing_complaint();
            self.dsl
                .when_i_evaluate_a_noul_question_a_choice_question_and_a_score_question_together()
                .await;
            self.dsl
                .then_the_response_contains_typed_answers_for_exactly_those_three_requested_question_identifiers();
            self.dsl
                .and_the_noul_answer_provides_a_finite_probability_of_true_between_0_and_1();
            self.dsl
                .and_the_choice_answer_provides_a_winning_choice_from_the_requested_options_a_finite_confidence_score_in_0_to_1_and_option_probabilities_summing_to_1_within_tolerance();
            self.dsl
                .and_the_score_answer_provides_a_finite_weighted_score_within_0_to_n_minus_1_a_finite_confidence_score_in_0_to_1_a_0_based_legend_and_level_probabilities_summing_to_1_within_tolerance();
            self.dsl
                .and_the_response_reports_non_negative_token_usage_and_the_resolved_model_identifier();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_structured_data_state(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl.and_a_structured_key_value_application_state();
            self.dsl
                .when_i_evaluate_a_choice_question_against_the_structured_state()
                .await;
            self.dsl
                .then_the_response_returns_the_typed_choice_answer_for_that_question_identifier();
        }

        #[scenario]
        #[valtron::test]
        pub async fn locate_an_object_in_an_attached_image_asset_with_a_box_question(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_a_named_non_empty_image_asset_in_a_supported_format_referenced_by_the_state_and_box_question();
            self.dsl.when_i_evaluate_the_box_question().await;
            self.dsl
                .then_the_provider_enables_image_evaluation_mode_automatically_on_the_remote_request();
            self.dsl
                .and_the_response_returns_a_box_answer_with_finite_fractional_coordinates_satisfying_left_less_than_right_and_top_less_than_bottom_in_0_to_1_and_a_finite_confidence_score();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_a_non_box_question_against_an_attached_image_asset(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_a_named_non_empty_image_asset_in_a_supported_format_referenced_by_the_state();
            self.dsl
                .when_i_evaluate_a_noul_question_against_that_state()
                .await;
            self.dsl
                .then_the_provider_enables_image_evaluation_mode_automatically_on_the_remote_request();
            self.dsl.and_the_response_returns_the_typed_noul_answer();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_a_decision_request_with_no_questions_or_blank_keys_and_instructions(
            &mut self,
        ) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .when_i_evaluate_a_request_with_an_empty_questions_map_or_a_blank_question_key_or_blank_instructions_or_blank_text_state()
                .await;
            self.dsl.then_the_call_fails_with_a_validation_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_a_choice_question_with_zero_options_or_more_than_255_options(
            &mut self,
        ) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .when_i_evaluate_a_choice_question_with_an_out_of_range_criteria_count()
                .await;
            self.dsl.then_the_call_fails_with_a_validation_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_a_score_question_with_fewer_than_2_levels_or_more_than_10_levels(
            &mut self,
        ) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .when_i_evaluate_a_score_question_with_an_out_of_range_rubric_level_count()
                .await;
            self.dsl.then_the_call_fails_with_a_validation_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_an_image_asset_with_an_unsupported_format_or_empty_payload(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .when_i_evaluate_a_request_containing_an_image_asset_with_an_unsupported_format_or_zero_bytes()
                .await;
            self.dsl.then_the_call_fails_with_a_validation_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_a_box_question_when_no_image_asset_is_attached(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .when_i_evaluate_a_box_question_with_no_attached_image_assets_or_an_empty_assets_map()
                .await;
            self.dsl.then_the_call_fails_with_a_validation_error();
            self.dsl.and_no_remote_request_is_sent();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_a_provider_configuration_with_an_invalid_endpoint_address(&mut self) {
            self.dsl
                .given_a_type_safe_jev_decision_provider_configuration_with_a_malformed_or_empty_endpoint_address();
            self.dsl.when_i_configure_the_provider();
            self.dsl.then_configuration_fails_with_a_validation_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn remote_service_returns_an_error_response_with_an_oversized_body(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_the_remote_service_responds_with_an_error_status_and_a_body_exceeding_the_configured_error_body_limit();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_provider_error_containing_at_most_the_configured_error_body_limit();
            self.dsl.and_no_partial_answers_are_returned();
        }

        #[scenario]
        #[valtron::test]
        pub async fn remote_service_rejects_authentication_credentials(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_the_remote_service_responds_with_an_unauthorized_status();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl.then_the_call_fails_with_an_authentication_error();
            self.dsl.and_no_partial_answers_are_returned();
        }

        #[scenario]
        #[valtron::test]
        pub async fn remote_service_times_out_or_returns_an_oversized_success_body(&mut self) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_the_remote_service_exceeds_the_configured_timeout_or_sends_a_success_body_exceeding_the_configured_success_body_limit();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_transport_or_size_limit_error();
            self.dsl.and_no_partial_answers_are_returned();
        }

        #[scenario]
        #[valtron::test]
        pub async fn remote_service_returns_malformed_output_extra_or_missing_answers_or_out_of_range_values(
            &mut self,
        ) {
            self.dsl.given_a_ready_type_safe_jev_decision_model();
            self.dsl
                .and_the_remote_service_returns_malformed_output_omits_a_requested_question_includes_an_extra_question_returns_a_wrong_answer_type_returns_a_non_finite_or_out_of_range_probability_returns_an_invalid_choice_winner_or_returns_an_inverted_box();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_response_integrity_error();
            self.dsl.and_no_partial_answers_are_returned();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use jev_decision_cases;
}

mod jev_native_driver {
    use std::collections::BTreeMap;
    use std::time::Duration;

    use ewe_specs::AsyncFixture;
    use foundation_ai::backends::jev_provider::{JevConfig, JevDecisionProvider, JEV_PROVIDER_ID};
    use foundation_ai::types::{
        BoxModel, DecisionAnswer, DecisionAsset, DecisionError, DecisionImageData,
        DecisionImageFormat, DecisionModel, DecisionProvider, DecisionProviderLimits,
        DecisionQuestion, DecisionRequest, DecisionResponse, DecisionRouter, DecisionState,
        ImageContent, MimeType, ModelId, ModelProvider, ModelProviderDescriptor, ModelProviders,
        ModelSpec, ProviderRouter, RoutableProvider, RoutableProviderBox,
    };
    use foundation_testing::http::{HttpRequest, HttpResponse};

    use crate::infra::fixtures::jev_decision::{
        configured_jev_provider, default_jev_model_id, deterministic_ctx, json_response,
        sample_png_asset, simple_noul_request, MockJevServer,
    };
    use crate::protocol::{
        DiscoveryObservation, FailureObservation, JevDecisionProtocol, MultiQuestionObservation,
        RoutingObservation, SetupObservation, SingleAnswerObservation, UnknownLookupObservation,
    };

    #[derive(Clone, Copy)]
    enum RemoteFailureMode {
        None,
        OversizedErrorBody,
        Unauthorized,
        TimeoutOrOversizedSuccess,
        IntegrityViolations,
    }

    struct EvalResult {
        result: Result<DecisionResponse, DecisionError>,
        remote_calls: usize,
        danger_zone_images_header: Option<String>,
    }

    struct StrictChatRoutable {
        inner: RoutableProviderBox<foundation_ai::backends::workers_ai::WorkersAiProvider>,
        allowed_model: String,
    }

    impl RoutableProvider for StrictChatRoutable {
        fn name(&self) -> &str {
            self.inner.name()
        }

        fn provider_id(&self) -> ModelProviders {
            self.inner.provider_id()
        }

        fn describe(&self) -> Option<ModelProviderDescriptor> {
            self.inner.describe()
        }

        fn serves(&self, model_id: &ModelId) -> bool {
            model_id.name() == self.allowed_model
        }

        fn get_one(&self, model_id: &ModelId) -> Option<ModelSpec> {
            if self.serves(model_id) {
                self.inner.get_one(model_id)
            } else {
                None
            }
        }

        fn get_all(&self, model_id: &ModelId) -> Vec<ModelSpec> {
            self.get_one(model_id).into_iter().collect()
        }

        fn get_model(&self, model_id: &ModelId) -> Option<BoxModel> {
            if self.serves(model_id) {
                self.inner.get_model(model_id)
            } else {
                None
            }
        }
    }

    pub(crate) struct JevNativeDriver {
        api_key: Option<String>,
        staged_endpoints: Vec<String>,
        staged_request: Option<DecisionRequest>,
        remote_mode: RemoteFailureMode,
    }

    impl JevNativeDriver {
        fn new() -> Self {
            Self {
                api_key: Some(String::from("jev-test-key")),
                staged_endpoints: Vec::new(),
                staged_request: None,
                remote_mode: RemoteFailureMode::None,
            }
        }

        async fn evaluate_with_handler<F>(
            &self,
            request: DecisionRequest,
            limits: DecisionProviderLimits,
            handler: F,
        ) -> EvalResult
        where
            F: Fn(&HttpRequest) -> HttpResponse + Send + Sync + 'static,
        {
            let server = MockJevServer::start(handler);
            let provider =
                configured_jev_provider(server.base_url(), self.api_key.as_deref(), limits);
            let model = provider
                .get_model(default_jev_model_id())
                .expect("select default Jev model");
            let result = model.decide(request).await;
            let danger_zone_images_header = server
                .requests()
                .first()
                .and_then(|req| req.danger_zone_images.clone());
            EvalResult {
                result,
                remote_calls: server.calls(),
                danger_zone_images_header,
            }
        }

        fn billing_complaint_request() -> DecisionRequest {
            let mut questions = BTreeMap::new();
            questions.insert(
                String::from("is_billing"),
                DecisionQuestion::noul(
                    "Does this ticket describe a billing issue?",
                    Some("Mentions double charge, refund, or invoice."),
                    Some("Does not mention billing."),
                ),
            );
            let mut choice_criteria = BTreeMap::new();
            choice_criteria.insert(
                String::from("billing"),
                Some(String::from("Payment or refund issue")),
            );
            choice_criteria.insert(
                String::from("technical"),
                Some(String::from("Software bug")),
            );
            choice_criteria.insert(
                String::from("account"),
                Some(String::from("Login or profile")),
            );
            questions.insert(
                String::from("category"),
                DecisionQuestion::choice("Classify the ticket category.", choice_criteria),
            );
            questions.insert(
                String::from("frustration"),
                DecisionQuestion::score(
                    "Score customer frustration.",
                    vec![
                        String::from("Calm"),
                        String::from("Annoyed"),
                        String::from("Angry"),
                    ],
                ),
            );
            DecisionRequest::new(
                DecisionState::text("I was charged twice for my invoice and need a refund now."),
                questions,
            )
        }

        fn structured_state_request() -> DecisionRequest {
            let mut criteria = BTreeMap::new();
            criteria.insert(String::from("approve"), Some(String::from("Low risk")));
            criteria.insert(
                String::from("review"),
                Some(String::from("Manual check needed")),
            );
            let mut questions = BTreeMap::new();
            questions.insert(
                String::from("action"),
                DecisionQuestion::choice("Select the next action.", criteria),
            );
            DecisionRequest::new(
                DecisionState::structured(serde_json::json!({
                    "account_age_days": 420,
                    "amount_usd": 19.99,
                    "verified": true
                })),
                questions,
            )
        }

        fn box_localization_request() -> DecisionRequest {
            let mut questions = BTreeMap::new();
            questions.insert(
                String::from("submit_btn"),
                DecisionQuestion::bounding_box("Locate the submit button in screenshot."),
            );
            DecisionRequest::new(
                DecisionState::text("Inspect the attached image asset screenshot."),
                questions,
            )
            .with_asset("screenshot", sample_png_asset())
        }

        fn noul_with_image_request() -> DecisionRequest {
            let mut questions = BTreeMap::new();
            questions.insert(
                String::from("has_error_banner"),
                DecisionQuestion::noul("Does screenshot show an error banner?", None, None),
            );
            DecisionRequest::new(
                DecisionState::text("Inspect the attached image asset screenshot."),
                questions,
            )
            .with_asset("screenshot", sample_png_asset())
        }

        fn delayed_response(delay_ms: u64) -> HttpResponse {
            std::thread::sleep(Duration::from_millis(delay_ms));
            json_response(200, "OK", b"{}")
        }
    }

    impl JevDecisionProtocol for JevNativeDriver {
        fn stage_configured_provider(&mut self) -> SetupObservation {
            self.api_key = Some(String::from("jev-test-key"));
            SetupObservation { ready: true }
        }

        fn discover_and_select_jev_model(&mut self) -> DiscoveryObservation {
            let server = MockJevServer::start(|_| json_response(200, "OK", b"{}"));
            let provider = configured_jev_provider(
                server.base_url(),
                self.api_key.as_deref(),
                DecisionProviderLimits::default(),
            );
            let specs = provider.get_all().expect("discover decision models");
            let model = provider
                .get_model(default_jev_model_id())
                .expect("select default Jev decision model");
            let provider_identity_matches = model
                .descriptor()
                .is_some_and(|desc| desc.id == JEV_PROVIDER_ID);
            DiscoveryObservation {
                catalog_non_empty: !specs.is_empty(),
                selected_model_name: model.spec().name,
                provider_identity_matches,
            }
        }

        fn stage_decision_router(&mut self) -> SetupObservation {
            self.api_key = Some(String::from("jev-test-key"));
            SetupObservation { ready: true }
        }

        fn resolve_jev_model_through_router(&mut self) -> RoutingObservation {
            let server = MockJevServer::start(|_| json_response(200, "OK", b"{}"));
            let provider = configured_jev_provider(
                server.base_url(),
                self.api_key.as_deref(),
                DecisionProviderLimits::default(),
            );
            let mut router = DecisionRouter::new();
            router.register(provider);
            let model = router
                .get_model(default_jev_model_id())
                .expect("route default Jev model");
            RoutingObservation {
                decision_model_name: model.spec().name,
                chat_router_resolves_chat: false,
                chat_router_rejects_jev: false,
            }
        }

        fn stage_chat_and_decision_routers(&mut self) -> SetupObservation {
            self.api_key = Some(String::from("jev-test-key"));
            SetupObservation { ready: true }
        }

        fn resolve_decision_and_check_chat_router(&mut self) -> RoutingObservation {
            let server = MockJevServer::start(|_| json_response(200, "OK", b"{}"));
            let jev_provider = configured_jev_provider(
                server.base_url(),
                self.api_key.as_deref(),
                DecisionProviderLimits::default(),
            );
            let mut decision_router = DecisionRouter::new();
            decision_router.register(jev_provider);

            let chat_model_id = ModelId::Name("@cf/meta/llama-3.1-8b-instruct".into(), None);
            let chat_provider = foundation_ai::backends::workers_ai::WorkersAiProvider::api_token(
                "chat-token",
                deterministic_ctx(),
            )
            .create(None)
            .expect("create chat provider");
            let strict_chat = StrictChatRoutable {
                inner: RoutableProviderBox::new(chat_provider),
                allowed_model: String::from("@cf/meta/llama-3.1-8b-instruct"),
            };
            let chat_router = ProviderRouter::builder()
                .add_provider(Box::new(strict_chat))
                .build();

            let decision_spec = decision_router
                .get_model(default_jev_model_id())
                .expect("decision router resolves Jev model")
                .spec();
            let chat_router_resolves_chat = chat_router.get_model(&chat_model_id).is_ok();
            let chat_router_rejects_jev = chat_router.get_model(&default_jev_model_id()).is_err();

            RoutingObservation {
                decision_model_name: decision_spec.name,
                chat_router_resolves_chat,
                chat_router_rejects_jev,
            }
        }

        fn lookup_unknown_model_identifier(&mut self) -> UnknownLookupObservation {
            let server = MockJevServer::start(|_| json_response(200, "OK", b"{}"));
            let provider = configured_jev_provider(
                server.base_url(),
                self.api_key.as_deref(),
                DecisionProviderLimits::default(),
            );
            let unknown_id = ModelId::Name(String::from("unknown-jev-99"), None);
            let provider_not_found = matches!(
                provider.get_model(unknown_id.clone()),
                Err(DecisionError::ModelNotFound(_))
            );
            let mut router = DecisionRouter::new();
            router.register(provider);
            let router_not_found = matches!(
                router.get_model(unknown_id),
                Err(DecisionError::ModelNotFound(_))
            );
            UnknownLookupObservation {
                provider_not_found,
                router_not_found,
            }
        }

        fn stage_provider_without_credentials(&mut self) -> SetupObservation {
            self.api_key = None;
            SetupObservation { ready: true }
        }

        async fn submit_valid_request_without_credentials(&mut self) -> FailureObservation {
            let outcome = self
                .evaluate_with_handler(
                    simple_noul_request(),
                    DecisionProviderLimits::default(),
                    |_| json_response(200, "OK", b"{}"),
                )
                .await;
            FailureObservation {
                remote_calls: outcome.remote_calls,
                all_missing_credentials: matches!(
                    outcome.result,
                    Err(DecisionError::MissingCredentials(_))
                ),
                all_validation_errors: false,
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: outcome.result.is_err(),
            }
        }

        fn stage_ready_decision_model(&mut self) -> SetupObservation {
            self.api_key = Some(String::from("jev-test-key"));
            self.remote_mode = RemoteFailureMode::None;
            SetupObservation { ready: true }
        }

        fn stage_billing_complaint_state(&mut self) -> SetupObservation {
            self.staged_request = Some(Self::billing_complaint_request());
            SetupObservation { ready: true }
        }

        async fn evaluate_noul_choice_and_score(&mut self) -> MultiQuestionObservation {
            let body = serde_json::json!({
                "model": "jev-latest",
                "answers": {
                    "is_billing": { "type": "noul", "noul": 0.94 },
                    "category": {
                        "type": "choice",
                        "choice": "billing",
                        "confidence": 0.91,
                        "probabilities": {
                            "billing": 0.91,
                            "technical": 0.06,
                            "account": 0.03
                        }
                    },
                    "frustration": {
                        "type": "score",
                        "score": 1.65,
                        "confidence": 0.87,
                        "legend": { "0": "Calm", "1": "Annoyed", "2": "Angry" },
                        "probabilities": { "0": 0.05, "1": 0.25, "2": 0.70 }
                    }
                },
                "usage": { "input_tokens": 110, "output_tokens": 22, "total_tokens": 132 }
            });
            let raw_body = serde_json::to_vec(&body).expect("serialize response");
            let request = self
                .staged_request
                .take()
                .unwrap_or_else(Self::billing_complaint_request);
            let outcome = self
                .evaluate_with_handler(request, DecisionProviderLimits::default(), move |_| {
                    json_response(200, "OK", &raw_body)
                })
                .await;
            let response = outcome.result.expect("multi-question evaluation succeeds");

            let noul_valid = matches!(
                response.answers.get("is_billing"),
                Some(DecisionAnswer::Noul { probability })
                    if probability.is_finite() && (0.0..=1.0).contains(probability)
            );
            let choice_valid = matches!(
                response.answers.get("category"),
                Some(DecisionAnswer::Choice {
                    choice,
                    confidence,
                    probabilities,
                }) if choice == "billing"
                    && confidence.is_finite()
                    && (0.0..=1.0).contains(confidence)
                    && (probabilities.values().sum::<f64>() - 1.0).abs() <= 0.02
            );
            let score_valid = matches!(
                response.answers.get("frustration"),
                Some(DecisionAnswer::Score {
                    score,
                    confidence,
                    legend,
                    probabilities,
                }) if score.is_finite()
                    && (0.0..=2.0).contains(score)
                    && confidence.is_finite()
                    && (0.0..=1.0).contains(confidence)
                    && legend.len() == 3
                    && (probabilities.values().sum::<f64>() - 1.0).abs() <= 0.02
            );
            let usage_non_negative = response.usage.input >= 0.0
                && response.usage.output >= 0.0
                && response.usage.total_tokens >= 0.0;

            MultiQuestionObservation {
                remote_calls: outcome.remote_calls,
                model_name: response.model,
                answer_count: response.answers.len(),
                exact_three_typed_answers: response.answers.len() == 3
                    && noul_valid
                    && choice_valid
                    && score_valid,
                noul_valid,
                choice_valid,
                score_valid,
                usage_non_negative,
            }
        }

        fn stage_structured_state(&mut self) -> SetupObservation {
            self.staged_request = Some(Self::structured_state_request());
            SetupObservation { ready: true }
        }

        async fn evaluate_choice_against_structured_state(&mut self) -> SingleAnswerObservation {
            let body = serde_json::json!({
                "model": "jev-latest",
                "answers": {
                    "action": {
                        "type": "choice",
                        "choice": "approve",
                        "confidence": 0.96,
                        "probabilities": { "approve": 0.96, "review": 0.04 }
                    }
                },
                "usage": { "input_tokens": 45, "output_tokens": 8, "total_tokens": 53 }
            });
            let raw_body = serde_json::to_vec(&body).expect("serialize response");
            let request = self
                .staged_request
                .take()
                .unwrap_or_else(Self::structured_state_request);
            let outcome = self
                .evaluate_with_handler(request, DecisionProviderLimits::default(), move |_| {
                    json_response(200, "OK", &raw_body)
                })
                .await;
            let response = outcome
                .result
                .expect("structured state evaluation succeeds");
            let choice_answer_valid = matches!(
                response.answers.get("action"),
                Some(DecisionAnswer::Choice { choice, .. }) if choice == "approve"
            );
            SingleAnswerObservation {
                image_mode_enabled: outcome.danger_zone_images_header.as_deref() == Some("true"),
                choice_answer_valid,
                box_answer_valid: false,
                noul_answer_valid: false,
            }
        }

        fn stage_image_asset_for_box(&mut self) -> SetupObservation {
            self.staged_request = Some(Self::box_localization_request());
            SetupObservation { ready: true }
        }

        async fn evaluate_box_question(&mut self) -> SingleAnswerObservation {
            let body = serde_json::json!({
                "model": "jev-latest",
                "answers": {
                    "submit_btn": {
                        "type": "box",
                        "box": { "left": 0.12, "top": 0.25, "right": 0.48, "bottom": 0.62 },
                        "confidence": 0.93
                    }
                },
                "usage": { "input_tokens": 250, "output_tokens": 12, "total_tokens": 262 }
            });
            let raw_body = serde_json::to_vec(&body).expect("serialize response");
            let request = self
                .staged_request
                .take()
                .unwrap_or_else(Self::box_localization_request);
            let outcome = self
                .evaluate_with_handler(request, DecisionProviderLimits::default(), move |_| {
                    json_response(200, "OK", &raw_body)
                })
                .await;
            let response = outcome.result.expect("box evaluation succeeds");
            let box_answer_valid = matches!(
                response.answers.get("submit_btn"),
                Some(DecisionAnswer::Box { bbox, confidence })
                    if bbox.left >= 0.0
                        && bbox.left < bbox.right
                        && bbox.right <= 1.0
                        && bbox.top >= 0.0
                        && bbox.top < bbox.bottom
                        && bbox.bottom <= 1.0
                        && confidence.is_none_or(|c| c.is_finite() && (0.0..=1.0).contains(&c))
            );
            SingleAnswerObservation {
                image_mode_enabled: outcome.danger_zone_images_header.as_deref() == Some("true"),
                choice_answer_valid: false,
                box_answer_valid,
                noul_answer_valid: false,
            }
        }

        fn stage_image_asset_for_noul(&mut self) -> SetupObservation {
            self.staged_request = Some(Self::noul_with_image_request());
            SetupObservation { ready: true }
        }

        async fn evaluate_noul_against_image_state(&mut self) -> SingleAnswerObservation {
            let body = serde_json::json!({
                "model": "jev-latest",
                "answers": {
                    "has_error_banner": { "type": "noul", "noul": 0.81 }
                },
                "usage": { "input_tokens": 220, "output_tokens": 6, "total_tokens": 226 }
            });
            let raw_body = serde_json::to_vec(&body).expect("serialize response");
            let request = self
                .staged_request
                .take()
                .unwrap_or_else(Self::noul_with_image_request);
            let outcome = self
                .evaluate_with_handler(request, DecisionProviderLimits::default(), move |_| {
                    json_response(200, "OK", &raw_body)
                })
                .await;
            let response = outcome.result.expect("noul with image succeeds");
            let noul_answer_valid = matches!(
                response.answers.get("has_error_banner"),
                Some(DecisionAnswer::Noul { .. })
            );
            SingleAnswerObservation {
                image_mode_enabled: outcome.danger_zone_images_header.as_deref() == Some("true"),
                choice_answer_valid: false,
                box_answer_valid: false,
                noul_answer_valid,
            }
        }

        async fn evaluate_empty_or_blank_requests(&mut self) -> FailureObservation {
            let cases = vec![
                DecisionRequest::new(DecisionState::text("Valid state"), BTreeMap::new()),
                {
                    let mut questions = BTreeMap::new();
                    questions.insert(
                        String::from("   "),
                        DecisionQuestion::noul("Valid instructions", None, None),
                    );
                    DecisionRequest::new(DecisionState::text("Valid state"), questions)
                },
                {
                    let mut questions = BTreeMap::new();
                    questions.insert(
                        String::from("q1"),
                        DecisionQuestion::noul("   ", None, None),
                    );
                    DecisionRequest::new(DecisionState::text("Valid state"), questions)
                },
                {
                    let mut questions = BTreeMap::new();
                    questions.insert(
                        String::from("q1"),
                        DecisionQuestion::noul("Valid instructions", None, None),
                    );
                    DecisionRequest::new(DecisionState::text("   "), questions)
                },
            ];
            let mut all_validation_errors = true;
            let mut remote_calls = 0;
            for req in cases {
                let outcome = self
                    .evaluate_with_handler(req, DecisionProviderLimits::default(), |_| {
                        json_response(200, "OK", b"{}")
                    })
                    .await;
                all_validation_errors &=
                    matches!(outcome.result, Err(DecisionError::Validation(_)));
                remote_calls += outcome.remote_calls;
            }
            FailureObservation {
                remote_calls,
                all_missing_credentials: false,
                all_validation_errors,
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: true,
            }
        }

        async fn evaluate_choice_out_of_range(&mut self) -> FailureObservation {
            let zero_req = {
                let mut questions = BTreeMap::new();
                questions.insert(
                    String::from("c"),
                    DecisionQuestion::choice("Pick one", BTreeMap::new()),
                );
                DecisionRequest::new(DecisionState::text("State"), questions)
            };
            let too_many_req = {
                let mut criteria = BTreeMap::new();
                for i in 0..256 {
                    criteria.insert(format!("opt_{i}"), None);
                }
                let mut questions = BTreeMap::new();
                questions.insert(
                    String::from("c"),
                    DecisionQuestion::choice("Pick one", criteria),
                );
                DecisionRequest::new(DecisionState::text("State"), questions)
            };
            let mut all_validation_errors = true;
            let mut remote_calls = 0;
            for req in [zero_req, too_many_req] {
                let outcome = self
                    .evaluate_with_handler(req, DecisionProviderLimits::default(), |_| {
                        json_response(200, "OK", b"{}")
                    })
                    .await;
                all_validation_errors &=
                    matches!(outcome.result, Err(DecisionError::Validation(_)));
                remote_calls += outcome.remote_calls;
            }
            FailureObservation {
                remote_calls,
                all_missing_credentials: false,
                all_validation_errors,
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: true,
            }
        }

        async fn evaluate_score_out_of_range(&mut self) -> FailureObservation {
            let one_level = {
                let mut questions = BTreeMap::new();
                questions.insert(
                    String::from("s"),
                    DecisionQuestion::score("Rate", vec![String::from("only")]),
                );
                DecisionRequest::new(DecisionState::text("State"), questions)
            };
            let eleven_levels = {
                let levels = (0..11).map(|i| format!("level_{i}")).collect();
                let mut questions = BTreeMap::new();
                questions.insert(String::from("s"), DecisionQuestion::score("Rate", levels));
                DecisionRequest::new(DecisionState::text("State"), questions)
            };
            let mut all_validation_errors = true;
            let mut remote_calls = 0;
            for req in [one_level, eleven_levels] {
                let outcome = self
                    .evaluate_with_handler(req, DecisionProviderLimits::default(), |_| {
                        json_response(200, "OK", b"{}")
                    })
                    .await;
                all_validation_errors &=
                    matches!(outcome.result, Err(DecisionError::Validation(_)));
                remote_calls += outcome.remote_calls;
            }
            FailureObservation {
                remote_calls,
                all_missing_credentials: false,
                all_validation_errors,
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: true,
            }
        }

        async fn evaluate_unsupported_or_empty_image(&mut self) -> FailureObservation {
            let gif_rejected = matches!(
                DecisionAsset::from_image_content(&ImageContent {
                    b64: String::from("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7"),
                    mime_type: MimeType::ImageGif,
                }),
                Err(DecisionError::Validation(_))
            );
            let mut empty_request = simple_noul_request();
            empty_request.assets.insert(
                String::from("empty_img"),
                DecisionAsset::new(
                    DecisionImageFormat::Png,
                    DecisionImageData::Bytes(Vec::new()),
                ),
            );
            let outcome = self
                .evaluate_with_handler(empty_request, DecisionProviderLimits::default(), |_| {
                    json_response(200, "OK", b"{}")
                })
                .await;
            let empty_rejected = matches!(outcome.result, Err(DecisionError::Validation(_)));
            FailureObservation {
                remote_calls: outcome.remote_calls,
                all_missing_credentials: false,
                all_validation_errors: gif_rejected && empty_rejected,
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: true,
            }
        }

        async fn evaluate_box_without_image(&mut self) -> FailureObservation {
            let mut questions = BTreeMap::new();
            questions.insert(
                String::from("loc"),
                DecisionQuestion::bounding_box("Locate object"),
            );
            let req = DecisionRequest::new(DecisionState::text("No image attached"), questions);
            let outcome = self
                .evaluate_with_handler(req, DecisionProviderLimits::default(), |_| {
                    json_response(200, "OK", b"{}")
                })
                .await;
            FailureObservation {
                remote_calls: outcome.remote_calls,
                all_missing_credentials: false,
                all_validation_errors: matches!(outcome.result, Err(DecisionError::Validation(_))),
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: true,
            }
        }

        fn stage_invalid_endpoint_configs(&mut self) -> SetupObservation {
            self.staged_endpoints = vec![
                String::new(),
                String::from("   "),
                String::from("ftp://api.typesafe.ai"),
                String::from("not-a-url"),
                String::from("https://"),
            ];
            SetupObservation { ready: true }
        }

        fn configure_staged_providers(&mut self) -> FailureObservation {
            let mut all_validation_errors = !self.staged_endpoints.is_empty();
            for endpoint in &self.staged_endpoints {
                let config = JevConfig::new()
                    .with_base_url(endpoint)
                    .with_api_key("jev-test-key");
                let result = JevDecisionProvider::with_config(config, deterministic_ctx())
                    .create(None)
                    .map(|_| ());
                all_validation_errors &= matches!(result, Err(DecisionError::Validation(_)));
            }
            FailureObservation {
                remote_calls: 0,
                all_missing_credentials: false,
                all_validation_errors,
                provider_error_capped: false,
                authentication_error: false,
                transport_or_size_limit_error: false,
                all_response_integrity_errors: false,
                no_partial_answers: true,
            }
        }

        fn stage_remote_oversized_error_mode(&mut self) -> SetupObservation {
            self.remote_mode = RemoteFailureMode::OversizedErrorBody;
            SetupObservation { ready: true }
        }

        fn stage_remote_unauthorized_mode(&mut self) -> SetupObservation {
            self.remote_mode = RemoteFailureMode::Unauthorized;
            SetupObservation { ready: true }
        }

        fn stage_remote_timeout_and_oversized_success_mode(&mut self) -> SetupObservation {
            self.remote_mode = RemoteFailureMode::TimeoutOrOversizedSuccess;
            SetupObservation { ready: true }
        }

        fn stage_remote_integrity_violation_mode(&mut self) -> SetupObservation {
            self.remote_mode = RemoteFailureMode::IntegrityViolations;
            SetupObservation { ready: true }
        }

        async fn evaluate_valid_request_against_staged_remote(&mut self) -> FailureObservation {
            match self.remote_mode {
                RemoteFailureMode::OversizedErrorBody => {
                    let limits = DecisionProviderLimits::default().with_max_error_body_bytes(64);
                    let huge_error = vec![b'E'; 4096];
                    let outcome = self
                        .evaluate_with_handler(simple_noul_request(), limits, move |_| {
                            json_response(500, "Internal Server Error", &huge_error)
                        })
                        .await;
                    let provider_error_capped = matches!(
                        outcome.result,
                        Err(DecisionError::RemoteHttp { status: 500, ref body })
                            if body.len() <= 64
                    );
                    FailureObservation {
                        remote_calls: outcome.remote_calls,
                        all_missing_credentials: false,
                        all_validation_errors: false,
                        provider_error_capped,
                        authentication_error: false,
                        transport_or_size_limit_error: false,
                        all_response_integrity_errors: false,
                        no_partial_answers: outcome.result.is_err(),
                    }
                }
                RemoteFailureMode::Unauthorized => {
                    let outcome = self
                        .evaluate_with_handler(
                            simple_noul_request(),
                            DecisionProviderLimits::default(),
                            |_| {
                                json_response(
                                    401,
                                    "Unauthorized",
                                    br#"{"error":"invalid api key"}"#,
                                )
                            },
                        )
                        .await;
                    let authentication_error = matches!(
                        outcome.result,
                        Err(DecisionError::Authentication { status: 401, .. })
                    );
                    FailureObservation {
                        remote_calls: outcome.remote_calls,
                        all_missing_credentials: false,
                        all_validation_errors: false,
                        provider_error_capped: false,
                        authentication_error,
                        transport_or_size_limit_error: false,
                        all_response_integrity_errors: false,
                        no_partial_answers: outcome.result.is_err(),
                    }
                }
                RemoteFailureMode::TimeoutOrOversizedSuccess => {
                    let small_limit =
                        DecisionProviderLimits::default().with_max_response_body_bytes(32);
                    let large_ok = format!(
                        r#"{{"model":"jev-latest","answers":{{"is_billing":{{"type":"noul","noul":0.5}}}},"padding":"{}"}}"#,
                        "x".repeat(512)
                    )
                    .into_bytes();
                    let oversized = self
                        .evaluate_with_handler(simple_noul_request(), small_limit, move |_| {
                            json_response(200, "OK", &large_ok)
                        })
                        .await;
                    let oversized_ok = matches!(
                        oversized.result,
                        Err(DecisionError::ResponseTooLarge { limit: 32 })
                    );

                    let fast_timeout =
                        DecisionProviderLimits::default().with_request_timeout_ms(100);
                    let timed_out = self
                        .evaluate_with_handler(simple_noul_request(), fast_timeout, |_| {
                            Self::delayed_response(400)
                        })
                        .await;
                    let timeout_ok = matches!(
                        timed_out.result,
                        Err(DecisionError::Timeout(_) | DecisionError::Transport(_))
                    );

                    FailureObservation {
                        remote_calls: oversized.remote_calls + timed_out.remote_calls,
                        all_missing_credentials: false,
                        all_validation_errors: false,
                        provider_error_capped: false,
                        authentication_error: false,
                        transport_or_size_limit_error: oversized_ok && timeout_ok,
                        all_response_integrity_errors: false,
                        no_partial_answers: oversized.result.is_err() && timed_out.result.is_err(),
                    }
                }
                RemoteFailureMode::IntegrityViolations => {
                    let bad_payloads: Vec<(DecisionRequest, Vec<u8>)> = vec![
                        // Malformed JSON
                        (simple_noul_request(), b"{not json".to_vec()),
                        // Missing requested question
                        (
                            simple_noul_request(),
                            serde_json::to_vec(&serde_json::json!({
                                "model": "jev-latest",
                                "answers": {},
                                "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
                            }))
                            .expect("serialize missing question payload"),
                        ),
                        // Extra unrequested question
                        (
                            simple_noul_request(),
                            serde_json::to_vec(&serde_json::json!({
                                "model": "jev-latest",
                                "answers": {
                                    "is_billing": { "type": "noul", "noul": 0.5 },
                                    "extra_q": { "type": "noul", "noul": 0.5 }
                                },
                                "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
                            }))
                            .expect("serialize extra question payload"),
                        ),
                        // Wrong answer type
                        (
                            simple_noul_request(),
                            serde_json::to_vec(&serde_json::json!({
                                "model": "jev-latest",
                                "answers": {
                                    "is_billing": {
                                        "type": "choice",
                                        "choice": "yes",
                                        "confidence": 0.9,
                                        "probabilities": { "yes": 0.9, "no": 0.1 }
                                    }
                                },
                                "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
                            }))
                            .expect("serialize wrong answer type payload"),
                        ),
                        // Out-of-range probability
                        (
                            simple_noul_request(),
                            serde_json::to_vec(&serde_json::json!({
                                "model": "jev-latest",
                                "answers": {
                                    "is_billing": { "type": "noul", "noul": 1.5 }
                                },
                                "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
                            }))
                            .expect("serialize out-of-range probability payload"),
                        ),
                        // Invalid choice winner
                        (
                            Self::structured_state_request(),
                            serde_json::to_vec(&serde_json::json!({
                                "model": "jev-latest",
                                "answers": {
                                    "action": {
                                        "type": "choice",
                                        "choice": "nonexistent",
                                        "confidence": 0.9,
                                        "probabilities": { "approve": 0.9, "review": 0.1 }
                                    }
                                },
                                "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
                            }))
                            .expect("serialize invalid choice winner payload"),
                        ),
                        // Inverted bounding box
                        (
                            Self::box_localization_request(),
                            serde_json::to_vec(&serde_json::json!({
                                "model": "jev-latest",
                                "answers": {
                                    "submit_btn": {
                                        "type": "box",
                                        "box": { "left": 0.7, "top": 0.2, "right": 0.3, "bottom": 0.8 },
                                        "confidence": 0.9
                                    }
                                },
                                "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
                            }))
                            .expect("serialize inverted box payload"),
                        ),
                    ];

                    let mut all_response_integrity_errors = true;
                    let mut no_partial_answers = true;
                    let mut remote_calls = 0;
                    for (req, payload) in bad_payloads {
                        let outcome = self
                            .evaluate_with_handler(
                                req,
                                DecisionProviderLimits::default(),
                                move |_| json_response(200, "OK", &payload),
                            )
                            .await;
                        all_response_integrity_errors &=
                            matches!(outcome.result, Err(DecisionError::ResponseIntegrity(_)));
                        no_partial_answers &= outcome.result.is_err();
                        remote_calls += outcome.remote_calls;
                    }

                    FailureObservation {
                        remote_calls,
                        all_missing_credentials: false,
                        all_validation_errors: false,
                        provider_error_capped: false,
                        authentication_error: false,
                        transport_or_size_limit_error: false,
                        all_response_integrity_errors,
                        no_partial_answers,
                    }
                }
                RemoteFailureMode::None => FailureObservation {
                    remote_calls: 0,
                    all_missing_credentials: false,
                    all_validation_errors: false,
                    provider_error_capped: false,
                    authentication_error: false,
                    transport_or_size_limit_error: false,
                    all_response_integrity_errors: false,
                    no_partial_answers: false,
                },
            }
        }
    }

    pub(crate) struct JevNativeFixture {
        driver: JevNativeDriver,
    }

    impl AsyncFixture for JevNativeFixture {
        type ProtocolDriver = JevNativeDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: JevNativeDriver::new(),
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
use jev_native_driver::JevNativeFixture;
use spec::{jev_decision_cases, JevDecisionSpec};

jev_decision_cases!(native, JevNativeFixture);
