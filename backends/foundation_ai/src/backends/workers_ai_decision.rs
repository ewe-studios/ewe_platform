//! Cloudflare Workers Artificial Intelligence (AI) Clef decision providers.
//!
//! Provides two `DecisionProvider` implementations for Cloudflare Clef models:
//! - [`WorkersAiClefProvider`]: Calls `POST {base_url}/accounts/{account_id}/ai/run/{model}` over HTTP.
//! - [`BindingClefProvider`]: Calls a Cloudflare Worker `AI` binding through [`DecisionAiBinding`]
//!   using typed [`ClefBindingInput`] structs (never untyped JSON maps).

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;
#[cfg(not(target_family = "wasm"))]
use std::time::Duration;

use foundation_auth::{AuthCredential, ConfidentialText};
use foundation_context::Ctx;
use foundation_netio::shared::client::body_reader::collect_bytes_bounded;
use foundation_netio::shared::client::request::PreparedRequest;
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders, SimpleMethod};
use foundation_netio::DynNetClient;
#[cfg(not(target_family = "wasm"))]
use foundation_netio::HttpClientBuilder;
use foundation_netio::PreparedRequestBuilder;
use serde::{Deserialize, Serialize};

use crate::backends::backend_utils::{empty_usage_report, model_id_to_string};
use crate::types::base_types::{
    AuthProvider, CostStatus, MessageType, ModelAPI, ModelId, ModelProviderDescriptor,
    ModelProviders, ModelSpec, ModelUsageCosting, UsageCosting, UsageReport,
};
use crate::types::decision_types::{
    DecisionAnswer, DecisionBox, DecisionError, DecisionModel, DecisionProvider,
    DecisionProviderLimits, DecisionQuestion, DecisionRequest, DecisionResponse, DecisionResult,
    DecisionState,
};

/// Default Cloudflare Workers AI base URL (includes `/client/v4`).
pub const WORKERS_AI_CLEF_DEFAULT_BASE_URL: &str = "https://api.cloudflare.com/client/v4";

/// Provider identifier for Cloudflare Workers AI Clef over HTTP.
pub const WORKERS_AI_CLEF_PROVIDER_ID: &str = "workers-ai-clef";

/// Provider identifier for Cloudflare Workers AI Clef over a Worker binding.
pub const BINDING_CLEF_PROVIDER_ID: &str = "workers-ai-clef-binding";

/// Default Cloudflare Clef decision model identifiers.
pub const CLEF_DEFAULT_MODELS: &[&str] = &[
    "@cf/cloudflare/clef",
    "@cf/cloudflare/clef-flash",
    "@cf/cloudflare/clef-2",
];

// ============================================================================
// HTTP Provider Configuration
// ============================================================================

/// Configuration for [`WorkersAiClefProvider`].
pub struct WorkersAiClefConfig {
    /// Cloudflare account identifier.
    pub account_id: String,
    /// Optional Cloudflare API token.
    pub api_token: Option<String>,
    /// Base URL for Cloudflare API (defaults to `https://api.cloudflare.com/client/v4`).
    pub base_url: String,
    /// Configurable timeouts, byte limits, and probability sum tolerance.
    pub limits: DecisionProviderLimits,
    /// Supported Cloudflare Clef model identifiers served by this provider.
    pub models: Vec<String>,
    /// Cached `AuthCredential` backing [`AuthProvider::auth`].
    auth_credential: Option<AuthCredential>,
}

impl Clone for WorkersAiClefConfig {
    fn clone(&self) -> Self {
        Self {
            account_id: self.account_id.clone(),
            api_token: self.api_token.clone(),
            base_url: self.base_url.clone(),
            limits: self.limits.clone(),
            models: self.models.clone(),
            auth_credential: self.auth_credential.as_ref().map(clone_auth_credential),
        }
    }
}

fn clone_auth_credential(cred: &AuthCredential) -> AuthCredential {
    match cred {
        AuthCredential::OAuth(oauth) => AuthCredential::OAuth(oauth.clone()),
        AuthCredential::SecretOnly(secret) => AuthCredential::SecretOnly(secret.clone()),
        AuthCredential::EmailAuth { email } => AuthCredential::EmailAuth {
            email: email.clone(),
        },
        AuthCredential::UsernameAndPassword { username, password } => {
            AuthCredential::UsernameAndPassword {
                username: username.clone(),
                password: password.clone(),
            }
        }
        AuthCredential::ClientSecret {
            client_id,
            client_secret,
        } => AuthCredential::ClientSecret {
            client_id: client_id.clone(),
            client_secret: client_secret.clone(),
        },
    }
}

impl fmt::Debug for WorkersAiClefConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkersAiClefConfig")
            .field("account_id", &self.account_id)
            .field("api_token", &self.api_token.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("limits", &self.limits)
            .field("models", &self.models)
            .finish_non_exhaustive()
    }
}

impl Default for WorkersAiClefConfig {
    fn default() -> Self {
        Self {
            account_id: String::new(),
            api_token: None,
            base_url: String::from(WORKERS_AI_CLEF_DEFAULT_BASE_URL),
            limits: DecisionProviderLimits::default(),
            models: CLEF_DEFAULT_MODELS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            auth_credential: None,
        }
    }
}

impl WorkersAiClefConfig {
    /// Create a default Cloudflare Workers AI Clef configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the Cloudflare account identifier.
    #[must_use]
    pub fn with_account_id(mut self, account_id: impl Into<String>) -> Self {
        self.account_id = account_id.into();
        self
    }

    /// Set the Cloudflare Bearer API token.
    #[must_use]
    pub fn with_api_token(mut self, api_token: impl Into<String>) -> Self {
        let token = api_token.into();
        self.auth_credential = Some(AuthCredential::SecretOnly(ConfidentialText::new(
            token.clone(),
        )));
        self.api_token = Some(token);
        self
    }

    /// Set an [`AuthCredential`] directly.
    #[must_use]
    pub fn with_auth(mut self, auth: AuthCredential) -> Self {
        self.auth_credential = Some(auth);
        self
    }

