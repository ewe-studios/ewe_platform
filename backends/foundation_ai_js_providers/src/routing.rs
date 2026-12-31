//! Three-layer compliance-verified router presets for `foundation_ai`.
//!
//! This module composes all three provider layers into one `foundation_ai::ProviderRouter`
//! while keeping `foundation_ai_js_providers` cleanly separated from `foundation_ai`:
//!
//! 1. Official vendor JavaScript (JS) Software Development Kit (SDK) providers
//!    (`AnthropicJsProvider`, `OpenAiJsProvider`, `GeminiJsProvider`).
//! 2. Pure-Rust Agent Client Protocol (ACP) Command Line Interface (CLI) harnesses
//!    (`AcpProvider`).
//! 3. Pure-Rust `Agent2Agent` (A2A) remote agents (`A2aProvider`).
//!
//! Every registration runs through `AuthPreflightValidator` fail-closed before any
//! provider enters the built `ProviderRouter`.

use std::fmt;
use std::sync::Arc;

use foundation_ai::backends::a2a::A2aProvider;
use foundation_ai::backends::acp::{AcpAuthMode, AcpConfig, AcpHarnessKind, AcpProvider};
use foundation_ai::backends::compliance::{
    a2a_provider_audit_name, sanitize_compliance_message, AuthPreflightValidator,
    BuiltProtocolRouter, ComplianceAuditReport, ComplianceAuthDescriptor, ComplianceAuthKind,
    ComplianceError, CompliancePolicy, ProtocolRouterBuilder, ProviderLayer,
};
use foundation_ai::harness::RouterPreset;
use foundation_ai::types::{ModelId, ModelProvider, ProviderRouter, RoutableProvider, RoutingRule};
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::auth::AuthMode;
use crate::config::ExecutionLimits;
use crate::providers::{
    AnthropicJsConfig, AnthropicJsProvider, GeminiJsConfig, GeminiJsProvider, OpenAiJsConfig,
    OpenAiJsProvider,
};
use crate::JsProviderRuntime;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
use crate::RuntimeConfig;

/// Multi-layer router preset declaring which architectural provider layers must be present.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsRouterPreset {
    /// Routes across one or more validated official vendor JS SDK providers.
    OfficialCloudSdks,
    /// Routes across official vendor JS SDK providers and local ACP CLI harnesses.
    HybridSdkAndHarnesses,
    /// Routes across all three layers: official JS SDKs, ACP harnesses, and remote A2A agents.
    FullThreeLayer,
}

impl JsRouterPreset {
    /// Returns the canonical preset label for audit logs and errors.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OfficialCloudSdks => "official_cloud_sdks",
            Self::HybridSdkAndHarnesses => "hybrid_sdk_and_harnesses",
            Self::FullThreeLayer => "full_three_layer",
        }
    }

    /// Returns the architectural provider layers required by this preset.
    #[must_use]
    pub const fn required_layers(self) -> &'static [ProviderLayer] {
        match self {
            Self::OfficialCloudSdks => &[ProviderLayer::JsSdk],
            Self::HybridSdkAndHarnesses => &[ProviderLayer::JsSdk, ProviderLayer::AcpHarness],
            Self::FullThreeLayer => &[
                ProviderLayer::JsSdk,
                ProviderLayer::AcpHarness,
                ProviderLayer::A2aRemoteAgent,
            ],
        }
    }
}

