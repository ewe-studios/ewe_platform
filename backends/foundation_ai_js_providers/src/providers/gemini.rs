//! Official Google Gemini provider backed by `@google/genai/web`.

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

use crate::auth::{AuthMode, AuthModeKind, CloudCredentials};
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

const GEMINI_CATALOG: &[&str] = &[
    "gemini-4-neon",
    "antigravity-preview-09-2026",
    "gemini-2.5-pro",
    "gemini-2.5-flash",
    "gemini-2.0-flash",
];

const GEMINI_PREFIXES: &[&str] = &["gemini-", "antigravity-"];

/// Configuration for `GeminiJsProvider`.
///
/// Requires an explicit `AuthMode` (`ApiKey`, `BearerToken`, or
/// `CloudCredentials`) and binds outbound access exclusively to
/// `generativelanguage.googleapis.com` (or an explicit custom or opted-in
/// loopback test endpoint).
pub struct GeminiJsConfig {
    /// Registered runtime provider identifier. Default: `"gemini"`.
    pub provider_id: String,
    /// Explicit authentication credential.
    pub auth_mode: AuthMode,
    /// Precomputed `foundation_auth` credential view for `AuthProvider`.
    credential: AuthCredential,
    /// Optional API base URL override.
    pub base_url: Option<String>,
    /// Optional interaction environment identifier for Antigravity agent requests.
    pub interaction_environment: Option<String>,
    /// Explicit local loopback HTTP opt-in for controlled tests.
    pub allow_loopback_http: bool,
    /// Maximum HTTP redirect hops allowed. Default: `5`.
    pub max_redirect_hops: usize,
    /// Optional per-request execution limits override.
    pub limits: Option<ExecutionLimits>,
    /// Adapter source to execute. Defaults to the embedded `providers.bundle.mjs`.
    pub adapter_source: AdapterSource,
}

impl std::fmt::Debug for GeminiJsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiJsConfig")
            .field("provider_id", &self.provider_id)
            .field("auth_mode", &self.auth_mode)
            .field("base_url", &self.base_url)
            .field("interaction_environment", &self.interaction_environment)
            .field("allow_loopback_http", &self.allow_loopback_http)
            .field("max_redirect_hops", &self.max_redirect_hops)
            .finish_non_exhaustive()
    }
}

impl Clone for GeminiJsConfig {
    fn clone(&self) -> Self {
        let credential = auth_mode_to_credential(&self.auth_mode);
        Self {
            provider_id: self.provider_id.clone(),
            auth_mode: self.auth_mode.clone(),
            credential,
            base_url: self.base_url.clone(),
            interaction_environment: self.interaction_environment.clone(),
            allow_loopback_http: self.allow_loopback_http,
            max_redirect_hops: self.max_redirect_hops,
            limits: self.limits.clone(),
            adapter_source: self.adapter_source.clone(),
        }
    }
}

impl GeminiJsConfig {
    /// Creates a Gemini configuration with an explicit API key.
    #[must_use]
    pub fn api_key(key: impl Into<String>) -> Self {
        Self::new(AuthMode::api_key(key))
    }

    /// Creates a Gemini configuration with an explicit bearer token.
    #[must_use]
    pub fn bearer_token(token: impl Into<String>) -> Self {
        Self::new(AuthMode::bearer_token(token))
    }

    /// Creates a Gemini configuration with explicit cloud credentials.
    #[must_use]
    pub fn cloud_credentials(credentials: CloudCredentials) -> Self {
        Self::new(AuthMode::cloud_credentials(credentials))
    }

    /// Creates a Gemini configuration with an explicit `AuthMode`.
    #[must_use]
    pub fn new(auth_mode: AuthMode) -> Self {
        let credential = auth_mode_to_credential(&auth_mode);
        Self {
            provider_id: OfficialProviderKind::Gemini.wire_name().to_string(),
            auth_mode,
            credential,
            base_url: None,
            interaction_environment: None,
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

    /// Sets the interaction environment for Antigravity agent requests.
    #[must_use]
    pub fn with_interaction_environment(mut self, env: impl Into<String>) -> Self {
        self.interaction_environment = Some(env.into());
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

    /// Returns the allowed authentication mode set for Google Gemini.
    #[must_use]
    pub fn allowed_auth_modes() -> BTreeSet<AuthModeKind> {
        [
            AuthModeKind::ApiKey,
            AuthModeKind::BearerToken,
            AuthModeKind::CloudCredentials,
        ]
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
            OfficialProviderKind::Gemini.default_host(),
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
            OfficialProviderKind::Gemini.default_host(),
            allowed,
            self.base_url.as_deref(),
            self.allow_loopback_http,
            self.max_redirect_hops,
            self.adapter_source.clone(),
        )
    }
}

impl AuthProvider for GeminiJsConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        Some(&self.credential)
    }
}