    /// Set the Cloudflare API base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Set custom [`DecisionProviderLimits`].
    #[must_use]
    pub fn with_limits(mut self, limits: DecisionProviderLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Override the list of served Cloudflare Clef model identifiers.
    #[must_use]
    pub fn with_models(mut self, models: Vec<String>) -> Self {
        self.models = models;
        self
    }

    /// Validate base URL, limits, and model list.
    pub fn validate(&self) -> DecisionResult<()> {
        validate_base_url(&self.base_url)?;
        self.limits.validate()?;
        if self.models.is_empty() || self.models.iter().any(|m| m.trim().is_empty()) {
            return Err(DecisionError::Validation(
                "WorkersAiClefConfig models must contain at least one non-blank model identifier"
                    .to_string(),
            ));
        }
        Ok(())
    }

    fn resolve_token(&self) -> DecisionResult<Option<ConfidentialText>> {
        if let Some(cred) = self.auth() {
            return extract_token_from_credential(cred).map(Some);
        }
        if let Some(token) = &self.api_token {
            if token.trim().is_empty() {
                return Ok(None);
            }
            return Ok(Some(ConfidentialText::new(token.clone())));
        }
        Ok(None)
    }
}

impl AuthProvider for WorkersAiClefConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        self.auth_credential.as_ref()
    }
}

fn extract_token_from_credential(cred: &AuthCredential) -> DecisionResult<ConfidentialText> {
    match cred {
        AuthCredential::SecretOnly(secret) => Ok(secret.clone()),
        AuthCredential::ClientSecret { client_secret, .. } => Ok(client_secret.clone()),
        AuthCredential::OAuth(oauth) => Ok(oauth.access_token.clone()),
        AuthCredential::EmailAuth { .. } | AuthCredential::UsernameAndPassword { .. } => {
            Err(DecisionError::Validation(
                "Cloudflare Workers AI Clef requires SecretOnly, ClientSecret, or OAuth credentials"
                    .to_string(),
            ))
        }
    }
}

fn validate_base_url(base_url: &str) -> DecisionResult<()> {
    let trimmed = base_url.trim();
    if trimmed.is_empty() {
        return Err(DecisionError::Validation(
            "Cloudflare Clef base_url must not be empty".to_string(),
        ));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(DecisionError::Validation(
            "Cloudflare Clef base_url must not contain whitespace".to_string(),
        ));
    }
    let remainder = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| {
            DecisionError::Validation(
                "Cloudflare Clef base_url must use http:// or https://".to_string(),
            )
        })?;
    let host_part = remainder.split('/').next().unwrap_or("");
    if host_part.is_empty() || host_part.starts_with(':') {
        return Err(DecisionError::Validation(
            "Cloudflare Clef base_url must include a valid host".to_string(),
        ));
    }
    let probe_url = format!(
        "{}/accounts/probe/ai/run/@cf/cloudflare/clef-flash",
        trimmed.trim_end_matches('/')
    );
    PreparedRequestBuilder::new(SimpleMethod::POST, &probe_url).map_err(|err| {
        DecisionError::Validation(format!("Cloudflare Clef base_url is malformed: {err}"))
    })?;
    Ok(())
}

// ============================================================================
// HTTP Provider
// ============================================================================

/// Cloudflare Workers AI Clef HTTP provider implementing [`DecisionProvider`].
pub struct WorkersAiClefProvider {
    ctx: Ctx,
    config: WorkersAiClefConfig,
    api_token: Option<ConfidentialText>,
    client: Option<DynNetClient>,
}

impl fmt::Debug for WorkersAiClefProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkersAiClefProvider")
            .field("config", &self.config)
            .field("has_token", &self.api_token.is_some())
            .field("has_client", &self.client.is_some())
            .finish_non_exhaustive()
    }
}

impl WorkersAiClefProvider {
    /// Create a provider with default configuration and injected runtime context.
    #[must_use]
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            config: WorkersAiClefConfig::default(),
            api_token: None,
            client: None,
        }
    }

    /// Create a provider with explicit configuration and injected runtime context.
    #[must_use]
    pub fn with_config(config: WorkersAiClefConfig, ctx: Ctx) -> Self {
        Self {
            ctx,
            config,
            api_token: None,
            client: None,
        }
    }

    /// Create a provider with an injected network client and default configuration.
    #[must_use]
    pub fn with_http_client(client: DynNetClient, ctx: Ctx) -> Self {
        Self {
            ctx,
            config: WorkersAiClefConfig::default(),
            api_token: None,
            client: Some(client),
        }
    }

    /// Create a provider with both an injected network client and explicit configuration.
    #[must_use]
    pub fn with_http_client_and_config(
        client: DynNetClient,
        config: WorkersAiClefConfig,
        ctx: Ctx,
    ) -> Self {
        Self {
            ctx,
            config,
            api_token: None,
            client: Some(client),
        }
    }

    /// Return the configured provider descriptor.
    #[must_use]
    pub fn provider_descriptor() -> ModelProviderDescriptor {
        ModelProviderDescriptor {
            id: WORKERS_AI_CLEF_PROVIDER_ID,
            name: "Cloudflare Workers AI Clef",
            reasoning: false,
            api: ModelAPI::Custom(WORKERS_AI_CLEF_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(WORKERS_AI_CLEF_PROVIDER_ID.to_string()),
            base_url: Some(WORKERS_AI_CLEF_DEFAULT_BASE_URL),
            inputs: MessageType::TextAndImages,
            cost: ModelUsageCosting::default(),
            context_window: 0,
            max_tokens: 0,
        }
    }

    fn resolve_model_name(&self, model_id: &ModelId) -> DecisionResult<String> {
        let requested = model_id_to_string(model_id);
        if self.config.models.iter().any(|m| m == &requested) {
            Ok(requested)
        } else {
            Err(DecisionError::ModelNotFound(requested))
        }
    }
}

impl DecisionProvider for WorkersAiClefProvider {
    type Config = WorkersAiClefConfig;
    type Model = WorkersAiClefModel;

    #[tracing::instrument(skip(self, config), fields(provider = WORKERS_AI_CLEF_PROVIDER_ID))]
    fn create(mut self, config: Option<Self::Config>) -> DecisionResult<Self> {
        if let Some(cfg) = config {
            self.config = cfg;
        }
        self.config.validate()?;
        self.api_token = self.config.resolve_token()?;

        #[cfg(not(target_family = "wasm"))]
        if self.client.is_none() {
            let timeout = Duration::from_millis(self.config.limits.request_timeout_ms);
            self.client = Some(
                HttpClientBuilder::new()
                    .connect_timeout(timeout)
                    .read_timeout(timeout)
                    .ttfb_timeout(timeout)
                    .max_redirects(0)
                    .preserve_auth_on_redirect(false)
                    .build(),
            );
        }

        #[cfg(target_family = "wasm")]
        if self.client.is_none() {
            return Err(DecisionError::Validation(
                "HTTP client must be provided on wasm targets".to_string(),
            ));
        }

        tracing::info!(
            provider = WORKERS_AI_CLEF_PROVIDER_ID,
            base_url = %self.config.base_url,
            model_count = self.config.models.len(),
            "initialized Cloudflare Workers AI Clef HTTP decision provider"
        );
        Ok(self)
    }

