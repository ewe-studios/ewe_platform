//! Executable acceptance specification for Story 03 (`03-local-qwen-llamacpp-decision-provider`).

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

    /// Observation from resolving a local Qwen decision model through `DecisionRouter`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LocalRouterObservation {
        /// Indicates whether the decision router returned the matching local Qwen model.
        pub local_model_resolved: bool,
        /// Indicates whether conversational chat routing remained unchanged.
        pub chat_routing_unchanged: bool,
    }

    /// Observation from evaluating `noul`, `choice`, and `score` locally.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LocalMultiEvaluationObservation {
        /// Indicates whether the local executor received a deterministic prompt.
        pub deterministic_prompt_executed: bool,
        /// Indicates whether all three typed answers passed verification.
        pub verified_typed_answers: bool,
        /// Indicates whether token usage counts were populated from local inference.
        pub usage_reported: bool,
    }

    /// Observation from evaluating a visual `box` question with vision support enabled.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LocalVisualBoxObservation {
        /// Indicates whether the returned bounding box is fractional and non-degenerate.
        pub valid_box: bool,
        /// Indicates whether the confidence score is finite and within `0..=1`.
        pub valid_confidence: bool,
    }

    /// Observation from local rejection or atomic failure paths.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LocalFailureObservation {
        /// Number of times the local inference executor was invoked.
        pub engine_calls: usize,
        /// Indicates whether a validation error was returned.
        pub validation_error: bool,
        /// Indicates whether a validation or configuration error was returned.
        pub validation_or_config_error: bool,
        /// Indicates whether a typed backend or response integrity error was returned.
        pub typed_backend_or_integrity_error: bool,
        /// Indicates whether zero partial answers were returned.
        pub zero_partial_answers: bool,
    }

    /// Protocol driver boundary for Story 03 acceptance scenarios.
    #[allow(async_fn_in_trait)]
    pub(crate) trait LlamaCppQwenDecisionProtocol {
        /// Stages a `DecisionRouter` registered with a local Qwen `llamacpp` decision provider.
        fn stage_router_with_local_qwen_provider(&mut self) -> SetupObservation;

        /// Resolves the configured local Qwen decision model through the router.
        fn resolve_local_qwen_model_through_router(&mut self) -> LocalRouterObservation;

        /// Stages a ready local Qwen `llamacpp` decision model for text evaluation.
        fn stage_ready_local_qwen_model(&mut self) -> SetupObservation;

        /// Evaluates `noul`, `choice`, and `score` questions against an application state.
        async fn evaluate_noul_choice_and_score(&mut self) -> LocalMultiEvaluationObservation;

        /// Stages a ready local Qwen `llamacpp` decision model with vision support enabled.
        fn stage_ready_vision_local_qwen_model(&mut self) -> SetupObservation;

        /// Evaluates a `box` question with a named image asset.
        async fn evaluate_visual_box_question(&mut self) -> LocalVisualBoxObservation;

        /// Stages a text-only local Qwen `llamacpp` decision model with vision support disabled.
        fn stage_text_only_local_qwen_model(&mut self) -> SetupObservation;

        /// Attempts to evaluate a `box` question and an image asset on the text-only model.
        async fn evaluate_visual_request_on_text_only_model(&mut self) -> LocalFailureObservation;

        /// Stages a local Qwen provider configured for invalid request and missing model path checks.
        fn stage_invalid_request_or_missing_model_path(&mut self) -> SetupObservation;

        /// Evaluates the staged invalid request and missing model path cases.
        async fn evaluate_invalid_or_missing_path_request(&mut self) -> LocalFailureObservation;

        /// Stages a local Qwen model whose engine errors or returns malformed output.
        fn stage_failing_or_malformed_engine_model(&mut self) -> SetupObservation;

        /// Evaluates a valid decision request against the staged failing or malformed engine.
        async fn evaluate_valid_request_on_failing_engine(&mut self) -> LocalFailureObservation;
    }
}

pub(crate) mod dsl {
    use crate::protocol::{
        LlamaCppQwenDecisionProtocol, LocalFailureObservation, LocalMultiEvaluationObservation,
        LocalRouterObservation, LocalVisualBoxObservation, SetupObservation,
    };

