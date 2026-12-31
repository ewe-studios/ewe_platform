//! Property-based and unit tests for Story 05 authentication compliance and router presets.
//!
//! Compiles and passes both with default features and with `--no-default-features`.

#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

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
                message: None,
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

    async fn cancel_task(&self, _config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError> {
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
    ComplianceAuthKind, ComplianceError, CompliancePolicy, PreflightVerdict, ProtocolRouterBuilder,
    ProtocolRouterPreset, ProviderLayer,
};
use foundation_ai_js_providers::{
    descriptor_from_js_auth, AbortToken, AnthropicJsConfig, AnthropicJsProvider, AuthMode,
    CloudCredentials, EdgeAdapterExecutor, EdgeExecutionBridge, EdgeWorkerBackend, HttpRequest,
    HttpResponse, JsProviderRuntime, JsRouterPreset, MultiLayerRouterBuilder, NetworkTransport,
    RuntimeConfig, StaticDnsResolver, StructuredError,
};
use foundation_context::Ctx;
use proptest::prelude::*;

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

fn arb_layer() -> impl Strategy<Value = ProviderLayer> {
    prop_oneof![
        Just(ProviderLayer::JsSdk),
        Just(ProviderLayer::AcpHarness),
        Just(ProviderLayer::A2aRemoteAgent),
    ]
}

fn arb_auth_kind() -> impl Strategy<Value = ComplianceAuthKind> {
    prop_oneof![
        Just(ComplianceAuthKind::Missing),
        Just(ComplianceAuthKind::JsApiKey),
        Just(ComplianceAuthKind::JsBearerToken),
        Just(ComplianceAuthKind::JsCloudCredentials),
        Just(ComplianceAuthKind::AcpHarnessManagedSubscription),
        Just(ComplianceAuthKind::AcpExplicitApiKey),
        Just(ComplianceAuthKind::A2aApiKeyHeader),
        Just(ComplianceAuthKind::A2aBearerToken),
        Just(ComplianceAuthKind::A2aPublicDiscoveryOnly),
    ]
}

fn arb_forbidden_marker() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just(".claude"),
        Just(".codex"),
        Just(".gemini"),
        Just("keychain"),
        Just("credentials.json"),
        Just("oauth_creds.json"),
        Just("auth.json"),
        Just("security find-generic-password"),
        Just("cli_token_extract"),
        Just("secret-tool"),
        Just("kwallet"),
        Just("credential-manager"),
    ]
}

