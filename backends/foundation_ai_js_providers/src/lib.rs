//! Isolated JavaScript (JS) provider runtime for native hosts and edge workers.
//!
//! `JsProviderRuntime` validates caller requests, explicit authentication
//! modes, and bounded execution limits before launching any adapter. Each
//! execution captures an immutable permission snapshot, streams zero-based
//! events over a bounded Valtron queue with a reserved terminal slot, redacts
//! secrets everywhere, and releases all runtime resources on termination.

macro_rules! recover_lock {
    ($expr:expr) => {{
        #[allow(clippy::redundant_closure_for_method_calls)]
        {
            $expr.unwrap_or_else(|err| err.into_inner())
        }
    }};
}

pub mod auth;
pub mod config;
pub mod edge_worker;
pub mod error;
pub mod host;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
pub mod native_deno;
pub mod permissions;
pub mod providers;
pub mod redaction;
pub mod routing;
pub mod state;
pub mod stream;

use std::sync::Arc;

use foundation_context::Ctx;

pub use auth::{AuthMode, AuthModeKind, CloudCredentials};
pub use config::{
    DiagnosticOverflowPolicy, ExecutionLimits, ExecutionRequest, RedactionConfig, RuntimeConfig,
};
pub use edge_worker::{EdgeAdapterExecutor, EdgeExecutionBridge, EdgeWorkerBackend};
pub use error::{
    parse_retry_after_header_ms, parse_retry_after_ms_i64, parse_retry_after_ms_str, ErrorCategory,
    StructuredError,
};
#[cfg(not(target_arch = "wasm32"))]
pub use host::SystemDnsResolver;
pub use host::{
    generate_execution_token, AdapterSource, DnsResolver, ExecutionPlan, GuardedHttpClient,
    HttpRequest, HttpResponse, NetworkTransport, RuntimeBackend, StaticDnsResolver,
};
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
pub use native_deno::{NativeDenoBackend, NativeHttpTransport};
pub use permissions::{
    is_disallowed_ip, AllowedHost, PermissionProfile, PermissionSnapshot, ProviderConfig,
    ProviderRegistry, ValidatedTarget,
};
pub use providers::{
    official_sdk_adapter_source, register_js_provider, AnthropicJsConfig, AnthropicJsModel,
    AnthropicJsProvider, GeminiJsConfig, GeminiJsModel, GeminiJsProvider, JsProviderRouterExt,
    OfficialProviderKind, OpenAiJsConfig, OpenAiJsModel, OpenAiJsProvider,
    OFFICIAL_SDK_BUNDLE_NAME, OFFICIAL_SDK_BUNDLE_SOURCE,
};
pub use redaction::SecretRedactor;
pub use routing::{
    descriptor_from_js_auth, BuiltMultiLayerRouter, JsPresets, JsRouterPreset,
    MultiLayerRouterBuilder,
};
pub use state::{
    AbortFuture, AbortToken, DiagnosticLog, EmitOutcome, ExecutionChannel, ExecutionState,
    NetworkHandleGuard, ResourceSnapshot, RuntimeResourceCounters, StreamEvent, StreamEventPayload,
    TimerGuard, TryPopOutcome,
};
pub use stream::{JsExecutionStream, JsModelStream};

/// High-level facade for registering providers and launching isolated JS executions.
pub struct JsProviderRuntime {
    config: RuntimeConfig,
    registry: ProviderRegistry,
    backend: Arc<dyn RuntimeBackend>,
    ctx: Ctx,
}

impl std::fmt::Debug for JsProviderRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsProviderRuntime")
            .field("config", &self.config)
            .field("registry", &self.registry)
            .finish_non_exhaustive()
    }
}

impl JsProviderRuntime {
    /// Creates a runtime facade backed by the given `RuntimeBackend` and injected `Ctx`.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` when `config` fails limit validation.
    pub fn new(
        config: RuntimeConfig,
        backend: Arc<dyn RuntimeBackend>,
        ctx: Ctx,
    ) -> Result<Self, StructuredError> {
        config.validate()?;
        Ok(Self {
            config,
            registry: ProviderRegistry::new(),
            backend,
            ctx,
        })
    }