impl fmt::Display for JsRouterPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Builds a non-secret [`ComplianceAuthDescriptor`] from an explicit JS SDK [`AuthMode`].
///
/// Inspects secret lengths and forbidden CLI credential store or keychain markers
/// immediately under `policy` without retaining any secret bytes.
#[must_use]
pub fn descriptor_from_js_auth(
    provider_name: impl Into<String>,
    auth_mode: &AuthMode,
    policy: &CompliancePolicy,
) -> ComplianceAuthDescriptor {
    let name = provider_name.into();
    match auth_mode {
        AuthMode::ApiKey { key } => {
            ComplianceAuthDescriptor::new(name, ProviderLayer::JsSdk, ComplianceAuthKind::JsApiKey)
                .with_credential_origin("explicit_js_sdk_api_key")
                .with_secret_inspection(key, policy)
        }
        AuthMode::BearerToken { token } => ComplianceAuthDescriptor::new(
            name,
            ProviderLayer::JsSdk,
            ComplianceAuthKind::JsBearerToken,
        )
        .with_credential_origin("explicit_js_sdk_bearer_token")
        .with_secret_inspection(token, policy),
        AuthMode::CloudCredentials(creds) => {
            let mut raw_values: Vec<&str> = vec![creds.access_key_id.as_str()];
            if let Some(secret) = creds.secret_access_key.as_deref() {
                raw_values.push(secret);
            }
            if let Some(token) = creds.session_token.as_deref() {
                raw_values.push(token);
            }
            if let Some(key) = creds.private_key.as_deref() {
                raw_values.push(key);
            }
            let has_secret_field = creds.secret_access_key.is_some()
                || creds.session_token.is_some()
                || creds.private_key.is_some();
            let mut descriptor = ComplianceAuthDescriptor::new(
                name,
                ProviderLayer::JsSdk,
                ComplianceAuthKind::JsCloudCredentials,
            )
            .with_credential_origin("explicit_js_sdk_cloud_credentials")
            .with_multi_secret_inspection(&raw_values, policy);
            if !has_secret_field
                || creds.access_key_id.trim().is_empty()
                || creds.region.trim().is_empty()
            {
                descriptor.has_non_empty_secret = false;
                descriptor.secret_length = 0;
            }
            descriptor
        }
    }
}

/// Built multi-layer router paired with its verified [`ComplianceAuditReport`].
pub struct BuiltMultiLayerRouter {
    /// Unified `foundation_ai::ProviderRouter` routing across all registered layers.
    pub router: ProviderRouter,
    /// Verified preflight compliance audit report approving every registered provider.
    pub audit: ComplianceAuditReport,
    /// Selected multi-layer preset enforced during build.
    pub preset: JsRouterPreset,
    primary_model: Option<ModelId>,
    memory_model: Option<ModelId>,
    fallback_models: Vec<ModelId>,
}

impl BuiltMultiLayerRouter {
    /// Converts this built multi-layer router into a [`RouterPreset`] for `AgentSession::builder`.
    #[must_use]
    pub fn into_router_preset(self) -> RouterPreset {
        RouterPreset {
            router: self.router,
            primary_model: self.primary_model,
            memory_model: self.memory_model,
            fallback_models: self.fallback_models,
        }
    }
}

impl From<BuiltMultiLayerRouter> for ProviderRouter {
    fn from(built: BuiltMultiLayerRouter) -> Self {
        built.router
    }
}

impl From<BuiltMultiLayerRouter> for RouterPreset {
    fn from(built: BuiltMultiLayerRouter) -> Self {
        built.into_router_preset()
    }
}

enum StagedProvider {
    AnthropicJs(AnthropicJsProvider),
    AnthropicJsConfig {
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: AnthropicJsConfig,
    },
    OpenAiJs(OpenAiJsProvider),
    OpenAiJsConfig {
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: OpenAiJsConfig,
    },
    GeminiJs(GeminiJsProvider),
    GeminiJsConfig {
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: GeminiJsConfig,
    },
    Acp(AcpProvider),
    A2a(A2aProvider),
    Custom {
        provider: Box<dyn RoutableProvider>,
        descriptor: ComplianceAuthDescriptor,
    },
}

/// Ergonomic fail-closed builder wiring official JS SDKs, ACP harnesses, and remote A2A agents
/// into one `foundation_ai::ProviderRouter`.
pub struct MultiLayerRouterBuilder {
    preset: JsRouterPreset,
    policy: CompliancePolicy,
    entries: Vec<StagedProvider>,
    rules: Vec<RoutingRule>,
    primary_model: Option<ModelId>,
    memory_model: Option<ModelId>,
    fallback_models: Vec<ModelId>,
}

