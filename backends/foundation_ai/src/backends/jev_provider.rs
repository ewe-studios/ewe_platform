//! `TypeSafe` Artificial Intelligence (AI) Jev decision provider.
//!
//! Calls `POST {base_url}/v1/systemone` over `foundation_netio`'s `DynNetClient`.
//! Keeps wire serialization types private and validates all requests and responses.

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

/// Default `TypeSafe` AI Jev base URL.
pub const JEV_DEFAULT_BASE_URL: &str = "https://api.typesafe.ai";

/// Provider identifier for `TypeSafe` AI Jev.
pub const JEV_PROVIDER_ID: &str = "typesafe-jev";

/// Default `TypeSafe` AI Jev decision model identifier.
pub const JEV_DEFAULT_MODEL: &str = "jev-latest";

/// Default `TypeSafe` AI Jev decision models served by [`JevDecisionProvider`].
pub const JEV_DEFAULT_MODELS: &[&str] = &[
    JEV_DEFAULT_MODEL,
    "jev-1.14.0",
    "jev-1.13.0",
    "jev-preview",
    "jev-1",
];

// ============================================================================
// Configuration
// ============================================================================

/// Configuration for [`JevDecisionProvider`].
pub struct JevConfig {
    /// Base endpoint URL (for example `https://api.typesafe.ai`).
    pub base_url: String,
    /// Optional Bearer API key for `TypeSafe` AI Jev.
    pub api_key: Option<String>,
    /// Configurable timeouts, byte limits, and probability sum tolerance.
    pub limits: DecisionProviderLimits,
    /// Enable the `TypeSafe-Danger-Zone-Long-Context: true` header when true.
    pub danger_zone_long_context: bool,
    /// Supported decision model identifiers served by this provider.
    pub models: Vec<String>,
    /// Cached `AuthCredential` backing [`AuthProvider::auth`].
    auth_credential: Option<AuthCredential>,
}

impl Clone for JevConfig {
    fn clone(&self) -> Self {
        Self {
            base_url: self.base_url.clone(),
            api_key: self.api_key.clone(),
            limits: self.limits.clone(),
            danger_zone_long_context: self.danger_zone_long_context,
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

impl fmt::Debug for JevConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JevConfig")
            .field("base_url", &self.base_url)
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("limits", &self.limits)
            .field("danger_zone_long_context", &self.danger_zone_long_context)
            .field("models", &self.models)
            .finish_non_exhaustive()
    }
}

impl Default for JevConfig {
    fn default() -> Self {
        Self {
            base_url: String::from(JEV_DEFAULT_BASE_URL),
            api_key: None,
            limits: DecisionProviderLimits::default(),
            danger_zone_long_context: false,
            models: JEV_DEFAULT_MODELS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            auth_credential: None,
        }
    }
}

impl JevConfig {
    /// Create a default Jev configuration.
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

    /// Set the Bearer API key.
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

    /// Override the list of served decision model identifiers.
    #[must_use]
    pub fn with_models(mut self, models: Vec<String>) -> Self {
        self.models = models;
        self
    }

    /// Validate endpoint URL and configured limits.
    pub fn validate(&self) -> DecisionResult<()> {
        validate_endpoint_url(&self.base_url)?;
        self.limits.validate()?;
        if self.models.is_empty() || self.models.iter().any(|m| m.trim().is_empty()) {
            return Err(DecisionError::Validation(
                "JevConfig models must contain at least one non-blank model identifier".to_string(),
            ));
        }
        Ok(())
    }

    fn resolve_token(&self) -> DecisionResult<Option<ConfidentialText>> {
        if let Some(cred) = self.auth() {
            return extract_token_from_credential(cred).map(Some);
        }
        if let Some(key) = &self.api_key {
            if key.trim().is_empty() {
                return Ok(None);
            }
            return Ok(Some(ConfidentialText::new(key.clone())));
        }
        Ok(None)
    }
}

impl AuthProvider for JevConfig {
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
                "TypeSafe Jev requires SecretOnly, ClientSecret, or OAuth credentials".to_string(),
            ))
        }
    }
}