    #[tracing::instrument(skip(self), fields(provider = WORKERS_AI_CLEF_PROVIDER_ID))]
    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(Self::provider_descriptor())
    }

    #[tracing::instrument(skip(self), fields(provider = WORKERS_AI_CLEF_PROVIDER_ID, model = %model_id.name()))]
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(WorkersAiClefModel {
            ctx: self.ctx.clone(),
            config: self.config.clone(),
            model_id,
            model_name,
            api_token: self.api_token.clone(),
            client: self.client.clone(),
        })
    }

    #[tracing::instrument(skip(self), fields(provider = WORKERS_AI_CLEF_PROVIDER_ID, model = %model_spec.name))]
    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    #[tracing::instrument(skip(self), fields(provider = WORKERS_AI_CLEF_PROVIDER_ID, model = %model_id.name()))]
    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(ModelSpec {
            name: model_name,
            id: model_id,
            devices: None,
            model_location: None,
            lora_location: None,
        })
    }

    #[tracing::instrument(skip(self), fields(provider = WORKERS_AI_CLEF_PROVIDER_ID))]
    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        Ok(self
            .config
            .models
            .iter()
            .map(|name| ModelSpec {
                name: name.clone(),
                id: ModelId::Name(name.clone(), None),
                devices: None,
                model_location: None,
                lora_location: None,
            })
            .collect())
    }
}

// ============================================================================
// HTTP Decision Model
// ============================================================================

/// Cloudflare Workers AI Clef HTTP decision model implementing [`DecisionModel`].
pub struct WorkersAiClefModel {
    ctx: Ctx,
    config: WorkersAiClefConfig,
    model_id: ModelId,
    model_name: String,
    api_token: Option<ConfidentialText>,
    client: Option<DynNetClient>,
}

impl fmt::Debug for WorkersAiClefModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkersAiClefModel")
            .field("model_name", &self.model_name)
            .field("config", &self.config)
            .field("has_token", &self.api_token.is_some())
            .finish_non_exhaustive()
    }
}

impl WorkersAiClefModel {
    fn endpoint_url(&self) -> String {
        format!(
            "{}/accounts/{}/ai/run/{}",
            self.config.base_url.trim_end_matches('/'),
            self.config.account_id.trim(),
            self.model_name
        )
    }

    fn build_headers(token: &ConfidentialText) -> SimpleHeaders {
        let mut headers = SimpleHeaders::new();
        headers.insert(
            SimpleHeader::AUTHORIZATION,
            vec![format!("Bearer {}", token.expose())],
        );
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![String::from("application/json")],
        );
        headers.insert(SimpleHeader::ACCEPT, vec![String::from("application/json")]);
        headers
    }

    fn build_prepared_request(
        url: &str,
        headers: SimpleHeaders,
        body: &str,
    ) -> DecisionResult<PreparedRequest> {
        let mut builder = PreparedRequestBuilder::new(SimpleMethod::POST, url)
            .map_err(|err| DecisionError::Validation(format!("Invalid Clef URL: {err}")))?;
        for (name, values) in headers {
            for value in values {
                builder = builder.header(name.clone(), value);
            }
        }
        builder = builder.body_text(body);
        Ok(builder.build())
    }
}

#[async_trait::async_trait]
impl DecisionModel for WorkersAiClefModel {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: self.model_name.clone(),
            id: self.model_id.clone(),
            devices: None,
            model_location: None,
            lora_location: None,
        }
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        Some(WorkersAiClefProvider::provider_descriptor())
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(empty_usage_report())
    }

    #[tracing::instrument(
        skip(self, request),
        fields(
            provider = WORKERS_AI_CLEF_PROVIDER_ID,
            model = %self.model_name,
            question_count = request.questions.len(),
            asset_count = request.assets.len()
        )
    )]
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        // 1. Validate account identifier, credentials, and request locally before any network call.
        if self.config.account_id.trim().is_empty() {
            tracing::warn!(
                provider = WORKERS_AI_CLEF_PROVIDER_ID,
                model = %self.model_name,
                "rejecting Clef decision request due to missing account_id"
            );
            return Err(DecisionError::Validation(
                "Cloudflare account_id is required for Clef decision evaluation".to_string(),
            ));
        }

        let token = self.api_token.as_ref().ok_or_else(|| {
            tracing::warn!(
                provider = WORKERS_AI_CLEF_PROVIDER_ID,
                model = %self.model_name,
                "rejecting Clef decision request due to missing credentials"
            );
            DecisionError::MissingCredentials(
                "Cloudflare API token is required for Clef decision evaluation".to_string(),
            )
        })?;
        if token.expose().trim().is_empty() {
            return Err(DecisionError::MissingCredentials(
                "Cloudflare API token must not be blank".to_string(),
            ));
        }

        request.validate(&self.config.limits)?;

        // 2. Build wire payload and enforce max_request_body_bytes.
        let wire_req = build_clef_wire_request(&request, &self.config.limits)?;
        let body = serde_json::to_string(&wire_req).map_err(|err| {
            DecisionError::Validation(format!("Failed to serialize Clef request: {err}"))
        })?;
        if body.len() > self.config.limits.max_request_body_bytes {
            return Err(DecisionError::Validation(format!(
                "serialized Clef request size {} exceeds max_request_body_bytes {}",
                body.len(),
                self.config.limits.max_request_body_bytes
            )));
        }

        let client = self.client.as_ref().ok_or_else(|| {
            DecisionError::Transport(
                "HTTP client not initialized on WorkersAiClefModel".to_string(),
            )
        })?;

        let url = self.endpoint_url();
        let headers = Self::build_headers(token);
        let prepared = Self::build_prepared_request(&url, headers, &body)?;

        let _ = &self.ctx;
        tracing::debug!(
            provider = WORKERS_AI_CLEF_PROVIDER_ID,
            model = %self.model_name,
            payload_bytes = body.len(),
            "sending Cloudflare Workers AI Clef HTTP decision request"
        );

        // 3. Single-shot remote HTTP call.
        let response = client.send_async(prepared).await.map_err(|err| {
            let msg = err.to_string();
            let lower = msg.to_ascii_lowercase();
            if lower.contains("timeout") || lower.contains("timed out") {
                tracing::warn!(
                    provider = WORKERS_AI_CLEF_PROVIDER_ID,
                    error = %msg,
                    "Clef HTTP request timed out"
                );
                DecisionError::Timeout(msg)
            } else {
                tracing::error!(
                    provider = WORKERS_AI_CLEF_PROVIDER_ID,
                    error = %msg,
                    "Clef HTTP transport error"
                );
                DecisionError::Transport(msg)
            }
        })?;

        let (status, _resp_headers, resp_body) = response.into_async_parts();
        let status_usize: usize = status.into();
        let status_code = u16::try_from(status_usize).unwrap_or(u16::MAX);

        // 4. Inspect status first; cap error body reading.
        if !(200..=299).contains(&status_code) {
            let capped =
                collect_bytes_bounded(resp_body, self.config.limits.max_error_body_bytes).await;
            let body_text = String::from_utf8_lossy(&capped).into_owned();
            if status_code == 401 || status_code == 403 {
                tracing::warn!(
                    provider = WORKERS_AI_CLEF_PROVIDER_ID,
                    status = status_code,
                    "Clef HTTP authentication rejected"
                );
                return Err(DecisionError::Authentication {
                    status: status_code,
                    body: body_text,
                });
            }
            tracing::warn!(
                provider = WORKERS_AI_CLEF_PROVIDER_ID,
                status = status_code,
                body_bytes = capped.len(),
                "Clef HTTP remote error"
            );
            return Err(DecisionError::RemoteHttp {
                status: status_code,
                body: body_text,
            });
        }

        // 5. Read success body up to max_response_body_bytes + 1 to detect oversize safely.
        let limit = self.config.limits.max_response_body_bytes;
        let bytes = collect_bytes_bounded(resp_body, limit.saturating_add(1)).await;
        if bytes.len() > limit {
            tracing::warn!(
                provider = WORKERS_AI_CLEF_PROVIDER_ID,
                limit,
                "Clef HTTP success response exceeded max_response_body_bytes"
            );
            return Err(DecisionError::ResponseTooLarge { limit });
        }

        // 6. Parse Cloudflare envelope and unwrap `result`.
        let envelope: CloudflareEnvelope = serde_json::from_slice(&bytes).map_err(|err| {
            DecisionError::ResponseIntegrity(format!("malformed Cloudflare envelope JSON: {err}"))
        })?;
        if !envelope.success {
            let summary =
                format_cloudflare_errors(&envelope.errors, self.config.limits.max_error_body_bytes);
            tracing::warn!(
                provider = WORKERS_AI_CLEF_PROVIDER_ID,
                status = status_code,
                error_count = envelope.errors.len(),
                "Cloudflare Workers AI returned success: false envelope"
            );
            return Err(DecisionError::RemoteHttp {
                status: status_code,
                body: summary,
            });
        }

        let result_value = envelope.result.ok_or_else(|| {
            DecisionError::ResponseIntegrity(
                "Cloudflare envelope reported success: true with null result".to_string(),
            )
        })?;

        // 7. Normalize dual-shape answers and validate strict response integrity.
        let domain_resp = normalize_clef_result(
            &self.model_name,
            &result_value,
            &request,
            &self.config.limits,
        )?;
        domain_resp.validate_against(&request, &self.config.limits)?;

        tracing::info!(
            provider = WORKERS_AI_CLEF_PROVIDER_ID,
            model = %domain_resp.model,
            answer_count = domain_resp.answers.len(),
            "completed Cloudflare Workers AI Clef HTTP decision evaluation"
        );
        Ok(domain_resp)
    }
}