impl MultiLayerRouterBuilder {
    /// Starts a multi-layer router builder enforcing `preset`.
    #[must_use]
    pub fn new(preset: JsRouterPreset) -> Self {
        Self {
            preset,
            policy: CompliancePolicy::default(),
            entries: Vec::new(),
            rules: Vec::new(),
            primary_model: None,
            memory_model: None,
            fallback_models: Vec::new(),
        }
    }

    /// Starts a builder targeting [`JsRouterPreset::OfficialCloudSdks`].
    #[must_use]
    pub fn official_cloud_sdks() -> Self {
        Self::new(JsRouterPreset::OfficialCloudSdks)
    }

    /// Starts a builder targeting [`JsRouterPreset::HybridSdkAndHarnesses`].
    #[must_use]
    pub fn hybrid_sdk_and_harnesses() -> Self {
        Self::new(JsRouterPreset::HybridSdkAndHarnesses)
    }

    /// Starts a builder targeting [`JsRouterPreset::FullThreeLayer`].
    #[must_use]
    pub fn full_three_layer() -> Self {
        Self::new(JsRouterPreset::FullThreeLayer)
    }

    /// Overrides the [`CompliancePolicy`] enforced during preflight audit and build.
    #[must_use]
    pub fn with_policy(mut self, policy: CompliancePolicy) -> Self {
        self.policy = policy;
        self
    }

    /// Registers an [`AnthropicJsProvider`] into the JS SDK layer.
    #[must_use]
    pub fn with_anthropic_js(mut self, provider: AnthropicJsProvider) -> Self {
        self.entries.push(StagedProvider::AnthropicJs(provider));
        self
    }

    /// Registers an Anthropic JS SDK provider directly from [`AnthropicJsConfig`],
    /// enabling full credential-origin and length inspection during preflight.
    #[must_use]
    pub fn with_anthropic_js_config(
        mut self,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: AnthropicJsConfig,
    ) -> Self {
        self.entries.push(StagedProvider::AnthropicJsConfig {
            runtime,
            ctx,
            config,
        });
        self
    }

    /// Registers an [`OpenAiJsProvider`] into the JS SDK layer.
    #[must_use]
    pub fn with_openai_js(mut self, provider: OpenAiJsProvider) -> Self {
        self.entries.push(StagedProvider::OpenAiJs(provider));
        self
    }

    /// Registers an `OpenAI` JS SDK provider directly from [`OpenAiJsConfig`],
    /// enabling full credential-origin and length inspection during preflight.
    #[must_use]
    pub fn with_openai_js_config(
        mut self,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: OpenAiJsConfig,
    ) -> Self {
        self.entries.push(StagedProvider::OpenAiJsConfig {
            runtime,
            ctx,
            config,
        });
        self
    }

    /// Registers a [`GeminiJsProvider`] into the JS SDK layer.
    #[must_use]
    pub fn with_gemini_js(mut self, provider: GeminiJsProvider) -> Self {
        self.entries.push(StagedProvider::GeminiJs(provider));
        self
    }

    /// Registers a Google Gemini JS SDK provider directly from [`GeminiJsConfig`],
    /// enabling full credential-origin and length inspection during preflight.
    #[must_use]
    pub fn with_gemini_js_config(
        mut self,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: GeminiJsConfig,
    ) -> Self {
        self.entries.push(StagedProvider::GeminiJsConfig {
            runtime,
            ctx,
            config,
        });
        self
    }

    /// Registers a pure-Rust [`AcpProvider`] into the ACP harness layer.
    #[must_use]
    pub fn with_acp_provider(mut self, provider: AcpProvider) -> Self {
        self.entries.push(StagedProvider::Acp(provider));
        self
    }

