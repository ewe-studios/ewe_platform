//! Configurable Qwen-backed Jev-compatible HTTP decision provider.
//!
//! Calls `POST {base_url}{endpoint_path}` over `foundation_netio`'s `DynNetClient`
//! with caller-configurable endpoint path, authentication header, and scheme.

use std::collections::BTreeMap;
use std::fmt;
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

/// Provider identifier for configurable Qwen-backed Jev-compatible HTTP servers.
pub const QWEN_JEV_PROVIDER_ID: &str = "qwen-jev";

/// Default endpoint path for Qwen-backed Jev-compatible servers.
pub const QWEN_JEV_DEFAULT_ENDPOINT_PATH: &str = "/v1/systemone";

/// Default HTTP authentication header name.
pub const QWEN_JEV_DEFAULT_AUTH_HEADER: &str = "Authorization";

/// Default authentication scheme prefix.
pub const QWEN_JEV_DEFAULT_AUTH_SCHEME: &str = "Bearer";

/// Default Qwen decision model identifier.
pub const QWEN_JEV_DEFAULT_MODEL: &str = "qwen-jev-1";

// ============================================================================
// Configuration
// ============================================================================

/// Configuration for [`QwenJevProvider`].
pub struct QwenJevConfig {
    /// Base endpoint URL (for example `https://qwen-decision.internal`).
    pub base_url: String,
    /// Endpoint path appended to `base_url` (defaults to `/v1/systemone`).
    pub endpoint_path: String,
    /// Optional API key sent in `auth_header`.
    pub api_key: Option<String>,
    /// Authentication header name (defaults to `Authorization`).
    pub auth_header: String,
    /// Optional authentication scheme prefix (defaults to `Some("Bearer")`).
    pub auth_scheme: Option<String>,
    /// Supported decision model identifiers served by this provider.
    pub models: Vec<String>,
    /// Configurable timeouts, byte limits, and probability sum tolerance.
    pub limits: DecisionProviderLimits,
    /// Enable the `TypeSafe-Danger-Zone-Long-Context: true` header when true.
    pub danger_zone_long_context: bool,
    /// Cached `AuthCredential` backing [`AuthProvider::auth`].
    auth_credential: Option<AuthCredential>,
}

impl Clone for QwenJevConfig {
    fn clone(&self) -> Self {
        Self {
            base_url: self.base_url.clone(),
            endpoint_path: self.endpoint_path.clone(),
            api_key: self.api_key.clone(),
            auth_header: self.auth_header.clone(),
            auth_scheme: self.auth_scheme.clone(),
            models: self.models.clone(),
            limits: self.limits.clone(),
            danger_zone_long_context: self.danger_zone_long_context,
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

impl fmt::Debug for QwenJevConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QwenJevConfig")
            .field("base_url", &self.base_url)
            .field("endpoint_path", &self.endpoint_path)
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("auth_header", &self.auth_header)
            .field("auth_scheme", &self.auth_scheme)
            .field("models", &self.models)
            .field("limits", &self.limits)
            .field("danger_zone_long_context", &self.danger_zone_long_context)
            .finish_non_exhaustive()
    }
}

impl Default for QwenJevConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            endpoint_path: String::from(QWEN_JEV_DEFAULT_ENDPOINT_PATH),
            api_key: None,
            auth_header: String::from(QWEN_JEV_DEFAULT_AUTH_HEADER),
            auth_scheme: Some(String::from(QWEN_JEV_DEFAULT_AUTH_SCHEME)),
            models: vec![String::from(QWEN_JEV_DEFAULT_MODEL)],
            limits: DecisionProviderLimits::default(),
            danger_zone_long_context: false,
            auth_credential: None,
        }
    }
}

impl QwenJevConfig {
    /// Create a default Qwen Jev-compatible configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the base endpoint URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Set the custom endpoint path (must start with `/`).
    #[must_use]
    pub fn with_endpoint_path(mut self, endpoint_path: impl Into<String>) -> Self {
        self.endpoint_path = endpoint_path.into();
        self
    }

