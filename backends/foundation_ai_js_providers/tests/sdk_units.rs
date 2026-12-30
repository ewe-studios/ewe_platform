//! Unit and property tests for official Anthropic, `OpenAI`, and Google Gemini
//! JavaScript (JS) Software Development Kit (SDK) providers.
//!
//! Runs under both default features and `--no-default-features`.

use std::sync::Arc;

use foundation_ai::errors::{GenerationError, ModelProviderErrors};
use foundation_ai::types::{
    Args, AuthProvider, CostStatus, ExecutionHint, Messages, ModelId, ModelInteraction,
    ModelOutput, ModelParams, ModelProvider, ModelProviders, ProviderRouter, RoutableProvider,
    StopReason, TextContent, Tool, ToolChoice, ToolChoiceFunction, ToolDeclarations,
    ToolDefinition, ToolFunctionRef, UsageCosting, UsageReport, UserModelContent,
};
use foundation_ai_js_providers::providers::{
    build_provider_permission_profile, build_wire_request, structured_to_generation_error,
    structured_to_provider_error, OfficialProviderKind, WireMessage, WireToolChoice,
};
use foundation_ai_js_providers::{
    register_js_provider, AnthropicJsConfig, AnthropicJsProvider, AuthMode, CloudCredentials,
    EdgeAdapterExecutor, EdgeExecutionBridge, EdgeWorkerBackend, ErrorCategory, GeminiJsConfig,
    GeminiJsProvider, JsProviderRouterExt, JsProviderRuntime, NetworkTransport, OpenAiJsConfig,
    OpenAiJsProvider, PermissionSnapshot, RuntimeConfig, StaticDnsResolver, StructuredError,
    OFFICIAL_SDK_BUNDLE_SOURCE,
};
use foundation_context::Ctx;

struct NoopTransport;