    /// Creates a runtime facade using the embedded native `deno_core` backend.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` when `config` fails limit validation.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    pub fn native(config: RuntimeConfig, ctx: Ctx) -> Result<Self, StructuredError> {
        config.validate()?;
        let backend = Arc::new(NativeDenoBackend::new(config.clone()));
        Self::new(config, backend, ctx)
    }

    /// Registers a provider configuration in the runtime registry.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` when the provider configuration is invalid.
    pub fn register_provider(&self, config: ProviderConfig) -> Result<(), StructuredError> {
        self.registry.register(config)
    }

    /// Updates an existing provider configuration without modifying active executions.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` or `UnknownProvider` when registration fails.
    pub fn update_provider(&self, config: ProviderConfig) -> Result<(), StructuredError> {
        self.registry.update(config)
    }

    /// Removes a provider configuration by identifier.
    #[must_use]
    pub fn unregister_provider(&self, provider_id: &str) -> bool {
        self.registry.unregister(provider_id)
    }

    /// Returns a reference to the provider registry.
    #[must_use]
    pub fn registry(&self) -> &ProviderRegistry {
        &self.registry
    }

    /// Validates the request, provider, limits, and explicit auth mode before starting execution.
    ///
    /// Creates zero active executions when any pre-start check fails.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest`, `UnknownProvider`, `Authentication`,
    /// `ResourceLimit`, or `AdapterRuntime`.
    #[tracing::instrument(skip(self, request), fields(provider_id = %request.provider_id))]
    pub fn start_execution(
        &self,
        request: ExecutionRequest,
    ) -> Result<JsExecutionStream, StructuredError> {
        if request.provider_id.trim().is_empty() {
            return Err(StructuredError::invalid_request(
                "provider_id must not be empty",
            ));
        }

        let limits = request
            .limits
            .unwrap_or_else(|| self.config.default_limits.clone());
        limits.validate()?;

        if request.payload.is_empty() {
            return Err(StructuredError::invalid_request(
                "execution request payload must not be empty",
            ));
        }
        if request.payload.len() > limits.max_payload_bytes {
            return Err(StructuredError::invalid_request(format!(
                "execution payload size {} exceeds configured {} byte limit",
                request.payload.len(),
                limits.max_payload_bytes
            )));
        }

        let (allowed_auth_modes, permissions, default_adapter) =
            self.registry.snapshot(&request.provider_id)?;

        // Explicit caller auth mode is mandatory; never read CLI stores, keychains, or ambient env.
        let auth_mode = request.auth_mode.ok_or_else(|| {
            StructuredError::authentication(
                "explicit authentication mode is required; local credential stores are never read",
            )
        })?;
        auth_mode.validate_for_provider(&allowed_auth_modes)?;

        let adapter_source = request.adapter_source.or(default_adapter).ok_or_else(|| {
            StructuredError::invalid_request(format!(
                "provider '{}' has no configured adapter source",
                request.provider_id
            ))
        })?;

        let mut redaction_config = self.config.redaction.clone();
        redaction_config.min_secret_len = limits.min_redaction_secret_len;
        let redactor = Arc::new(SecretRedactor::new(
            redaction_config.clone(),
            Some(&auth_mode),
            &permissions.profile().env_vars,
        ));

        let execution_token = generate_execution_token(&self.ctx)?;
        let plan = ExecutionPlan {
            provider_id: request.provider_id,
            auth_mode,
            payload: request.payload,
            limits,
            permissions,
            adapter_source,
            redaction_config,
            redactor,
            execution_token,
            ctx: self.ctx.clone(),
        };

        tracing::info!(provider_id = %plan.provider_id, "starting isolated JS provider execution");
        self.backend.start(plan)
    }

    /// Returns the backend's current runtime-wide resource snapshot.
    #[must_use]
    pub fn resource_snapshot(&self) -> ResourceSnapshot {
        self.backend.resource_snapshot()
    }
}