fn validate_endpoint_url(base_url: &str) -> DecisionResult<()> {
    let trimmed = base_url.trim();
    if trimmed.is_empty() {
        return Err(DecisionError::Validation(
            "Jev endpoint base_url must not be empty".to_string(),
        ));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(DecisionError::Validation(
            "Jev endpoint base_url must not contain whitespace".to_string(),
        ));
    }
    let remainder = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| {
            DecisionError::Validation(
                "Jev endpoint base_url must use http:// or https://".to_string(),
            )
        })?;
    let host_part = remainder.split('/').next().unwrap_or("");
    if host_part.is_empty() || host_part.starts_with(':') {
        return Err(DecisionError::Validation(
            "Jev endpoint base_url must include a valid host".to_string(),
        ));
    }
    let probe_url = format!("{}/v1/systemone", trimmed.trim_end_matches('/'));
    PreparedRequestBuilder::new(SimpleMethod::POST, &probe_url).map_err(|err| {
        DecisionError::Validation(format!("Jev endpoint base_url is malformed: {err}"))
    })?;
    Ok(())
}

// ============================================================================
// Provider
// ============================================================================

/// `TypeSafe` AI Jev provider implementing [`DecisionProvider`].
pub struct JevDecisionProvider {
    ctx: Ctx,
    config: JevConfig,
    api_token: Option<ConfidentialText>,
    client: Option<DynNetClient>,
}

impl fmt::Debug for JevDecisionProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JevDecisionProvider")
            .field("config", &self.config)
            .field("has_token", &self.api_token.is_some())
            .field("has_client", &self.client.is_some())
            .finish_non_exhaustive()
    }
}

impl JevDecisionProvider {
    /// Create a provider with default configuration and injected runtime context.
    #[must_use]
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            config: JevConfig::default(),
            api_token: None,
            client: None,
        }
    }

    /// Create a provider with explicit configuration and injected runtime context.
    #[must_use]
    pub fn with_config(config: JevConfig, ctx: Ctx) -> Self {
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
            config: JevConfig::default(),
            api_token: None,
            client: Some(client),
        }
    }

    /// Create a provider with both an injected network client and explicit configuration.
    #[must_use]
    pub fn with_http_client_and_config(client: DynNetClient, config: JevConfig, ctx: Ctx) -> Self {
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
            id: JEV_PROVIDER_ID,
            name: "TypeSafe Jev",
            reasoning: false,
            api: ModelAPI::Custom(JEV_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(JEV_PROVIDER_ID.to_string()),
            base_url: Some(JEV_DEFAULT_BASE_URL),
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

impl DecisionProvider for JevDecisionProvider {
    type Config = JevConfig;
    type Model = JevDecisionModel;

    #[tracing::instrument(skip(self, config), fields(provider = JEV_PROVIDER_ID))]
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
            provider = JEV_PROVIDER_ID,
            base_url = %self.config.base_url,
            model_count = self.config.models.len(),
            "initialized TypeSafe Jev decision provider"
        );
        Ok(self)
    }

    #[tracing::instrument(skip(self), fields(provider = JEV_PROVIDER_ID))]
    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(Self::provider_descriptor())
    }

    #[tracing::instrument(skip(self), fields(provider = JEV_PROVIDER_ID, model = %model_id.name()))]
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(JevDecisionModel {
            ctx: self.ctx.clone(),
            config: self.config.clone(),
            model_id,
            model_name,
            api_token: self.api_token.clone(),
            client: self.client.clone(),
        })
    }

    #[tracing::instrument(skip(self), fields(provider = JEV_PROVIDER_ID, model = %model_spec.name))]
    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    #[tracing::instrument(skip(self), fields(provider = JEV_PROVIDER_ID, model = %model_id.name()))]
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

    #[tracing::instrument(skip(self), fields(provider = JEV_PROVIDER_ID))]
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