/// Official Google Gemini provider executing `@google/genai/web` inside `JsProviderRuntime`.
#[derive(Clone)]
pub struct GeminiJsProvider {
    runtime: Arc<JsProviderRuntime>,
    ctx: Ctx,
    config: Option<GeminiJsConfig>,
}

impl std::fmt::Debug for GeminiJsProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiJsProvider")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl GeminiJsProvider {
    /// Creates an unconfigured provider ready for `ModelProvider::create`.
    #[must_use]
    pub fn unconfigured(runtime: Arc<JsProviderRuntime>, ctx: Ctx) -> Self {
        Self {
            runtime,
            ctx,
            config: None,
        }
    }

    /// Creates and registers a Gemini JS provider in one step.
    ///
    /// # Errors
    ///
    /// Returns `StructuredError` when authentication, permissions, or limits are invalid.
    #[tracing::instrument(skip(runtime, ctx, config), fields(provider_id = %config.provider_id))]
    pub fn new(
        runtime: Arc<JsProviderRuntime>,
        ctx: Ctx,
        config: GeminiJsConfig,
    ) -> Result<Self, StructuredError> {
        let provider_cfg = config.provider_config()?;
        runtime.register_provider(provider_cfg)?;
        tracing::info!(provider_id = %config.provider_id, "initialized Google Gemini official JS SDK provider");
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
            .map_or(OfficialProviderKind::Gemini.wire_name(), |c| {
                c.provider_id.as_str()
            })
    }

    fn require_config(&self) -> ModelProviderResult<&GeminiJsConfig> {
        self.config.as_ref().ok_or_else(|| {
            structured_to_provider_error(StructuredError::authentication(
                "GeminiJsProvider requires explicit GeminiJsConfig via new() or create()",
            ))
        })
    }

    fn descriptor_value() -> ModelProviderDescriptor {
        make_provider_descriptor(
            "gemini",
            "Google Gemini (Official JS SDK)",
            OfficialProviderKind::Gemini,
            1_000_000,
            8_192,
        )
    }
}

impl ModelProvider for GeminiJsProvider {
    type Config = GeminiJsConfig;
    type Model = GeminiJsModel;

    fn create(self, config: Option<Self::Config>) -> ModelProviderResult<Self> {
        let cfg = config.ok_or_else(|| {
            structured_to_provider_error(StructuredError::authentication(
                "explicit GeminiJsConfig with AuthMode is required",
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
            kind: OfficialProviderKind::Gemini,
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
        Ok(GeminiJsModel {
            core,
            interaction_environment: cfg.interaction_environment.clone(),
        })
    }

    fn get_one(&self, model_id: ModelId) -> ModelProviderResult<ModelSpec> {
        let _ = self.require_config()?;
        resolve_model_spec(
            "GeminiJsProvider",
            model_id,
            GEMINI_PREFIXES,
            GEMINI_CATALOG,
        )
    }

    fn get_all(&self, model_id: ModelId) -> ModelProviderResult<Vec<ModelSpec>> {
        let _ = self.require_config()?;
        Ok(filter_catalog_specs(&model_id, GEMINI_CATALOG))
    }
}

impl RoutableProvider for GeminiJsProvider {
    fn name(&self) -> &str {
        self.provider_id_str()
    }

    fn provider_id(&self) -> ModelProviders {
        ModelProviders::GOOGLE
    }

    fn describe(&self) -> Option<ModelProviderDescriptor> {
        Some(Self::descriptor_value())
    }

    fn serves(&self, model_id: &ModelId) -> bool {
        self.config.is_some() && matches_model_prefixes(model_id, GEMINI_PREFIXES, GEMINI_CATALOG)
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

/// Google Gemini model handle executing through `@google/genai/web`.
#[derive(Debug, Clone)]
pub struct GeminiJsModel {
    core: JsOfficialModelCore,
    interaction_environment: Option<String>,
}

impl GeminiJsModel {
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
        self.core.start_execution_stream_with_env(
            interaction,
            params,
            self.interaction_environment.as_deref(),
        )
    }
}

#[async_trait::async_trait]
impl Model for GeminiJsModel {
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
        self.core.generate_sync_with_env(
            &interaction,
            specs.as_ref(),
            self.interaction_environment.as_deref(),
        )
    }

    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        self.core
            .generate_async_with_env(
                &interaction,
                specs.as_ref(),
                self.interaction_environment.as_deref(),
            )
            .await
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        self.core.stream_model_with_env(
            &interaction,
            specs.as_ref(),
            self.interaction_environment.as_deref(),
        )
    }
}