    /// Set the API key credential.
    #[must_use]
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        let key = api_key.into();
        self.auth_credential = Some(AuthCredential::SecretOnly(ConfidentialText::new(
            key.clone(),
        )));
        self.api_key = Some(key);
        self
    }

    /// Set an [`AuthCredential`] directly.
    #[must_use]
    pub fn with_auth(mut self, auth: AuthCredential) -> Self {
        self.auth_credential = Some(auth);
        self
    }

    /// Set the authentication HTTP header name (for example `Authorization` or `X-Api-Key`).
    #[must_use]
    pub fn with_auth_header(mut self, auth_header: impl Into<String>) -> Self {
        self.auth_header = auth_header.into();
        self
    }

    /// Set the optional authentication scheme prefix (for example `Some("Bearer")` or `None`).
    #[must_use]
    pub fn with_auth_scheme(mut self, auth_scheme: Option<String>) -> Self {
        self.auth_scheme = auth_scheme;
        self
    }

    /// Override the list of served decision model identifiers.
    #[must_use]
    pub fn with_models(mut self, models: Vec<String>) -> Self {
        self.models = models;
        self
    }

    /// Set custom [`DecisionProviderLimits`].
    #[must_use]
    pub fn with_limits(mut self, limits: DecisionProviderLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Enable or disable the `TypeSafe-Danger-Zone-Long-Context` header.
    #[must_use]
    pub fn with_danger_zone_long_context(mut self, enabled: bool) -> Self {
        self.danger_zone_long_context = enabled;
        self
    }

    /// Build the full resolved endpoint URL.
    #[must_use]
    pub fn full_endpoint_url(&self) -> String {
        format!(
            "{}{}",
            self.base_url.trim().trim_end_matches('/'),
            self.endpoint_path.trim()
        )
    }

    /// Validate base URL, endpoint path, authentication header, limits, and model list.
    pub fn validate(&self) -> DecisionResult<()> {
        validate_qwen_endpoint(&self.base_url, &self.endpoint_path)?;
        let header = self.auth_header.trim();
        if header.is_empty() || header.chars().any(char::is_whitespace) {
            return Err(DecisionError::Validation(
                "QwenJevConfig auth_header must be a non-empty token without whitespace"
                    .to_string(),
            ));
        }
        if let Some(scheme) = &self.auth_scheme {
            if scheme.trim().is_empty() || scheme.chars().any(char::is_whitespace) {
                return Err(DecisionError::Validation(
                    "QwenJevConfig auth_scheme must not be blank or contain whitespace".to_string(),
                ));
            }
        }
        self.limits.validate()?;
        if self.models.is_empty() || self.models.iter().any(|m| m.trim().is_empty()) {
            return Err(DecisionError::Validation(
                "QwenJevConfig models must contain at least one non-blank model identifier"
                    .to_string(),
            ));
        }
        Ok(())
    }

    fn resolve_token(&self) -> DecisionResult<Option<ConfidentialText>> {
        if let Some(cred) = self.auth() {
            return extract_token_from_credential(cred).map(Some);
        }
        if let Some(key) = &self.api_key {
            return Ok(Some(ConfidentialText::new(key.clone())));
        }
        Ok(None)
    }
}

impl AuthProvider for QwenJevConfig {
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
                "Qwen Jev provider requires SecretOnly, ClientSecret, or OAuth credentials"
                    .to_string(),
            ))
        }
    }
}