/// `TypeSafe` AI Jev decision model implementing [`DecisionModel`].
pub struct JevDecisionModel {
    ctx: Ctx,
    config: JevConfig,
    model_id: ModelId,
    model_name: String,
    api_token: Option<ConfidentialText>,
    client: Option<DynNetClient>,
}

impl fmt::Debug for JevDecisionModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JevDecisionModel")
            .field("model_name", &self.model_name)
            .field("config", &self.config)
            .field("has_token", &self.api_token.is_some())
            .finish_non_exhaustive()
    }
}

impl JevDecisionModel {
    fn endpoint_url(&self) -> String {
        format!(
            "{}/v1/systemone",
            self.config.base_url.trim_end_matches('/')
        )
    }

    fn build_headers(&self, token: &ConfidentialText, requires_images: bool) -> SimpleHeaders {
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
            .map_err(|err| DecisionError::Validation(format!("Invalid Jev URL: {err}")))?;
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
impl DecisionModel for JevDecisionModel {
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
        Some(JevDecisionProvider::provider_descriptor())
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(empty_usage_report())
    }

    #[tracing::instrument(
        skip(self, request),
        fields(
            provider = JEV_PROVIDER_ID,
            model = %self.model_name,
            question_count = request.questions.len(),
            asset_count = request.assets.len()
        )
    )]
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        // 1. Validate credentials and request locally before any network call.
        let token = self.api_token.as_ref().ok_or_else(|| {
            tracing::warn!(
                provider = JEV_PROVIDER_ID,
                model = %self.model_name,
                "rejecting decision request due to missing credentials"
            );
            DecisionError::MissingCredentials(
                "TypeSafe Jev API key is required for decision evaluation".to_string(),
            )
        })?;
        if token.expose().trim().is_empty() {
            return Err(DecisionError::MissingCredentials(
                "TypeSafe Jev API key must not be blank".to_string(),
            ));
        }

        request.validate(&self.config.limits)?;

        // 2. Build wire payload and enforce max_request_body_bytes before sending.
        let wire_req = build_wire_request(&self.model_name, &request, &self.config.limits)?;
        let body = serde_json::to_string(&wire_req).map_err(|err| {
            DecisionError::Validation(format!("Failed to serialize Jev request: {err}"))
        })?;
        if body.len() > self.config.limits.max_request_body_bytes {
            return Err(DecisionError::Validation(format!(
                "serialized Jev request size {} exceeds max_request_body_bytes {}",
                body.len(),
                self.config.limits.max_request_body_bytes
            )));
        }

        let client = self.client.as_ref().ok_or_else(|| {
            DecisionError::Transport("HTTP client not initialized on JevDecisionModel".to_string())
        })?;

        let requires_images = request.requires_image_mode();
        let headers = self.build_headers(token, requires_images);
        let url = self.endpoint_url();
        let prepared = Self::build_prepared_request(&url, headers, &body)?;

        let _ = &self.ctx;
        tracing::debug!(
            provider = JEV_PROVIDER_ID,
            model = %self.model_name,
            requires_images,
            payload_bytes = body.len(),
            "sending TypeSafe Jev decision request"
        );

        // 3. Single-shot remote HTTP call.
        let response = client.send_async(prepared).await.map_err(|err| {
            let msg = err.to_string();
            let lower = msg.to_ascii_lowercase();
            if lower.contains("timeout") || lower.contains("timed out") {
                tracing::warn!(provider = JEV_PROVIDER_ID, error = %msg, "Jev request timed out");
                DecisionError::Timeout(msg)
            } else {
                tracing::error!(provider = JEV_PROVIDER_ID, error = %msg, "Jev transport error");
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
                    provider = JEV_PROVIDER_ID,
                    status = status_code,
                    "Jev authentication rejected"
                );
                return Err(DecisionError::Authentication {
                    status: status_code,
                    body: body_text,
                });
            }
            tracing::warn!(
                provider = JEV_PROVIDER_ID,
                status = status_code,
                body_bytes = capped.len(),
                "Jev remote HTTP error"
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
                provider = JEV_PROVIDER_ID,
                limit,
                "Jev success response exceeded max_response_body_bytes"
            );
            return Err(DecisionError::ResponseTooLarge { limit });
        }

        // 6. Parse wire JSON and validate strict response integrity.
        let wire_resp: WireJevResponse = serde_json::from_slice(&bytes).map_err(|err| {
            DecisionError::ResponseIntegrity(format!("malformed Jev JSON response: {err}"))
        })?;
        let domain_resp = wire_resp.into_domain();
        domain_resp.validate_against(&request, &self.config.limits)?;

        tracing::info!(
            provider = JEV_PROVIDER_ID,
            model = %domain_resp.model,
            answer_count = domain_resp.answers.len(),
            "completed TypeSafe Jev decision evaluation"
        );
        Ok(domain_resp)
    }
}

