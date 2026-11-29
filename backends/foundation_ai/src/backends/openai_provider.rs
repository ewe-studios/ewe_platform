//! OpenAI-compatible HTTP provider for connecting to `OpenAI`, llama.cpp server,
//! vLLM, `Ollama`, `OpenRouter`, and any `OpenAI`-compatible endpoint.
//!
//! Uses `foundation_netio`'s `DynNetClient` (the native client, or the fetch
//! client on wasm32) for HTTP I/O with
//! Valtron `TaskIterator`/`StreamIterator` patterns — no tokio, no async-trait.
// The provider path still mints message ids with the global generator, so a
// DST run does not repeat them here. Issue #677 injects `Env` into the provider
// constructors and removes this allowance.
#![allow(clippy::disallowed_methods)]

use foundation_compact::SendWrapper;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::backends::backend_utils::{
    capped_error_body, empty_usage_report, flatten_tools, model_id_to_string, prepared_request,
    sleep, tool_arguments_from_str,
};
use derive_more::From;
use foundation_auth::{AuthCredential, ConfidentialText};
use foundation_context::Ctx;
use foundation_core::valtron::{sleep_async, Stream, StreamSpread};
use foundation_errstacks::ErrorTrace;
use foundation_netio::event_source::{Event, ParseResult};
use foundation_netio::shared::client::{
    body_reader::{collect_bytes_bounded, collect_string_async, collect_strings_from_send_safe},
    http_client::{BoxedSseIterator, SseProgress},
    request::PreparedRequest,
};
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders, SimpleMethod};
use foundation_netio::DynNetClient;
#[cfg(not(target_family = "wasm"))]
use foundation_netio::HttpClientBuilder;
use serde::{Deserialize, Serialize};

use crate::backends::model_info::{self, ModelInfoCache};
use crate::costing::{calculate_cost, CostAccumulator};
use crate::errors::{GenerationError, GenerationResult, ModelProviderErrors, ModelProviderResult};
use crate::types::base_types::{
    AuthProvider, CostStatus, ExtractResult, Messages, Model, ModelId, ModelInteraction,
    ModelOutput, ModelParams, ModelProvider, ModelProviderDescriptor, ModelProviders, ModelSpec,
    ModelState, ModelStreamBox, ModelUsageCosting, StopReason, TextContent, Tool, ToolCallingError,
    ToolFormatter, UsageCosting, UsageReport,
};

/// `OpenRouter`'s OpenAI-compatible API base URL.
///
/// Without the version segment: [`OpenAIConfig::build_url`] appends
/// `api_version` (`v1`), giving `https://openrouter.ai/api/v1/chat/completions`.
pub const OPENROUTER_BASE_URL: &str = "https://openrouter.ai/api";

// ============================================================================
// OpenAI Configuration
// ============================================================================

/// Configuration for the `OpenAI` provider.
#[derive(Debug)]
pub struct OpenAIConfig {
    pub base_url: String,
    pub api_version: String,
    pub timeout_secs: u64,
    pub max_retries: u32,
    /// At most this many bytes of a non-2xx response body are read to form the
    /// error message. Default is 64 KiB, the error-drain limit Go `net/http`
    /// uses before it closes a response body it will not use.
    pub max_error_body: usize,
    pub proxy_url: Option<String>,
    pub streaming: bool,
    pub auth: Option<AuthCredential>,
}

impl Default for OpenAIConfig {
    fn default() -> Self {
        Self {
            base_url: String::from("https://api.openai.com"),
            api_version: String::from("v1"),
            timeout_secs: 30,
            max_retries: 3,
            max_error_body: 64 * 1024,
            proxy_url: None,
            streaming: true,
            auth: None,
        }
    }
}

impl OpenAIConfig {
    /// A config authenticated with an API key (`AuthCredential::SecretOnly`).
    #[must_use]
    pub fn api_key(key: impl Into<String>) -> Self {
        Self::new().with_auth(AuthCredential::SecretOnly(ConfidentialText::new(
            key.into(),
        )))
    }

    /// [`api_key`](Self::api_key) from the `OPENAI_API_KEY` environment variable.
    ///
    /// # Errors
    /// [`std::env::VarError`] when `OPENAI_API_KEY` is unset or not unicode.
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self::api_key(std::env::var("OPENAI_API_KEY")?))
    }

    /// A config for `OpenRouter` (OpenAI-compatible) with the given API key.
    #[must_use]
    pub fn openrouter(key: impl Into<String>) -> Self {
        Self::api_key(key).with_base_url(OPENROUTER_BASE_URL)
    }

    /// [`openrouter`](Self::openrouter) from the `OPENROUTER_API_KEY`
    /// environment variable.
    ///
    /// # Errors
    /// [`std::env::VarError`] when `OPENROUTER_API_KEY` is unset or not unicode.
    pub fn openrouter_from_env() -> Result<Self, std::env::VarError> {
        Ok(Self::openrouter(std::env::var("OPENROUTER_API_KEY")?))
    }

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    #[must_use]
    pub fn with_api_version(mut self, version: impl Into<String>) -> Self {
        self.api_version = version.into();
        self
    }

    #[must_use]
    pub fn with_timeout_secs(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    #[must_use]
    pub fn with_max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    #[must_use]
    pub fn with_max_error_body(mut self, bytes: usize) -> Self {
        self.max_error_body = bytes;
        self
    }

    #[must_use]
    pub fn with_proxy_url(mut self, url: impl Into<String>) -> Self {
        self.proxy_url = Some(url.into());
        self
    }

    #[must_use]
    pub fn with_streaming(mut self, enabled: bool) -> Self {
        self.streaming = enabled;
        self
    }

    #[must_use]
    pub fn with_auth(mut self, auth: AuthCredential) -> Self {
        self.auth = Some(auth);
        self
    }

    /// Build a full URL for an API endpoint.
    #[must_use]
    pub fn build_url(&self, endpoint: &str) -> String {
        format!(
            "{}/{}/{}",
            self.base_url.trim_end_matches('/'),
            self.api_version,
            endpoint.trim_start_matches('/')
        )
    }
}

impl Clone for OpenAIConfig {
    fn clone(&self) -> Self {
        Self {
            base_url: self.base_url.clone(),
            api_version: self.api_version.clone(),
            timeout_secs: self.timeout_secs,
            max_retries: self.max_retries,
            max_error_body: self.max_error_body,
            proxy_url: self.proxy_url.clone(),
            streaming: self.streaming,
            auth: None,
        }
    }
}

impl crate::types::base_types::AuthProvider for OpenAIConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        self.auth.as_ref()
    }
}

impl OpenAIProvider {
    fn build_url(&self, endpoint: &str) -> String {
        self.config.build_url(endpoint)
    }
}

// ============================================================================
// OpenAI Provider
// ============================================================================

/// OpenAI-compatible HTTP provider implementing [`ModelProvider`].
pub struct OpenAIProvider {
    config: OpenAIConfig,
    api_key: Option<ConfidentialText>,
    http_client: Option<DynNetClient>,
    models_cache: ModelInfoCache,
    /// The context. Every message this provider emits reads its clock from it.
    ctx: Ctx,
}

impl OpenAIProvider {
    #[must_use]
    pub fn new(ctx: Ctx) -> Self {
        Self {
            config: OpenAIConfig::default(),
            api_key: None,
            http_client: None,
            models_cache: model_info::new_cache(),
            ctx,
        }
    }

    /// A provider authenticated with an API key: shorthand for
    /// `with_config(OpenAIConfig::api_key(key))`.
    #[must_use]
    pub fn api_key(key: impl Into<String>, ctx: Ctx) -> Self {
        Self::with_config(OpenAIConfig::api_key(key), ctx)
    }

    #[must_use]
    pub fn with_config(config: OpenAIConfig, ctx: Ctx) -> Self {
        Self {
            config,
            api_key: None,
            http_client: None,
            models_cache: model_info::new_cache(),
            ctx,
        }
    }

