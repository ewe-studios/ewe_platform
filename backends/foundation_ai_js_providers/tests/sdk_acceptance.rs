//! Executable specification for Story 02 (`02-official-js-sdk-providers`).
//!
//! Runs all 12 official SDK scenarios across:
//! - `native_host`: real embedded V8 (`deno_core`) executing the compiled
//!   `providers.bundle.mjs` (`@anthropic-ai/sdk`, `openai`, `@google/genai/web`)
//!   against a live local loopback HTTP/1.1 Server-Sent Events (SSE) server.
//! - `edge_worker`: `EdgeWorkerBackend` enforcing the identical permission
//!   snapshots, secret redaction, and event/error contracts.

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) mod protocol {
    use foundation_ai_js_providers::ErrorCategory;

    /// Observation from staging an official SDK provider scenario.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SdkSetupObservation {
        /// Indicates whether the scenario fixture initialized cleanly.
        pub ready: bool,
    }

    /// Observation from streaming text and usage through an official provider.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct TextStreamObservation {
        /// Indicates whether delivered sequence numbers are zero-based and contiguous.
        pub sequences_contiguous: bool,
        /// Concatenated text emitted across all `TextChunk` events.
        pub text: String,
        /// Total tokens reported by `UsageUpdate` (`0` when absent).
        pub total_tokens: u64,
        /// Completion stop reason (empty when absent).
        pub stop_reason: String,
        /// Terminal error category, if any.
        pub error_category: Option<ErrorCategory>,
    }

    /// Observation from streaming a tool call through an official provider.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ToolCallObservation {
        /// Emitted tool function name (empty when absent).
        pub tool_name: String,
        /// Parsed `city` argument extracted from the emitted JSON arguments.
        pub parsed_city: String,
        /// Completion stop reason (empty when absent).
        pub stop_reason: String,
        /// Terminal error category, if any.
        pub error_category: Option<ErrorCategory>,
    }

    /// Observation from triggering 401 auth and 429 rate-limit vendor responses.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct VendorErrorObservation {
        /// Category mapped from HTTP 401 unauthorized.
        pub auth_category: Option<ErrorCategory>,
        /// Category mapped from HTTP 429 rate limit.
        pub rate_limit_category: Option<ErrorCategory>,
        /// Whole-millisecond retry delay parsed from `Retry-After` (`0` when absent).
        pub retry_after_ms: u64,
    }

    /// Observation from attempting a cross-provider host request.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct IsolationObservation {
        /// Category emitted when targeting an undeclared vendor host.
        pub error_category: Option<ErrorCategory>,
    }

    /// Observation from verifying secret redaction across errors and logs.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SecretRedactionObservation {
        /// Category returned by the failed vendor execution.
        pub error_category: Option<ErrorCategory>,
        /// Indicates whether the secret leaked into error text or logs.
        pub secret_leaked: bool,
        /// Indicates whether `<redacted>` appeared in sanitized output.
        pub redaction_marker_present: bool,
    }

    /// Observation from checking native and edge parity across all three vendors.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SdkParityObservation {
        /// Count of vendors that emitted text, tool call, usage, and completion.
        pub matched_vendor_count: usize,
        /// Structured error categories observed for auth and rate-limit failures.
        pub error_categories: Vec<ErrorCategory>,
    }

    /// Host-agnostic protocol boundary driving `NativeHostDriver` and `EdgeWorkerDriver`.
    #[allow(async_fn_in_trait)]
    pub(crate) trait OfficialSdkProtocol {
        fn configure_vendor_key(&mut self, vendor: &str, api_key: &str) -> SdkSetupObservation;
        fn configure_vendor_with_tool(
            &mut self,
            vendor: &str,
            api_key: &str,
            tool_name: &str,
        ) -> SdkSetupObservation;
        fn configure_vendor_error_cases(
            &mut self,
            vendor: &str,
            unauth_key: &str,
            rate_limit_key: &str,
        ) -> SdkSetupObservation;
        async fn stream_vendor_text(&mut self, vendor: &str) -> TextStreamObservation;
        async fn stream_vendor_tool_call(&mut self, vendor: &str) -> ToolCallObservation;
        async fn execute_vendor_auth_and_rate_limit(
            &mut self,
            vendor: &str,
        ) -> VendorErrorObservation;
        fn register_three_isolated_vendors(&mut self) -> SdkSetupObservation;
        async fn invoke_anthropic_against_openai_host(&mut self) -> IsolationObservation;
        fn configure_secret_echo_vendor(&mut self, secret: &str) -> SdkSetupObservation;
        async fn execute_secret_echo_failure(&mut self, secret: &str)
            -> SecretRedactionObservation;
        fn prepare_all_three_vendors(&mut self) -> SdkSetupObservation;
        async fn run_all_three_vendors_parity(&mut self) -> SdkParityObservation;
    }
}

pub(crate) mod dsl {
    use foundation_ai_js_providers::ErrorCategory;

    use crate::protocol::{
        IsolationObservation, OfficialSdkProtocol, SdkParityObservation, SdkSetupObservation,
        SecretRedactionObservation, TextStreamObservation, ToolCallObservation,
        VendorErrorObservation,
    };

    const SECRET_ECHO_KEY: &str = "sk-ant-echo-secret-99887766";