fn validate_qwen_endpoint(base_url: &str, endpoint_path: &str) -> DecisionResult<()> {
    let trimmed_base = base_url.trim();
    if trimmed_base.is_empty() {
        return Err(DecisionError::Validation(
            "QwenJevConfig base_url must not be empty".to_string(),
        ));
    }
    if trimmed_base.chars().any(char::is_whitespace) {
        return Err(DecisionError::Validation(
            "QwenJevConfig base_url must not contain whitespace".to_string(),
        ));
    }
    let remainder = trimmed_base
        .strip_prefix("https://")
        .or_else(|| trimmed_base.strip_prefix("http://"))
        .ok_or_else(|| {
            DecisionError::Validation(
                "QwenJevConfig base_url must use http:// or https://".to_string(),
            )
        })?;
    let host_part = remainder.split('/').next().unwrap_or("");
    if host_part.is_empty() || host_part.starts_with(':') {
        return Err(DecisionError::Validation(
            "QwenJevConfig base_url must include a valid host".to_string(),
        ));
    }

    let trimmed_path = endpoint_path.trim();
    if trimmed_path.is_empty() || !trimmed_path.starts_with('/') {
        return Err(DecisionError::Validation(
            "QwenJevConfig endpoint_path must start with '/'".to_string(),
        ));
    }
    if trimmed_path.chars().any(char::is_whitespace) {
        return Err(DecisionError::Validation(
            "QwenJevConfig endpoint_path must not contain whitespace".to_string(),
        ));
    }

    let probe_url = format!("{}{}", trimmed_base.trim_end_matches('/'), trimmed_path);
    PreparedRequestBuilder::new(SimpleMethod::POST, &probe_url).map_err(|err| {
        DecisionError::Validation(format!("QwenJevConfig endpoint URL is malformed: {err}"))
    })?;
    Ok(())
}

// ============================================================================
// Provider
// ============================================================================

/// Configurable Qwen-backed Jev-compatible HTTP provider implementing [`DecisionProvider`].
pub struct QwenJevProvider {
    ctx: Ctx,
    config: QwenJevConfig,
    api_token: Option<ConfidentialText>,
    client: Option<DynNetClient>,
}

impl fmt::Debug for QwenJevProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QwenJevProvider")
            .field("config", &self.config)
            .field("has_token", &self.api_token.is_some())
            .field("has_client", &self.client.is_some())
            .finish_non_exhaustive()
    }
}

impl QwenJevProvider {
    /// Create a provider with default configuration and injected runtime context.
    #[must_use]
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            config: QwenJevConfig::default(),
            api_token: None,
            client: None,
        }
    }

    /// Create a provider with explicit configuration and injected runtime context.
    #[must_use]
    pub fn with_config(config: QwenJevConfig, ctx: Ctx) -> Self {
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
            config: QwenJevConfig::default(),
            api_token: None,
            client: Some(client),
        }
    }

    /// Create a provider with both an injected network client and explicit configuration.
    #[must_use]
    pub fn with_http_client_and_config(
        client: DynNetClient,
        config: QwenJevConfig,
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
            id: QWEN_JEV_PROVIDER_ID,
            name: "Qwen Jev HTTP",
            reasoning: false,
            api: ModelAPI::Custom(QWEN_JEV_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(QWEN_JEV_PROVIDER_ID.to_string()),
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

impl DecisionProvider for QwenJevProvider {
    type Config = QwenJevConfig;
    type Model = QwenJevModel;

    #[tracing::instrument(skip(self, config), fields(provider = QWEN_JEV_PROVIDER_ID))]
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
            provider = QWEN_JEV_PROVIDER_ID,
            endpoint = %self.config.full_endpoint_url(),
            model_count = self.config.models.len(),
            "initialized Qwen Jev-compatible HTTP decision provider"
        );
        Ok(self)
    }

    #[tracing::instrument(skip(self), fields(provider = QWEN_JEV_PROVIDER_ID))]
    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(Self::provider_descriptor())
    }

    #[tracing::instrument(skip(self), fields(provider = QWEN_JEV_PROVIDER_ID, model = %model_id.name()))]
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(QwenJevModel {
            ctx: self.ctx.clone(),
            config: self.config.clone(),
            model_id,
            model_name,
            api_token: self.api_token.clone(),
            client: self.client.clone(),
        })
    }

    #[tracing::instrument(skip(self), fields(provider = QWEN_JEV_PROVIDER_ID, model = %model_spec.name))]
    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    #[tracing::instrument(skip(self), fields(provider = QWEN_JEV_PROVIDER_ID, model = %model_id.name()))]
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

    #[tracing::instrument(skip(self), fields(provider = QWEN_JEV_PROVIDER_ID))]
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
// Decision Model
// ============================================================================