    /// A provider that sends its requests through `client` (a shared client,
    /// or a test client). Without it, `create` builds the default native
    /// client with `HttpClientBuilder` on native targets; on wasm32 the caller
    /// gives the client (`HttpClientBuilder::new().build()` is the fetch client).
    #[must_use]
    pub fn with_http_client(client: DynNetClient, ctx: Ctx) -> Self {
        Self {
            config: OpenAIConfig::default(),
            api_key: None,
            http_client: Some(client),
            models_cache: model_info::new_cache(),
            ctx,
        }
    }

    /// [`Self::with_http_client`] with a config.
    #[must_use]
    pub fn with_http_client_and_config(
        client: DynNetClient,
        config: OpenAIConfig,
        ctx: Ctx,
    ) -> Self {
        Self {
            config,
            api_key: None,
            http_client: Some(client),
            models_cache: model_info::new_cache(),
            ctx,
        }
    }

    fn auth_headers(&self) -> SimpleHeaders {
        let mut headers = SimpleHeaders::new();
        if let Some(key) = &self.api_key {
            headers.insert(
                SimpleHeader::AUTHORIZATION,
                vec![format!("Bearer {}", key.expose())],
            );
        }
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![String::from("application/json")],
        );
        headers
    }

    /// Build a JSON request for `url`.
    ///
    /// An empty `body` means there is no payload, which for this API is always a
    /// read (`GET /v1/models/{id}`), so the method follows the body. Sending
    /// those as `POST` with `content-length: 0` made the vendor answer 404 — and
    /// because the caller falls back to synthesised model info on any error, the
    /// lookup silently never succeeded.
    fn build_prepared_request(&self, url: &str, body: &str) -> GenerationResult<PreparedRequest> {
        let mut headers = self.auth_headers();
        headers.insert(SimpleHeader::ACCEPT, vec![String::from("application/json")]);
        let method = if body.is_empty() {
            SimpleMethod::GET
        } else {
            SimpleMethod::POST
        };
        prepared_request(method, url, headers, body)
    }

    /// Execute a non-streaming HTTP request with retry on 429/5xx errors.
    fn execute_request<T: for<'de> Deserialize<'de> + Send>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<T> {
        let mut attempt = 0;
        let max_retries = self.config.max_retries;

        loop {
            let result = self.do_request::<T>(url, body)?;
            match result {
                Ok(value) => return Ok(value),
                Err((status, retry_after, msg)) => {
                    if attempt >= max_retries || !is_retryable_status(status) {
                        return Err(GenerationError::Backend(msg));
                    }
                    let delay = retry_after.unwrap_or_else(|| exponential_backoff(attempt));
                    attempt += 1;
                    sleep(Duration::from_secs(delay));
                }
            }
        }
    }

    /// Perform a single HTTP request attempt and parse the JSON response.
    /// Returns `Err((status, retry_after, message))` on HTTP errors.
    #[allow(clippy::type_complexity, clippy::cast_possible_truncation)]
    fn do_request<T: for<'de> Deserialize<'de> + Send>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<Result<T, (u16, Option<u64>, String)>> {
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_prepared_request(url, body)?;
        let response = client
            .send(req)
            .map_err(|e| GenerationError::Backend(format!("Request failed: {e}")))?;

        let (status, headers, body) = response.into_parts();
        let status_code: usize = status.into();

        if !(200..=299).contains(&status_code) {
            // Status first: only the error message is needed, so the body read
            // stops at the configured cap instead of buffering the whole reply.
            let body_text = capped_error_body(body, self.config.max_error_body);
            let retry_after = extract_retry_after(&headers);
            let detail = parse_openai_error(&body_text).unwrap_or_else(|| body_text.clone());
            let msg = format_http_error(status_code, &detail);
            return Ok(Err((status_code as u16, retry_after, msg)));
        }

        let body_text = collect_strings_from_send_safe(body)
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))?;

        serde_json::from_str(&body_text)
            .map(|v| Ok(v))
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))
    }
}

impl OpenAIProvider {
    /// Placeholder metadata used when `models/{name}` cannot be (or is not)
    /// fetched. The lookup is best-effort: nothing downstream needs more than
    /// the model id, so a failed lookup has always fallen back to this.
    fn fallback_model_info(model_name: &str) -> OpenAIModelInfo {
        model_info::placeholder(model_name, "")
    }

    /// The `GET models/{name}` request for [`Self::fetch_model_info`].
    fn model_info_request(&self, model_name: &str) -> GenerationResult<PreparedRequest> {
        let url = self.build_url(&format!("models/{model_name}"));
        self.build_prepared_request(&url, "")
    }

    /// Fetch a model's metadata (`GET models/{name}`) without blocking.
    ///
    /// Uses [`HttpClient::send_async`], so on wasm it yields to the JS event loop
    /// while the `fetch` is in flight. On success the result also replaces the
    /// cached entry, so later [`ModelProvider::get_model`] calls and
    /// [`OpenAIModel::info`] see it.
    ///
    /// # Errors
    ///
    /// Returns an error when no HTTP client is configured, the request fails, the
    /// vendor answers with a non-2xx status, or the body is not a model object.
    pub async fn fetch_model_info(&self, model_name: &str) -> GenerationResult<OpenAIModelInfo> {
        let client = self
            .http_client
            .clone()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;
        let req = self.model_info_request(model_name)?;
        let info = fetch_model_info_with(client, req, self.config.max_error_body).await?;
        model_info::store(&self.models_cache, model_name, info.clone());
        Ok(info)
    }

    /// Placeholder metadata now; the `GET models/{name}` lookup runs in the
    /// background ([`model_info::spawn_lookup`]) and replaces it in the shared
    /// cache, which [`OpenAIModel::info`] reads. `get_model` therefore never
    /// blocks on the network, on any target.
    fn lookup_model_info(&self, model_name: &str) -> OpenAIModelInfo {
        if let Some(client) = self.http_client.clone() {
            match self.model_info_request(model_name) {
                Ok(req) => model_info::spawn_lookup(
                    Arc::clone(&self.models_cache),
                    model_name.to_string(),
                    fetch_model_info_with(client, req, self.config.max_error_body),
                ),
                Err(e) => {
                    tracing::warn!(model = model_name, error = %e, "model metadata lookup not started");
                }
            }
        }
        Self::fallback_model_info(model_name)
    }
}

/// Perform a `GET models/{name}` request over [`HttpClient::send_async`].
///
/// Owns its inputs so it can run as a detached task. The body is a small JSON
/// object needed whole to parse it, so it is read in full after the status check.
async fn fetch_model_info_with(
    client: DynNetClient,
    req: PreparedRequest,
    max_error_body: usize,
) -> GenerationResult<OpenAIModelInfo> {
    model_info::fetch(
        client,
        req,
        parse_openai_error,
        <OpenAIModelInfo as From<OpenAIModelResponse>>::from,
        max_error_body,
    )
    .await
}

impl ModelProvider for OpenAIProvider {
    type Config = OpenAIConfig;
    type Model = OpenAIModel;

    fn create(mut self, config: Option<Self::Config>) -> ModelProviderResult<Self> {
        if let Some(cfg) = config {
            if let Some(cred) = cfg.auth() {
                match &cred {
                    AuthCredential::SecretOnly(key) => {
                        self.api_key = Some(key.clone());
                    }
                    AuthCredential::ClientSecret {
                        client_id: _,
                        client_secret,
                    } => {
                        self.api_key = Some(client_secret.clone());
                    }
                    AuthCredential::OAuth(cred) => {
                        self.api_key = Some(cred.access_token.clone());
                    }
                    AuthCredential::EmailAuth { .. }
                    | AuthCredential::UsernameAndPassword { .. } => {
                        return Err(ModelProviderErrors::NotFound(
                            "OpenAI provider requires SecretOnly, ClientSecret, or OAuth credentials"
                                .into(),
                        ));
                    }
                }
            }
            self.config = cfg;
        }
        // Native only: on wasm the sync `generate` path cannot wait for a
        // `fetch`, so a wasm caller injects its client (`with_http_client`).
        #[cfg(not(target_family = "wasm"))]
        if self.http_client.is_none() {
            self.http_client = Some(HttpClientBuilder::new().build());
        }

        Ok(self)
    }