    /// Registers a pure-Rust [`A2aProvider`] into the A2A remote agent layer.
    #[must_use]
    pub fn with_a2a_provider(mut self, provider: A2aProvider) -> Self {
        self.entries.push(StagedProvider::A2a(provider));
        self
    }

    /// Registers any [`RoutableProvider`] with an explicit [`ComplianceAuthDescriptor`].
    #[must_use]
    pub fn with_custom_routable(
        mut self,
        provider: Box<dyn RoutableProvider>,
        descriptor: ComplianceAuthDescriptor,
    ) -> Self {
        self.entries.push(StagedProvider::Custom {
            provider,
            descriptor,
        });
        self
    }

    /// Adds an explicit [`RoutingRule`] override to the built router.
    #[must_use]
    pub fn with_rule(mut self, rule: RoutingRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Sets the optional primary model identifier for [`RouterPreset`] conversion.
    #[must_use]
    pub fn with_primary_model(mut self, model: impl Into<ModelId>) -> Self {
        self.primary_model = Some(model.into());
        self
    }

    /// Sets the optional memory model identifier for [`RouterPreset`] conversion.
    #[must_use]
    pub fn with_memory_model(mut self, model: impl Into<ModelId>) -> Self {
        self.memory_model = Some(model.into());
        self
    }

    /// Adds an optional fallback model identifier for [`RouterPreset`] conversion.
    #[must_use]
    pub fn with_fallback_model(mut self, model: impl Into<ModelId>) -> Self {
        self.fallback_models.push(model.into());
        self
    }

    /// Runs [`AuthPreflightValidator`] across every registered provider and verifies
    /// that all layers required by [`JsRouterPreset`] are present.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when any provider fails compliance validation or when
    /// a required preset layer is missing.
    #[tracing::instrument(skip(self), fields(preset = %self.preset, count = self.entries.len()))]
    pub fn preflight_audit(&self) -> Result<ComplianceAuditReport, ComplianceError> {
        let validator = AuthPreflightValidator::new(self.policy.clone());
        let descriptors: Vec<ComplianceAuthDescriptor> = self
            .entries
            .iter()
            .map(|entry| self.describe_entry(entry))
            .collect();

        let report = validator.validate_all(&descriptors)?;
        for required_layer in self.preset.required_layers() {
            if !report.has_layer(*required_layer) {
                tracing::warn!(
                    preset = %self.preset,
                    required_layer = %required_layer,
                    "multi-layer router preset missing required provider layer"
                );
                return Err(ComplianceError::PresetRequirementUnmet {
                    preset: self.preset.label().to_string(),
                    required_layer: *required_layer,
                });
            }
        }
        Ok(report)
    }

    /// Executes mandatory fail-closed preflight validation and builds [`BuiltMultiLayerRouter`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when preflight validation, preset coverage, or
    /// provider initialization fails.
    #[tracing::instrument(skip(self), fields(preset = %self.preset, count = self.entries.len()))]
    pub fn build(self) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let audit = self.preflight_audit()?;
        let min_len = self.policy.min_redaction_secret_len;
        let mut router_builder = ProviderRouter::builder();

        for entry in self.entries {
            let boxed = materialize_entry(entry, min_len)?;
            router_builder = router_builder.add_provider(boxed);
        }

        for rule in self.rules {
            router_builder = router_builder.rule(rule);
        }

        let router = router_builder.build();
        tracing::info!(
            preset = %self.preset,
            providers = audit.provider_count(),
            "built compliance-verified multi-layer provider router"
        );
        Ok(BuiltMultiLayerRouter {
            router,
            audit,
            preset: self.preset,
            primary_model: self.primary_model,
            memory_model: self.memory_model,
            fallback_models: self.fallback_models,
        })
    }