// ============================================================================
// Private Wire DTOs for `POST /v1/systemone`
// ============================================================================

#[derive(Serialize)]
struct WireJevRequest {
    model: String,
    state: serde_json::Value,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    assets: BTreeMap<String, WireJevAsset>,
    questions: BTreeMap<String, WireJevQuestion>,
}

#[derive(Serialize)]
struct WireJevAsset {
    #[serde(rename = "type")]
    asset_type: &'static str,
    format: String,
    data_base64: String,
}

#[derive(Serialize)]
struct WireNoulCriteria {
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    true_criterion: Option<String>,
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    false_criterion: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WireJevQuestion {
    Noul {
        instructions: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<WireNoulCriteria>,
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
) -> DecisionResult<WireJevRequest> {
    let state = match &request.state {
        DecisionState::Text(text) => serde_json::Value::String(text.clone()),
        DecisionState::Structured(value) => value.clone(),
    };

    let mut assets = BTreeMap::new();
    for (key, asset) in &request.assets {
        let encoded = asset.data.to_base64_checked(limits.max_asset_bytes)?;
        assets.insert(
            key.clone(),
            WireJevAsset {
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
                    Some(WireNoulCriteria {
                        true_criterion: true_criterion.clone(),
                        false_criterion: false_criterion.clone(),
                    })
                };
                WireJevQuestion::Noul {
                    instructions: instructions.clone(),
                    criteria,
                }
            }
            DecisionQuestion::Choice {
                instructions,
                criteria,
            } => WireJevQuestion::Choice {
                instructions: instructions.clone(),
                criteria: criteria.clone(),
            },
            DecisionQuestion::Score {
                instructions,
                criteria,
            } => WireJevQuestion::Score {
                instructions: instructions.clone(),
                criteria: criteria.clone(),
            },
            DecisionQuestion::Box { instructions } => WireJevQuestion::Box {
                instructions: instructions.clone(),
            },
        };
        questions.insert(key.clone(), wire_q);
    }

    Ok(WireJevRequest {
        model: model_name.to_string(),
        state,
        assets,
        questions,
    })
}

#[derive(Deserialize)]
struct WireJevResponse {
    model: String,
    answers: BTreeMap<String, WireJevAnswer>,
    #[serde(default)]
    usage: Option<WireJevUsage>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WireJevAnswer {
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
struct WireJevUsage {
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

impl WireJevResponse {
    #[allow(clippy::cast_precision_loss)]
    fn into_domain(self) -> DecisionResponse {
        let answers = self
            .answers
            .into_iter()
            .map(|(k, v)| {
                let answer = match v {
                    WireJevAnswer::Noul { probability } => DecisionAnswer::Noul { probability },
                    WireJevAnswer::Choice {
                        choice,
                        confidence,
                        probabilities,
                    } => DecisionAnswer::Choice {
                        choice,
                        confidence,
                        probabilities,
                    },
                    WireJevAnswer::Score {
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
                    WireJevAnswer::Box { bbox, confidence } => {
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

        let usage = UsageReport {
            input,
            output,
            cache_read,
            cache_write,
            total_tokens,
            cost: UsageCosting::zero(CostStatus::Actual),
        };

        DecisionResponse {
            model: self.model,
            answers,
            usage,
        }
    }
}