proptest! {
    #[test]
    fn validator_enforces_exact_layer_to_auth_compatibility_matrix(
        layer in arb_layer(),
        kind in arb_auth_kind(),
        secret in "[A-Za-z0-9]{10,24}",
    ) {
        let policy = CompliancePolicy::default();
        let validator = AuthPreflightValidator::new(policy.clone());
        let mut desc = ComplianceAuthDescriptor::new("provider-matrix", layer, kind)
            .with_secret_inspection(&secret, &policy)
            .with_credential_origin("explicit_caller_config");

        if matches!(kind, ComplianceAuthKind::AcpExplicitApiKey) {
            desc = desc.with_header_or_env_name("EXPLICIT_API_KEY");
        } else if matches!(kind, ComplianceAuthKind::A2aApiKeyHeader) {
            desc = desc.with_header_or_env_name("x-api-key");
        }

        let result = validator.validate(&desc);
        match (layer, kind) {
            (_, ComplianceAuthKind::Missing) => {
                let ok = matches!(result, Err(ComplianceError::MissingAuthentication { .. }));
                prop_assert!(ok);
            }
            (ProviderLayer::A2aRemoteAgent, ComplianceAuthKind::A2aPublicDiscoveryOnly) => {
                let ok = matches!(
                    result,
                    Err(ComplianceError::DisallowedUnauthenticatedExecution { .. })
                );
                prop_assert!(ok);
            }
            (l, k) if k.matches_layer(l) => {
                let verdict = result.expect("matching layer and auth kind must approve");
                prop_assert_eq!(
                    verdict,
                    PreflightVerdict::Approved {
                        layer: l,
                        provider_name: String::from("provider-matrix"),
                        auth_label: k.label().to_string(),
                    }
                );
            }
            _ => {
                let ok = matches!(result, Err(ComplianceError::LayerAuthMismatch { .. }));
                prop_assert!(ok);
            }
        }
    }

    #[test]
    fn forbidden_cli_and_keychain_markers_always_reject_across_origins_and_secrets(
        layer in arb_layer(),
        marker in arb_forbidden_marker(),
        prefix in "[a-z0-9/_-]{0,12}",
        suffix in "[a-z0-9/_-]{0,12}",
        upper in any::<bool>(),
    ) {
        let policy = CompliancePolicy::default();
        let validator = AuthPreflightValidator::new(policy.clone());
        let auth_kind = match layer {
            ProviderLayer::JsSdk => ComplianceAuthKind::JsApiKey,
            ProviderLayer::AcpHarness => ComplianceAuthKind::AcpExplicitApiKey,
            ProviderLayer::A2aRemoteAgent => ComplianceAuthKind::A2aBearerToken,
        };
        let rendered_marker = if upper {
            marker.to_ascii_uppercase()
        } else {
            marker.to_string()
        };
        let candidate = format!("{prefix}{rendered_marker}{suffix}");

        // 1. Forbidden marker in credential origin
        let origin_desc = ComplianceAuthDescriptor::new("provider-origin", layer, auth_kind)
            .with_non_empty_secret(true)
            .with_credential_origin(candidate.clone());
        let origin_res = validator.validate(&origin_desc);
        let origin_rejected = matches!(
            origin_res,
            Err(ComplianceError::ForbiddenCredentialOrigin { .. })
        );
        prop_assert!(origin_rejected);

        // 2. Forbidden marker in raw inspected secret
        let secret_desc = ComplianceAuthDescriptor::new("provider-secret", layer, auth_kind)
            .with_secret_inspection(&candidate, &policy);
        let secret_res = validator.validate(&secret_desc);
        let secret_rejected = matches!(
            secret_res,
            Err(ComplianceError::ForbiddenCredentialOrigin { .. })
        );
        prop_assert!(secret_rejected);
    }

    #[test]
    fn compliance_errors_and_sanitization_never_leak_generated_secrets(
        secret in "[A-Za-z0-9]{12,32}",
        marker in arb_forbidden_marker(),
    ) {
        let policy = CompliancePolicy::default();
        let validator = AuthPreflightValidator::new(policy.clone());

        let polluted_secret = format!("/home/user/{marker}/{secret}");
        let desc = descriptor_from_js_auth("anthropic", &AuthMode::api_key(polluted_secret), &policy);
        let err = validator.validate(&desc).expect_err("forbidden secret must fail");
        let display = err.to_string();
        let debug = format!("{err:?}");
        prop_assert!(!display.contains(&secret));
        prop_assert!(!debug.contains(&secret));

        let diagnostic = format!("failed auth with Bearer {secret} and raw={secret}");
        let sanitized = sanitize_compliance_message(
            &diagnostic,
            &[secret.as_str()],
            policy.min_redaction_secret_len,
        );
        prop_assert!(!sanitized.contains(&secret));
        prop_assert!(sanitized.contains("<redacted>"));
    }
}

#[test]
fn policy_validation_rejects_zero_bounds_and_blank_markers() {
    assert!(matches!(
        CompliancePolicy::new()
            .with_min_credential_length(0)
            .validate(),
        Err(ComplianceError::InvalidPolicy { .. })
    ));
    assert!(matches!(
        CompliancePolicy::new()
            .with_max_provider_name_len(0)
            .validate(),
        Err(ComplianceError::InvalidPolicy { .. })
    ));
    assert!(matches!(
        CompliancePolicy::new()
            .with_max_registered_providers(0)
            .validate(),
        Err(ComplianceError::InvalidPolicy { .. })
    ));
    assert!(matches!(
        CompliancePolicy::new()
            .with_min_redaction_secret_len(0)
            .validate(),
        Err(ComplianceError::InvalidPolicy { .. })
    ));
    assert!(matches!(
        CompliancePolicy::new()
            .with_forbidden_origin_markers(Vec::new())
            .validate(),
        Err(ComplianceError::InvalidPolicy { .. })
    ));
    assert!(matches!(
        CompliancePolicy::new()
            .with_forbidden_origin_marker("   ")
            .validate(),
        Err(ComplianceError::InvalidPolicy { .. })
    ));
}