// ============================================================================
// Typed Cloudflare Workers AI Binding Provider
// ============================================================================

/// Typed application state passed to a Cloudflare Worker `AI` binding.
///
/// Serializes directly as a plain string or structured JSON value to match the
/// canonical Cloudflare Workers AI Clef request schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ClefBindingState {
    /// Plain text application state.
    Text(String),
    /// Structured JSON object or array state.
    Structured(serde_json::Value),
}

/// Typed image asset entry passed to a Cloudflare Worker `AI` binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClefBindingAsset {
    /// Wire asset type discriminator (`"image"`).
    #[serde(rename = "type")]
    pub asset_type: String,
    /// Wire image format (`png`, `jpg`, or `jpeg`).
    pub format: String,
    /// Standard Base64-encoded image bytes.
    pub data_base64: String,
}

/// Typed binary criteria for [`ClefBindingQuestion::Noul`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClefBindingNoulCriteria {
    /// Optional description of what counts as true.
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    pub true_criterion: Option<String>,
    /// Optional description of what counts as false.
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    pub false_criterion: Option<String>,
}

/// Typed decision question payload passed to a Cloudflare Worker `AI` binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClefBindingQuestion {
    /// Binary yes-or-no question.
    Noul {
        /// Evaluation instructions.
        instructions: String,
        /// Optional true and false criteria descriptions.
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<ClefBindingNoulCriteria>,
    },
    /// Discrete choice question with named option criteria.
    Choice {
        /// Evaluation instructions.
        instructions: String,
        /// Option keys mapped to optional descriptions.
        criteria: BTreeMap<String, Option<String>>,
    },
    /// Ordered rubric score question.
    Score {
        /// Evaluation instructions.
        instructions: String,
        /// Ordered rubric levels indexed `"0"` through `"N - 1"`.
        criteria: Vec<String>,
    },
    /// Visual bounding box localization question.
    Box {
        /// Localization instructions.
        instructions: String,
    },
}

/// Typed serializable input passed to [`DecisionAiBinding::run_decision`].
///
/// Matches the canonical Cloudflare Workers AI Clef schema (`state`, optional
/// `assets` object, and `questions` object) with strongly typed outer fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClefBindingInput {
    /// Typed application state.
    pub state: ClefBindingState,
    /// Named image assets map, omitted when empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assets: BTreeMap<String, ClefBindingAsset>,
    /// Named decision questions map.
    pub questions: BTreeMap<String, ClefBindingQuestion>,
}