#[async_trait::async_trait]
impl NetworkTransport for NoopTransport {
    async fn send(
        &self,
        _request: foundation_ai_js_providers::HttpRequest,
        _abort: foundation_ai_js_providers::AbortToken,
    ) -> Result<foundation_ai_js_providers::HttpResponse, StructuredError> {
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

fn edge_runtime() -> (Arc<JsProviderRuntime>, Ctx) {
    let ctx = Ctx::host();
    let cfg = RuntimeConfig::default();
    let backend = Arc::new(EdgeWorkerBackend::new(
        cfg.clone(),
        Arc::new(StaticDnsResolver::new()),
        Arc::new(NoopTransport),
        Arc::new(NoopEdgeExecutor),
    ));
    let runtime = Arc::new(
        JsProviderRuntime::new(cfg, backend, ctx.clone()).expect("edge runtime must build"),
    );
    (runtime, ctx)
}

#[test]
fn embedded_official_sdk_bundle_is_non_empty_and_has_no_node_builtins() {
    assert!(
        !OFFICIAL_SDK_BUNDLE_SOURCE.trim().is_empty(),
        "providers.bundle.mjs must be embedded"
    );
    assert!(!OFFICIAL_SDK_BUNDLE_SOURCE.contains("from \"node:"));
    assert!(!OFFICIAL_SDK_BUNDLE_SOURCE.contains("require(\"node:"));
}

#[test]
fn default_permission_profiles_isolate_each_vendor_to_its_own_host() {
    let anth = PermissionSnapshot::capture(
        AnthropicJsConfig::api_key("sk-ant-test-12345678")
            .permission_profile()
            .expect("anthropic profile"),
    );
    let openai = PermissionSnapshot::capture(
        OpenAiJsConfig::api_key("sk-openai-test-12345678")
            .permission_profile()
            .expect("openai profile"),
    );
    let gemini = PermissionSnapshot::capture(
        GeminiJsConfig::api_key("gem-test-12345678")
            .permission_profile()
            .expect("gemini profile"),
    );

    assert!(anth
        .validate_url("https://api.anthropic.com/v1/messages")
        .is_ok());
    assert_eq!(
        anth.validate_url("https://api.openai.com/v1/chat/completions")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );
    assert_eq!(
        anth.validate_url("https://generativelanguage.googleapis.com/v1beta/models")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );

    assert!(openai
        .validate_url("https://api.openai.com/v1/chat/completions")
        .is_ok());
    assert_eq!(
        openai
            .validate_url("https://api.anthropic.com/v1/messages")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );

    assert!(gemini
        .validate_url("https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash")
        .is_ok());
    assert_eq!(
        gemini
            .validate_url("https://api.openai.com/v1/chat/completions")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );
}

#[test]
fn plain_http_base_url_requires_explicit_loopback_opt_in() {
    let err = build_provider_permission_profile(
        "api.anthropic.com",
        Some("http://127.0.0.1:9191"),
        false,
        5,
    )
    .unwrap_err();
    assert_eq!(err.category, ErrorCategory::PermissionDenial);

    let remote_http_err = build_provider_permission_profile(
        "api.anthropic.com",
        Some("http://api.anthropic.com"),
        true,
        5,
    )
    .unwrap_err();
    assert_eq!(remote_http_err.category, ErrorCategory::PermissionDenial);

    let loopback_ok = PermissionSnapshot::capture(
        build_provider_permission_profile(
            "api.anthropic.com",
            Some("http://127.0.0.1:9191"),
            true,
            5,
        )
        .expect("loopback profile must succeed"),
    );
    assert!(loopback_ok
        .validate_url("http://127.0.0.1:9191/v1/messages")
        .is_ok());
    assert_eq!(
        loopback_ok
            .validate_url("http://127.0.0.1:9192/v1/messages")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );
}

#[test]
fn provider_configs_validate_auth_and_redact_secrets_in_debug() {
    let secret = "sk-super-secret-value-99887766";
    let anth = AnthropicJsConfig::api_key(secret);
    let openai = OpenAiJsConfig::bearer_token(secret);
    let gemini = GeminiJsConfig::cloud_credentials(CloudCredentials::with_secret_key(
        "proj-id",
        secret,
        "us-central1",
    ));

    assert!(anth.auth().is_some());
    assert!(openai.auth().is_some());
    assert!(gemini.auth().is_some());

    assert!(!format!("{anth:?}").contains(secret));
    assert!(!format!("{openai:?}").contains(secret));
    assert!(!format!("{gemini:?}").contains(secret));

    assert_eq!(
        AnthropicJsConfig::api_key("   ")
            .provider_config()
            .unwrap_err()
            .category,
        ErrorCategory::Authentication
    );
    assert_eq!(
        OpenAiJsConfig::new(AuthMode::cloud_credentials(
            CloudCredentials::with_secret_key("acc", "sec", "us-east-1")
        ))
        .provider_config()
        .unwrap_err()
        .category,
        ErrorCategory::Authentication
    );
}

#[test]
fn model_provider_create_requires_explicit_config() {
    let (runtime, ctx) = edge_runtime();
    assert!(
        AnthropicJsProvider::unconfigured(Arc::clone(&runtime), ctx.clone())
            .create(None)
            .is_err()
    );
    assert!(
        OpenAiJsProvider::unconfigured(Arc::clone(&runtime), ctx.clone())
            .create(None)
            .is_err()
    );
    assert!(GeminiJsProvider::unconfigured(runtime, ctx)
        .create(None)
        .is_err());
}

#[test]
#[allow(clippy::too_many_lines)]
fn build_wire_request_maps_messages_tools_tool_choice_and_params() {
    let tool = Tool::SingleCommand(Box::new(ToolDefinition {
        name: "lookup_weather".to_string(),
        category: "weather".to_string(),
        description: "Get city weather".to_string(),
        arguments: Args::from_value(serde_json::json!({
            "type": "object",
            "properties": { "city": { "type": "string" } },
            "required": ["city"]
        })),
        returns: None,
    }));

    let mut args_map = serde_json::Map::new();
    args_map.insert("city".to_string(), serde_json::json!("Lagos"));
    let ctx = Ctx::host();

    let interaction = ModelInteraction {
        system_prompt: Some("System line".to_string()),
        soul: Some("Soul line".to_string()),
        tools_shed: ToolDeclarations {
            shed: None,
            tools: vec![tool],
        },
        messages: vec![
            Messages::user("Check weather"),
            Messages::Assistant {
                id: ctx.env().expect("env").ids().next_id(),
                model: ModelId::from("claude-sonnet-4-6"),
                timestamp: ctx.clock().wall_now(),
                usage: UsageReport {
                    input: 0.0,
                    output: 0.0,
                    cache_read: 0.0,
                    cache_write: 0.0,
                    total_tokens: 0.0,
                    cost: UsageCosting::zero(CostStatus::Unknown),
                },
                content: ModelOutput::ToolCall {
                    id: "call_1".to_string(),
                    name: "lookup_weather".to_string(),
                    arguments: Some(args_map),
                    signature: None,
                    depends_on: Vec::new(),
                    execution_hint: ExecutionHint::Unspecified,
                },
                stop_reason: StopReason::ToolUse,
                provider: ModelProviders::ANTHROPIC,
                error_detail: None,
                signature: None,
                metadata: None,
            },
            Messages::ToolResult {
                id: ctx.env().expect("env").ids().next_id(),
                tool_call_id: "call_1".to_string(),
                name: "lookup_weather".to_string(),
                timestamp: ctx.clock().wall_now(),
                details: None,
                content: UserModelContent::Text(TextContent {
                    content: "{\"temp_c\":30}".to_string(),
                    signature: None,
                }),
                error_detail: None,
                signature: None,
            },
        ],
        chat_template: None,
        tool_choice: Some(ToolChoice::Function(ToolChoiceFunction {
            tool_type: "function".to_string(),
            function: ToolFunctionRef {
                name: "lookup_weather".to_string(),
            },
        })),
    };

    let params = ModelParams {
        max_tokens: 512,
        temperature: 0.25,
        top_p: 0.9,
        stop_tokens: vec!["END".to_string()],
        ..ModelParams::default()
    };

    let wire = build_wire_request(
        OfficialProviderKind::Anthropic,
        &ModelId::from("claude-sonnet-4-6"),
        Some("https://api.anthropic.com"),
        Some("2023-06-01"),
        &interaction,
        Some(&params),
    )
    .expect("wire request must build");

    assert_eq!(wire.provider, "anthropic");
    assert_eq!(wire.model, "claude-sonnet-4-6");
    assert_eq!(
        wire.system_prompt.as_deref(),
        Some("System line\n\nSoul line")
    );
    assert_eq!(wire.messages.len(), 3);
    assert!(matches!(wire.messages[0], WireMessage::User { .. }));
    assert!(matches!(wire.messages[1], WireMessage::Assistant { .. }));
    assert!(matches!(wire.messages[2], WireMessage::Tool { .. }));
    assert_eq!(wire.tools.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        wire.tool_choice,
        Some(WireToolChoice::Function {
            name: "lookup_weather".to_string()
        })
    );
    let wire_params = wire.params.expect("params must map");
    assert_eq!(wire_params.max_tokens, Some(512));
    assert_eq!(wire_params.stop_sequences, Some(vec!["END".to_string()]));

    let empty_err = build_wire_request(
        OfficialProviderKind::OpenAi,
        &ModelId::from("   "),
        None,
        None,
        &interaction,
        None,
    )
    .unwrap_err();
    assert_eq!(empty_err.category, ErrorCategory::InvalidRequest);
}

#[test]
fn structured_error_mappings_preserve_rate_limit_and_unknown_provider() {
    let rate = StructuredError::rate_limit("throttled", Some(4500));
    let gen = structured_to_generation_error(&rate);
    match gen {
        GenerationError::Backend(msg) => {
            assert!(msg.contains("rate_limit"));
            assert!(msg.contains("retry_after_ms=4500"));
        }
        other => panic!("expected Backend error, got {other:?}"),
    }

    let unknown = StructuredError::unknown_provider("missing");
    assert!(matches!(
        structured_to_provider_error(unknown),
        ModelProviderErrors::NotFound(_)
    ));
}

#[test]
fn router_ext_and_register_helper_route_all_three_official_providers() {
    let (runtime, ctx) = edge_runtime();
    let anth = AnthropicJsProvider::new(
        Arc::clone(&runtime),
        ctx.clone(),
        AnthropicJsConfig::api_key("sk-ant-router-test"),
    )
    .expect("anthropic provider");
    let openai = OpenAiJsProvider::new(
        Arc::clone(&runtime),
        ctx.clone(),
        OpenAiJsConfig::api_key("sk-openai-router-test"),
    )
    .expect("openai provider");
    let gemini = GeminiJsProvider::new(runtime, ctx, GeminiJsConfig::api_key("gem-router-test"))
        .expect("gemini provider");

    assert!(anth.serves(&ModelId::from("claude-sonnet-4-6")));
    assert!(!anth.serves(&ModelId::from("gpt-4.1")));
    assert!(openai.serves(&ModelId::from("gpt-4.1")));
    assert!(!openai.serves(&ModelId::from("gemini-2.5-flash")));
    assert!(gemini.serves(&ModelId::from("gemini-2.5-flash")));
    assert!(!gemini.serves(&ModelId::from("claude-sonnet-4-6")));

    let builder = ProviderRouter::builder()
        .with_js_provider(anth)
        .with_js_provider(openai);
    let router = register_js_provider(builder, gemini).build();

    assert_eq!(router.provider_count(), 3);
    assert_eq!(
        router
            .resolve(&ModelId::from("claude-sonnet-4-6"))
            .expect("claude resolves")
            .provider_id(),
        ModelProviders::ANTHROPIC
    );
    assert_eq!(
        router
            .resolve(&ModelId::from("gpt-4.1"))
            .expect("gpt resolves")
            .provider_id(),
        ModelProviders::OPENAI
    );
    assert_eq!(
        router
            .resolve(&ModelId::from("gemini-2.5-flash"))
            .expect("gemini resolves")
            .provider_id(),
        ModelProviders::GOOGLE
    );
    assert!(router.resolve(&ModelId::from("unknown-model-x")).is_err());
}

#[cfg(not(target_arch = "wasm32"))]
mod property_tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn provider_loopback_profile_never_permits_other_ports(port in 1025u16..60000u16) {
            let base = format!("http://127.0.0.1:{port}");
            let snap = PermissionSnapshot::capture(
                build_provider_permission_profile("api.openai.com", Some(&base), true, 5)
                    .expect("valid loopback profile"),
            );
            let ok_url = format!("http://127.0.0.1:{port}/v1/chat/completions");
            prop_assert!(snap.validate_url(&ok_url).is_ok());
            let other_port = port.saturating_add(1);
            let bad_url = format!("http://127.0.0.1:{other_port}/v1/chat/completions");
            prop_assert!(snap.validate_url(&bad_url).is_err());
        }
    }
}