    fn describe_entry(&self, entry: &StagedProvider) -> ComplianceAuthDescriptor {
        match entry {
            StagedProvider::AnthropicJs(provider) => {
                let configured = ModelProvider::get_all(provider, ModelId::from("")).is_ok();
                self.opaque_js_descriptor(provider.provider_id_str(), configured)
            }
            StagedProvider::AnthropicJsConfig { config, .. } => {
                descriptor_from_js_auth(&config.provider_id, &config.auth_mode, &self.policy)
            }
            StagedProvider::OpenAiJs(provider) => {
                let configured = ModelProvider::get_all(provider, ModelId::from("")).is_ok();
                self.opaque_js_descriptor(provider.provider_id_str(), configured)
            }
            StagedProvider::OpenAiJsConfig { config, .. } => {
                descriptor_from_js_auth(&config.provider_id, &config.auth_mode, &self.policy)
            }
            StagedProvider::GeminiJs(provider) => {
                let configured = ModelProvider::get_all(provider, ModelId::from("")).is_ok();
                self.opaque_js_descriptor(provider.provider_id_str(), configured)
            }
            StagedProvider::GeminiJsConfig { config, .. } => {
                descriptor_from_js_auth(&config.provider_id, &config.auth_mode, &self.policy)
            }
            StagedProvider::Acp(provider) => {
                ComplianceAuthDescriptor::from_acp_config(provider.config(), &self.policy)
            }
            StagedProvider::A2a(provider) => {
                ComplianceAuthDescriptor::from_a2a_provider(provider, &self.policy)
            }
            StagedProvider::Custom { descriptor, .. } => descriptor.clone(),
        }
    }

    fn opaque_js_descriptor(
        &self,
        provider_name: &str,
        configured: bool,
    ) -> ComplianceAuthDescriptor {
        if configured {
            ComplianceAuthDescriptor::new(
                provider_name,
                ProviderLayer::JsSdk,
                ComplianceAuthKind::JsApiKey,
            )
            .with_credential_origin("explicit_js_sdk_provider_config")
            .with_secret_length(self.policy.min_credential_length.max(1))
        } else {
            ComplianceAuthDescriptor::new(
                provider_name,
                ProviderLayer::JsSdk,
                ComplianceAuthKind::Missing,
            )
        }
    }
}

fn materialize_entry(
    entry: StagedProvider,
    min_len: usize,
) -> Result<Box<dyn RoutableProvider>, ComplianceError> {
    match entry {
        StagedProvider::AnthropicJs(provider) => Ok(Box::new(provider)),
        StagedProvider::AnthropicJsConfig {
            runtime,
            ctx,
            config,
        } => {
            let name = config.provider_id.clone();
            let secrets = config.auth_mode.collect_secrets();
            let secret_refs: Vec<&str> = secrets.iter().map(String::as_str).collect();
            let provider = AnthropicJsProvider::new(runtime, ctx, config).map_err(|err| {
                ComplianceError::ProviderInitialization {
                    provider_name: name,
                    reason: sanitize_compliance_message(&err.to_string(), &secret_refs, min_len),
                }
            })?;
            Ok(Box::new(provider))
        }
        StagedProvider::OpenAiJs(provider) => Ok(Box::new(provider)),
        StagedProvider::OpenAiJsConfig {
            runtime,
            ctx,
            config,
        } => {
            let name = config.provider_id.clone();
            let secrets = config.auth_mode.collect_secrets();
            let secret_refs: Vec<&str> = secrets.iter().map(String::as_str).collect();
            let provider = OpenAiJsProvider::new(runtime, ctx, config).map_err(|err| {
                ComplianceError::ProviderInitialization {
                    provider_name: name,
                    reason: sanitize_compliance_message(&err.to_string(), &secret_refs, min_len),
                }
            })?;
            Ok(Box::new(provider))
        }
        StagedProvider::GeminiJs(provider) => Ok(Box::new(provider)),
        StagedProvider::GeminiJsConfig {
            runtime,
            ctx,
            config,
        } => {
            let name = config.provider_id.clone();
            let secrets = config.auth_mode.collect_secrets();
            let secret_refs: Vec<&str> = secrets.iter().map(String::as_str).collect();
            let provider = GeminiJsProvider::new(runtime, ctx, config).map_err(|err| {
                ComplianceError::ProviderInitialization {
                    provider_name: name,
                    reason: sanitize_compliance_message(&err.to_string(), &secret_refs, min_len),
                }
            })?;
            Ok(Box::new(provider))
        }
        StagedProvider::Acp(provider) => {
            let name = format!("acp:{}", provider.config().harness.name());
            let initialized =
                provider
                    .create(None)
                    .map_err(|err| ComplianceError::ProviderInitialization {
                        provider_name: name,
                        reason: sanitize_compliance_message(&err.to_string(), &[], min_len),
                    })?;
            Ok(Box::new(initialized))
        }
        StagedProvider::A2a(provider) => {
            let name = a2a_provider_audit_name(&provider);
            let initialized =
                provider
                    .create(None)
                    .map_err(|err| ComplianceError::ProviderInitialization {
                        provider_name: name,
                        reason: sanitize_compliance_message(&err.to_string(), &[], min_len),
                    })?;
            Ok(Box::new(initialized))
        }
        StagedProvider::Custom { provider, .. } => Ok(provider),
    }
}