#[test]
fn multi_layer_and_protocol_builders_fail_closed_on_limits_duplicates_and_bad_auth() {
    let ctx = Ctx::host();
    let cfg = RuntimeConfig::default();
    let backend = Arc::new(EdgeWorkerBackend::new(
        cfg.clone(),
        Arc::new(StaticDnsResolver::new()),
        Arc::new(NoopTransport),
        Arc::new(NoopEdgeExecutor),
    ));
    let runtime = Arc::new(JsProviderRuntime::new(cfg, backend, ctx.clone()).expect("runtime"));

    // 1. Empty builders fail closed.
    assert!(matches!(
        MultiLayerRouterBuilder::official_cloud_sdks().build(),
        Err(ComplianceError::EmptyRouter { .. })
    ));
    assert!(matches!(
        ProtocolRouterBuilder::new(ProtocolRouterPreset::Custom).build(),
        Err(ComplianceError::EmptyRouter { .. })
    ));

    // 2. Duplicate provider names fail closed.
    let anth_a = AnthropicJsProvider::new(
        Arc::clone(&runtime),
        ctx.clone(),
        AnthropicJsConfig::api_key("sk-ant-dup-1"),
    )
    .expect("anth a");
    let anth_b = anth_a.clone();
    assert!(matches!(
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_anthropic_js(anth_a.clone())
            .with_anthropic_js(anth_b)
            .build(),
        Err(ComplianceError::DuplicateProvider { .. })
    ));

    // 3. Provider limit exceeded fails closed.
    let tight_policy = CompliancePolicy::new().with_max_registered_providers(1);
    let acp = AcpProvider::new(
        AcpConfig::new(AcpHarnessKind::ClaudeCode)
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        ctx.clone(),
    );
    assert!(matches!(
        MultiLayerRouterBuilder::new(JsRouterPreset::HybridSdkAndHarnesses)
            .with_policy(tight_policy)
            .with_anthropic_js(anth_a)
            .with_acp_provider(acp)
            .build(),
        Err(ComplianceError::ProviderLimitExceeded {
            count: 2,
            max_providers: 1,
        })
    ));

    // 4. Config-based JS SDK registration catches forbidden CLI paths before runtime registration.
    let bad_cfg = AnthropicJsConfig::api_key("~/.claude/.credentials.json")
        .with_provider_id("anthropic-bad-path");
    assert!(matches!(
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_anthropic_js_config(Arc::clone(&runtime), ctx, bad_cfg)
            .build(),
        Err(ComplianceError::ForbiddenCredentialOrigin {
            layer: ProviderLayer::JsSdk,
            ..
        })
    ));
}

#[test]
fn cloud_credentials_policy_toggle_and_protocol_router_preset_bridge() {
    let ctx = Ctx::host();

    // 1. CloudCredentials descriptor approves valid cloud credentials.
    let cloud_valid =
        CloudCredentials::with_secret_key("AKIA_VALID_1234", "secret-val-9999", "us-east-1");
    let policy = CompliancePolicy::default();
    let validator = AuthPreflightValidator::new(policy.clone());
    let valid_desc = descriptor_from_js_auth(
        "gemini-cloud",
        &AuthMode::cloud_credentials(cloud_valid),
        &policy,
    );
    assert!(validator.validate(&valid_desc).is_ok());

    // 2. Disallowing ACP subscription mode in policy forces explicit API key.
    let strict_policy = CompliancePolicy::new().with_allow_acp_subscription_harness(false);
    let sub_acp = AcpProvider::new(
        AcpConfig::new(AcpHarnessKind::GeminiCli)
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        ctx.clone(),
    );
    assert!(matches!(
        ProtocolRouterBuilder::acp_only()
            .with_policy(strict_policy)
            .with_acp_provider(sub_acp)
            .build(),
        Err(ComplianceError::DisallowedUnauthenticatedExecution {
            layer: ProviderLayer::AcpHarness,
            ..
        })
    ));

    // 3. A2A provider with explicit BearerToken passes A2aOnly preset and converts into RouterPreset.
    let a2a = A2aProvider::with_transport(
        A2aConfig::new("https://remote.example.test")
            .with_auth_mode(A2aAuthMode::bearer_token("tok-a2a-valid-999")),
        Arc::new(StubA2aTransport),
        ctx,
    );
    let built = ProtocolRouterBuilder::a2a_only()
        .with_a2a_provider(a2a)
        .with_primary_model("a2a:remote.example.test")
        .build()
        .expect("valid a2a protocol router");
    assert_eq!(built.audit.provider_count(), 1);
    let preset = built.into_router_preset();
    assert_eq!(
        preset
            .primary_model
            .as_ref()
            .map(foundation_ai::types::ModelId::name),
        Some("a2a:remote.example.test")
    );
}