impl ClefBindingInput {
    /// Convert a validated [`DecisionRequest`] into a typed [`ClefBindingInput`].
    pub fn from_request(
        request: &DecisionRequest,
        limits: &DecisionProviderLimits,
    ) -> DecisionResult<Self> {
        let state = match &request.state {
            DecisionState::Text(text) => ClefBindingState::Text(text.clone()),
            DecisionState::Structured(value) => ClefBindingState::Structured(value.clone()),
        };

        let mut assets = BTreeMap::new();
        for (name, asset) in &request.assets {
            let data_base64 = asset.data.to_base64_checked(limits.max_asset_bytes)?;
            assets.insert(
                name.clone(),
                ClefBindingAsset {
                    asset_type: String::from("image"),
                    format: asset.format.as_str().to_string(),
                    data_base64,
                },
            );
        }

        let mut questions = BTreeMap::new();
        for (id, question) in &request.questions {
            let item = match question {
                DecisionQuestion::Noul {
                    instructions,
                    true_criterion,
                    false_criterion,
                } => {
                    let criteria = if true_criterion.is_none() && false_criterion.is_none() {
                        None
                    } else {
                        Some(ClefBindingNoulCriteria {
                            true_criterion: true_criterion.clone(),
                            false_criterion: false_criterion.clone(),
                        })
                    };
                    ClefBindingQuestion::Noul {
                        instructions: instructions.clone(),
                        criteria,
                    }
                }
                DecisionQuestion::Choice {
                    instructions,
                    criteria,
                } => ClefBindingQuestion::Choice {
                    instructions: instructions.clone(),
                    criteria: criteria.clone(),
                },
                DecisionQuestion::Score {
                    instructions,
                    criteria,
                } => ClefBindingQuestion::Score {
                    instructions: instructions.clone(),
                    criteria: criteria.clone(),
                },
                DecisionQuestion::Box { instructions } => ClefBindingQuestion::Box {
                    instructions: instructions.clone(),
                },
            };
            questions.insert(id.clone(), item);
        }

        Ok(Self {
            state,
            assets,
            questions,
        })
    }
}

/// Async trait abstracting a Cloudflare Worker `env.AI.run` binding for Clef decision models.
#[async_trait::async_trait]
pub trait DecisionAiBinding: Send + Sync {
    /// Execute `model` with typed `input` and return the raw JSON answer payload.
    async fn run_decision(&self, model: &str, input: ClefBindingInput) -> Result<String, String>;
}

/// Configuration for [`BindingClefProvider`].
#[derive(Debug, Clone)]
pub struct BindingClefConfig {
    /// Configurable timeouts, byte limits, and probability sum tolerance.
    pub limits: DecisionProviderLimits,
    /// Supported Cloudflare Clef model identifiers served by this binding provider.
    pub models: Vec<String>,
}

impl Default for BindingClefConfig {
    fn default() -> Self {
        Self {
            limits: DecisionProviderLimits::default(),
            models: CLEF_DEFAULT_MODELS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
        }
    }
}

impl BindingClefConfig {
    /// Create a default binding configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set custom [`DecisionProviderLimits`].
    #[must_use]
    pub fn with_limits(mut self, limits: DecisionProviderLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Override the list of served Cloudflare Clef model identifiers.
    #[must_use]
    pub fn with_models(mut self, models: Vec<String>) -> Self {
        self.models = models;
        self
    }

    /// Validate limits and model list.
    pub fn validate(&self) -> DecisionResult<()> {
        self.limits.validate()?;
        if self.models.is_empty() || self.models.iter().any(|m| m.trim().is_empty()) {
            return Err(DecisionError::Validation(
                "BindingClefConfig models must contain at least one non-blank model identifier"
                    .to_string(),
            ));
        }
        Ok(())
    }
}

impl AuthProvider for BindingClefConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        None
    }
}

/// Cloudflare Workers AI Clef binding provider implementing [`DecisionProvider`].
pub struct BindingClefProvider<B: DecisionAiBinding> {
    binding: Arc<B>,
    config: BindingClefConfig,
}

impl<B: DecisionAiBinding> fmt::Debug for BindingClefProvider<B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BindingClefProvider")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl<B: DecisionAiBinding> BindingClefProvider<B> {
    /// Create a binding provider wrapping `binding` with default configuration.
    #[must_use]
    pub fn new(binding: Arc<B>) -> Self {
        Self {
            binding,
            config: BindingClefConfig::default(),
        }
    }

    /// Create a binding provider wrapping `binding` with explicit configuration.
    #[must_use]
    pub fn with_config(binding: Arc<B>, config: BindingClefConfig) -> Self {
        Self { binding, config }
    }

    /// Return the provider descriptor for the binding provider.
    #[must_use]
    pub fn provider_descriptor() -> ModelProviderDescriptor {
        ModelProviderDescriptor {
            id: BINDING_CLEF_PROVIDER_ID,
            name: "Cloudflare Workers AI Clef Binding",
            reasoning: false,
            api: ModelAPI::Custom(BINDING_CLEF_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(BINDING_CLEF_PROVIDER_ID.to_string()),
            base_url: None,
            inputs: MessageType::TextAndImages,
            cost: ModelUsageCosting::default(),
            context_window: 0,
            max_tokens: 0,
        }
    }

    fn resolve_model_name(&self, model_id: &ModelId) -> DecisionResult<String> {
        let requested = model_id_to_string(model_id);
        if self.config.models.iter().any(|m| m == &requested) {
            Ok(requested)
        } else {
            Err(DecisionError::ModelNotFound(requested))
        }
    }
}

impl<B: DecisionAiBinding + 'static> DecisionProvider for BindingClefProvider<B> {
    type Config = BindingClefConfig;
    type Model = BindingClefModel<B>;

    #[tracing::instrument(skip(self, config), fields(provider = BINDING_CLEF_PROVIDER_ID))]
    fn create(mut self, config: Option<Self::Config>) -> DecisionResult<Self> {
        if let Some(cfg) = config {
            self.config = cfg;
        }
        self.config.validate()?;
        tracing::info!(
            provider = BINDING_CLEF_PROVIDER_ID,
            model_count = self.config.models.len(),
            "initialized Cloudflare Workers AI Clef binding provider"
        );
        Ok(self)
    }

    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(Self::provider_descriptor())
    }

    #[tracing::instrument(skip(self), fields(provider = BINDING_CLEF_PROVIDER_ID, model = %model_id.name()))]
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(BindingClefModel {
            binding: Arc::clone(&self.binding),
            config: self.config.clone(),
            model_id,
            model_name,
        })
    }

    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(ModelSpec {
            name: model_name,
            id: model_id,
            devices: None,
            model_location: None,
            lora_location: None,
        })
    }

    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        Ok(self
            .config
            .models
            .iter()
            .map(|name| ModelSpec {
                name: name.clone(),
                id: ModelId::Name(name.clone(), None),
                devices: None,
                model_location: None,
                lora_location: None,
            })
            .collect())
    }
}

/// Cloudflare Workers AI Clef binding model implementing [`DecisionModel`].
pub struct BindingClefModel<B: DecisionAiBinding> {
    binding: Arc<B>,
    config: BindingClefConfig,
    model_id: ModelId,
    model_name: String,
}

impl<B: DecisionAiBinding> fmt::Debug for BindingClefModel<B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BindingClefModel")
            .field("model_name", &self.model_name)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