/// One-line compliance-verified router presets for official JS SDK providers and ACP harnesses.
///
/// Each constructor validates credentials with [`AuthPreflightValidator`] before it registers any
/// provider. The runtime-injected constructors work on native hosts and `wasm32`. Native helper
/// constructors create a default [`JsProviderRuntime`] automatically.
pub struct JsPresets;

impl JsPresets {
    /// Builds an Anthropic JS SDK router with `claude-sonnet-4-5` as primary and
    /// `claude-haiku-4-5` as memory model.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn anthropic(
        api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_anthropic_js_config(runtime, ctx, AnthropicJsConfig::api_key(api_key))
            .with_primary_model("claude-sonnet-4-5")
            .with_memory_model("claude-haiku-4-5")
            .build()
    }

    /// Builds an `OpenAI` JS SDK router with `gpt-6.3-astra` as primary and
    /// `gpt-4.1-mini` as memory model.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn openai(
        api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_openai_js_config(runtime, ctx, OpenAiJsConfig::api_key(api_key))
            .with_primary_model("gpt-6.3-astra")
            .with_memory_model("gpt-4.1-mini")
            .build()
    }

    /// Builds a Google Gemini JS SDK router with `gemini-4-neon` as primary and
    /// `gemini-2.5-flash` as memory model.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn gemini(
        api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_gemini_js_config(runtime, ctx, GeminiJsConfig::api_key(api_key))
            .with_primary_model("gemini-4-neon")
            .with_memory_model("gemini-2.5-flash")
            .build()
    }

    /// Builds a Google Gemini Interactions Application Programming Interface (API) router with
    /// `antigravity-preview-09-2026` as primary and `gemini-4-neon` as memory model.
    ///
    /// Configures remote sandbox timeouts (`120_000` ms idle and `300_000` ms total) by default.
    /// Use [`Self::antigravity_sdk_with_limits`] to pass custom [`ExecutionLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn antigravity_sdk(
        api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let limits = ExecutionLimits::default()
            .with_total_deadline_ms(300_000)
            .with_idle_chunk_timeout_ms(120_000);
        Self::antigravity_sdk_with_limits(api_key, runtime, limits, ctx)
    }

    /// Builds a Google Gemini Interactions API router with explicit [`ExecutionLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn antigravity_sdk_with_limits(
        api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        limits: ExecutionLimits,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_gemini_js_config(
                runtime,
                ctx,
                GeminiJsConfig::api_key(api_key).with_limits(limits),
            )
            .with_primary_model("antigravity-preview-09-2026")
            .with_memory_model("gemini-4-neon")
            .build()
    }

    /// Builds a dual-provider router with `gpt-6.3-astra` as primary, `gemini-4-neon` as
    /// fallback, and `gpt-4.1-mini` as memory model.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn chatgpt_and_gemini(
        openai_api_key: impl Into<String>,
        gemini_api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        MultiLayerRouterBuilder::official_cloud_sdks()
            .with_openai_js_config(
                Arc::clone(&runtime),
                ctx.clone(),
                OpenAiJsConfig::api_key(openai_api_key),
            )
            .with_gemini_js_config(runtime, ctx, GeminiJsConfig::api_key(gemini_api_key))
            .with_primary_model("gpt-6.3-astra")
            .with_fallback_model("gemini-4-neon")
            .with_memory_model("gpt-4.1-mini")
            .build()
    }

    /// Builds a hybrid router combining Antigravity ACP with `OpenAI` and Google Gemini JS SDK
    /// fallbacks.
    ///
    /// Sets `acp:antigravity/gemini-4-neon-high` as primary and adds `gpt-6.3-astra` and
    /// `gemini-4-neon` as fallback models.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when credential validation or provider setup fails.
    pub fn hybrid_antigravity_and_sdks(
        openai_api_key: impl Into<String>,
        gemini_api_key: impl Into<String>,
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let acp_provider = AcpProvider::new(
            AcpConfig::new(AcpHarnessKind::Antigravity)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
            ctx.clone(),
        );
        MultiLayerRouterBuilder::hybrid_sdk_and_harnesses()
            .with_openai_js_config(
                Arc::clone(&runtime),
                ctx.clone(),
                OpenAiJsConfig::api_key(openai_api_key),
            )
            .with_gemini_js_config(runtime, ctx, GeminiJsConfig::api_key(gemini_api_key))
            .with_acp_provider(acp_provider)
            .with_primary_model("acp:antigravity/gemini-4-neon-high")
            .with_fallback_model("gpt-6.3-astra")
            .with_fallback_model("gemini-4-neon")
            .build()
    }

    /// Builds a pure-Rust Antigravity ACP router using harness-managed subscription mode.
    ///
    /// Sets `acp:antigravity/gemini-4-neon-high` as the primary model.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when preflight validation or ACP provider setup fails.
    pub fn antigravity_acp(ctx: Ctx) -> Result<BuiltProtocolRouter, ComplianceError> {
        let acp_provider = AcpProvider::new(
            AcpConfig::new(AcpHarnessKind::Antigravity)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
            ctx,
        );
        ProtocolRouterBuilder::acp_only()
            .with_acp_provider(acp_provider)
            .with_primary_model("acp:antigravity/gemini-4-neon-high")
            .build()
    }

    /// Builds a pure-Rust `OpenAI` Codex App-Server ACP router using harness-managed subscription mode.
    ///
    /// Sets `acp:codex-app-server/gpt-6.3-astra` as the primary model.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when preflight validation or ACP provider setup fails.
    pub fn codex_acp(ctx: Ctx) -> Result<BuiltProtocolRouter, ComplianceError> {
        let acp_provider = AcpProvider::new(
            AcpConfig::new(AcpHarnessKind::CodexAppServer)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
            ctx,
        );
        ProtocolRouterBuilder::acp_only()
            .with_acp_provider(acp_provider)
            .with_primary_model("acp:codex-app-server/gpt-6.3-astra")
            .build()
    }

    /// Builds a dual-subscription pure-Rust ACP router combining Google Antigravity and `OpenAI` Codex App-Server.
    ///
    /// Registers both `AcpHarnessKind::Antigravity` and `AcpHarnessKind::CodexAppServer` in one router.
    /// Sets `acp:antigravity/gemini-4-neon-high` as primary and `acp:codex-app-server/gpt-6.3-astra` as fallback.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when preflight validation or ACP provider setup fails.
    pub fn antigravity_and_codex_acp(ctx: Ctx) -> Result<BuiltProtocolRouter, ComplianceError> {
        let antigravity_provider = AcpProvider::new(
            AcpConfig::new(AcpHarnessKind::Antigravity)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
            ctx.clone(),
        );
        let codex_provider = AcpProvider::new(
            AcpConfig::new(AcpHarnessKind::CodexAppServer)
                .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
            ctx,
        );
        ProtocolRouterBuilder::acp_only()
            .with_acp_provider(antigravity_provider)
            .with_acp_provider(codex_provider)
            .with_primary_model("acp:antigravity/gemini-4-neon-high")
            .with_fallback_model("acp:codex-app-server/gpt-6.3-astra")
            .build()
    }

    /// Builds a native Anthropic JS SDK router with a default embedded runtime.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn anthropic_native(
        api_key: impl Into<String>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let runtime = Self::native_runtime(&ctx)?;
        Self::anthropic(api_key, runtime, ctx)
    }

    /// Builds a native `OpenAI` JS SDK router with a default embedded runtime.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn openai_native(
        api_key: impl Into<String>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let runtime = Self::native_runtime(&ctx)?;
        Self::openai(api_key, runtime, ctx)
    }

    /// Builds a native Google Gemini JS SDK router with a default embedded runtime.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn gemini_native(
        api_key: impl Into<String>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let runtime = Self::native_runtime(&ctx)?;
        Self::gemini(api_key, runtime, ctx)
    }

    /// Builds a native Antigravity SDK router with a default embedded runtime.
    ///
    /// Configures remote sandbox timeouts (`120_000` ms idle and `300_000` ms total) by default.
    /// Use [`Self::antigravity_sdk_native_with_limits`] to pass custom [`ExecutionLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn antigravity_sdk_native(
        api_key: impl Into<String>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let limits = ExecutionLimits::default()
            .with_total_deadline_ms(300_000)
            .with_idle_chunk_timeout_ms(120_000);
        Self::antigravity_sdk_native_with_limits(api_key, limits, ctx)
    }

    /// Builds a native Antigravity SDK router with explicit [`ExecutionLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn antigravity_sdk_native_with_limits(
        api_key: impl Into<String>,
        limits: ExecutionLimits,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let runtime = Self::native_runtime_with_limits(&ctx, limits.clone())?;
        Self::antigravity_sdk_with_limits(api_key, runtime, limits, ctx)
    }

    /// Builds a native `OpenAI` and Google Gemini router with a shared embedded runtime.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn chatgpt_and_gemini_native(
        openai_api_key: impl Into<String>,
        gemini_api_key: impl Into<String>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let runtime = Self::native_runtime(&ctx)?;
        Self::chatgpt_and_gemini(openai_api_key, gemini_api_key, runtime, ctx)
    }

    /// Builds a native hybrid Antigravity ACP and JS SDK router with a shared embedded runtime.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when runtime startup, credential checks, or provider setup fail.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn hybrid_antigravity_and_sdks_native(
        openai_api_key: impl Into<String>,
        gemini_api_key: impl Into<String>,
        ctx: Ctx,
    ) -> Result<BuiltMultiLayerRouter, ComplianceError> {
        let runtime = Self::native_runtime(&ctx)?;
        Self::hybrid_antigravity_and_sdks(openai_api_key, gemini_api_key, runtime, ctx)
    }

    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    fn native_runtime(ctx: &Ctx) -> Result<Arc<JsProviderRuntime>, ComplianceError> {
        Self::native_runtime_with_limits(ctx, ExecutionLimits::default())
    }

    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    fn native_runtime_with_limits(
        ctx: &Ctx,
        limits: ExecutionLimits,
    ) -> Result<Arc<JsProviderRuntime>, ComplianceError> {
        let min_len = CompliancePolicy::default().min_redaction_secret_len;
        let runtime_cfg = RuntimeConfig::default().with_default_limits(limits);
        let runtime = JsProviderRuntime::native(runtime_cfg, ctx.clone()).map_err(|err| {
            ComplianceError::ProviderInitialization {
                provider_name: String::from("js_provider_runtime"),
                reason: sanitize_compliance_message(&err.to_string(), &[], min_len),
            }
        })?;
        Ok(Arc::new(runtime))
    }
}
