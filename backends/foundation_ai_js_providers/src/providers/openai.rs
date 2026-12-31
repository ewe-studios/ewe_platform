//! Official `OpenAI` provider backed by the `openai` SDK.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use foundation_ai::errors::{GenerationResult, ModelProviderResult};
use foundation_ai::types::{
    AuthProvider, BoxModel, Messages, Model, ModelId, ModelInteraction, ModelParams, ModelProvider,
    ModelProviderDescriptor, ModelProviders, ModelSpec, ModelStreamBox, RoutableProvider,
    ToolFormatter, UsageReport,
};
use foundation_auth::AuthCredential;
use foundation_context::Ctx;

use crate::auth::{AuthMode, AuthModeKind};
use crate::config::ExecutionLimits;
use crate::error::StructuredError;
use crate::host::AdapterSource;
use crate::permissions::{PermissionProfile, ProviderConfig};
use crate::providers::{
    auth_mode_to_credential, build_provider_config, build_provider_permission_profile,
    filter_catalog_specs, make_provider_descriptor, matches_model_prefixes,
    official_sdk_adapter_source, resolve_model_spec, structured_to_provider_error,
    JsOfficialModelCore, OfficialProviderKind,
};
use crate::stream::JsExecutionStream;
use crate::JsProviderRuntime;

const OPENAI_CATALOG: &[&str] = &[
    "gpt-6.3-astra",
    "gpt-4.1",
    "gpt-4.1-mini",
    "gpt-4o",
    "gpt-4o-mini",
    "o3-mini",
];

const OPENAI_PREFIXES: &[&str] = &["gpt-", "o1", "o3", "o4", "chatgpt-"];

/// Configuration for `OpenAiJsProvider`.
///
/// Requires an explicit `AuthMode` (`ApiKey` or `BearerToken`) and binds
/// outbound access exclusively to `api.openai.com` (or an explicit custom or
/// opted-in loopback test endpoint).
pub struct OpenAiJsConfig {
    /// Registered runtime provider identifier. Default: `"openai"`.
    pub provider_id: String,
    /// Explicit authentication credential.
    pub auth_mode: AuthMode,
    /// Precomputed `foundation_auth` credential view for `AuthProvider`.
    credential: AuthCredential,
    /// Optional API base URL override.
    pub base_url: Option<String>,
    /// Explicit local loopback HTTP opt-in for controlled tests.
    pub allow_loopback_http: bool,
    /// Maximum HTTP redirect hops allowed. Default: `5`.
    pub max_redirect_hops: usize,
    /// Optional per-request execution limits override.
    pub limits: Option<ExecutionLimits>,
    /// Adapter source to execute. Defaults to the embedded `providers.bundle.mjs`.
    pub adapter_source: AdapterSource,
}

impl std::fmt::Debug for OpenAiJsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiJsConfig")
            .field("provider_id", &self.provider_id)
            .field("auth_mode", &self.auth_mode)
            .field("base_url", &self.base_url)
            .field("allow_loopback_http", &self.allow_loopback_http)
            .field("max_redirect_hops", &self.max_redirect_hops)
            .finish_non_exhaustive()
    }
}

impl Clone for OpenAiJsConfig {
    fn clone(&self) -> Self {
        let credential = auth_mode_to_credential(&self.auth_mode);
        Self {
            provider_id: self.provider_id.clone(),
            auth_mode: self.auth_mode.clone(),
            credential,
            base_url: self.base_url.clone(),
            allow_loopback_http: self.allow_loopback_http,
            max_redirect_hops: self.max_redirect_hops,
            limits: self.limits.clone(),
            adapter_source: self.adapter_source.clone(),
        }
    }
}

impl OpenAiJsConfig {
    /// Creates an `OpenAI` configuration with an explicit API key.
    #[must_use]
    pub fn api_key(key: impl Into<String>) -> Self {
        Self::new(AuthMode::api_key(key))
    }

    /// Creates an `OpenAI` configuration with an explicit bearer token.
    #[must_use]
    pub fn bearer_token(token: impl Into<String>) -> Self {
        Self::new(AuthMode::bearer_token(token))
    }

    /// Creates an `OpenAI` configuration with an explicit `AuthMode`.
    #[must_use]
    pub fn new(auth_mode: AuthMode) -> Self {
        let credential = auth_mode_to_credential(&auth_mode);
        Self {
            provider_id: OfficialProviderKind::OpenAi.wire_name().to_string(),
            auth_mode,
            credential,
            base_url: None,
            allow_loopback_http: false,
            max_redirect_hops: PermissionProfile::default().max_redirect_hops,
            limits: None,
            adapter_source: official_sdk_adapter_source(),
        }
    }