#[async_trait::async_trait]
impl<B: DecisionAiBinding + 'static> DecisionModel for BindingClefModel<B> {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: self.model_name.clone(),
            id: self.model_id.clone(),
            devices: None,
            model_location: None,
            lora_location: None,
        }
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        Some(BindingClefProvider::<B>::provider_descriptor())
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(empty_usage_report())
    }

    #[tracing::instrument(
        skip(self, request),
        fields(
            provider = BINDING_CLEF_PROVIDER_ID,
            model = %self.model_name,
            question_count = request.questions.len(),
            asset_count = request.assets.len()
        )
    )]
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        request.validate(&self.config.limits)?;
        let input = ClefBindingInput::from_request(&request, &self.config.limits)?;

        tracing::debug!(
            provider = BINDING_CLEF_PROVIDER_ID,
            model = %self.model_name,
            "invoking Cloudflare Workers AI Clef binding"
        );

        let raw = self
            .binding
            .run_decision(&self.model_name, input)
            .await
            .map_err(|err| {
                let capped = truncate_utf8(&err, self.config.limits.max_error_body_bytes);
                tracing::warn!(
                    provider = BINDING_CLEF_PROVIDER_ID,
                    model = %self.model_name,
                    error = %capped,
                    "Cloudflare AI binding returned an error"
                );
                DecisionError::Transport(format!("Cloudflare AI binding failed: {capped}"))
            })?;

        let limit = self.config.limits.max_response_body_bytes;
        if raw.len() > limit {
            return Err(DecisionError::ResponseTooLarge { limit });
        }

        let parsed: serde_json::Value = serde_json::from_str(&raw).map_err(|err| {
            DecisionError::ResponseIntegrity(format!(
                "malformed Cloudflare AI binding JSON output: {err}"
            ))
        })?;

        // Unwrap a Cloudflare envelope if the binding host returned one; otherwise use raw result.
        let result_value = if parsed
            .as_object()
            .is_some_and(|obj| obj.contains_key("success") && obj.contains_key("result"))
        {
            let envelope: CloudflareEnvelope = serde_json::from_value(parsed).map_err(|err| {
                DecisionError::ResponseIntegrity(format!(
                    "malformed Cloudflare binding envelope: {err}"
                ))
            })?;
            if !envelope.success {
                let summary = format_cloudflare_errors(
                    &envelope.errors,
                    self.config.limits.max_error_body_bytes,
                );
                return Err(DecisionError::Transport(format!(
                    "Cloudflare AI binding reported failure: {summary}"
                )));
            }
            envelope.result.ok_or_else(|| {
                DecisionError::ResponseIntegrity(
                    "Cloudflare binding envelope returned null result".to_string(),
                )
            })?
        } else {
            parsed
        };

        let domain_resp = normalize_clef_result(
            &self.model_name,
            &result_value,
            &request,
            &self.config.limits,
        )?;
        domain_resp.validate_against(&request, &self.config.limits)?;

        tracing::info!(
            provider = BINDING_CLEF_PROVIDER_ID,
            model = %domain_resp.model,
            answer_count = domain_resp.answers.len(),
            "completed Cloudflare Workers AI Clef binding decision evaluation"
        );
        Ok(domain_resp)
    }
}

// ============================================================================
// Private Wire DTOs and Dual-Shape Normalization
// ============================================================================

#[derive(Serialize)]
struct WireClefRequest {
    state: serde_json::Value,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    assets: BTreeMap<String, WireClefAsset>,
    questions: BTreeMap<String, WireClefQuestion>,
}

#[derive(Serialize)]
struct WireClefAsset {
    #[serde(rename = "type")]
    asset_type: &'static str,
    format: String,
    data_base64: String,
}