/// Qwen-backed Jev-compatible HTTP decision model implementing [`DecisionModel`].
pub struct QwenJevModel {
    ctx: Ctx,
    config: QwenJevConfig,
    model_id: ModelId,
    model_name: String,
    api_token: Option<ConfidentialText>,
    client: Option<DynNetClient>,
}

impl fmt::Debug for QwenJevModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QwenJevModel")
            .field("model_name", &self.model_name)
            .field("config", &self.config)
            .field("has_token", &self.api_token.is_some())
            .finish_non_exhaustive()
    }
}

impl QwenJevModel {
    fn build_headers(
        &self,
        token: Option<&ConfidentialText>,
        requires_images: bool,
    ) -> SimpleHeaders {
        let mut headers = SimpleHeaders::new();
        if let Some(token) = token {
            let auth_value = match &self.config.auth_scheme {
                Some(scheme) => format!("{} {}", scheme.trim(), token.expose()),
                None => token.expose().to_string(),
            };
            let header_name = if self
                .config
                .auth_header
                .eq_ignore_ascii_case("authorization")
            {
                SimpleHeader::AUTHORIZATION
            } else {
                SimpleHeader::Custom(self.config.auth_header.trim().to_string())
            };
            headers.insert(header_name, vec![auth_value]);
        }
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![String::from("application/json")],
        );
        headers.insert(SimpleHeader::ACCEPT, vec![String::from("application/json")]);
        if requires_images {
            headers.insert(
                SimpleHeader::Custom(String::from("TypeSafe-Danger-Zone-Images")),
                vec![String::from("true")],
            );
        }
        if self.config.danger_zone_long_context {
            headers.insert(
                SimpleHeader::Custom(String::from("TypeSafe-Danger-Zone-Long-Context")),
                vec![String::from("true")],
            );
        }
        headers
    }

    fn build_prepared_request(
        url: &str,
        headers: SimpleHeaders,
        body: &str,
    ) -> DecisionResult<PreparedRequest> {
        let mut builder = PreparedRequestBuilder::new(SimpleMethod::POST, url)
            .map_err(|err| DecisionError::Validation(format!("Invalid Qwen Jev URL: {err}")))?;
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
impl DecisionModel for QwenJevModel {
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
        Some(QwenJevProvider::provider_descriptor())
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(empty_usage_report())
    }

    #[tracing::instrument(
        skip(self, request),
        fields(
            provider = QWEN_JEV_PROVIDER_ID,
            model = %self.model_name,
            question_count = request.questions.len(),
            asset_count = request.assets.len()
        )
    )]
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        if let Some(token) = self.api_token.as_ref() {
            if token.expose().trim().is_empty() {
                return Err(DecisionError::MissingCredentials(
                    "Qwen Jev API key must not be blank".to_string(),
                ));
            }
        }

        request.validate(&self.config.limits)?;

        let wire_req = build_wire_request(&self.model_name, &request, &self.config.limits)?;
        let body = serde_json::to_string(&wire_req).map_err(|err| {
            DecisionError::Validation(format!("Failed to serialize Qwen Jev request: {err}"))
        })?;
        if body.len() > self.config.limits.max_request_body_bytes {
            return Err(DecisionError::Validation(format!(
                "serialized Qwen Jev request size {} exceeds max_request_body_bytes {}",
                body.len(),
                self.config.limits.max_request_body_bytes
            )));
        }

        let client = self.client.as_ref().ok_or_else(|| {
            DecisionError::Transport("HTTP client not initialized on QwenJevModel".to_string())
        })?;

        let requires_images = request.requires_image_mode();
        let headers = self.build_headers(self.api_token.as_ref(), requires_images);
        let url = self.config.full_endpoint_url();
        let prepared = Self::build_prepared_request(&url, headers, &body)?;

        let _ = &self.ctx;
        tracing::debug!(
            provider = QWEN_JEV_PROVIDER_ID,
            model = %self.model_name,
            requires_images,
            payload_bytes = body.len(),
            "sending Qwen Jev HTTP decision request"
        );

        let response = client.send_async(prepared).await.map_err(|err| {
            let msg = err.to_string();
            let lower = msg.to_ascii_lowercase();
            if lower.contains("timeout") || lower.contains("timed out") {
                tracing::warn!(
                    provider = QWEN_JEV_PROVIDER_ID,
                    error = %msg,
                    "Qwen Jev request timed out"
                );
                DecisionError::Timeout(msg)
            } else {
                tracing::error!(
                    provider = QWEN_JEV_PROVIDER_ID,
                    error = %msg,
                    "Qwen Jev transport error"
                );
                DecisionError::Transport(msg)
            }
        })?;

        let (status, _resp_headers, resp_body) = response.into_async_parts();
        let status_usize: usize = status.into();
        let status_code = u16::try_from(status_usize).unwrap_or(u16::MAX);

        if !(200..=299).contains(&status_code) {
            let capped =
                collect_bytes_bounded(resp_body, self.config.limits.max_error_body_bytes).await;
            let body_text = String::from_utf8_lossy(&capped).into_owned();
            if status_code == 401 || status_code == 403 {
                tracing::warn!(
                    provider = QWEN_JEV_PROVIDER_ID,
                    status = status_code,
                    "Qwen Jev authentication rejected"
                );
                return Err(DecisionError::Authentication {
                    status: status_code,
                    body: body_text,
                });
            }
            tracing::warn!(
                provider = QWEN_JEV_PROVIDER_ID,
                status = status_code,
                body_bytes = capped.len(),
                "Qwen Jev remote HTTP error"
            );
            return Err(DecisionError::RemoteHttp {
                status: status_code,
                body: body_text,
            });
        }

        let limit = self.config.limits.max_response_body_bytes;
        let bytes = collect_bytes_bounded(resp_body, limit.saturating_add(1)).await;
        if bytes.len() > limit {
            tracing::warn!(
                provider = QWEN_JEV_PROVIDER_ID,
                limit,
                "Qwen Jev success response exceeded max_response_body_bytes"
            );
            return Err(DecisionError::ResponseTooLarge { limit });
        }

        let wire_resp: WireQwenJevResponse = serde_json::from_slice(&bytes).map_err(|err| {
            DecisionError::ResponseIntegrity(format!("malformed Qwen Jev JSON response: {err}"))
        })?;
        let domain_resp = wire_resp.into_domain();
        domain_resp.validate_against(&request, &self.config.limits)?;

        tracing::info!(
            provider = QWEN_JEV_PROVIDER_ID,
            model = %domain_resp.model,
            answer_count = domain_resp.answers.len(),
            "completed Qwen Jev HTTP decision evaluation"
        );
        Ok(domain_resp)
    }
}