    /// Overrides the registered provider identifier.
    #[must_use]
    pub fn with_provider_id(mut self, provider_id: impl Into<String>) -> Self {
        self.provider_id = provider_id.into();
        self
    }

    /// Sets an explicit HTTPS base URL override.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Sets a local loopback HTTP test base URL and opts in for that port only.
    #[must_use]
    pub fn with_loopback_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self.allow_loopback_http = true;
        self
    }

    /// Sets maximum redirect hops allowed during outbound requests.
    #[must_use]
    pub const fn with_max_redirect_hops(mut self, max_redirect_hops: usize) -> Self {
        self.max_redirect_hops = max_redirect_hops;
        self
    }

    /// Sets per-execution resource and timeout limits.
    #[must_use]
    pub fn with_limits(mut self, limits: ExecutionLimits) -> Self {
        self.limits = Some(limits);
        self
    }

    /// Overrides the adapter source (for example with a prebuilt edge handler).
    #[must_use]
    pub fn with_adapter_source(mut self, adapter_source: AdapterSource) -> Self {
        self.adapter_source = adapter_source;
        self
    }

    /// Returns the allowed authentication mode set for `OpenAI`.
    #[must_use]
    pub fn allowed_auth_modes() -> BTreeSet<AuthModeKind> {
        [AuthModeKind::ApiKey, AuthModeKind::BearerToken]
            .into_iter()
            .collect()
    }

    /// Builds the strict per-provider `PermissionProfile`.
    ///
    /// # Errors
    ///
    /// Returns `PermissionDenial` when `base_url` violates host or scheme rules.
    pub fn permission_profile(&self) -> Result<PermissionProfile, StructuredError> {
        build_provider_permission_profile(
            OfficialProviderKind::OpenAi.default_host(),
            self.base_url.as_deref(),
            self.allow_loopback_http,
            self.max_redirect_hops,
        )
    }

    /// Validates credentials and builds a runtime `ProviderConfig`.
    ///
    /// # Errors
    ///
    /// Returns `Authentication`, `PermissionDenial`, or `InvalidRequest`.
    pub fn provider_config(&self) -> Result<ProviderConfig, StructuredError> {
        let allowed = Self::allowed_auth_modes();
        self.auth_mode.validate_for_provider(&allowed)?;
        build_provider_config(
            &self.provider_id,
            OfficialProviderKind::OpenAi.default_host(),
            allowed,
            self.base_url.as_deref(),
            self.allow_loopback_http,
            self.max_redirect_hops,
            self.adapter_source.clone(),
        )
    }
}

impl AuthProvider for OpenAiJsConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        Some(&self.credential)
    }
}

/// Official `OpenAI` provider executing `openai` inside `JsProviderRuntime`.
#[derive(Clone)]
pub struct OpenAiJsProvider {
    runtime: Arc<JsProviderRuntime>,
    ctx: Ctx,
    config: Option<OpenAiJsConfig>,
}

impl std::fmt::Debug for OpenAiJsProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiJsProvider")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl OpenAiJsProvider {
    /// Creates an unconfigured provider ready for `ModelProvider::create`.
    #[must_use]
    pub fn unconfigured(runtime: Arc<JsProviderRuntime>, ctx: Ctx) -> Self {
        Self {
            runtime,
            ctx,
            config: None,
        }
    }

    /// Creates and registers an `OpenAI` JS provider in one step.
    ///
    /// # Errors
    ///
    /// Returns `StructuredError` when authentication, permissions, or limits are invalid.
    #[tracing::instrument(skip(runtime, ctx, config), fields(provider_id = %config.provider_id))]
    pub fn new(
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: OpenAiJsConfig,
    ) -> Result<Self, StructuredError> {
        let provider_cfg = config.provider_config()?;
        runtime.register_provider(provider_cfg)?;
        tracing::info!(provider_id = %config.provider_id, "initialized OpenAI official JS SDK provider");
        Ok(Self {
            runtime,
            ctx,
            config: Some(config),
        })
    }

    /// Returns the registered provider identifier.
    #[must_use]
    pub fn provider_id_str(&self) -> &str {
        self.config
            .as_ref()
            .map_or(OfficialProviderKind::OpenAi.wire_name(), |c| {
                c.provider_id.as_str()
            })
    }

    fn require_config(&self) -> ModelProviderResult<&OpenAiJsConfig> {
        self.config.as_ref().ok_or_else(|| {
            structured_to_provider_error(StructuredError::authentication(
                "OpenAiJsProvider requires explicit OpenAiJsConfig via new() or create()",
            ))
        })
    }

    fn descriptor_value() -> ModelProviderDescriptor {
        make_provider_descriptor(
            "openai",
            "OpenAI (Official JS SDK)",
            OfficialProviderKind::OpenAi,
            128_000,
            16_384,
        )
    }
}