#[derive(Serialize)]
struct WireClefNoulCriteria {
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    true_criterion: Option<String>,
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    false_criterion: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WireClefQuestion {
    Noul {
        instructions: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<WireClefNoulCriteria>,
    },
    Choice {
        instructions: String,
        criteria: BTreeMap<String, Option<String>>,
    },
    Score {
        instructions: String,
        criteria: Vec<String>,
    },
    Box {
        instructions: String,
    },
}

fn build_clef_wire_request(
    request: &DecisionRequest,
    limits: &DecisionProviderLimits,
) -> DecisionResult<WireClefRequest> {
    let state = match &request.state {
        DecisionState::Text(text) => serde_json::Value::String(text.clone()),
        DecisionState::Structured(value) => value.clone(),
    };

    let mut assets = BTreeMap::new();
    for (key, asset) in &request.assets {
        let encoded = asset.data.to_base64_checked(limits.max_asset_bytes)?;
        assets.insert(
            key.clone(),
            WireClefAsset {
                asset_type: "image",
                format: asset.format.as_str().to_string(),
                data_base64: encoded,
            },
        );
    }

    let mut questions = BTreeMap::new();
    for (key, question) in &request.questions {
        let wire_q = match question {
            DecisionQuestion::Noul {
                instructions,
                true_criterion,
                false_criterion,
            } => {
                let criteria = if true_criterion.is_none() && false_criterion.is_none() {
                    None
                } else {
                    Some(WireClefNoulCriteria {
                        true_criterion: true_criterion.clone(),
                        false_criterion: false_criterion.clone(),
                    })
                };
                WireClefQuestion::Noul {
                    instructions: instructions.clone(),
                    criteria,
                }
            }
            DecisionQuestion::Choice {
                instructions,
                criteria,
            } => WireClefQuestion::Choice {
                instructions: instructions.clone(),
                criteria: criteria.clone(),
            },
            DecisionQuestion::Score {
                instructions,
                criteria,
            } => WireClefQuestion::Score {
                instructions: instructions.clone(),
                criteria: criteria.clone(),
            },
            DecisionQuestion::Box { instructions } => WireClefQuestion::Box {
                instructions: instructions.clone(),
            },
        };
        questions.insert(key.clone(), wire_q);
    }

    Ok(WireClefRequest {
        state,
        assets,
        questions,
    })
}

#[derive(Deserialize)]
struct CloudflareEnvelope {
    success: bool,
    #[serde(default)]
    errors: Vec<CloudflareErrorEntry>,
    #[serde(default)]
    #[allow(dead_code)]
    messages: Vec<serde_json::Value>,
    result: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct CloudflareErrorEntry {
    #[serde(default)]
    code: Option<i64>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Default, Deserialize)]
#[allow(clippy::struct_field_names)]
struct WireClefUsage {
    #[serde(default)]
    input_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
    #[serde(default)]
    cache_read_tokens: Option<u64>,
    #[serde(default)]
    cache_write_tokens: Option<u64>,
    #[serde(default)]
    total_tokens: Option<u64>,
}

impl WireClefUsage {
    #[allow(clippy::cast_precision_loss)]
    fn into_usage_report(self) -> UsageReport {
        let input = self.input_tokens.unwrap_or(0) as f64;
        let output = self.output_tokens.unwrap_or(0) as f64;
        let cache_read = self.cache_read_tokens.unwrap_or(0) as f64;
        let cache_write = self.cache_write_tokens.unwrap_or(0) as f64;
        let total_tokens = match self.total_tokens {
            Some(total) if total > 0 => total as f64,
            _ if input > 0.0 || output > 0.0 => input + output,
            _ => 0.0,
        };
        UsageReport {
            input,
            output,
            cache_read,
            cache_write,
            total_tokens,
            cost: UsageCosting::zero(CostStatus::Unknown),
        }
    }
}

fn format_cloudflare_errors(errors: &[CloudflareErrorEntry], max_bytes: usize) -> String {
    if errors.is_empty() {
        return truncate_utf8("Cloudflare API returned success: false", max_bytes);
    }
    let joined = errors
        .iter()
        .map(|entry| match (entry.code, entry.message.as_deref()) {
            (Some(code), Some(msg)) => format!("[{code}] {msg}"),
            (Some(code), None) => format!("[{code}] Cloudflare error"),
            (None, Some(msg)) => msg.to_string(),
            (None, None) => "Cloudflare error".to_string(),
        })
        .collect::<Vec<_>>()
        .join("; ");
    truncate_utf8(&joined, max_bytes)
}

fn truncate_utf8(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    input[..end].to_string()
}

/// Normalize either a Cloudflare Clef probability-map payload or a native Jev answer payload
/// into a [`DecisionResponse`].
pub fn normalize_clef_result(
    default_model: &str,
    result_value: &serde_json::Value,
    request: &DecisionRequest,
    limits: &DecisionProviderLimits,
) -> DecisionResult<DecisionResponse> {
    let obj = result_value.as_object().ok_or_else(|| {
        DecisionError::ResponseIntegrity("Clef result payload must be a JSON object".to_string())
    })?;

    let (model_name, usage, raw_answers) = if let Some(answers_val) = obj.get("answers") {
        let answers_obj = answers_val.as_object().ok_or_else(|| {
            DecisionError::ResponseIntegrity(
                "Clef result answers must be a JSON object".to_string(),
            )
        })?;
        let model = obj
            .get("model")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(default_model)
            .to_string();
        let usage = match obj.get("usage") {
            None | Some(serde_json::Value::Null) => empty_usage_report(),
            Some(val) => serde_json::from_value::<WireClefUsage>(val.clone())
                .map_err(|err| {
                    DecisionError::ResponseIntegrity(format!("malformed Clef usage object: {err}"))
                })?
                .into_usage_report(),
        };
        (model, usage, answers_obj)
    } else {
        (default_model.to_string(), empty_usage_report(), obj)
    };

    let mut answers = BTreeMap::new();
    for (question_id, raw_answer) in raw_answers {
        let question_hint = request.questions.get(question_id);
        let normalized = normalize_single_answer(question_id, raw_answer, question_hint, limits)?;
        answers.insert(question_id.clone(), normalized);
    }

    Ok(DecisionResponse {
        model: model_name,
        answers,
        usage,
    })
}

fn normalize_single_answer(
    question_id: &str,
    raw: &serde_json::Value,
    question_hint: Option<&DecisionQuestion>,
    limits: &DecisionProviderLimits,
) -> DecisionResult<DecisionAnswer> {
    let obj = raw.as_object().ok_or_else(|| {
        DecisionError::ResponseIntegrity(format!(
            "answer for '{question_id}' must be a JSON object"
        ))
    })?;

    // Native Jev tagged shape: `{ "type": "noul" | "choice" | "score" | "box", ... }`
    if let Some(tag) = obj.get("type").and_then(serde_json::Value::as_str) {
        return normalize_typed_jev_answer(question_id, tag, obj);
    }

    // Cloudflare Clef probability-map shapes: `{ "noul": ... }`, `{ "choice": ... }`, etc.
    if let Some(noul_val) = obj.get("noul") {
        return normalize_clef_noul(question_id, noul_val, limits);
    }
    if let Some(choice_val) = obj.get("choice") {
        return normalize_clef_choice(question_id, choice_val);
    }
    if let Some(score_val) = obj.get("score") {
        return normalize_clef_score(question_id, score_val, question_hint);
    }
    if let Some(box_val) = obj.get("box") {
        return normalize_clef_box(question_id, box_val);
    }

    Err(DecisionError::ResponseIntegrity(format!(
        "unrecognized answer shape for question '{question_id}'"
    )))
}

fn normalize_typed_jev_answer(
    question_id: &str,
    tag: &str,
    obj: &serde_json::Map<String, serde_json::Value>,
) -> DecisionResult<DecisionAnswer> {
    match tag {
        "noul" => {
            let probability = obj
                .get("noul")
                .or_else(|| obj.get("probability"))
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed noul answer for '{question_id}' missing finite probability"
                    ))
                })?;
            Ok(DecisionAnswer::Noul { probability })
        }
        "choice" => {
            let choice = obj
                .get("choice")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed choice answer for '{question_id}' missing choice string"
                    ))
                })?
                .to_string();
            let confidence = obj
                .get("confidence")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed choice answer for '{question_id}' missing confidence"
                    ))
                })?;
            let probs_val = obj.get("probabilities").ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "typed choice answer for '{question_id}' missing probabilities"
                ))
            })?;
            let probabilities = parse_probability_map(question_id, probs_val)?;
            Ok(DecisionAnswer::Choice {
                choice,
                confidence,
                probabilities,
            })
        }
        "score" => {
            let score = obj
                .get("score")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed score answer for '{question_id}' missing score"
                    ))
                })?;
            let confidence = obj
                .get("confidence")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed score answer for '{question_id}' missing confidence"
                    ))
                })?;
            let legend: BTreeMap<String, String> = obj
                .get("legend")
                .cloned()
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed score answer for '{question_id}' missing legend"
                    ))
                })
                .and_then(|v| {
                    serde_json::from_value(v).map_err(|err| {
                        DecisionError::ResponseIntegrity(format!(
                            "malformed score legend for '{question_id}': {err}"
                        ))
                    })
                })?;
            let probs_val = obj.get("probabilities").ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "typed score answer for '{question_id}' missing probabilities"
                ))
            })?;
            let probabilities = parse_probability_map(question_id, probs_val)?;
            Ok(DecisionAnswer::Score {
                score,
                confidence,
                legend,
                probabilities,
            })
        }
        "box" => {
            let bbox_val = obj
                .get("box")
                .or_else(|| obj.get("bbox"))
                .cloned()
                .ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed box answer for '{question_id}' missing box"
                    ))
                })?;
            let bbox: DecisionBox = serde_json::from_value(bbox_val).map_err(|err| {
                DecisionError::ResponseIntegrity(format!(
                    "malformed box for '{question_id}': {err}"
                ))
            })?;
            let confidence = match obj.get("confidence") {
                None | Some(serde_json::Value::Null) => None,
                Some(val) => Some(val.as_f64().ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "typed box answer for '{question_id}' has non-numeric confidence"
                    ))
                })?),
            };
            Ok(DecisionAnswer::Box { bbox, confidence })
        }
        other => Err(DecisionError::ResponseIntegrity(format!(
            "unsupported answer type '{other}' for question '{question_id}'"
        ))),
    }
}