    fn describe(&self) -> ModelProviderResult<ModelProviderDescriptor> {
        Ok(ModelProviderDescriptor {
            id: "openai",
            name: "OpenAI",
            reasoning: false,
            api: crate::types::base_types::ModelAPI::OpenAICompletions,
            provider: ModelProviders::OPENAI,
            base_url: None,
            inputs: crate::types::base_types::MessageType::TextAndImages,
            cost: crate::types::base_types::ModelUsageCosting {
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
            },
            context_window: 0,
            max_tokens: 0,
        })
    }

    fn get_model(&self, model_id: ModelId) -> ModelProviderResult<Self::Model> {
        let model_name = model_id_to_string(&model_id);

        if !model_info::contains(&self.models_cache, &model_name) {
            let info = self.lookup_model_info(&model_name);
            model_info::store_if_absent(&self.models_cache, &model_name, info);
        }

        Ok(OpenAIModel {
            config: self.config.clone(),
            model_id,
            model_name,
            api_key: self.api_key.clone(),
            http_client: self.http_client.clone(),
            models_cache: Arc::clone(&self.models_cache),
            pricing: self.describe().ok().map_or_default(|d| d.cost),
            cumulative_cost: Arc::new(Mutex::new(CostAccumulator::new())),
            ctx: self.ctx.clone(),
        })
    }

    fn get_model_by_spec(&self, spec: ModelSpec) -> ModelProviderResult<Self::Model> {
        self.get_model(spec.id)
    }

    fn get_one(&self, model_id: ModelId) -> ModelProviderResult<ModelSpec> {
        self.get_all(model_id.clone())?
            .into_iter()
            .next()
            .ok_or_else(|| ModelProviderErrors::NotFound(format!("No model matching {model_id:?}")))
    }

    fn get_all(&self, model_id: ModelId) -> ModelProviderResult<Vec<ModelSpec>> {
        let url = self.build_url("models");
        let response: OpenAIListResponse = self
            .execute_request(&url, "")
            .map_err(|e| ModelProviderErrors::NotFound(e.to_string()))?;

        let filter_pattern = match &model_id {
            ModelId::Name(name, _) => name.to_lowercase(),
            ModelId::Alias(alias, _) => alias.to_lowercase(),
            ModelId::Group(group, _) => group.to_lowercase(),
            ModelId::Architecture(arch, _) => arch.to_lowercase(),
        };

        let specs: Vec<ModelSpec> = response
            .data
            .into_iter()
            .filter(|m| m.id.to_lowercase().contains(&filter_pattern))
            .map(|m| ModelSpec {
                name: m.id.clone(),
                id: ModelId::Name(m.id.clone(), None),
                devices: None,
                model_location: None,
                lora_location: None,
            })
            .collect();

        Ok(specs)
    }
}

// ============================================================================
// OpenAI Model
// ============================================================================

/// A model handle for the `OpenAI` provider implementing [`Model`].
///
/// The `F` type parameter allows customizing the tool formatter. When used
/// natively with `OpenAI` it defaults to `OpenAIFormatter`; when used as a
/// proxy to other endpoints the caller can supply a different formatter.
pub struct OpenAIModel {
    config: OpenAIConfig,
    model_id: ModelId,
    model_name: String,
    api_key: Option<ConfidentialText>,
    http_client: Option<DynNetClient>,
    /// The provider's model-metadata cache, shared so [`OpenAIModel::info`]
    /// reports a lookup that completes after this model was handed out.
    models_cache: ModelInfoCache,
    pricing: ModelUsageCosting,
    cumulative_cost: Arc<Mutex<CostAccumulator>>,
    /// The context. Every message this model emits reads its clock from it.
    ctx: Ctx,
}

impl OpenAIModel {
    /// This model's metadata: the vendor's `models/{name}` answer once a lookup
    /// has completed, otherwise a placeholder carrying just the model id.
    #[must_use]
    pub fn info(&self) -> OpenAIModelInfo {
        model_info::cached_or_placeholder(&self.models_cache, &self.model_name, "")
    }

    fn build_url(&self, endpoint: &str) -> String {
        self.config.build_url(endpoint)
    }