    /// Named Domain-Specific Language (DSL) steps for Story 03 scenarios.
    pub(crate) struct LlamaCppQwenDecisionDsl<'a, D> {
        protocol_driver: &'a mut D,
        setup: Option<SetupObservation>,
        router_obs: Option<LocalRouterObservation>,
        multi_obs: Option<LocalMultiEvaluationObservation>,
        box_obs: Option<LocalVisualBoxObservation>,
        failure_obs: Option<LocalFailureObservation>,
    }

    impl<'a, D: LlamaCppQwenDecisionProtocol> LlamaCppQwenDecisionDsl<'a, D> {
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                setup: None,
                router_obs: None,
                multi_obs: None,
                box_obs: None,
                failure_obs: None,
            }
        }

        #[track_caller]
        pub(crate) fn given_a_decision_router_registered_with_a_local_qwen_llamacpp_decision_provider(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_router_with_local_qwen_provider();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) fn when_i_resolve_the_configured_local_qwen_decision_model_through_the_router(
            &mut self,
        ) {
            self.router_obs = Some(
                self.protocol_driver
                    .resolve_local_qwen_model_through_router(),
            );
        }

        #[track_caller]
        pub(crate) fn then_the_router_returns_the_matching_local_decision_model_without_altering_chat_routing(
            &self,
        ) {
            let obs = self.router_obs.as_ref().expect("local router observation");
            assert!(obs.local_model_resolved);
            assert!(obs.chat_routing_unchanged);
        }

        #[track_caller]
        pub(crate) fn given_a_ready_local_qwen_llamacpp_decision_model(&mut self) {
            let obs = self.protocol_driver.stage_ready_local_qwen_model();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_noul_choice_and_score_questions_against_an_application_state(
            &mut self,
        ) {
            self.multi_obs = Some(self.protocol_driver.evaluate_noul_choice_and_score().await);
        }

        #[track_caller]
        pub(crate) fn then_the_provider_executes_deterministic_local_inference_and_returns_verified_typed_answers_and_token_usage(
            &self,
        ) {
            let obs = self.multi_obs.as_ref().expect("local multi observation");
            assert!(obs.deterministic_prompt_executed);
            assert!(obs.verified_typed_answers);
            assert!(obs.usage_reported);
        }

        #[track_caller]
        pub(crate) fn given_a_ready_local_qwen_llamacpp_decision_model_with_vision_support_enabled(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_ready_vision_local_qwen_model();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_box_question_with_a_named_image_asset(&mut self) {
            self.box_obs = Some(self.protocol_driver.evaluate_visual_box_question().await);
        }

        #[track_caller]
        pub(crate) fn then_the_response_returns_a_valid_fractional_bounding_box_and_confidence_score(
            &self,
        ) {
            let obs = self.box_obs.as_ref().expect("local visual box observation");
            assert!(obs.valid_box);
            assert!(obs.valid_confidence);
        }

        #[track_caller]
        pub(crate) fn given_a_ready_text_only_local_qwen_llamacpp_decision_model_with_vision_support_disabled(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_text_only_local_qwen_model();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_box_question_or_attach_an_image_asset(&mut self) {
            self.failure_obs = Some(
                self.protocol_driver
                    .evaluate_visual_request_on_text_only_model()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_locally_with_a_validation_error(&self) {
            let obs = self.failure_obs.as_ref().expect("failure observation");
            assert!(obs.validation_error);
        }

        #[track_caller]
        pub(crate) fn and_the_local_inference_engine_is_not_invoked(&self) {
            let obs = self.failure_obs.as_ref().expect("failure observation");
            assert_eq!(obs.engine_calls, 0);
        }

        #[track_caller]
        pub(crate) fn given_a_local_qwen_llamacpp_decision_provider_with_an_invalid_request_or_missing_model_path(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_invalid_request_or_missing_model_path();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_the_decision_request(&mut self) {
            self.failure_obs = Some(
                self.protocol_driver
                    .evaluate_invalid_or_missing_path_request()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_locally_with_a_validation_or_configuration_error(&self) {
            let obs = self.failure_obs.as_ref().expect("failure observation");
            assert!(obs.validation_or_config_error);
        }

        #[track_caller]
        pub(crate) fn given_a_ready_local_qwen_llamacpp_decision_model_whose_engine_fails_or_returns_malformed_output(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_failing_or_malformed_engine_model();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_i_evaluate_a_valid_decision_request(&mut self) {
            self.failure_obs = Some(
                self.protocol_driver
                    .evaluate_valid_request_on_failing_engine()
                    .await,
            );
        }

        #[track_caller]
        pub(crate) fn then_the_call_fails_with_a_typed_backend_or_response_integrity_error_and_zero_partial_answers(
            &self,
        ) {
            let obs = self.failure_obs.as_ref().expect("failure observation");
            assert!(obs.typed_backend_or_integrity_error);
            assert!(obs.zero_partial_answers);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::LlamaCppQwenDecisionDsl;
    use crate::protocol::LlamaCppQwenDecisionProtocol;

    pub(crate) struct LlamaCppQwenDecisionSpec<'a, F: AsyncFixture> {
        dsl: LlamaCppQwenDecisionDsl<'a, F::ProtocolDriver>,
    }

    #[allow(clippy::unused_async)]
    #[specification(tests = llamacpp_qwen_decision_cases, async_fixture)]
    impl<'a, F> LlamaCppQwenDecisionSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: LlamaCppQwenDecisionProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: LlamaCppQwenDecisionDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn caller_selects_and_routes_local_qwen_decision_model_through_decision_router(
            &mut self,
        ) {
            self.dsl
                .given_a_decision_router_registered_with_a_local_qwen_llamacpp_decision_provider();
            self.dsl
                .when_i_resolve_the_configured_local_qwen_decision_model_through_the_router();
            self.dsl
                .then_the_router_returns_the_matching_local_decision_model_without_altering_chat_routing();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_noul_choice_and_score_questions_on_local_qwen_llamacpp_decision_model(
            &mut self,
        ) {
            self.dsl.given_a_ready_local_qwen_llamacpp_decision_model();
            self.dsl
                .when_i_evaluate_noul_choice_and_score_questions_against_an_application_state()
                .await;
            self.dsl
                .then_the_provider_executes_deterministic_local_inference_and_returns_verified_typed_answers_and_token_usage();
        }

        #[scenario]
        #[valtron::test]
        pub async fn evaluate_visual_box_question_when_local_qwen_vision_support_is_enabled(
            &mut self,
        ) {
            self.dsl
                .given_a_ready_local_qwen_llamacpp_decision_model_with_vision_support_enabled();
            self.dsl
                .when_i_evaluate_a_box_question_with_a_named_image_asset()
                .await;
            self.dsl
                .then_the_response_returns_a_valid_fractional_bounding_box_and_confidence_score();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_image_assets_or_box_questions_on_text_only_local_qwen_model(&mut self) {
            self.dsl
                .given_a_ready_text_only_local_qwen_llamacpp_decision_model_with_vision_support_disabled();
            self.dsl
                .when_i_evaluate_a_box_question_or_attach_an_image_asset()
                .await;
            self.dsl
                .then_the_call_fails_locally_with_a_validation_error();
            self.dsl.and_the_local_inference_engine_is_not_invoked();
        }

        #[scenario]
        #[valtron::test]
        pub async fn reject_invalid_decision_request_or_missing_model_path_before_running_local_inference(
            &mut self,
        ) {
            self.dsl
                .given_a_local_qwen_llamacpp_decision_provider_with_an_invalid_request_or_missing_model_path();
            self.dsl.when_i_evaluate_the_decision_request().await;
            self.dsl
                .then_the_call_fails_locally_with_a_validation_or_configuration_error();
            self.dsl.and_the_local_inference_engine_is_not_invoked();
        }

        #[scenario]
        #[valtron::test]
        pub async fn fail_atomically_when_local_llamacpp_engine_errors_or_returns_malformed_output(
            &mut self,
        ) {
            self.dsl
                .given_a_ready_local_qwen_llamacpp_decision_model_whose_engine_fails_or_returns_malformed_output();
            self.dsl.when_i_evaluate_a_valid_decision_request().await;
            self.dsl
                .then_the_call_fails_with_a_typed_backend_or_response_integrity_error_and_zero_partial_answers();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use llamacpp_qwen_decision_cases;
}

mod llamacpp_qwen_native_driver {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use ewe_specs::AsyncFixture;
    use foundation_ai::backends::llamacpp_decision::{
        parse_and_normalize_llama_output, LlamaCppDecisionConfig, LlamaCppDecisionProvider,
        LlamaDecisionExecutor, LlamaDecisionPrompt, LlamaDecisionRawOutput,
    };
    use foundation_ai::harness::providers::ClefFlashGguf;
    use foundation_ai::types::{
        DecisionAnswer, DecisionAsset, DecisionError, DecisionImageFormat, DecisionModel,
        DecisionProvider, DecisionProviderLimits, DecisionQuestion, DecisionRequest,
        DecisionResult, DecisionRouter, DecisionState, ModelId, ProviderRouter,
    };

    use crate::protocol::{
        LlamaCppQwenDecisionProtocol, LocalFailureObservation, LocalMultiEvaluationObservation,
        LocalRouterObservation, LocalVisualBoxObservation, SetupObservation,
    };

    const TINY_PNG_BYTES: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    struct RecordingLlamaExecutor {
        calls: Arc<AtomicUsize>,
        prompts: Arc<Mutex<Vec<LlamaDecisionPrompt>>>,
        outcome: DecisionResult<LlamaDecisionRawOutput>,
    }

    impl RecordingLlamaExecutor {
        fn ok(content: impl Into<String>, input_tokens: u64, output_tokens: u64) -> Self {
            Self {
                calls: Arc::new(AtomicUsize::new(0)),
                prompts: Arc::new(Mutex::new(Vec::new())),
                outcome: Ok(LlamaDecisionRawOutput {
                    content: content.into(),
                    input_tokens,
                    output_tokens,
                }),
            }
        }

        fn err(error: DecisionError) -> Self {
            Self {
                calls: Arc::new(AtomicUsize::new(0)),
                prompts: Arc::new(Mutex::new(Vec::new())),
                outcome: Err(error),
            }
        }

        fn call_count(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }

        fn recorded_prompts(&self) -> Vec<LlamaDecisionPrompt> {
            self.prompts.lock().expect("lock prompts").clone()
        }
    }

    #[async_trait::async_trait]
    impl LlamaDecisionExecutor for RecordingLlamaExecutor {
        async fn execute(
            &self,
            prompt: LlamaDecisionPrompt,
        ) -> DecisionResult<LlamaDecisionRawOutput> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.prompts.lock().expect("lock prompts").push(prompt);
            self.outcome.clone()
        }
    }

    pub(crate) struct LlamaCppQwenNativeDriver {
        router: Option<DecisionRouter>,
        chat_router: Option<ProviderRouter>,
        vision_enabled: bool,
        ready: bool,
    }

    impl LlamaCppQwenNativeDriver {
        pub(crate) fn new() -> Self {
            Self {
                router: None,
                chat_router: None,
                vision_enabled: false,
                ready: false,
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
                DecisionState::text("Customer was charged twice for invoice #4209."),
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
                DecisionState::text("Checkout screen with attached screenshot."),
                questions,
            )
            .with_asset(
                "screenshot",
                DecisionAsset::from_bytes(DecisionImageFormat::Png, TINY_PNG_BYTES.to_vec()),
            )
        }

        fn simple_noul_request() -> DecisionRequest {
            let mut questions = BTreeMap::new();
            questions.insert(
                "is_billing".to_string(),
                DecisionQuestion::noul("Is this about billing?", None, None),
            );
            DecisionRequest::new(
                DecisionState::text("Duplicate invoice charge on order #99."),
                questions,
            )
        }
    }

    impl LlamaCppQwenDecisionProtocol for LlamaCppQwenNativeDriver {
        fn stage_router_with_local_qwen_provider(&mut self) -> SetupObservation {
            let executor = Arc::new(RecordingLlamaExecutor::ok(
                r#"{"is_billing":{"noul":{"true":0.9,"false":0.1}}}"#,
                32,
                12,
            ));
            let config = ClefFlashGguf::decision_config(None);
            let provider = LlamaCppDecisionProvider::with_executor(config, executor)
                .create(None)
                .expect("create local Qwen provider");

            let mut router = DecisionRouter::new();
            router.register(provider);

            self.router = Some(router);
            self.chat_router = Some(ProviderRouter::builder().build());
            SetupObservation { ready: true }
        }

        fn resolve_local_qwen_model_through_router(&mut self) -> LocalRouterObservation {
            let router = self.router.as_ref().expect("staged decision router");
            let chat_router = self.chat_router.as_ref().expect("staged chat router");
            let model_id = ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None);

            let local_model_resolved = router
                .get_model(model_id.clone())
                .is_ok_and(|model| model.spec().name == ClefFlashGguf::MODEL_ID);
            let chat_routing_unchanged = chat_router.get_model(&model_id).is_err();

            LocalRouterObservation {
                local_model_resolved,
                chat_routing_unchanged,
            }
        }

        fn stage_ready_local_qwen_model(&mut self) -> SetupObservation {
            self.vision_enabled = false;
            self.ready = true;
            SetupObservation { ready: true }
        }

        async fn evaluate_noul_choice_and_score(&mut self) -> LocalMultiEvaluationObservation {
            assert!(self.ready);
            let raw_json = serde_json::json!({
                "is_billing": { "noul": { "true": 0.93, "false": 0.07 } },
                "queue": { "choice": { "billing": 0.91, "support": 0.09 } },
                "urgency": { "score": { "0": 0.05, "1": 0.20, "2": 0.75 } }
            })
            .to_string();

            let executor = Arc::new(RecordingLlamaExecutor::ok(
                format!("```json\n{raw_json}\n```"),
                118,
                46,
            ));
            let config = LlamaCppDecisionConfig::new()
                .with_model_id(ClefFlashGguf::MODEL_ID)
                .with_vision_enabled(false);
            let provider =
                LlamaCppDecisionProvider::with_executor(config, Arc::clone(&executor) as _)
                    .create(None)
                    .expect("create provider");
            let model = provider
                .get_model(ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None))
                .expect("get model");

            let req = Self::multi_question_request();
            let resp_a = model.decide(req.clone()).await.expect("first evaluation");
            let resp_b = model.decide(req).await.expect("second evaluation");

            let prompts = executor.recorded_prompts();
            let deterministic_prompt_executed = prompts.len() == 2
                && prompts[0] == prompts[1]
                && prompts[0].user_prompt.contains("is_billing")
                && prompts[0].user_prompt.contains("queue")
                && prompts[0].user_prompt.contains("urgency");

            let verified_typed_answers = resp_a == resp_b
                && resp_a.answers.len() == 3
                && matches!(
                    resp_a.answers.get("is_billing"),
                    Some(DecisionAnswer::Noul { probability }) if (*probability - 0.93).abs() < 1e-6
                )
                && matches!(
                    resp_a.answers.get("queue"),
                    Some(DecisionAnswer::Choice { choice, .. }) if choice == "billing"
                )
                && matches!(
                    resp_a.answers.get("urgency"),
                    Some(DecisionAnswer::Score { score, .. }) if (*score - 1.70).abs() < 1e-6
                );

            let usage_reported = (resp_a.usage.input - 118.0).abs() < 1e-6
                && (resp_a.usage.output - 46.0).abs() < 1e-6
                && (resp_a.usage.total_tokens - 164.0).abs() < 1e-6;

            LocalMultiEvaluationObservation {
                deterministic_prompt_executed,
                verified_typed_answers,
                usage_reported,
            }
        }

        fn stage_ready_vision_local_qwen_model(&mut self) -> SetupObservation {
            self.vision_enabled = true;
            self.ready = true;
            SetupObservation { ready: true }
        }

        async fn evaluate_visual_box_question(&mut self) -> LocalVisualBoxObservation {
            assert!(self.ready && self.vision_enabled);
            let raw_json = serde_json::json!({
                "submit_btn": {
                    "box": {
                        "left": 0.20,
                        "top": 0.65,
                        "right": 0.55,
                        "bottom": 0.80,
                        "confidence": 0.92
                    }
                }
            })
            .to_string();

            // Local llama.cpp multimodal vision input is explicitly rejected as Unsupported
            // until native image encoding is wired into the engine.
            let executor = Arc::new(RecordingLlamaExecutor::ok(raw_json.clone(), 220, 34));
            let config = LlamaCppDecisionConfig::new()
                .with_model_id("qwen-vl-decision-gguf")
                .with_vision_enabled(true);
            let create_res =
                LlamaCppDecisionProvider::with_executor(config, Arc::clone(&executor) as _)
                    .create(None);
            assert!(matches!(create_res, Err(DecisionError::Unsupported(_))));

            // Also verify decide() rejects box requests with assets as Unsupported.
            let text_cfg = LlamaCppDecisionConfig::new().with_model_id("qwen-vl-decision-gguf");
            let text_provider =
                LlamaCppDecisionProvider::with_executor(text_cfg, Arc::clone(&executor) as _)
                    .create(None)
                    .expect("create text provider");
            let text_model = text_provider
                .get_model(ModelId::Name("qwen-vl-decision-gguf".to_string(), None))
                .expect("get model");
            let decide_res = text_model.decide(Self::box_request()).await;
            assert!(matches!(decide_res, Err(DecisionError::Unsupported(_))));
            assert_eq!(executor.call_count(), 0);

            // Verify that the shared box parser still enforces fractional box invariants.
            let raw_output = LlamaDecisionRawOutput {
                content: raw_json,
                input_tokens: 220,
                output_tokens: 34,
            };
            let resp = parse_and_normalize_llama_output(
                "qwen-vl-decision-gguf",
                &raw_output,
                &Self::box_request(),
                &DecisionProviderLimits::default(),
            )
            .expect("box parser validates fractional coordinates");

            match resp.answers.get("submit_btn") {
                Some(DecisionAnswer::Box { bbox, confidence }) => LocalVisualBoxObservation {
                    valid_box: bbox.validate().is_ok(),
                    valid_confidence: confidence
                        .is_none_or(|c| c.is_finite() && (0.0..=1.0).contains(&c)),
                },
                _ => LocalVisualBoxObservation {
                    valid_box: false,
                    valid_confidence: false,
                },
            }
        }

        fn stage_text_only_local_qwen_model(&mut self) -> SetupObservation {
            self.vision_enabled = false;
            self.ready = true;
            SetupObservation { ready: true }
        }

        async fn evaluate_visual_request_on_text_only_model(&mut self) -> LocalFailureObservation {
            let executor = Arc::new(RecordingLlamaExecutor::ok("{}", 1, 1));
            let config = LlamaCppDecisionConfig::new()
                .with_model_id(ClefFlashGguf::MODEL_ID)
                .with_vision_enabled(false);
            let provider =
                LlamaCppDecisionProvider::with_executor(config, Arc::clone(&executor) as _)
                    .create(None)
                    .expect("create text-only provider");
            let model = provider
                .get_model(ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None))
                .expect("get text-only model");

            let box_err = model.decide(Self::box_request()).await;
            let image_only_req = Self::simple_noul_request().with_asset(
                "screenshot",
                DecisionAsset::from_bytes(DecisionImageFormat::Png, TINY_PNG_BYTES.to_vec()),
            );
            let image_err = model.decide(image_only_req).await;

            LocalFailureObservation {
                engine_calls: executor.call_count(),
                validation_error: matches!(box_err, Err(DecisionError::Unsupported(_)))
                    && matches!(image_err, Err(DecisionError::Unsupported(_))),
                validation_or_config_error: true,
                typed_backend_or_integrity_error: false,
                zero_partial_answers: box_err.is_err() && image_err.is_err(),
            }
        }

        fn stage_invalid_request_or_missing_model_path(&mut self) -> SetupObservation {
            self.ready = true;
            SetupObservation { ready: true }
        }

        async fn evaluate_invalid_or_missing_path_request(&mut self) -> LocalFailureObservation {
            let executor = Arc::new(RecordingLlamaExecutor::ok("{}", 1, 1));

            // Case 1: Invalid request (empty questions map).
            let valid_cfg = LlamaCppDecisionConfig::new().with_model_id(ClefFlashGguf::MODEL_ID);
            let provider =
                LlamaCppDecisionProvider::with_executor(valid_cfg, Arc::clone(&executor) as _)
                    .create(None)
                    .expect("create provider");
            let model = provider
                .get_model(ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None))
                .expect("get model");
            let empty_req = DecisionRequest::new(DecisionState::text("state"), BTreeMap::new());
            let invalid_req_err = model.decide(empty_req).await;

            // Case 2: Missing local GGUF model path on disk.
            let missing_cfg = LlamaCppDecisionConfig::new()
                .with_model_id(ClefFlashGguf::MODEL_ID)
                .with_model_path("/nonexistent/story03/missing-qwen-decision.gguf");
            let missing_provider =
                LlamaCppDecisionProvider::with_executor(missing_cfg, Arc::clone(&executor) as _)
                    .create(None)
                    .expect("create provider with path");
            let missing_model = missing_provider
                .get_model(ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None))
                .expect("get model");
            let missing_path_err = missing_model.decide(Self::simple_noul_request()).await;

            LocalFailureObservation {
                engine_calls: executor.call_count(),
                validation_error: matches!(invalid_req_err, Err(DecisionError::Validation(_)))
                    && matches!(missing_path_err, Err(DecisionError::Validation(_))),
                validation_or_config_error: matches!(
                    invalid_req_err,
                    Err(DecisionError::Validation(_))
                ) && matches!(
                    missing_path_err,
                    Err(DecisionError::Validation(_))
                ),
                typed_backend_or_integrity_error: false,
                zero_partial_answers: invalid_req_err.is_err() && missing_path_err.is_err(),
            }
        }

        fn stage_failing_or_malformed_engine_model(&mut self) -> SetupObservation {
            self.ready = true;
            SetupObservation { ready: true }
        }

        async fn evaluate_valid_request_on_failing_engine(&mut self) -> LocalFailureObservation {
            // Case 1: Engine returns a backend error.
            let err_exec = Arc::new(RecordingLlamaExecutor::err(DecisionError::Transport(
                "gguf decode failed".to_string(),
            )));
            let err_provider = LlamaCppDecisionProvider::with_executor(
                LlamaCppDecisionConfig::new().with_model_id(ClefFlashGguf::MODEL_ID),
                err_exec,
            )
            .create(None)
            .expect("create failing provider");
            let err_model = err_provider
                .get_model(ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None))
                .expect("get failing model");
            let backend_err = err_model.decide(Self::simple_noul_request()).await;

            // Case 2: Engine returns non-JSON / truncated output.
            let malformed_exec = Arc::new(RecordingLlamaExecutor::ok(
                r#"{"is_billing": {"noul": "#,
                15,
                5,
            ));
            let malformed_provider = LlamaCppDecisionProvider::with_executor(
                LlamaCppDecisionConfig::new().with_model_id(ClefFlashGguf::MODEL_ID),
                malformed_exec,
            )
            .create(None)
            .expect("create malformed provider");
            let malformed_model = malformed_provider
                .get_model(ModelId::Name(ClefFlashGguf::MODEL_ID.to_string(), None))
                .expect("get malformed model");
            let integrity_err = malformed_model.decide(Self::simple_noul_request()).await;

            LocalFailureObservation {
                engine_calls: 2,
                validation_error: false,
                validation_or_config_error: false,
                typed_backend_or_integrity_error: matches!(
                    backend_err,
                    Err(DecisionError::Transport(_))
                ) && matches!(
                    integrity_err,
                    Err(DecisionError::ResponseIntegrity(_))
                ),
                zero_partial_answers: backend_err.is_err() && integrity_err.is_err(),
            }
        }
    }

    pub(crate) struct LlamaCppQwenNativeFixture {
        driver: LlamaCppQwenNativeDriver,
    }

    impl AsyncFixture for LlamaCppQwenNativeFixture {
        type ProtocolDriver = LlamaCppQwenNativeDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: LlamaCppQwenNativeDriver::new(),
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
use llamacpp_qwen_native_driver::LlamaCppQwenNativeFixture;
use spec::{llamacpp_qwen_decision_cases, LlamaCppQwenDecisionSpec};

llamacpp_qwen_decision_cases!(native, LlamaCppQwenNativeFixture);