fn normalize_clef_noul(
    question_id: &str,
    val: &serde_json::Value,
    limits: &DecisionProviderLimits,
) -> DecisionResult<DecisionAnswer> {
    if let Some(p) = val.as_f64() {
        return Ok(DecisionAnswer::Noul { probability: p });
    }
    let map = parse_probability_map(question_id, val)?;
    let p_true = *map.get("true").ok_or_else(|| {
        DecisionError::ResponseIntegrity(format!(
            "Clef noul probability map for '{question_id}' missing 'true' key"
        ))
    })?;
    if let Some(&p_false) = map.get("false") {
        if !p_false.is_finite() || !(0.0..=1.0).contains(&p_false) {
            return Err(DecisionError::ResponseIntegrity(format!(
                "Clef noul 'false' probability for '{question_id}' must be in [0.0, 1.0]"
            )));
        }
        if ((p_true + p_false) - 1.0).abs() > limits.probability_sum_tolerance {
            return Err(DecisionError::ResponseIntegrity(format!(
                "Clef noul probabilities for '{question_id}' sum {} deviates from 1.0 beyond tolerance {}",
                p_true + p_false,
                limits.probability_sum_tolerance
            )));
        }
    }
    Ok(DecisionAnswer::Noul {
        probability: p_true,
    })
}

fn normalize_clef_choice(
    question_id: &str,
    val: &serde_json::Value,
) -> DecisionResult<DecisionAnswer> {
    let probabilities = parse_probability_map(question_id, val)?;
    if probabilities.is_empty() {
        return Err(DecisionError::ResponseIntegrity(format!(
            "Clef choice probability map for '{question_id}' must not be empty"
        )));
    }
    let mut best_key = String::new();
    let mut best_prob = f64::NEG_INFINITY;
    for (key, &prob) in &probabilities {
        if prob > best_prob {
            best_prob = prob;
            best_key.clone_from(key);
        }
    }
    Ok(DecisionAnswer::Choice {
        choice: best_key,
        confidence: best_prob,
        probabilities,
    })
}

fn normalize_clef_score(
    question_id: &str,
    val: &serde_json::Value,
    question_hint: Option<&DecisionQuestion>,
) -> DecisionResult<DecisionAnswer> {
    let probabilities = parse_probability_map(question_id, val)?;
    if probabilities.is_empty() {
        return Err(DecisionError::ResponseIntegrity(format!(
            "Clef score probability map for '{question_id}' must not be empty"
        )));
    }
    let mut weighted_score = 0.0;
    let mut confidence = 0.0_f64;
    for (idx_str, &prob) in &probabilities {
        let idx: usize = idx_str.parse().map_err(|_| {
            DecisionError::ResponseIntegrity(format!(
                "Clef score key '{idx_str}' for '{question_id}' is not a non-negative integer index"
            ))
        })?;
        weighted_score += (idx as f64) * prob;
        if prob > confidence {
            confidence = prob;
        }
    }

    let mut legend = BTreeMap::new();
    if let Some(DecisionQuestion::Score { criteria, .. }) = question_hint {
        for (idx, label) in criteria.iter().enumerate() {
            legend.insert(idx.to_string(), label.clone());
        }
    } else {
        for idx_str in probabilities.keys() {
            legend.insert(idx_str.clone(), idx_str.clone());
        }
    }

    Ok(DecisionAnswer::Score {
        score: weighted_score,
        confidence,
        legend,
        probabilities,
    })
}

fn normalize_clef_box(
    question_id: &str,
    val: &serde_json::Value,
) -> DecisionResult<DecisionAnswer> {
    let obj = val.as_object().ok_or_else(|| {
        DecisionError::ResponseIntegrity(format!(
            "Clef box answer for '{question_id}' must be a JSON object"
        ))
    })?;

    let bbox: DecisionBox = if let Some(nested) = obj.get("box").or_else(|| obj.get("bbox")) {
        serde_json::from_value(nested.clone()).map_err(|err| {
            DecisionError::ResponseIntegrity(format!(
                "malformed Clef box for '{question_id}': {err}"
            ))
        })?
    } else {
        let left = obj
            .get("left")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "Clef box answer for '{question_id}' missing 'left'"
                ))
            })?;
        let top = obj
            .get("top")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "Clef box answer for '{question_id}' missing 'top'"
                ))
            })?;
        let right = obj
            .get("right")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "Clef box answer for '{question_id}' missing 'right'"
                ))
            })?;
        let bottom = obj
            .get("bottom")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "Clef box answer for '{question_id}' missing 'bottom'"
                ))
            })?;
        DecisionBox {
            left,
            top,
            right,
            bottom,
        }
    };

    let confidence = match obj.get("confidence") {
        None | Some(serde_json::Value::Null) => None,
        Some(val) => Some(val.as_f64().ok_or_else(|| {
            DecisionError::ResponseIntegrity(format!(
                "Clef box answer for '{question_id}' has non-numeric confidence"
            ))
        })?),
    };

    Ok(DecisionAnswer::Box { bbox, confidence })
}

fn parse_probability_map(
    question_id: &str,
    val: &serde_json::Value,
) -> DecisionResult<BTreeMap<String, f64>> {
    let obj = val.as_object().ok_or_else(|| {
        DecisionError::ResponseIntegrity(format!(
            "probabilities for '{question_id}' must be a JSON object"
        ))
    })?;
    let mut out = BTreeMap::new();
    for (k, v) in obj {
        let p = v.as_f64().ok_or_else(|| {
            DecisionError::ResponseIntegrity(format!(
                "probability for '{question_id}.{k}' must be a finite number"
            ))
        })?;
        if !p.is_finite() {
            return Err(DecisionError::ResponseIntegrity(format!(
                "probability for '{question_id}.{k}' must be finite"
            )));
        }
        out.insert(k.clone(), p);
    }
    Ok(out)
}