// ============================================================================
// Private Wire DTOs
// ============================================================================

#[derive(Serialize)]
struct WireQwenJevRequest {
    model: String,
    state: serde_json::Value,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    assets: BTreeMap<String, WireQwenJevAsset>,
    questions: BTreeMap<String, WireQwenJevQuestion>,
}

#[derive(Serialize)]
struct WireQwenJevAsset {
    #[serde(rename = "type")]
    asset_type: &'static str,
    format: String,
    data_base64: String,
}

#[derive(Serialize)]
struct WireQwenNoulCriteria {
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    true_criterion: Option<String>,
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    false_criterion: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WireQwenJevQuestion {
    Noul {
        instructions: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<WireQwenNoulCriteria>,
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

fn build_wire_request(
    model_name: &str,
    request: &DecisionRequest,
    limits: &DecisionProviderLimits,
) -> DecisionResult<WireQwenJevRequest> {
    let state = match &request.state {
        DecisionState::Text(text) => serde_json::Value::String(text.clone()),
        DecisionState::Structured(value) => value.clone(),
    };

    let mut assets = BTreeMap::new();
    for (key, asset) in &request.assets {
        let encoded = asset.data.to_base64_checked(limits.max_asset_bytes)?;
        assets.insert(
            key.clone(),
            WireQwenJevAsset {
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
                    Some(WireQwenNoulCriteria {
                        true_criterion: true_criterion.clone(),
                        false_criterion: false_criterion.clone(),
                    })
                };
                WireQwenJevQuestion::Noul {
                    instructions: instructions.clone(),
                    criteria,
                }
            }
            DecisionQuestion::Choice {
                instructions,
                criteria,
            } => WireQwenJevQuestion::Choice {
                instructions: instructions.clone(),
                criteria: criteria.clone(),
            },
            DecisionQuestion::Score {
                instructions,
                criteria,
            } => WireQwenJevQuestion::Score {
                instructions: instructions.clone(),
                criteria: criteria.clone(),
            },
            DecisionQuestion::Box { instructions } => WireQwenJevQuestion::Box {
                instructions: instructions.clone(),
            },
        };
        questions.insert(key.clone(), wire_q);
    }

    Ok(WireQwenJevRequest {
        model: model_name.to_string(),
        state,
        assets,
        questions,
    })
}

#[derive(Deserialize)]
struct WireQwenJevResponse {
    model: String,
    answers: BTreeMap<String, WireQwenJevAnswer>,
    #[serde(default)]
    usage: Option<WireQwenJevUsage>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WireQwenJevAnswer {
    Noul {
        #[serde(rename = "noul", alias = "probability")]
        probability: f64,
    },
    Choice {
        choice: String,
        confidence: f64,
        probabilities: BTreeMap<String, f64>,
    },
    Score {
        score: f64,
        confidence: f64,
        legend: BTreeMap<String, String>,
        probabilities: BTreeMap<String, f64>,
    },
    Box {
        #[serde(rename = "box", alias = "bbox")]
        bbox: DecisionBox,
        #[serde(default)]
        confidence: Option<f64>,
    },
}

#[derive(Default, Deserialize)]
#[allow(clippy::struct_field_names)]
struct WireQwenJevUsage {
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

impl WireQwenJevResponse {
    #[allow(clippy::cast_precision_loss)]
    fn into_domain(self) -> DecisionResponse {
        let answers = self
            .answers
            .into_iter()
            .map(|(k, v)| {
                let answer = match v {
                    WireQwenJevAnswer::Noul { probability } => DecisionAnswer::Noul { probability },
                    WireQwenJevAnswer::Choice {
                        choice,
                        confidence,
                        probabilities,
                    } => DecisionAnswer::Choice {
                        choice,
                        confidence,
                        probabilities,
                    },
                    WireQwenJevAnswer::Score {
                        score,
                        confidence,
                        legend,
                        probabilities,
                    } => DecisionAnswer::Score {
                        score,
                        confidence,
                        legend,
                        probabilities,
                    },
                    WireQwenJevAnswer::Box { bbox, confidence } => {
                        DecisionAnswer::Box { bbox, confidence }
                    }
                };
                (k, answer)
            })
            .collect();

        let raw_usage = self.usage.unwrap_or_default();
        let input = raw_usage.input_tokens.unwrap_or(0) as f64;
        let output = raw_usage.output_tokens.unwrap_or(0) as f64;
        let cache_read = raw_usage.cache_read_tokens.unwrap_or(0) as f64;
        let cache_write = raw_usage.cache_write_tokens.unwrap_or(0) as f64;
        let total_tokens = match raw_usage.total_tokens {
            Some(total) if total > 0 => total as f64,
            _ if input > 0.0 || output > 0.0 => input + output,
            _ => 0.0,
        };

        DecisionResponse {
            model: self.model,
            answers,
            usage: UsageReport {
                input,
                output,
                cache_read,
                cache_write,
                total_tokens,
                cost: UsageCosting::zero(CostStatus::Unknown),
            },
        }
    }
}