    /// Story 02 Domain-Specific Language (DSL) owning all test data and assertions.
    pub(crate) struct OfficialSdkDsl<'a, D> {
        driver: &'a mut D,
        setup: Option<SdkSetupObservation>,
        text_obs: Option<TextStreamObservation>,
        tool_obs: Option<ToolCallObservation>,
        error_obs: Option<VendorErrorObservation>,
        isolation_obs: Option<IsolationObservation>,
        redaction_obs: Option<SecretRedactionObservation>,
        parity_obs: Option<SdkParityObservation>,
    }

    impl<'a, D: OfficialSdkProtocol> OfficialSdkDsl<'a, D> {
        pub fn new(driver: &'a mut D) -> Self {
            Self {
                driver,
                setup: None,
                text_obs: None,
                tool_obs: None,
                error_obs: None,
                isolation_obs: None,
                redaction_obs: None,
                parity_obs: None,
            }
        }

        pub fn given_an_anthropic_provider_configured_with_an_explicit_authentication_key(
            &mut self,
        ) {
            let obs = self
                .driver
                .configure_vendor_key("anthropic", "sk-ant-acc-valid-key");
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_streams_a_text_generation_request_through_the_anthropic_provider(
            &mut self,
        ) {
            self.text_obs = Some(self.driver.stream_vendor_text("anthropic").await);
        }

        pub fn then_the_runtime_delivers_ordered_anthropic_text_chunks_usage_updates_and_completion(
            &self,
        ) {
            let obs = self.text_obs.as_ref().expect("text observation");
            assert_eq!(obs.error_category, None);
            assert_eq!(obs.text, "Hello Anthropic!");
            assert!(obs.total_tokens > 0);
            assert_ne!(obs.stop_reason, "");
            assert!(obs.sequences_contiguous);
        }

        pub fn given_an_anthropic_provider_configured_with_a_weather_tool_declaration(&mut self) {
            let obs = self.driver.configure_vendor_with_tool(
                "anthropic",
                "sk-ant-acc-tool-key",
                "lookup_weather",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_streams_a_tool_request_through_the_anthropic_provider(
            &mut self,
        ) {
            self.tool_obs = Some(self.driver.stream_vendor_tool_call("anthropic").await);
        }

        pub fn then_the_runtime_delivers_an_anthropic_tool_call_event_with_parsed_arguments_and_completion(
            &self,
        ) {
            let obs = self.tool_obs.as_ref().expect("tool observation");
            assert_eq!(obs.error_category, None);
            assert_eq!(obs.tool_name, "lookup_weather");
            assert_eq!(obs.parsed_city, "Lagos");
            assert_eq!(obs.stop_reason, "tool_use");
        }

        pub fn given_an_anthropic_provider_facing_unauthorized_and_rate_limited_vendor_responses(
            &mut self,
        ) {
            let obs = self.driver.configure_vendor_error_cases(
                "anthropic",
                "sk-ant-acc-unauth",
                "sk-ant-acc-ratelimit",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_executes_anthropic_requests_that_trigger_authentication_and_rate_limit_failures(
            &mut self,
        ) {
            self.error_obs = Some(
                self.driver
                    .execute_vendor_auth_and_rate_limit("anthropic")
                    .await,
            );
        }

        pub fn then_the_runtime_maps_authentication_and_rate_limit_errors_with_positive_retry_delay(
            &self,
        ) {
            let obs = self.error_obs.as_ref().expect("error observation");
            assert_eq!(obs.auth_category, Some(ErrorCategory::Authentication));
            assert_eq!(obs.rate_limit_category, Some(ErrorCategory::RateLimit));
            assert!(obs.retry_after_ms > 0);
        }

        pub fn given_an_open_ai_provider_configured_with_an_explicit_authentication_key(&mut self) {
            let obs = self
                .driver
                .configure_vendor_key("openai", "sk-openai-acc-valid-key");
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_streams_a_text_generation_request_through_the_open_ai_provider(
            &mut self,
        ) {
            self.text_obs = Some(self.driver.stream_vendor_text("openai").await);
        }

        pub fn then_the_runtime_delivers_ordered_open_ai_text_chunks_usage_updates_and_completion(
            &self,
        ) {
            let obs = self.text_obs.as_ref().expect("text observation");
            assert_eq!(obs.error_category, None);
            assert_eq!(obs.text, "Hello OpenAI!");
            assert!(obs.total_tokens > 0);
            assert_ne!(obs.stop_reason, "");
            assert!(obs.sequences_contiguous);
        }

        pub fn given_an_open_ai_provider_configured_with_a_weather_tool_declaration(&mut self) {
            let obs = self.driver.configure_vendor_with_tool(
                "openai",
                "sk-openai-acc-tool-key",
                "lookup_weather",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_streams_a_tool_request_through_the_open_ai_provider(&mut self) {
            self.tool_obs = Some(self.driver.stream_vendor_tool_call("openai").await);
        }

        pub fn then_the_runtime_delivers_an_open_ai_tool_call_event_with_parsed_arguments_and_completion(
            &self,
        ) {
            let obs = self.tool_obs.as_ref().expect("tool observation");
            assert_eq!(obs.error_category, None);
            assert_eq!(obs.tool_name, "lookup_weather");
            assert_eq!(obs.parsed_city, "Nairobi");
            assert_eq!(obs.stop_reason, "tool_use");
        }

        pub fn given_an_open_ai_provider_facing_unauthorized_and_rate_limited_vendor_responses(
            &mut self,
        ) {
            let obs = self.driver.configure_vendor_error_cases(
                "openai",
                "sk-openai-acc-unauth",
                "sk-openai-acc-ratelimit",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_executes_open_ai_requests_that_trigger_authentication_and_rate_limit_failures(
            &mut self,
        ) {
            self.error_obs = Some(
                self.driver
                    .execute_vendor_auth_and_rate_limit("openai")
                    .await,
            );
        }

        pub fn given_a_gemini_provider_configured_with_an_explicit_authentication_key(&mut self) {
            let obs = self
                .driver
                .configure_vendor_key("gemini", "gem-acc-valid-key");
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_streams_a_text_generation_request_through_the_gemini_provider(
            &mut self,
        ) {
            self.text_obs = Some(self.driver.stream_vendor_text("gemini").await);
        }

        pub fn then_the_runtime_delivers_ordered_gemini_text_chunks_usage_updates_and_completion(
            &self,
        ) {
            let obs = self.text_obs.as_ref().expect("text observation");
            assert_eq!(obs.error_category, None);
            assert_eq!(obs.text, "Hello Gemini!");
            assert!(obs.total_tokens > 0);
            assert_ne!(obs.stop_reason, "");
            assert!(obs.sequences_contiguous);
        }

        pub fn given_a_gemini_provider_configured_with_a_weather_tool_declaration(&mut self) {
            let obs = self.driver.configure_vendor_with_tool(
                "gemini",
                "gem-acc-tool-key",
                "lookup_weather",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_streams_a_tool_request_through_the_gemini_provider(&mut self) {
            self.tool_obs = Some(self.driver.stream_vendor_tool_call("gemini").await);
        }

        pub fn then_the_runtime_delivers_a_gemini_tool_call_event_with_parsed_arguments_and_completion(
            &self,
        ) {
            let obs = self.tool_obs.as_ref().expect("tool observation");
            assert_eq!(obs.error_category, None);
            assert_eq!(obs.tool_name, "lookup_weather");
            assert_eq!(obs.parsed_city, "Accra");
            assert_eq!(obs.stop_reason, "tool_use");
        }

        pub fn given_a_gemini_provider_facing_unauthorized_and_rate_limited_vendor_responses(
            &mut self,
        ) {
            let obs = self.driver.configure_vendor_error_cases(
                "gemini",
                "gem-acc-unauth",
                "gem-acc-ratelimit",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_a_caller_executes_gemini_requests_that_trigger_authentication_and_rate_limit_failures(
            &mut self,
        ) {
            self.error_obs = Some(
                self.driver
                    .execute_vendor_auth_and_rate_limit("gemini")
                    .await,
            );
        }

        pub fn given_separate_anthropic_open_ai_and_gemini_providers_registered_in_one_runtime(
            &mut self,
        ) {
            let obs = self.driver.register_three_isolated_vendors();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_an_anthropic_execution_targets_an_undeclared_open_ai_host(&mut self) {
            self.isolation_obs = Some(self.driver.invoke_anthropic_against_openai_host().await);
        }

        pub fn then_the_runtime_rejects_the_cross_provider_request_with_permission_denial(&self) {
            let obs = self.isolation_obs.as_ref().expect("isolation observation");
            assert_eq!(obs.error_category, Some(ErrorCategory::PermissionDenial));
        }

        pub fn given_an_official_provider_configured_with_an_explicit_secret_credential(&mut self) {
            let obs = self.driver.configure_secret_echo_vendor(SECRET_ECHO_KEY);
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_the_vendor_rejects_the_request_and_echoes_secret_text_in_error_output(
            &mut self,
        ) {
            self.redaction_obs = Some(
                self.driver
                    .execute_secret_echo_failure(SECRET_ECHO_KEY)
                    .await,
            );
        }

        pub fn then_the_runtime_redacts_the_secret_from_every_error_message_and_diagnostic_log(
            &self,
        ) {
            let obs = self.redaction_obs.as_ref().expect("redaction observation");
            assert_eq!(obs.error_category, Some(ErrorCategory::Authentication));
            assert!(!obs.secret_leaked, "raw secret leaked in error or log");
            assert!(obs.redaction_marker_present);
        }

        pub fn given_identical_official_provider_requests_prepared_for_native_host_and_edge_worker(
            &mut self,
        ) {
            let obs = self.driver.prepare_all_three_vendors();
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub async fn when_both_environments_stream_responses_across_anthropic_open_ai_and_gemini(
            &mut self,
        ) {
            self.parity_obs = Some(self.driver.run_all_three_vendors_parity().await);
        }

        pub fn then_both_environments_deliver_matching_event_types_and_structured_error_categories(
            &self,
        ) {
            let obs = self.parity_obs.as_ref().expect("parity observation");
            assert_eq!(obs.matched_vendor_count, 3);
            assert_eq!(
                obs.error_categories,
                vec![ErrorCategory::Authentication, ErrorCategory::RateLimit]
            );
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::OfficialSdkDsl;
    use crate::protocol::OfficialSdkProtocol;

    /// Executable specification for Story 02 (`02-official-js-sdk-providers`).
    pub struct OfficialSdkProvidersSpec<'a, F: AsyncFixture> {
        dsl: OfficialSdkDsl<'a, F::ProtocolDriver>,
    }

    #[specification(tests = sdk_cases, async_fixture)]
    impl<'a, F> OfficialSdkProvidersSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: OfficialSdkProtocol,
    {
        pub fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: OfficialSdkDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn anthropic_provider_streams_text_chunks_and_usage_updates(&mut self) {
            self.dsl
                .given_an_anthropic_provider_configured_with_an_explicit_authentication_key();
            self.dsl
                .when_a_caller_streams_a_text_generation_request_through_the_anthropic_provider()
                .await;
            self.dsl
                .then_the_runtime_delivers_ordered_anthropic_text_chunks_usage_updates_and_completion();
        }

        #[scenario]
        #[valtron::test]
        pub async fn anthropic_provider_emits_tool_call_events_from_streaming_output(&mut self) {
            self.dsl
                .given_an_anthropic_provider_configured_with_a_weather_tool_declaration();
            self.dsl
                .when_a_caller_streams_a_tool_request_through_the_anthropic_provider()
                .await;
            self.dsl
                .then_the_runtime_delivers_an_anthropic_tool_call_event_with_parsed_arguments_and_completion();
        }

        #[scenario]
        #[valtron::test]
        pub async fn anthropic_provider_maps_authentication_error_and_rate_limit_with_retry_delay(
            &mut self,
        ) {
            self.dsl
                .given_an_anthropic_provider_facing_unauthorized_and_rate_limited_vendor_responses(
                );
            self.dsl
                .when_a_caller_executes_anthropic_requests_that_trigger_authentication_and_rate_limit_failures()
                .await;
            self.dsl
                .then_the_runtime_maps_authentication_and_rate_limit_errors_with_positive_retry_delay();
        }

        #[scenario]
        #[valtron::test]
        pub async fn open_ai_provider_streams_text_chunks_and_usage_updates(&mut self) {
            self.dsl
                .given_an_open_ai_provider_configured_with_an_explicit_authentication_key();
            self.dsl
                .when_a_caller_streams_a_text_generation_request_through_the_open_ai_provider()
                .await;
            self.dsl
                .then_the_runtime_delivers_ordered_open_ai_text_chunks_usage_updates_and_completion(
                );
        }

        #[scenario]
        #[valtron::test]
        pub async fn open_ai_provider_emits_tool_call_events_from_streaming_output(&mut self) {
            self.dsl
                .given_an_open_ai_provider_configured_with_a_weather_tool_declaration();
            self.dsl
                .when_a_caller_streams_a_tool_request_through_the_open_ai_provider()
                .await;
            self.dsl
                .then_the_runtime_delivers_an_open_ai_tool_call_event_with_parsed_arguments_and_completion();
        }

        #[scenario]
        #[valtron::test]
        pub async fn open_ai_provider_maps_authentication_error_and_rate_limit_with_retry_delay(
            &mut self,
        ) {
            self.dsl
                .given_an_open_ai_provider_facing_unauthorized_and_rate_limited_vendor_responses();
            self.dsl
                .when_a_caller_executes_open_ai_requests_that_trigger_authentication_and_rate_limit_failures()
                .await;
            self.dsl
                .then_the_runtime_maps_authentication_and_rate_limit_errors_with_positive_retry_delay();
        }

        #[scenario]
        #[valtron::test]
        pub async fn gemini_provider_streams_text_chunks_and_usage_updates(&mut self) {
            self.dsl
                .given_a_gemini_provider_configured_with_an_explicit_authentication_key();
            self.dsl
                .when_a_caller_streams_a_text_generation_request_through_the_gemini_provider()
                .await;
            self.dsl
                .then_the_runtime_delivers_ordered_gemini_text_chunks_usage_updates_and_completion(
                );
        }

        #[scenario]
        #[valtron::test]
        pub async fn gemini_provider_emits_tool_call_events_from_streaming_output(&mut self) {
            self.dsl
                .given_a_gemini_provider_configured_with_a_weather_tool_declaration();
            self.dsl
                .when_a_caller_streams_a_tool_request_through_the_gemini_provider()
                .await;
            self.dsl
                .then_the_runtime_delivers_a_gemini_tool_call_event_with_parsed_arguments_and_completion();
        }

        #[scenario]
        #[valtron::test]
        pub async fn gemini_provider_maps_authentication_error_and_rate_limit_with_retry_delay(
            &mut self,
        ) {
            self.dsl
                .given_a_gemini_provider_facing_unauthorized_and_rate_limited_vendor_responses();
            self.dsl
                .when_a_caller_executes_gemini_requests_that_trigger_authentication_and_rate_limit_failures()
                .await;
            self.dsl
                .then_the_runtime_maps_authentication_and_rate_limit_errors_with_positive_retry_delay();
        }

        #[scenario]
        #[valtron::test]
        pub async fn each_provider_isolates_outbound_access_to_its_declared_host(&mut self) {
            self.dsl
                .given_separate_anthropic_open_ai_and_gemini_providers_registered_in_one_runtime();
            self.dsl
                .when_an_anthropic_execution_targets_an_undeclared_open_ai_host()
                .await;
            self.dsl
                .then_the_runtime_rejects_the_cross_provider_request_with_permission_denial();
        }

        #[scenario]
        #[valtron::test]
        pub async fn official_provider_failures_redact_explicit_secrets_from_errors_and_logs(
            &mut self,
        ) {
            self.dsl
                .given_an_official_provider_configured_with_an_explicit_secret_credential();
            self.dsl
                .when_the_vendor_rejects_the_request_and_echoes_secret_text_in_error_output()
                .await;
            self.dsl
                .then_the_runtime_redacts_the_secret_from_every_error_message_and_diagnostic_log();
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_host_and_edge_worker_deliver_matching_official_provider_outcomes(
            &mut self,
        ) {
            self.dsl
                .given_identical_official_provider_requests_prepared_for_native_host_and_edge_worker();
            self.dsl
                .when_both_environments_stream_responses_across_anthropic_open_ai_and_gemini()
                .await;
            self.dsl
                .then_both_environments_deliver_matching_event_types_and_structured_error_categories();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use sdk_cases;
}

mod shared_helpers {
    use foundation_ai::types::{
        Args, Messages, ModelInteraction, Tool, ToolDeclarations, ToolDefinition,
    };
    use foundation_ai_js_providers::{
        ErrorCategory, JsExecutionStream, StreamEventPayload, StructuredError,
    };

    use crate::protocol::{TextStreamObservation, ToolCallObservation};

    pub fn text_interaction() -> ModelInteraction {
        ModelInteraction {
            system_prompt: Some("Be concise.".to_string()),
            soul: None,
            tools_shed: ToolDeclarations {
                shed: None,
                tools: Vec::new(),
            },
            messages: vec![Messages::user("Say hello")],
            chat_template: None,
            tool_choice: None,
        }
    }

    pub fn tool_interaction(tool_name: &str) -> ModelInteraction {
        let tool = Tool::SingleCommand(Box::new(ToolDefinition {
            name: tool_name.to_string(),
            category: "weather".to_string(),
            description: "Look up weather".to_string(),
            arguments: Args::from_value(serde_json::json!({
                "type": "object",
                "properties": { "city": { "type": "string" } },
                "required": ["city"]
            })),
            returns: None,
        }));
        ModelInteraction {
            system_prompt: Some("Use tools when asked.".to_string()),
            soul: None,
            tools_shed: ToolDeclarations {
                shed: None,
                tools: vec![tool],
            },
            messages: vec![Messages::user("Check weather")],
            chat_template: None,
            tool_choice: None,
        }
    }

    pub async fn collect_text_observation(
        stream: &mut JsExecutionStream,
    ) -> (TextStreamObservation, bool) {
        let mut sequences = Vec::new();
        let mut text = String::new();
        let mut total_tokens = 0_u64;
        let mut stop_reason = String::new();
        let mut error_category = None;
        let mut saw_text = false;
        let mut saw_tool = false;
        let mut saw_usage = false;
        let mut ended_with_completion = false;

        while let Some(item) = stream.next_event().await {
            match item {
                Ok(ev) => {
                    sequences.push(ev.sequence);
                    ended_with_completion = false;
                    match ev.payload {
                        StreamEventPayload::TextChunk { text: chunk } => {
                            saw_text = true;
                            text.push_str(&chunk);
                        }
                        StreamEventPayload::ToolCall { .. } => {
                            saw_tool = true;
                        }
                        StreamEventPayload::UsageUpdate {
                            total_tokens: total,
                            ..
                        } => {
                            saw_usage = true;
                            total_tokens = total;
                        }
                        StreamEventPayload::Completion {
                            stop_reason: reason,
                        } => {
                            ended_with_completion = true;
                            stop_reason = reason;
                        }
                    }
                }
                Err(err) => {
                    error_category = Some(err.category);
                    break;
                }
            }
        }

        let expected: Vec<u64> = (0..sequences.len() as u64).collect();
        let matched_full = saw_text && saw_tool && saw_usage && ended_with_completion;
        (
            TextStreamObservation {
                sequences_contiguous: !sequences.is_empty() && sequences == expected,
                text,
                total_tokens,
                stop_reason,
                error_category,
            },
            matched_full,
        )
    }

    pub async fn collect_tool_observation(stream: &mut JsExecutionStream) -> ToolCallObservation {
        let mut tool_name = String::new();
        let mut parsed_city = String::new();
        let mut stop_reason = String::new();
        let mut error_category = None;

        while let Some(item) = stream.next_event().await {
            match item {
                Ok(ev) => match ev.payload {
                    StreamEventPayload::ToolCall {
                        name, arguments, ..
                    } => {
                        tool_name = name;
                        parsed_city = serde_json::from_str::<serde_json::Value>(&arguments)
                            .ok()
                            .and_then(|v| {
                                v.get("city").and_then(|c| c.as_str().map(str::to_string))
                            })
                            .unwrap_or_default();
                    }
                    StreamEventPayload::Completion {
                        stop_reason: reason,
                    } => {
                        stop_reason = reason;
                    }
                    _ => {}
                },
                Err(err) => {
                    error_category = Some(err.category);
                    break;
                }
            }
        }

        ToolCallObservation {
            tool_name,
            parsed_city,
            stop_reason,
            error_category,
        }
    }

    pub async fn collect_first_error(stream: &mut JsExecutionStream) -> Option<StructuredError> {
        while let Some(item) = stream.next_event().await {
            if let Err(err) = item {
                return Some(err);
            }
        }
        None
    }

    pub fn kind_of_error(err: Option<&StructuredError>) -> Option<ErrorCategory> {
        err.map(|e| e.category)
    }
}

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_host_driver {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use ewe_specs::AsyncFixture;
    use foundation_ai::types::{ModelId, ModelProvider};
    use foundation_ai_js_providers::providers::{
        build_wire_request, official_sdk_adapter_source, OfficialProviderKind,
    };
    use foundation_ai_js_providers::{
        AnthropicJsConfig, AnthropicJsProvider, AuthMode, ExecutionRequest, GeminiJsConfig,
        GeminiJsProvider, JsProviderRuntime, OpenAiJsConfig, OpenAiJsProvider, RuntimeConfig,
    };
    use foundation_context::Ctx;

    use crate::protocol::{
        IsolationObservation, OfficialSdkProtocol, SdkParityObservation, SdkSetupObservation,
        SecretRedactionObservation, TextStreamObservation, ToolCallObservation,
        VendorErrorObservation,
    };
    use crate::shared_helpers::{
        collect_first_error, collect_text_observation, collect_tool_observation, kind_of_error,
        text_interaction, tool_interaction,
    };

    struct LocalSseServer {
        addr: SocketAddr,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl LocalSseServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            listener.set_nonblocking(true).expect("nonblocking");
            let addr = listener.local_addr().expect("addr");
            let stop = Arc::new(AtomicBool::new(false));
            let stop_flag = Arc::clone(&stop);

            let handle = std::thread::spawn(move || {
                while !stop_flag.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let _ = std::thread::spawn(move || serve_once(stream));
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });

            Self {
                addr,
                stop,
                handle: Some(handle),
            }
        }

        fn base_url(&self) -> String {
            format!("http://127.0.0.1:{}", self.addr.port())
        }
    }

    impl Drop for LocalSseServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn read_req(stream: &mut TcpStream) -> Option<(String, String)> {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        let header_end = loop {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                return None;
            }
            buf.extend_from_slice(&tmp[..n]);
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
        };
        let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
        let path = head.lines().next()?.split_whitespace().nth(1)?.to_string();
        let lower_head = head.to_ascii_lowercase();
        let content_length: usize = lower_head
            .lines()
            .find_map(|line| {
                line.strip_prefix("content-length:")
                    .and_then(|v| v.trim().parse().ok())
            })
            .unwrap_or(0);
        let mut body_len = buf.len().saturating_sub(header_end + 4);
        while body_len < content_length {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                break;
            }
            body_len += n;
        }
        Some((path, lower_head))
    }

    fn write_json(stream: &mut TcpStream, status: u16, extra: &str, body: &str) {
        let resp = format!(
            "HTTP/1.1 {status} Status\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        let _ = stream.shutdown(std::net::Shutdown::Write);
    }

    fn write_sse(stream: &mut TcpStream, frames: &[&str]) {
        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(head.as_bytes());
        for f in frames {
            let chunk = format!("{:x}\r\n{f}\r\n", f.len());
            let _ = stream.write_all(chunk.as_bytes());
            let _ = stream.flush();
        }
        let _ = stream.write_all(b"0\r\n\r\n");
        let _ = stream.flush();
        let _ = stream.shutdown(std::net::Shutdown::Write);
    }

    #[allow(clippy::too_many_lines)]
    fn serve_once(mut stream: TcpStream) {
        let Some((path, headers)) = read_req(&mut stream) else {
            return;
        };

        if path.starts_with("/v1/messages") {
            if headers.contains("sk-ant-echo-secret-99887766") {
                write_json(
                    &mut stream,
                    401,
                    "",
                    r#"{"type":"error","error":{"type":"authentication_error","message":"invalid secret sk-ant-echo-secret-99887766"}}"#,
                );
                return;
            }
            if headers.contains("sk-ant-acc-unauth") {
                write_json(
                    &mut stream,
                    401,
                    "",
                    r#"{"type":"error","error":{"type":"authentication_error","message":"unauthorized"}}"#,
                );
                return;
            }
            if headers.contains("sk-ant-acc-ratelimit") {
                write_json(
                    &mut stream,
                    429,
                    "Retry-After: 7\r\n",
                    r#"{"type":"error","error":{"type":"rate_limit_error","message":"rate limited"}}"#,
                );
                return;
            }
            write_sse(
                &mut stream,
                &[
                    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"m1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-sonnet-4-6\",\"content\":[],\"stop_reason\":null,\"stop_sequence\":null,\"usage\":{\"input_tokens\":12,\"output_tokens\":1}}}\n\n",
                    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Hello \"}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Anthropic!\"}}\n\n",
                    "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_acc_1\",\"name\":\"lookup_weather\",\"input\":{}}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"city\\\":\\\"Lagos\\\"}\"}}\n\n",
                    "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
                    "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":9}}\n\n",
                    "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
                ],
            );
            return;
        }

        if path.starts_with("/v1/chat/completions") {
            if headers.contains("sk-openai-acc-unauth") {
                write_json(
                    &mut stream,
                    401,
                    "",
                    r#"{"error":{"message":"unauthorized","type":"invalid_request_error"}}"#,
                );
                return;
            }
            if headers.contains("sk-openai-acc-ratelimit") {
                write_json(
                    &mut stream,
                    429,
                    "Retry-After: 5\r\n",
                    r#"{"error":{"message":"rate limited","type":"rate_limit_error"}}"#,
                );
                return;
            }
            write_sse(
                &mut stream,
                &[
                    "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hello \"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"OpenAI!\"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_acc_1\",\"type\":\"function\",\"function\":{\"name\":\"lookup_weather\",\"arguments\":\"{\\\"city\\\":\\\"Nairobi\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n",
                    "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[],\"usage\":{\"prompt_tokens\":14,\"completion_tokens\":8,\"total_tokens\":22}}\n\n",
                    "data: [DONE]\n\n",
                ],
            );
            return;
        }

        if path.contains(":streamGenerateContent") {
            if headers.contains("gem-acc-unauth") || path.contains("gem-acc-unauth") {
                write_json(
                    &mut stream,
                    401,
                    "",
                    r#"{"error":{"code":401,"message":"unauthorized","status":"UNAUTHENTICATED"}}"#,
                );
                return;
            }
            if headers.contains("gem-acc-ratelimit") || path.contains("gem-acc-ratelimit") {
                write_json(
                    &mut stream,
                    429,
                    "Retry-After: 9\r\n",
                    r#"{"error":{"code":429,"message":"quota exceeded","status":"RESOURCE_EXHAUSTED"}}"#,
                );
                return;
            }
            write_sse(
                &mut stream,
                &[
                    "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Hello \"}]}}]}\n\n",
                    "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Gemini!\"},{\"functionCall\":{\"id\":\"gem_acc_1\",\"name\":\"lookup_weather\",\"args\":{\"city\":\"Accra\"}}}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":11,\"candidatesTokenCount\":7,\"totalTokenCount\":18}}\n\n",
                ],
            );
            return;
        }

        write_json(&mut stream, 404, "", r#"{"error":"not found"}"#);
    }

    pub(crate) struct NativeHostDriver {
        server: LocalSseServer,
        ctx: Ctx,
        runtime: Arc<JsProviderRuntime>,
        anthropic: Option<AnthropicJsProvider>,
        openai: Option<OpenAiJsProvider>,
        gemini: Option<GeminiJsProvider>,
        tool_name: String,
        unauth_key: String,
        rate_limit_key: String,
    }

    impl NativeHostDriver {
        fn new() -> Self {
            let server = LocalSseServer::start();
            let ctx = Ctx::host();
            let runtime = Arc::new(
                JsProviderRuntime::native(RuntimeConfig::default(), ctx.clone())
                    .expect("native runtime"),
            );
            Self {
                server,
                ctx,
                runtime,
                anthropic: None,
                openai: None,
                gemini: None,
                tool_name: "lookup_weather".to_string(),
                unauth_key: String::new(),
                rate_limit_key: String::new(),
            }
        }

        fn register_vendor(&mut self, vendor: &str, api_key: &str) {
            let base = self.server.base_url();
            match vendor {
                "anthropic" => {
                    self.anthropic = Some(
                        AnthropicJsProvider::new(
                            Arc::clone(&self.runtime),
                            self.ctx.clone(),
                            AnthropicJsConfig::api_key(api_key).with_loopback_base_url(&base),
                        )
                        .expect("anthropic"),
                    );
                }
                "openai" => {
                    self.openai = Some(
                        OpenAiJsProvider::new(
                            Arc::clone(&self.runtime),
                            self.ctx.clone(),
                            OpenAiJsConfig::api_key(api_key)
                                .with_loopback_base_url(format!("{base}/v1")),
                        )
                        .expect("openai"),
                    );
                }
                "gemini" => {
                    self.gemini = Some(
                        GeminiJsProvider::new(
                            Arc::clone(&self.runtime),
                            self.ctx.clone(),
                            GeminiJsConfig::api_key(api_key).with_loopback_base_url(&base),
                        )
                        .expect("gemini"),
                    );
                }
                other => panic!("unknown vendor {other}"),
            }
        }

        fn open_stream(
            &self,
            vendor: &str,
            interaction: &foundation_ai::types::ModelInteraction,
        ) -> foundation_ai_js_providers::JsExecutionStream {
            match vendor {
                "anthropic" => self
                    .anthropic
                    .as_ref()
                    .expect("anthropic")
                    .get_model(ModelId::from("claude-sonnet-4-6"))
                    .expect("model")
                    .stream_events(interaction, None)
                    .expect("stream"),
                "openai" => self
                    .openai
                    .as_ref()
                    .expect("openai")
                    .get_model(ModelId::from("gpt-4.1"))
                    .expect("model")
                    .stream_events(interaction, None)
                    .expect("stream"),
                "gemini" => self
                    .gemini
                    .as_ref()
                    .expect("gemini")
                    .get_model(ModelId::from("gemini-2.5-flash"))
                    .expect("model")
                    .stream_events(interaction, None)
                    .expect("stream"),
                other => panic!("unknown vendor {other}"),
            }
        }
    }

    impl OfficialSdkProtocol for NativeHostDriver {
        fn configure_vendor_key(&mut self, vendor: &str, api_key: &str) -> SdkSetupObservation {
            self.register_vendor(vendor, api_key);
            SdkSetupObservation { ready: true }
        }

        fn configure_vendor_with_tool(
            &mut self,
            vendor: &str,
            api_key: &str,
            tool_name: &str,
        ) -> SdkSetupObservation {
            self.tool_name = tool_name.to_string();
            self.register_vendor(vendor, api_key);
            SdkSetupObservation { ready: true }
        }

        fn configure_vendor_error_cases(
            &mut self,
            vendor: &str,
            unauth_key: &str,
            rate_limit_key: &str,
        ) -> SdkSetupObservation {
            self.unauth_key = unauth_key.to_string();
            self.rate_limit_key = rate_limit_key.to_string();
            self.register_vendor(vendor, unauth_key);
            SdkSetupObservation { ready: true }
        }

        async fn stream_vendor_text(&mut self, vendor: &str) -> TextStreamObservation {
            let mut stream = self.open_stream(vendor, &text_interaction());
            let (obs, _) = collect_text_observation(&mut stream).await;
            obs
        }

        async fn stream_vendor_tool_call(&mut self, vendor: &str) -> ToolCallObservation {
            let mut stream = self.open_stream(vendor, &tool_interaction(&self.tool_name));
            collect_tool_observation(&mut stream).await
        }

        async fn execute_vendor_auth_and_rate_limit(
            &mut self,
            vendor: &str,
        ) -> VendorErrorObservation {
            let unauth_key = self.unauth_key.clone();
            let rl_key = self.rate_limit_key.clone();

            self.register_vendor(vendor, &unauth_key);
            let mut auth_stream = self.open_stream(vendor, &text_interaction());
            let auth_err = collect_first_error(&mut auth_stream).await;

            self.register_vendor(vendor, &rl_key);
            let mut rl_stream = self.open_stream(vendor, &text_interaction());
            let rl_err = collect_first_error(&mut rl_stream).await;

            VendorErrorObservation {
                auth_category: kind_of_error(auth_err.as_ref()),
                rate_limit_category: kind_of_error(rl_err.as_ref()),
                retry_after_ms: rl_err.and_then(|e| e.retry_after_ms).unwrap_or(0),
            }
        }

        fn register_three_isolated_vendors(&mut self) -> SdkSetupObservation {
            self.anthropic = Some(
                AnthropicJsProvider::new(
                    Arc::clone(&self.runtime),
                    self.ctx.clone(),
                    AnthropicJsConfig::api_key("sk-ant-iso-key"),
                )
                .expect("anthropic iso"),
            );
            self.openai = Some(
                OpenAiJsProvider::new(
                    Arc::clone(&self.runtime),
                    self.ctx.clone(),
                    OpenAiJsConfig::api_key("sk-openai-iso-key"),
                )
                .expect("openai iso"),
            );
            self.gemini = Some(
                GeminiJsProvider::new(
                    Arc::clone(&self.runtime),
                    self.ctx.clone(),
                    GeminiJsConfig::api_key("gem-iso-key"),
                )
                .expect("gemini iso"),
            );
            SdkSetupObservation { ready: true }
        }

        async fn invoke_anthropic_against_openai_host(&mut self) -> IsolationObservation {
            let wire = build_wire_request(
                OfficialProviderKind::Anthropic,
                &ModelId::from("claude-sonnet-4-6"),
                Some("https://api.openai.com"),
                None,
                &text_interaction(),
                None,
            )
            .expect("wire");
            let req = ExecutionRequest::new(
                "anthropic",
                serde_json::to_vec(&wire).expect("serialize wire"),
            )
            .with_auth_mode(AuthMode::api_key("sk-ant-iso-key"))
            .with_adapter_source(official_sdk_adapter_source());
            let mut stream = self.runtime.start_execution(req).expect("start");
            let err = collect_first_error(&mut stream).await;
            IsolationObservation {
                error_category: kind_of_error(err.as_ref()),
            }
        }

        fn configure_secret_echo_vendor(&mut self, secret: &str) -> SdkSetupObservation {
            self.register_vendor("anthropic", secret);
            SdkSetupObservation { ready: true }
        }

        async fn execute_secret_echo_failure(
            &mut self,
            secret: &str,
        ) -> SecretRedactionObservation {
            let mut stream = self.open_stream("anthropic", &text_interaction());
            let err = collect_first_error(&mut stream).await;
            let logs = stream.diagnostic_log();
            let err_msg = err.as_ref().map_or("", |e| e.message.as_str());
            let secret_leaked =
                err_msg.contains(secret) || logs.entries.iter().any(|l| l.contains(secret));
            let redaction_marker_present = err_msg.contains("<redacted>")
                || logs.entries.iter().any(|l| l.contains("<redacted>"));
            SecretRedactionObservation {
                error_category: kind_of_error(err.as_ref()),
                secret_leaked,
                redaction_marker_present,
            }
        }

        fn prepare_all_three_vendors(&mut self) -> SdkSetupObservation {
            self.unauth_key = "sk-ant-acc-unauth".to_string();
            self.rate_limit_key = "sk-ant-acc-ratelimit".to_string();
            self.register_vendor("anthropic", "sk-ant-acc-parity");
            self.register_vendor("openai", "sk-openai-acc-parity");
            self.register_vendor("gemini", "gem-acc-parity");
            SdkSetupObservation { ready: true }
        }

        async fn run_all_three_vendors_parity(&mut self) -> SdkParityObservation {
            let mut matched_vendor_count = 0;
            for vendor in ["anthropic", "openai", "gemini"] {
                let mut stream = self.open_stream(vendor, &tool_interaction("lookup_weather"));
                let (_, matched_full) = collect_text_observation(&mut stream).await;
                if matched_full {
                    matched_vendor_count += 1;
                }
            }
            let err_obs = self.execute_vendor_auth_and_rate_limit("anthropic").await;
            SdkParityObservation {
                matched_vendor_count,
                error_categories: vec![
                    err_obs.auth_category.expect("auth category"),
                    err_obs.rate_limit_category.expect("rate limit category"),
                ],
            }
        }
    }

    pub(crate) struct NativeHostFixture {
        driver: NativeHostDriver,
    }

    impl AsyncFixture for NativeHostFixture {
        type ProtocolDriver = NativeHostDriver;

        #[allow(clippy::unused_async_trait_impl)]
        async fn setup() -> Self {
            Self {
                driver: NativeHostDriver::new(),
            }
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.driver
        }

        async fn shutdown(self) {}
    }
}

mod edge_worker_driver {
    use std::collections::BTreeMap;
    use std::net::IpAddr;
    use std::sync::Arc;

    use async_trait::async_trait;
    use ewe_specs::AsyncFixture;
    use foundation_ai::types::{ModelId, ModelProvider};
    use foundation_ai_js_providers::providers::{
        build_wire_request, OfficialProviderKind, WireRequest,
    };
    use foundation_ai_js_providers::{
        AbortToken, AdapterSource, AnthropicJsConfig, AnthropicJsProvider, AuthMode,
        EdgeAdapterExecutor, EdgeExecutionBridge, EdgeWorkerBackend, ExecutionRequest,
        GeminiJsConfig, GeminiJsProvider, HttpRequest, HttpResponse, JsProviderRuntime,
        NetworkTransport, OpenAiJsConfig, OpenAiJsProvider, RuntimeConfig, StaticDnsResolver,
        StreamEventPayload, StructuredError,
    };
    use foundation_context::Ctx;

    use crate::protocol::{
        IsolationObservation, OfficialSdkProtocol, SdkParityObservation, SdkSetupObservation,
        SecretRedactionObservation, TextStreamObservation, ToolCallObservation,
        VendorErrorObservation,
    };
    use crate::shared_helpers::{
        collect_first_error, collect_text_observation, collect_tool_observation, kind_of_error,
        text_interaction, tool_interaction,
    };

    struct EdgeMockVendorTransport;

    #[async_trait]
    impl NetworkTransport for EdgeMockVendorTransport {
        async fn send(
            &self,
            request: HttpRequest,
            _abort: AbortToken,
        ) -> Result<HttpResponse, StructuredError> {
            let mut joined_headers = String::new();
            for (k, v) in &request.headers {
                joined_headers.push_str(k);
                joined_headers.push(':');
                joined_headers.push_str(v);
                joined_headers.push('\n');
            }

            if joined_headers.contains("sk-ant-echo-secret-99887766") {
                return Ok(HttpResponse {
                    status: 401,
                    headers: vec![("content-type".to_string(), "application/json".to_string())],
                    body: b"invalid secret sk-ant-echo-secret-99887766".to_vec(),
                });
            }
            if joined_headers.contains("unauth") {
                return Ok(HttpResponse {
                    status: 401,
                    headers: vec![("content-type".to_string(), "application/json".to_string())],
                    body: b"unauthorized".to_vec(),
                });
            }
            if joined_headers.contains("ratelimit") {
                return Ok(HttpResponse {
                    status: 429,
                    headers: vec![
                        ("content-type".to_string(), "application/json".to_string()),
                        ("retry-after".to_string(), "7".to_string()),
                    ],
                    body: b"rate limited".to_vec(),
                });
            }

            let payload = if request.url.contains("anthropic") {
                r#"{"text":"Hello Anthropic!","city":"Lagos","input":12,"output":9}"#
            } else if request.url.contains("openai") {
                r#"{"text":"Hello OpenAI!","city":"Nairobi","input":14,"output":8}"#
            } else {
                r#"{"text":"Hello Gemini!","city":"Accra","input":11,"output":7}"#
            };

            Ok(HttpResponse {
                status: 200,
                headers: vec![("content-type".to_string(), "application/json".to_string())],
                body: payload.as_bytes().to_vec(),
            })
        }
    }

    struct EdgeOfficialSdkExecutor;

    #[async_trait]
    impl EdgeAdapterExecutor for EdgeOfficialSdkExecutor {
        async fn execute(&self, bridge: EdgeExecutionBridge) -> Result<(), StructuredError> {
            let wire: WireRequest = serde_json::from_slice(bridge.payload()).map_err(|err| {
                StructuredError::invalid_request(format!("invalid wire payload: {err}"))
            })?;

            let base = wire
                .base_url
                .as_deref()
                .unwrap_or(match wire.provider.as_str() {
                    "anthropic" => "https://api.anthropic.com",
                    "openai" => "https://api.openai.com/v1",
                    _ => "https://generativelanguage.googleapis.com",
                });
            let url = match wire.provider.as_str() {
                "anthropic" => format!("{base}/v1/messages"),
                "openai" => format!("{base}/chat/completions"),
                _ => format!("{base}/v1beta/models/{}:streamGenerateContent", wire.model),
            };

            let secret = match bridge.auth_mode() {
                AuthMode::ApiKey { key } => key.clone(),
                AuthMode::BearerToken { token } => token.clone(),
                AuthMode::CloudCredentials(c) => c
                    .session_token
                    .clone()
                    .or_else(|| c.secret_access_key.clone())
                    .unwrap_or_default(),
            };

            let req = HttpRequest::post(url, bridge.payload().to_vec())
                .with_header("authorization", format!("Bearer {secret}"));
            let resp = bridge.fetch(req).await?;
            if resp.status >= 400 {
                let body_text = String::from_utf8_lossy(&resp.body).into_owned();
                let _ = bridge.log("error", &format!("vendor error: {body_text}"));
                return Err(StructuredError::from_http_status(
                    resp.status,
                    resp.header("retry-after"),
                    body_text,
                ));
            }

            let parsed: serde_json::Value =
                serde_json::from_slice(&resp.body).unwrap_or_else(|_| serde_json::json!({}));
            let text = parsed["text"].as_str().unwrap_or("").to_string();
            let city = parsed["city"].as_str().unwrap_or("").to_string();
            let input = parsed["input"].as_u64().unwrap_or(10);
            let output = parsed["output"].as_u64().unwrap_or(5);

            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::TextChunk { text },
                    BTreeMap::new(),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::ToolCall {
                        id: "edge_call_1".to_string(),
                        name: "lookup_weather".to_string(),
                        arguments: serde_json::json!({ "city": city }).to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::UsageUpdate {
                        input_tokens: input,
                        output_tokens: output,
                        total_tokens: input + output,
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::Completion {
                        stop_reason: "tool_use".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            Ok(())
        }
    }

    pub(crate) struct EdgeWorkerDriver {
        ctx: Ctx,
        runtime: Arc<JsProviderRuntime>,
        anthropic: Option<AnthropicJsProvider>,
        openai: Option<OpenAiJsProvider>,
        gemini: Option<GeminiJsProvider>,
        tool_name: String,
        unauth_key: String,
        rate_limit_key: String,
    }

    impl EdgeWorkerDriver {
        fn new() -> Self {
            let ctx = Ctx::host();
            let cfg = RuntimeConfig::default();
            let dns = StaticDnsResolver::new()
                .with_record("api.anthropic.com", vec![IpAddr::from([93, 184, 216, 34])])
                .with_record("api.openai.com", vec![IpAddr::from([93, 184, 216, 35])])
                .with_record(
                    "generativelanguage.googleapis.com",
                    vec![IpAddr::from([93, 184, 216, 36])],
                );
            let backend = Arc::new(EdgeWorkerBackend::new(
                cfg.clone(),
                Arc::new(dns),
                Arc::new(EdgeMockVendorTransport),
                Arc::new(EdgeOfficialSdkExecutor),
            ));
            let runtime =
                Arc::new(JsProviderRuntime::new(cfg, backend, ctx.clone()).expect("edge runtime"));
            Self {
                ctx,
                runtime,
                anthropic: None,
                openai: None,
                gemini: None,
                tool_name: "lookup_weather".to_string(),
                unauth_key: String::new(),
                rate_limit_key: String::new(),
            }
        }

        fn register_vendor(&mut self, vendor: &str, api_key: &str) {
            let adapter = AdapterSource::prebuilt_handler("edge-official-sdk");
            match vendor {
                "anthropic" => {
                    self.anthropic = Some(
                        AnthropicJsProvider::new(
                            Arc::clone(&self.runtime),
                            self.ctx.clone(),
                            AnthropicJsConfig::api_key(api_key).with_adapter_source(adapter),
                        )
                        .expect("anthropic"),
                    );
                }
                "openai" => {
                    self.openai = Some(
                        OpenAiJsProvider::new(
                            Arc::clone(&self.runtime),
                            self.ctx.clone(),
                            OpenAiJsConfig::api_key(api_key).with_adapter_source(adapter),
                        )
                        .expect("openai"),
                    );
                }
                "gemini" => {
                    self.gemini = Some(
                        GeminiJsProvider::new(
                            Arc::clone(&self.runtime),
                            self.ctx.clone(),
                            GeminiJsConfig::api_key(api_key).with_adapter_source(adapter),
                        )
                        .expect("gemini"),
                    );
                }
                other => panic!("unknown vendor {other}"),
            }
        }

        fn open_stream(
            &self,
            vendor: &str,
            interaction: &foundation_ai::types::ModelInteraction,
        ) -> foundation_ai_js_providers::JsExecutionStream {
            match vendor {
                "anthropic" => self
                    .anthropic
                    .as_ref()
                    .expect("anthropic")
                    .get_model(ModelId::from("claude-sonnet-4-6"))
                    .expect("model")
                    .stream_events(interaction, None)
                    .expect("stream"),
                "openai" => self
                    .openai
                    .as_ref()
                    .expect("openai")
                    .get_model(ModelId::from("gpt-4.1"))
                    .expect("model")
                    .stream_events(interaction, None)
                    .expect("stream"),
                "gemini" => self
                    .gemini
                    .as_ref()
                    .expect("gemini")
                    .get_model(ModelId::from("gemini-2.5-flash"))
                    .expect("model")
                    .stream_events(interaction, None)
                    .expect("stream"),
                other => panic!("unknown vendor {other}"),
            }
        }
    }

    impl OfficialSdkProtocol for EdgeWorkerDriver {
        fn configure_vendor_key(&mut self, vendor: &str, api_key: &str) -> SdkSetupObservation {
            self.register_vendor(vendor, api_key);
            SdkSetupObservation { ready: true }
        }

        fn configure_vendor_with_tool(
            &mut self,
            vendor: &str,
            api_key: &str,
            tool_name: &str,
        ) -> SdkSetupObservation {
            self.tool_name = tool_name.to_string();
            self.register_vendor(vendor, api_key);
            SdkSetupObservation { ready: true }
        }

        fn configure_vendor_error_cases(
            &mut self,
            vendor: &str,
            unauth_key: &str,
            rate_limit_key: &str,
        ) -> SdkSetupObservation {
            self.unauth_key = unauth_key.to_string();
            self.rate_limit_key = rate_limit_key.to_string();
            self.register_vendor(vendor, unauth_key);
            SdkSetupObservation { ready: true }
        }

        async fn stream_vendor_text(&mut self, vendor: &str) -> TextStreamObservation {
            let mut stream = self.open_stream(vendor, &text_interaction());
            let (obs, _) = collect_text_observation(&mut stream).await;
            obs
        }

        async fn stream_vendor_tool_call(&mut self, vendor: &str) -> ToolCallObservation {
            let mut stream = self.open_stream(vendor, &tool_interaction(&self.tool_name));
            collect_tool_observation(&mut stream).await
        }

        async fn execute_vendor_auth_and_rate_limit(
            &mut self,
            vendor: &str,
        ) -> VendorErrorObservation {
            let unauth_key = self.unauth_key.clone();
            let rl_key = self.rate_limit_key.clone();

            self.register_vendor(vendor, &unauth_key);
            let mut auth_stream = self.open_stream(vendor, &text_interaction());
            let auth_err = collect_first_error(&mut auth_stream).await;

            self.register_vendor(vendor, &rl_key);
            let mut rl_stream = self.open_stream(vendor, &text_interaction());
            let rl_err = collect_first_error(&mut rl_stream).await;

            VendorErrorObservation {
                auth_category: kind_of_error(auth_err.as_ref()),
                rate_limit_category: kind_of_error(rl_err.as_ref()),
                retry_after_ms: rl_err.and_then(|e| e.retry_after_ms).unwrap_or(0),
            }
        }

        fn register_three_isolated_vendors(&mut self) -> SdkSetupObservation {
            self.register_vendor("anthropic", "sk-ant-iso-key");
            self.register_vendor("openai", "sk-openai-iso-key");
            self.register_vendor("gemini", "gem-iso-key");
            SdkSetupObservation { ready: true }
        }

        async fn invoke_anthropic_against_openai_host(&mut self) -> IsolationObservation {
            let wire = build_wire_request(
                OfficialProviderKind::Anthropic,
                &ModelId::from("claude-sonnet-4-6"),
                Some("https://api.openai.com"),
                None,
                &text_interaction(),
                None,
            )
            .expect("wire");
            let req = ExecutionRequest::new(
                "anthropic",
                serde_json::to_vec(&wire).expect("serialize wire"),
            )
            .with_auth_mode(AuthMode::api_key("sk-ant-iso-key"))
            .with_adapter_source(AdapterSource::prebuilt_handler("edge-official-sdk"));
            let mut stream = self.runtime.start_execution(req).expect("start");
            let err = collect_first_error(&mut stream).await;
            IsolationObservation {
                error_category: kind_of_error(err.as_ref()),
            }
        }

        fn configure_secret_echo_vendor(&mut self, secret: &str) -> SdkSetupObservation {
            self.register_vendor("anthropic", secret);
            SdkSetupObservation { ready: true }
        }

        async fn execute_secret_echo_failure(
            &mut self,
            secret: &str,
        ) -> SecretRedactionObservation {
            let mut stream = self.open_stream("anthropic", &text_interaction());
            let err = collect_first_error(&mut stream).await;
            let logs = stream.diagnostic_log();
            let err_msg = err.as_ref().map_or("", |e| e.message.as_str());
            let secret_leaked =
                err_msg.contains(secret) || logs.entries.iter().any(|l| l.contains(secret));
            let redaction_marker_present = err_msg.contains("<redacted>")
                || logs.entries.iter().any(|l| l.contains("<redacted>"));
            SecretRedactionObservation {
                error_category: kind_of_error(err.as_ref()),
                secret_leaked,
                redaction_marker_present,
            }
        }

        fn prepare_all_three_vendors(&mut self) -> SdkSetupObservation {
            self.unauth_key = "sk-ant-acc-unauth".to_string();
            self.rate_limit_key = "sk-ant-acc-ratelimit".to_string();
            self.register_vendor("anthropic", "sk-ant-acc-parity");
            self.register_vendor("openai", "sk-openai-acc-parity");
            self.register_vendor("gemini", "gem-acc-parity");
            SdkSetupObservation { ready: true }
        }

        async fn run_all_three_vendors_parity(&mut self) -> SdkParityObservation {
            let mut matched_vendor_count = 0;
            for vendor in ["anthropic", "openai", "gemini"] {
                let mut stream = self.open_stream(vendor, &tool_interaction("lookup_weather"));
                let (_, matched_full) = collect_text_observation(&mut stream).await;
                if matched_full {
                    matched_vendor_count += 1;
                }
            }
            let err_obs = self.execute_vendor_auth_and_rate_limit("anthropic").await;
            SdkParityObservation {
                matched_vendor_count,
                error_categories: vec![
                    err_obs.auth_category.expect("auth category"),
                    err_obs.rate_limit_category.expect("rate limit category"),
                ],
            }
        }
    }

    pub(crate) struct EdgeWorkerFixture {
        driver: EdgeWorkerDriver,
    }

    impl AsyncFixture for EdgeWorkerFixture {
        type ProtocolDriver = EdgeWorkerDriver;

        #[allow(clippy::unused_async_trait_impl)]
        async fn setup() -> Self {
            Self {
                driver: EdgeWorkerDriver::new(),
            }
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.driver
        }

        async fn shutdown(self) {}
    }
}

use edge_worker_driver::EdgeWorkerFixture;
use ewe_specs::AsyncFixture;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
use native_host_driver::NativeHostFixture;
use spec::{sdk_cases, OfficialSdkProvidersSpec};

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
sdk_cases!(native_host, NativeHostFixture);
sdk_cases!(edge_worker, EdgeWorkerFixture);