    fn auth_headers(&self) -> SimpleHeaders {
        let mut headers = SimpleHeaders::new();
        if let Some(key) = &self.api_key {
            headers.insert(
                SimpleHeader::AUTHORIZATION,
                vec![format!("Bearer {}", key.expose())],
            );
        }
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![String::from("application/json")],
        );
        headers
    }

    /// Build a JSON request for `url`.
    ///
    /// An empty `body` means there is no payload, which for this API is always a
    /// read (`GET /v1/models/{id}`), so the method follows the body. Sending
    /// those as `POST` with `content-length: 0` made the vendor answer 404 — and
    /// because the caller falls back to synthesised model info on any error, the
    /// lookup silently never succeeded.
    fn build_prepared_request(&self, url: &str, body: &str) -> GenerationResult<PreparedRequest> {
        let mut headers = self.auth_headers();
        headers.insert(SimpleHeader::ACCEPT, vec![String::from("application/json")]);
        let method = if body.is_empty() {
            SimpleMethod::GET
        } else {
            SimpleMethod::POST
        };
        prepared_request(method, url, headers, body)
    }

    fn build_sse_request(&self, url: &str, body: &str) -> GenerationResult<PreparedRequest> {
        let mut headers = self.auth_headers();
        headers.insert(
            SimpleHeader::ACCEPT,
            vec![String::from("text/event-stream")],
        );
        prepared_request(SimpleMethod::POST, url, headers, body)
    }

    /// Execute a non-streaming HTTP request with retry on 429/5xx errors.
    fn execute_request<T: for<'de> Deserialize<'de> + Send>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<T> {
        let mut attempt = 0;
        let max_retries = self.config.max_retries;

        loop {
            let result = self.do_request::<T>(url, body)?;
            match result {
                Ok(value) => return Ok(value),
                Err((status, retry_after, msg)) => {
                    if attempt >= max_retries || !is_retryable_status(status) {
                        return Err(GenerationError::Backend(msg));
                    }
                    let delay = retry_after.unwrap_or_else(|| exponential_backoff(attempt));
                    attempt += 1;
                    sleep(Duration::from_secs(delay));
                }
            }
        }
    }

    #[allow(clippy::type_complexity, clippy::cast_possible_truncation)]
    fn do_request<T: for<'de> Deserialize<'de> + Send>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<Result<T, (u16, Option<u64>, String)>> {
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_prepared_request(url, body)?;
        let response = client
            .send(req)
            .map_err(|e| GenerationError::Backend(format!("Request failed: {e}")))?;

        let (status, headers, body) = response.into_parts();
        let status_code: usize = status.into();

        if !(200..=299).contains(&status_code) {
            // Status first; cap the error body so a huge reply is not buffered.
            let body_text = capped_error_body(body, self.config.max_error_body);
            let retry_after = extract_retry_after(&headers);
            let detail = parse_openai_error(&body_text).unwrap_or_else(|| body_text.clone());
            let msg = format_http_error(status_code, &detail);
            return Ok(Err((status_code as u16, retry_after, msg)));
        }

        let body_text = collect_strings_from_send_safe(body)
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))?;

        serde_json::from_str(&body_text)
            .map(|v| Ok(v))
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))
    }

    /// Async single attempt. Mirrors [`Self::do_request`] over
    /// [`HttpClient::send_async`], so it yields on wasm instead of deadlocking.
    #[allow(clippy::type_complexity, clippy::cast_possible_truncation)]
    async fn do_request_async<T: for<'de> Deserialize<'de> + Send>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<Result<T, (u16, Option<u64>, String)>> {
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_prepared_request(url, body)?;
        let response = client
            .send_async(req)
            .await
            .map_err(|e| GenerationError::Backend(format!("Request failed: {e}")))?;

        let (status, headers, body) = response.into_async_parts();
        let status_code: usize = status.into();

        if !(200..=299).contains(&status_code) {
            // Status first; cap the error body so a huge reply is not buffered.
            let bytes = collect_bytes_bounded(body, self.config.max_error_body).await;
            let body_text = String::from_utf8_lossy(&bytes);
            let retry_after = extract_retry_after(&headers);
            let detail = parse_openai_error(&body_text).unwrap_or_else(|| body_text.into_owned());
            let msg = format_http_error(status_code, &detail);
            return Ok(Err((status_code as u16, retry_after, msg)));
        }

        let body_text = collect_string_async(body)
            .await
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))?;

        serde_json::from_str(&body_text)
            .map(|v| Ok(v))
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))
    }

    /// Execute a non-streaming HTTP request asynchronously with retry on
    /// 429/5xx errors. Back-off uses valtron's [`sleep_async`] timer, which
    /// yields on wasm instead of spinning.
    async fn execute_request_async<T: for<'de> Deserialize<'de> + Send>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<T> {
        let mut attempt = 0;
        let max_retries = self.config.max_retries;

        loop {
            let result = self.do_request_async::<T>(url, body).await?;
            match result {
                Ok(value) => return Ok(value),
                Err((status, retry_after, msg)) => {
                    if attempt >= max_retries || !is_retryable_status(status) {
                        return Err(GenerationError::Backend(msg));
                    }
                    let delay = retry_after.unwrap_or_else(|| exponential_backoff(attempt));
                    attempt += 1;
                    // `sleep_async` is `!Send` on wasm (single-threaded valtron
                    // executor); wrap it so this async-trait future stays `Send`.
                    SendWrapper::new(sleep_async(Duration::from_secs(delay), &self.ctx)).await;
                }
            }
        }
    }

    /// Generate embeddings via `/v1/embeddings` endpoint.
    fn generate_embeddings(
        &self,
        interaction: &ModelInteraction,
    ) -> GenerationResult<Vec<Messages>> {
        let text = interaction
            .messages
            .iter()
            .filter_map(|msg| {
                if let Messages::User {
                    content: crate::types::base_types::UserModelContent::Text(tc),
                    ..
                } = msg
                {
                    Some(tc.content.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        let input = if text.len() == 1 {
            EmbeddingInput::String(text.into_iter().next().unwrap())
        } else {
            EmbeddingInput::Strings(text)
        };

        let request = EmbeddingRequest {
            model: self.model_name.clone(),
            input,
            encoding_format: Some("float".to_string()),
        };

        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url("embeddings");
        let response: EmbeddingResponse = self.execute_request(&url, &body)?;

        let data = response
            .data
            .first()
            .ok_or_else(|| GenerationError::Generic("No embeddings in response".into()))?;

        #[allow(clippy::cast_precision_loss)]
        let emb_usage = UsageReport {
            input: response
                .usage
                .as_ref()
                .map_or(0.0, |u| u.prompt_tokens as f64),
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: response
                .usage
                .as_ref()
                .map_or(0.0, |u| u.total_tokens as f64),
            cost: UsageCosting {
                currency: "USD".to_string(),
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: 0.0,
                status: CostStatus::Actual,
            },
        };
        let emb_cost = calculate_cost(&self.pricing, &emb_usage, CostStatus::Actual);
        let emb_usage = UsageReport {
            cost: emb_cost,
            ..emb_usage
        };
        self.cumulative_cost.lock().unwrap().add(&emb_usage.cost);
        Ok(vec![Messages::Assistant {
            id: foundation_compact::ids::new_scru128(),
            model: self.model_id.clone(),
            timestamp: self.ctx.clock().wall_now(),
            usage: emb_usage,
            content: ModelOutput::Embedding {
                dimensions: data.embedding.len(),
                values: data.embedding.clone(),
            },
            stop_reason: StopReason::Stop,
            provider: ModelProviders::OPENAI,
            error_detail: None,
            signature: None,
            metadata: None,
        }])
    }
}

// ============================================================================
// OpenAI Tool Formatter
// ============================================================================

/// Formatter for `OpenAI`'s native tool calling format.
///
/// Tool defs: `{type: "function", function: {name, description, parameters}}`
/// Tool calls: `{id: "...", type: "function", function: {name, arguments: "..."}}`
/// Tool results: `{role: "tool", tool_call_id: "...", content: "..."}`
#[derive(Default, Clone, Copy)]
pub struct OpenAIFormatter;

impl ToolFormatter for OpenAIFormatter {
    fn format_tools(
        &self,
        tools: &[Tool],
    ) -> Result<serde_json::Value, ErrorTrace<ToolCallingError>> {
        Ok(serde_json::Value::Array(
            // One function per tool; a MultiCommands tool becomes one discriminated
            // function (`command` selects the sub-command). See Tool::function_spec.
            tools
                .iter()
                .map(|tool| {
                    let spec = tool.function_spec();
                    let mut func = serde_json::json!({
                        "type": "function",
                        "function": {
                            "name": spec.name,
                            "description": spec.description,
                            "parameters": spec.parameters,
                        },
                    });
                    // OpenAI: when a tool declares a return schema, signal strict
                    // structured-output mode so the model knows its output will be
                    // validated against that schema.
                    if spec.returns.is_some() {
                        func["function"]["strict"] = serde_json::json!(true);
                    }
                    func
                })
                .collect(),
        ))
    }

    fn tool_calling_instructions(&self) -> Option<String> {
        None
    }

    fn extract_tool_calls(
        &self,
        response: &str,
    ) -> Result<ExtractResult, ErrorTrace<ToolCallingError>> {
        let parsed: serde_json::Value = serde_json::from_str(response).map_err(|e| {
            ErrorTrace::new(ToolCallingError::Extract {
                reason: e.to_string(),
            })
            .attach("source=openai_response")
        })?;

        let mut calls = Vec::new();
        let mut remaining_text = None;

        if let Some(choice) = parsed
            .get("choices")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
        {
            if let Some(message) = choice.get("message") {
                // Check for tool_calls
                if let Some(tool_calls) = message.get("tool_calls").and_then(|v| v.as_array()) {
                    for tc in tool_calls {
                        let id = tc
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let function = tc.get("function").and_then(|v| v.as_object());
                        let name = function
                            .and_then(|f| f.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let args_str = function
                            .and_then(|f| f.get("arguments"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("{}");
                        let arguments = tool_arguments_from_str(&name, args_str);
                        calls.push(ModelOutput::ToolCall {
                            id,
                            name,
                            arguments,
                            signature: None,
                            depends_on: Vec::new(),
                            execution_hint: crate::types::base_types::ExecutionHint::default(),
                        });
                    }
                }
                // Get text content for remaining_text
                if let Some(content) = message.get("content").and_then(|v| v.as_str()) {
                    if !content.is_empty() {
                        remaining_text = Some(content.to_string());
                    }
                }
            }
        }

        let has_tool_calls = !calls.is_empty();
        Ok(ExtractResult {
            calls,
            remaining_text,
            has_tool_calls,
        })
    }

    fn format_tool_response(
        &self,
        result: &Messages,
    ) -> Result<serde_json::Value, ErrorTrace<ToolCallingError>> {
        let Messages::ToolResult {
            tool_call_id,
            content,
            ..
        } = result
        else {
            return Err(ErrorTrace::new(ToolCallingError::Response {
                tool_name: String::new(),
                reason: "expected Messages::ToolResult".to_string(),
            })
            .attach("source=openai_formatter"));
        };

        let content_str = match content {
            crate::types::base_types::UserModelContent::Text(t) => t.content.clone(),
            crate::types::base_types::UserModelContent::Image(_) => "[image]".to_string(),
        };

        Ok(serde_json::json!({
            "role": "tool",
            "tool_call_id": tool_call_id,
            "content": content_str,
        }))
    }
}

#[async_trait::async_trait]
impl Model for OpenAIModel {
    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        Box::new(OpenAIFormatter)
    }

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
        Some(ModelProviderDescriptor {
            id: "openai",
            name: "OpenAI",
            reasoning: false,
            api: crate::types::base_types::ModelAPI::OpenAICompletions,
            provider: ModelProviders::OPENAI,
            base_url: None,
            inputs: crate::types::base_types::MessageType::TextAndImages,
            cost: self.pricing,
            context_window: 0,
            max_tokens: 0,
        })
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        let cost = self.cumulative_cost.lock().unwrap().result();
        Ok(UsageReport {
            input: 0.0,
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: cost.total_tokens,
            cost,
        })
    }

    fn generate(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        let params = specs.unwrap_or_default();

        // Check if this is an embedding request (model returns ModelOutput::Embedding)
        if is_embedding_request(&interaction.messages) {
            return self.generate_embeddings(&interaction);
        }

        let request = build_chat_request(&self.model_name, &interaction, &params, false);

        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url("chat/completions");
        let response: ChatCompletionResponse = self.execute_request(&url, &body)?;

        let (message, report) =
            parse_chat_response(&response, &self.model_id, &self.pricing, &self.ctx)?;
        self.cumulative_cost.lock().unwrap().add(&report.cost);
        Ok(vec![message])
    }

    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        let params = specs.unwrap_or_default();

        if is_embedding_request(&interaction.messages) {
            // Embeddings have no async path yet; the sync path runs on the
            // worker and returns immediately for the local use case.
            return self.generate_embeddings(&interaction);
        }

        let request = build_chat_request(&self.model_name, &interaction, &params, false);

        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url("chat/completions");
        let response: ChatCompletionResponse = self.execute_request_async(&url, &body).await?;

        let (message, report) =
            parse_chat_response(&response, &self.model_id, &self.pricing, &self.ctx)?;
        self.cumulative_cost.lock().unwrap().add(&report.cost);
        Ok(vec![message])
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        let params = specs.unwrap_or_default();
        let request = build_chat_request(&self.model_name, &interaction, &params, true);

        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url("chat/completions");
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_sse_request(&url, &body)?;
        let sse_iter = client
            .send_sse(req)
            .map_err(|e| GenerationError::Backend(format!("SSE request failed: {e}")))?;

        Ok(Box::new(OpenAIStream {
            inner: sse_iter,
            model_id: self.model_id.clone(),
            accumulated_text: String::new(),
            tool_calls: Vec::new(),
            finish_reason: None,
            usage: None,
            done: false,
            pricing: self.pricing,
            cumulative_cost: Arc::clone(&self.cumulative_cost),
            ctx: self.ctx.clone(),
        }))
    }
}

// ============================================================================
// Streaming: SSE Parser
// ============================================================================

/// Streaming iterator that yields incremental `Messages` from an `OpenAI` SSE stream.
///
/// Wraps a `BoxedSseIterator` from the `HttpClient`. For each `Event::Message`
/// containing a `ChatCompletionChunk`, yields incremental text as `Stream::Next`.
/// On stream completion (`[DONE]`), yields the final accumulated message.
struct OpenAIStream {
    inner: BoxedSseIterator,
    model_id: ModelId,
    accumulated_text: String,
    tool_calls: Vec<AccumulatedToolCall>,
    finish_reason: Option<String>,
    usage: Option<OpenAIUsage>,
    done: bool,
    pricing: ModelUsageCosting,
    cumulative_cost: Arc<Mutex<CostAccumulator>>,
    ctx: Ctx,
}

pub struct AccumulatedToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// Readiness comes from the underlying SSE stream: a consumer parked on this
/// stream's `Wait` is woken when the next SSE event (or end of stream) arrives.
impl foundation_core::valtron::WakeableStream for OpenAIStream {
    fn wake(
        &mut self,
        cb: foundation_core::valtron::WakeCallback,
    ) -> foundation_core::valtron::WakeResult {
        self.inner.wake(cb)
    }

    /// The inner SSE iterator polls its fetch and body read loop inside
    /// `next()`. A wrapper that forwards `wake` must forward this too, or the
    /// parking adapter hides the re-drive and parks on a wake that never comes.
    fn drives_its_producer(&self) -> bool {
        self.inner.drives_its_producer()
    }

    /// See [`foundation_core::valtron::WakeableStream::can_make_progress`].
    fn can_make_progress(&self) -> bool {
        self.inner.can_make_progress()
    }

    fn announce(&mut self) {
        self.inner.announce();
    }
}

impl Iterator for OpenAIStream {
    type Item = Stream<Messages, ModelState>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let item = self.inner.next()?;

        match item {
            Stream::Next(ref parse_result) => Some(self.process_parse_result(parse_result)),
            Stream::Pending(SseProgress::Failed(msg)) => {
                // Emit any partial text already accumulated, then the failure.
                Some(self.partial_then_error(msg))
            }
            Stream::Pending(_) => Some(Stream::Pending(ModelState::GeneratingTokens(None))),
            Stream::Delayed(d) => Some(Stream::Delayed(d)),
            Stream::Init => Some(Stream::Init),
            Stream::Ignore => Some(Stream::Ignore),
            Stream::Wait => Some(Stream::Wait),
            Stream::Spread(items) => {
                let mut mapped: Vec<StreamSpread<Messages, ModelState>> = Vec::new();
                for item in items {
                    match item {
                        StreamSpread::Done(ref parse_result) => {
                            match self.process_parse_result(parse_result) {
                                Stream::Next(msg) => mapped.push(StreamSpread::Done(msg)),
                                Stream::Pending(p) => mapped.push(StreamSpread::Pending(p)),
                                Stream::Delayed(_) => {
                                    self.done = true;
                                    let (msg, _) = self.build_final_message();
                                    mapped.push(StreamSpread::Done(msg));
                                }
                                Stream::Init | Stream::Ignore | Stream::Wait => {}
                                Stream::Spread(inner) => mapped.extend(inner),
                            }
                        }
                        StreamSpread::Pending(SseProgress::Failed(msg)) => {
                            mapped.push(StreamSpread::Pending(ModelState::Error(msg)));
                        }
                        StreamSpread::Pending(_) => {
                            mapped.push(StreamSpread::Pending(ModelState::GeneratingTokens(None)));
                        }
                    }
                }
                if mapped.is_empty() {
                    Some(Stream::Ignore)
                } else {
                    Some(Stream::Spread(mapped))
                }
            }
        }
    }
}

impl OpenAIStream {
    /// Parse a single `ParseResult` from the SSE stream into a `Stream<Messages, ModelState>`.
    fn process_parse_result(&mut self, parse_result: &ParseResult) -> Stream<Messages, ModelState> {
        let Event::Message { data, .. } = &parse_result.event else {
            return Stream::Ignore;
        };

        if data.trim() == "[DONE]" {
            self.done = true;
            let (msg, report) = self.build_final_message();
            self.cumulative_cost.lock().unwrap().add(&report.cost);
            return Stream::Next(msg);
        }

        let Ok(chunk) = serde_json::from_str::<ChatCompletionChunk>(data) else {
            tracing::warn!(data = %data, "Failed to parse SSE chunk JSON");
            // An in-band error (e.g. `{"error":{...}}` from OpenRouter) is not a
            // chunk. Emit the text accumulated so far, then the failure, in one
            // `Spread`, so the loop sees partial output before `FailedAction`.
            return self.partial_then_error(format!("Failed to parse SSE chunk: {data}"));
        };

        if let Some(u) = chunk.usage {
            self.usage = Some(u);
        }

        let mut text_yielded = false;
        for choice in &chunk.choices {
            if let Some(ref delta) = choice.delta {
                if let Some(ref content) = delta.content {
                    if !content.is_empty() {
                        self.accumulated_text.push_str(content);
                        text_yielded = true;
                    }
                }
                if let Some(ref tool_calls) = delta.tool_calls {
                    self.accumulate_tool_calls(tool_calls);
                }
            }
            if let Some(ref reason) = choice.finish_reason {
                if reason != "null" {
                    self.finish_reason = Some(reason.clone());
                }
            }
        }

        if text_yielded {
            Stream::Next(Messages::Assistant {
                id: foundation_compact::ids::new_scru128(),
                model: self.model_id.clone(),
                timestamp: self.ctx.clock().wall_now(),
                usage: empty_usage_report(),
                content: ModelOutput::Text(TextContent {
                    content: self.accumulated_text.clone(),
                    signature: None,
                }),
                stop_reason: StopReason::Stop,
                provider: ModelProviders::OPENAI,
                error_detail: None,
                signature: None,
                metadata: None,
            })
        } else {
            Stream::Ignore
        }
    }

    /// Emit the text accumulated so far, then a failure, in one `Spread`.
    ///
    /// An in-band parse failure can happen after the model already produced
    /// partial text. The loop must see that partial output before it records the
    /// `FailedAction`, so this spreads `Done(partial text)` then
    /// `Pending(ModelState::Error)`. The failure is terminal: it also marks the
    /// stream `done` so the next poll ends instead of re-reading a still-open
    /// connection.
    fn partial_then_error(&mut self, message: String) -> Stream<Messages, ModelState> {
        self.done = true;
        if self.accumulated_text.is_empty() {
            return Stream::Pending(ModelState::Error(message));
        }

        let partial = Messages::Assistant {
            id: foundation_compact::ids::new_scru128(),
            model: self.model_id.clone(),
            timestamp: self.ctx.clock().wall_now(),
            usage: empty_usage_report(),
            content: ModelOutput::Text(TextContent {
                content: self.accumulated_text.clone(),
                signature: None,
            }),
            stop_reason: StopReason::Stop,
            provider: ModelProviders::OPENAI,
            error_detail: None,
            signature: None,
            metadata: None,
        };

        Stream::Spread(vec![
            StreamSpread::Done(partial),
            StreamSpread::Pending(ModelState::Error(message)),
        ])
    }

    fn accumulate_tool_calls(&mut self, deltas: &[OpenAIToolCallDelta]) {
        for delta in deltas {
            let idx = delta.index as usize;

            // Grow the vec if needed
            while self.tool_calls.len() <= idx {
                self.tool_calls.push(AccumulatedToolCall {
                    id: String::new(),
                    name: String::new(),
                    arguments: String::new(),
                });
            }

            let tc = &mut self.tool_calls[idx];
            if let Some(ref id) = delta.id {
                tc.id.clone_from(id);
            }
            if let Some(ref func) = delta.function {
                if let Some(ref name) = func.name {
                    tc.name.clone_from(name);
                }
                if let Some(ref args) = func.arguments {
                    tc.arguments.push_str(args);
                }
            }
        }
    }

    fn build_final_message(&self) -> (Messages, UsageReport) {
        let stop_reason = match self.finish_reason.as_deref() {
            Some("stop") | None => StopReason::Stop,
            Some("length") => StopReason::Length,
            Some("tool_calls") => StopReason::ToolUse,
            Some(reason) => StopReason::Message(reason.to_string()),
        };

        let usage_report = self.usage.as_ref().map_or_else(empty_usage_report, |u| {
            #[allow(clippy::cast_precision_loss)]
            let usage = UsageReport {
                input: u.prompt_tokens as f64,
                output: u.completion_tokens as f64,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: u.total_tokens as f64,
                cost: UsageCosting {
                    currency: String::from("USD"),
                    input: 0.0,
                    output: 0.0,
                    cache_read: 0.0,
                    cache_write: 0.0,
                    total_tokens: u.total_tokens as f64,
                    status: CostStatus::Actual,
                },
            };
            let costing = calculate_cost(&self.pricing, &usage, CostStatus::Actual);
            UsageReport {
                cost: costing,
                ..usage
            }
        });

        let content = if self.tool_calls.is_empty() {
            ModelOutput::Text(TextContent {
                content: self.accumulated_text.clone(),
                signature: None,
            })
        } else {
            let tc = &self.tool_calls[0];
            let arguments = tool_arguments_from_str(&tc.name, &tc.arguments);

            ModelOutput::ToolCall {
                id: tc.id.clone(),
                name: tc.name.clone(),
                arguments,
                signature: None,
                depends_on: Vec::new(),
                execution_hint: crate::types::base_types::ExecutionHint::default(),
            }
        };

        let msg = Messages::Assistant {
            id: foundation_compact::ids::new_scru128(),
            model: self.model_id.clone(),
            timestamp: self.ctx.clock().wall_now(),
            usage: usage_report.clone(),
            content,
            stop_reason,
            provider: ModelProviders::OPENAI,
            error_detail: None,
            signature: None,
            metadata: None,
        };
        (msg, usage_report)
    }
}

// ============================================================================
// OpenAI API Request/Response Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<OpenAITool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<OpenAIToolChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logit_bias: Option<HashMap<String, i32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<OpenAIResponseFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<usize>,
}

/// Wire format for `OpenAI` `response_format` field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OpenAIResponseFormat {
    Text,
    JsonObject,
    JsonSchema {
        #[serde(skip_serializing_if = "Option::is_none")]
        json_schema: Option<OpenAIJsonSchema>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIJsonSchema {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub schema: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
}

/// Wire format for `OpenAI` `tool_choice` field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OpenAIToolChoice {
    /// `"auto"` or `"none"` or `"required"`
    Simple(String),
    /// `{ "type": "function", "function": { "name": "..." } }`
    Function {
        #[serde(rename = "type")]
        type_: String,
        function: OpenAIToolChoiceFunction,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIToolChoiceFunction {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<OpenAIMessageContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<OpenAIToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Refusal text when model declines due to safety/policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
}

/// Content for an `OpenAI` message — either simple text or multimodal parts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum OpenAIMessageContent {
    /// Simple text content (shorthand form).
    Text(String),
    /// Array of content parts for multimodal messages.
    Parts(Vec<OpenAIContentPart>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OpenAIContentPart {
    Text { text: String },
    ImageUrl { image_url: OpenAIImageUrlObject },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OpenAIImageUrlObject {
    /// Data URL (base64) or HTTPS URL.
    pub url: String,
    /// Detail level: "low", "high", or "auto".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAITool {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: OpenAIFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIFunction {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<serde_json::Value>,
    /// When `true`, the model uses structured output for this function call
    /// (the `returns` schema from `ToolDefinition`). `OpenAI` Chat Completions
    /// only — other providers ignore this field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: OpenAIFunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIFunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<OpenAIChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<OpenAIUsage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_fingerprint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionChunk {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<OpenAIChunkChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<OpenAIUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIChoice {
    pub index: u32,
    pub message: Option<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<OpenAILogProbs>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIChunkChoice {
    pub index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<OpenAIDelta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<OpenAIToolCallDelta>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIToolCallDelta {
    pub index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub tool_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function: Option<OpenAIFunctionCallDelta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIFunctionCallDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIUsage {
    #[serde(rename = "prompt_tokens")]
    pub prompt_tokens: u64,
    #[serde(rename = "completion_tokens")]
    pub completion_tokens: u64,
    #[serde(rename = "total_tokens")]
    pub total_tokens: u64,
}

/// Wire format — `OpenAI`'s logprobs in the response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAILogProbs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<OpenAIContentLogProb>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Vec<OpenAIRefusalLogProb>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIContentLogProb {
    pub token: String,
    pub logprob: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<Vec<OpenAITopLogProb>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAITopLogProb {
    pub token: String,
    pub logprob: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIRefusalLogProb {
    pub token: String,
    pub logprob: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAIErrorResponse {
    error: OpenAIErrorDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAIErrorDetail {
    message: String,
    #[serde(rename = "type")]
    error_type: Option<String>,
    code: Option<String>,
}

// ============================================================================
// Retry & Error Helpers
// ============================================================================

/// Check if the user is requesting embeddings by looking for a marker message.
fn is_embedding_request(messages: &[Messages]) -> bool {
    messages.iter().any(|msg| {
        if let Messages::Assistant { content, .. } = msg {
            matches!(content, ModelOutput::Embedding { .. })
        } else {
            false
        }
    })
}

#[must_use]
pub fn is_retryable_status(status: u16) -> bool {
    status == 429 || (500..=503).contains(&status)
}

#[must_use]
pub fn exponential_backoff(attempt: u32) -> u64 {
    let base_secs: u64 = 1 << attempt.min(5); // 1, 2, 4, 8, 16, 32
    base_secs.min(30) // cap at 30s
}

fn extract_retry_after(headers: &SimpleHeaders) -> Option<u64> {
    let header = SimpleHeader::from("Retry-After".to_string());
    headers
        .get(&header)
        .and_then(|values| values.first())
        .and_then(|v| v.parse::<u64>().ok())
}

#[must_use]
pub fn parse_openai_error(body: &str) -> Option<String> {
    serde_json::from_str::<OpenAIErrorResponse>(body)
        .ok()
        .map(|e| e.error.message)
}

#[must_use]
pub fn format_http_error(status_code: usize, detail: &str) -> String {
    match status_code {
        401 => format!("Authentication failed: {detail}"),
        403 => format!("Permission denied: {detail}"),
        404 => format!("Not found: {detail}"),
        429 => format!("Rate limit exceeded: {detail}"),
        500..=503 => format!("Server error (HTTP {status_code}): {detail}"),
        _ => format!("HTTP {status_code}: {detail}"),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIModelResponse {
    pub id: String,
    pub object: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIListResponse {
    pub object: String,
    pub data: Vec<OpenAIModelResponse>,
}

#[derive(Debug, Clone)]
pub struct OpenAIModelInfo {
    pub id: String,
    pub object: String,
    pub owned_by: String,
    pub created: u64,
}

impl From<OpenAIModelResponse> for OpenAIModelInfo {
    fn from(resp: OpenAIModelResponse) -> Self {
        Self {
            id: resp.id,
            object: resp.object,
            owned_by: resp.owned_by.unwrap_or_default(),
            created: resp.created.unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingRequest {
    pub model: String,
    pub input: EmbeddingInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding_format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmbeddingInput {
    String(String),
    Strings(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResponse {
    pub object: String,
    pub data: Vec<EmbeddingData>,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<OpenAIUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingData {
    pub index: u32,
    pub object: String,
    pub embedding: Vec<f32>,
}

// ============================================================================
// Error Types
// ============================================================================

/// OpenAI-specific errors.
#[derive(From, Debug)]
pub enum OpenAIError {
    #[from(ignore)]
    Http(String),

    #[from(ignore)]
    Parse(String),

    #[from(ignore)]
    Valtron(String),

    HttpStatus {
        code: u16,
        body: String,
    },

    NoResult,

    RateLimit {
        retry_after: Option<u64>,
    },
}

impl core::fmt::Display for OpenAIError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            OpenAIError::Http(e) => write!(f, "OpenAI HTTP error: {e}"),
            OpenAIError::HttpStatus { code, body } => write!(f, "OpenAI HTTP {code}: {body}"),
            OpenAIError::Parse(e) => write!(f, "OpenAI parse error: {e}"),
            OpenAIError::Valtron(e) => write!(f, "OpenAI Valtron error: {e}"),
            OpenAIError::NoResult => write!(f, "No result from OpenAI API"),
            OpenAIError::RateLimit { retry_after } => {
                if let Some(secs) = retry_after {
                    write!(f, "OpenAI rate limited, retry after {secs}s")
                } else {
                    write!(f, "OpenAI rate limited")
                }
            }
        }
    }
}

impl std::error::Error for OpenAIError {}

// ============================================================================
// Helper Functions
// ============================================================================

#[allow(clippy::too_many_lines)]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn build_chat_request(
    model_name: &str,
    interaction: &ModelInteraction,
    params: &ModelParams,
    streaming: bool,
) -> ChatCompletionRequest {
    let mut messages = Vec::new();

    // System: combine system_prompt + soul
    let system_content = match (&interaction.system_prompt, &interaction.soul) {
        (Some(sys), Some(soul)) => Some(format!("{sys}\n\n{soul}")),
        (Some(sys), None) => Some(sys.clone()),
        (None, Some(soul)) => Some(soul.clone()),
        (None, None) => None,
    };
    if let Some(content) = system_content {
        messages.push(OpenAIMessage {
            role: String::from("system"),
            content: Some(OpenAIMessageContent::Text(content)),
            tool_calls: None,
            tool_call_id: None,
            refusal: None,
        });
    }

    for msg in &interaction.messages {
        match msg {
            Messages::User { content, .. } => {
                let msg_content = match content {
                    crate::types::base_types::UserModelContent::Text(tc) => {
                        OpenAIMessageContent::Text(tc.content.clone())
                    }
                    crate::types::base_types::UserModelContent::Image(img) => {
                        let mime_str = match img.mime_type {
                            #[allow(clippy::match_same_arms)]
                            crate::types::base_types::MimeType::ImagePng => "image/png",
                            crate::types::base_types::MimeType::ImageJpeg => "image/jpeg",
                            crate::types::base_types::MimeType::ImageGif => "image/gif",
                            crate::types::base_types::MimeType::ImageWebp => "image/webp",
                            _ => "image/png",
                        };
                        let data_url = format!("data:{};base64,{}", mime_str, img.b64);
                        OpenAIMessageContent::Parts(vec![OpenAIContentPart::ImageUrl {
                            image_url: OpenAIImageUrlObject {
                                url: data_url,
                                detail: Some(String::from("auto")),
                            },
                        }])
                    }
                };
                messages.push(OpenAIMessage {
                    role: String::from("user"),
                    content: Some(msg_content),
                    tool_calls: None,
                    tool_call_id: None,
                    refusal: None,
                });
            }
            Messages::Assistant { content, .. } => match content {
                ModelOutput::Text(tc) => {
                    messages.push(OpenAIMessage {
                        role: String::from("assistant"),
                        content: Some(OpenAIMessageContent::Text(tc.content.clone())),
                        tool_calls: None,
                        tool_call_id: None,
                        refusal: None,
                    });
                }
                ModelOutput::ToolCall {
                    id,
                    name,
                    arguments,
                    ..
                } => {
                    let tool_calls = vec![OpenAIToolCall {
                        id: id.clone(),
                        tool_type: String::from("function"),
                        function: OpenAIFunctionCall {
                            name: name.clone(),
                            arguments: arguments.as_ref().map_or_default(|args| {
                                serde_json::to_string(args).unwrap_or_default()
                            }),
                        },
                    }];
                    messages.push(OpenAIMessage {
                        role: String::from("assistant"),
                        content: None,
                        tool_calls: Some(tool_calls),
                        tool_call_id: None,
                        refusal: None,
                    });
                }
                ModelOutput::ThinkingContent { thinking, .. } => {
                    messages.push(OpenAIMessage {
                        role: String::from("assistant"),
                        content: Some(OpenAIMessageContent::Text(thinking.clone())),
                        tool_calls: None,
                        tool_call_id: None,
                        refusal: None,
                    });
                }
                ModelOutput::Image(img) => {
                    #[allow(clippy::match_same_arms)]
                    let mime_str = match img.mime_type {
                        crate::types::base_types::MimeType::ImagePng => "image/png",
                        crate::types::base_types::MimeType::ImageJpeg => "image/jpeg",
                        crate::types::base_types::MimeType::ImageGif => "image/gif",
                        crate::types::base_types::MimeType::ImageWebp => "image/webp",
                        _ => "image/png",
                    };
                    let data_url = format!("data:{};base64,{}", mime_str, img.b64);
                    messages.push(OpenAIMessage {
                        role: String::from("assistant"),
                        content: Some(OpenAIMessageContent::Parts(vec![
                            OpenAIContentPart::ImageUrl {
                                image_url: OpenAIImageUrlObject {
                                    url: data_url,
                                    detail: Some(String::from("auto")),
                                },
                            },
                        ])),
                        tool_calls: None,
                        tool_call_id: None,
                        refusal: None,
                    });
                }
                ModelOutput::Embedding { .. } => {}
            },
            Messages::ToolResult {
                tool_call_id,
                name,
                content,
                ..
            } => {
                let text = match content {
                    crate::types::base_types::UserModelContent::Text(tc) => tc.content.clone(),
                    crate::types::base_types::UserModelContent::Image(_) => String::from("[Image]"),
                };
                messages.push(OpenAIMessage {
                    role: String::from("tool"),
                    content: Some(OpenAIMessageContent::Text(format!("[{name}] {text}"))),
                    tool_calls: None,
                    tool_call_id: Some(tool_call_id.clone()),
                    refusal: None,
                });
            }
        }
    }

    let tools = {
        let all = flatten_tools(&interaction.tools_shed);
        if all.is_empty() {
            None
        } else {
            Some(
                all.iter()
                    .map(|tool| {
                        let spec = tool.function_spec();
                        OpenAITool {
                            tool_type: String::from("function"),
                            function: OpenAIFunction {
                                name: spec.name,
                                description: Some(spec.description),
                                parameters: Some(spec.parameters),
                                strict: spec.returns.as_ref().map(|_| true),
                            },
                        }
                    })
                    .collect::<Vec<_>>(),
            )
        }
    };

    let response_format = params.output_format.as_ref().map(|fmt| match fmt {
        crate::types::base_types::OutputFormat::Text => OpenAIResponseFormat::Text,
        crate::types::base_types::OutputFormat::JsonObject => OpenAIResponseFormat::JsonObject,
        crate::types::base_types::OutputFormat::JsonSchema(js) => {
            OpenAIResponseFormat::JsonSchema {
                json_schema: Some(OpenAIJsonSchema {
                    name: js.name.clone(),
                    description: js.description.clone(),
                    schema: js.schema.clone(),
                    strict: js.strict,
                }),
            }
        }
    });

    let tool_choice = interaction.tool_choice.as_ref().map(|tc| match tc {
        crate::types::base_types::ToolChoice::Auto => {
            OpenAIToolChoice::Simple(String::from("auto"))
        }
        crate::types::base_types::ToolChoice::None => {
            OpenAIToolChoice::Simple(String::from("none"))
        }
        crate::types::base_types::ToolChoice::Required => {
            OpenAIToolChoice::Simple(String::from("required"))
        }
        crate::types::base_types::ToolChoice::Function(f) => OpenAIToolChoice::Function {
            type_: f.tool_type.clone(),
            function: OpenAIToolChoiceFunction {
                name: f.function.name.clone(),
            },
        },
    });

    let logit_bias = params.logit_bias.as_ref().map(|bias| {
        bias.iter()
            .map(|(k, v)| (k.clone(), (*v).round() as i32))
            .collect()
    });

    #[allow(clippy::cast_possible_truncation)]
    ChatCompletionRequest {
        model: model_name.to_string(),
        messages,
        temperature: if params.temperature > 0.0 {
            Some(params.temperature)
        } else {
            None
        },
        top_p: if params.top_p > 0.0 && params.top_p < 1.0 {
            Some(params.top_p)
        } else {
            None
        },
        max_tokens: if params.max_tokens > 0 {
            Some(params.max_tokens)
        } else {
            None
        },
        stop: if params.stop_tokens.is_empty() {
            None
        } else {
            Some(params.stop_tokens.clone())
        },
        stream: Some(streaming),
        tools,
        tool_choice,
        n: Some(1),
        seed: params.seed,
        frequency_penalty: params.frequency_penalty,
        presence_penalty: params.presence_penalty,
        logit_bias,
        response_format,
        logprobs: None,
        top_logprobs: None,
    }
}

pub fn parse_chat_response(
    response: &ChatCompletionResponse,
    model_id: &ModelId,
    pricing: &ModelUsageCosting,
    ctx: &Ctx,
) -> GenerationResult<(Messages, UsageReport)> {
    let choice = response
        .choices
        .first()
        .ok_or_else(|| GenerationError::Generic("No choices in response".into()))?;

    let message = choice
        .message
        .as_ref()
        .ok_or_else(|| GenerationError::Generic("No message in response choice".into()))?;

    let content = match &message.content {
        Some(OpenAIMessageContent::Text(text)) => text.clone(),
        Some(OpenAIMessageContent::Parts(parts)) => parts
            .iter()
            .filter_map(|p| match p {
                OpenAIContentPart::Text { text } => Some(text.clone()),
                OpenAIContentPart::ImageUrl { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
        None => String::new(),
    };

    let stop_reason = match choice.finish_reason.as_deref() {
        Some("stop") | None => StopReason::Stop,
        Some("length") => StopReason::Length,
        Some("tool_calls") => StopReason::ToolUse,
        Some("content_filter") => StopReason::Error,
        Some(other) => StopReason::Message(other.to_string()),
    };

    let usage_report = response
        .usage
        .as_ref()
        .map_or_else(empty_usage_report, |u| {
            #[allow(clippy::cast_precision_loss)]
            let usage = UsageReport {
                input: u.prompt_tokens as f64,
                output: u.completion_tokens as f64,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: u.total_tokens as f64,
                cost: UsageCosting {
                    currency: String::from("USD"),
                    input: 0.0,
                    output: 0.0,
                    cache_read: 0.0,
                    cache_write: 0.0,
                    total_tokens: u.total_tokens as f64,
                    status: CostStatus::Actual,
                },
            };
            let costing = calculate_cost(pricing, &usage, CostStatus::Actual);
            UsageReport {
                cost: costing,
                ..usage
            }
        });

    let output = if let Some(tool_calls) = &message.tool_calls {
        if let Some(tc) = tool_calls.first() {
            let arguments = tool_arguments_from_str(&tc.function.name, &tc.function.arguments);

            ModelOutput::ToolCall {
                id: tc.id.clone(),
                name: tc.function.name.clone(),
                arguments,
                signature: None,
                depends_on: Vec::new(),
                execution_hint: crate::types::base_types::ExecutionHint::default(),
            }
        } else {
            ModelOutput::Text(TextContent {
                content,
                signature: None,
            })
        }
    } else {
        ModelOutput::Text(TextContent {
            content,
            signature: None,
        })
    };

    Ok((
        Messages::Assistant {
            id: foundation_compact::ids::new_scru128(),
            model: model_id.clone(),
            timestamp: ctx.clock().wall_now(),
            usage: usage_report.clone(),
            content: output,
            stop_reason,
            provider: ModelProviders::OPENAI,
            error_detail: None,
            signature: None,
            metadata: build_metadata(
                choice.logprobs.as_ref(),
                response.system_fingerprint.as_ref(),
                message.refusal.as_ref(),
            ),
        },
        usage_report,
    ))
}

fn build_metadata(
    logprobs: Option<&OpenAILogProbs>,
    system_fingerprint: Option<&String>,
    refusal: Option<&String>,
) -> Option<Vec<crate::types::base_types::GenerationMetadata>> {
    let mut metadata = Vec::new();

    if let Some(lp) = logprobs {
        let content: Vec<crate::types::base_types::ContentLogProb> =
            lp.content.as_ref().map_or_default(|items| {
                items
                    .iter()
                    .map(|p| crate::types::base_types::ContentLogProb {
                        token: p.token.clone(),
                        logprob: p.logprob,
                        bytes: p.bytes.clone(),
                        top_logprobs: p.top_logprobs.as_ref().map(|tops| {
                            tops.iter()
                                .map(|t| crate::types::base_types::TopLogProbEntry {
                                    token: t.token.clone(),
                                    logprob: t.logprob,
                                    bytes: t.bytes.clone(),
                                })
                                .collect()
                        }),
                    })
                    .collect()
            });

        let refusal_probs: Option<Vec<crate::types::base_types::RefusalLogProb>> =
            lp.refusal.as_ref().map(|items| {
                items
                    .iter()
                    .map(|p| crate::types::base_types::RefusalLogProb {
                        token: p.token.clone(),
                        logprob: p.logprob,
                        bytes: p.bytes.clone(),
                    })
                    .collect()
            });

        if !content.is_empty() || refusal_probs.is_some() {
            metadata.push(crate::types::base_types::GenerationMetadata::LogProbs {
                content,
                refusal: refusal_probs,
            });
        }
    }

    if let Some(fp) = system_fingerprint {
        metadata.push(crate::types::base_types::GenerationMetadata::SystemFingerprint(fp.clone()));
    }

    if let Some(reason) = refusal {
        metadata.push(crate::types::base_types::GenerationMetadata::RefusalReason(
            reason.clone(),
        ));
    }

    if metadata.is_empty() {
        None
    } else {
        Some(metadata)
    }
}