impl ModelProvider for OpenAiJsProvider {
    type Config = OpenAiJsConfig;
    type Model = OpenAiJsModel;

    fn create(self, config: Option<Self::Config>) -> ModelProviderResult<Self> {
        let cfg = config.ok_or_else(|| {
            structured_to_provider_error(StructuredError::authentication(
                "explicit OpenAiJsConfig with AuthMode is required",
            ))
        })?;
        Self::new(self.runtime, self.ctx, cfg).map_err(structured_to_provider_error)
    }

    fn describe(&self) -> ModelProviderResult<ModelProviderDescriptor> {
        Ok(Self::descriptor_value())
    }

    fn get_model(&self, model_id: ModelId) -> ModelProviderResult<Self::Model> {
        let spec = ModelProvider::get_one(self, model_id)?;
        self.get_model_by_spec(spec)
    }

    fn get_model_by_spec(&self, model_spec: ModelSpec) -> ModelProviderResult<Self::Model> {
        let cfg = self.require_config()?;
        let core = JsOfficialModelCore {
            kind: OfficialProviderKind::OpenAi,
            provider_id: cfg.provider_id.clone(),
            runtime: Arc::clone(&self.runtime),
            auth_mode: cfg.auth_mode.clone(),
            base_url: cfg.base_url.clone(),
            api_version: None,
            limits: cfg.limits.clone(),
            adapter_source: cfg.adapter_source.clone(),
            spec: model_spec,
            descriptor: Self::descriptor_value(),
            ctx: self.ctx.clone(),
            last_usage: Arc::new(Mutex::new(JsOfficialModelCore::zero_usage())),
        };
        Ok(OpenAiJsModel { core })
    }

    fn get_one(&self, model_id: ModelId) -> ModelProviderResult<ModelSpec> {
        let _ = self.require_config()?;
        resolve_model_spec(
            "OpenAiJsProvider",
            model_id,
            OPENAI_PREFIXES,
            OPENAI_CATALOG,
        )
    }

    fn get_all(&self, model_id: ModelId) -> ModelProviderResult<Vec<ModelSpec>> {
        let _ = self.require_config()?;
        Ok(filter_catalog_specs(&model_id, OPENAI_CATALOG))
    }
}

impl RoutableProvider for OpenAiJsProvider {
    fn name(&self) -> &str {
        self.provider_id_str()
    }

    fn provider_id(&self) -> ModelProviders {
        ModelProviders::OPENAI
    }

    fn describe(&self) -> Option<ModelProviderDescriptor> {
        Some(Self::descriptor_value())
    }

    fn serves(&self, model_id: &ModelId) -> bool {
        self.config.is_some() && matches_model_prefixes(model_id, OPENAI_PREFIXES, OPENAI_CATALOG)
    }

    fn get_one(&self, model_id: &ModelId) -> Option<ModelSpec> {
        ModelProvider::get_one(self, model_id.clone()).ok()
    }

    fn get_all(&self, model_id: &ModelId) -> Vec<ModelSpec> {
        ModelProvider::get_all(self, model_id.clone()).unwrap_or_default()
    }

    fn get_model(&self, model_id: &ModelId) -> Option<BoxModel> {
        ModelProvider::get_model(self, model_id.clone())
            .ok()
            .map(|m| Box::new(m) as BoxModel)
    }
}

/// `OpenAI` model handle executing through the official `openai` SDK.
#[derive(Debug, Clone)]
pub struct OpenAiJsModel {
    core: JsOfficialModelCore,
}

impl OpenAiJsModel {
    /// Launches an isolated execution and returns the raw `JsExecutionStream`.
    ///
    /// # Errors
    ///
    /// Returns `StructuredError` on pre-start validation or runtime launch failure.
    pub fn stream_events(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
    ) -> Result<JsExecutionStream, StructuredError> {
        self.core.start_execution_stream(interaction, params)
    }
}

#[async_trait::async_trait]
impl Model for OpenAiJsModel {
    fn spec(&self) -> ModelSpec {
        self.core.spec.clone()
    }

    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        JsOfficialModelCore::tool_formatter()
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        Some(self.core.descriptor.clone())
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        Ok(self.core.costing())
    }

    fn generate(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        self.core.generate_sync(&interaction, specs.as_ref())
    }

    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        self.core.generate_async(&interaction, specs.as_ref()).await
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        self.core.stream_model(&interaction, specs.as_ref())
    }
}
