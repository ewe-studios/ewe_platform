//! Cloudflare Workers AI HTTP provider.
//!
//! Calls the Workers AI REST endpoint
//! (`POST /client/v4/accounts/{account_id}/ai/run/{model}`) over
//! `foundation_netio`'s `HttpClient` seam — the same cross-platform seam the
//! OpenAI/Anthropic providers use. Target-agnostic: compiles native and wasm,
//! with streaming served by `Model::stream()` (SSE, `BoxedSseIterator`).
//!
//! Workers AI text generation is an OpenAI-compatible chat API: it accepts a
//! `messages` array of `{role, content}` and, with `stream: true`, answers
//! `text/event-stream` where each `data:` line is `{"response": "<text so far>"}`
//! (the `response` field is cumulative). There is no `[DONE]` sentinel; the
//! stream ends when the connection closes.
// The provider path still mints message ids with the global generator, so a
// DST run does not repeat them here. Issue #677 injects `Env` into the provider
// constructors and removes this allowance.
#![allow(clippy::disallowed_methods)]

use crate::backends::backend_utils::{
    capped_error_body, empty_usage_report, model_id_to_string, prepared_request,
};
use crate::backends::openai_provider::OpenAIFormatter;
use crate::errors::{GenerationError, GenerationResult, ModelProviderErrors, ModelProviderResult};
use crate::types::base_types::{
    AuthProvider, MessageType, Messages, Model, ModelAPI, ModelId, ModelInteraction, ModelOutput,
    ModelParams, ModelProvider, ModelProviderDescriptor, ModelProviders, ModelSpec, ModelState,
    ModelStreamBox, ModelUsageCosting, StopReason, TextContent, ToolFormatter, UsageReport,
    UserModelContent,
};
#[cfg(any(feature = "multi", target_family = "wasm"))]
use std::future::Future;
#[cfg(any(feature = "multi", target_family = "wasm"))]
use std::pin::Pin;
#[cfg(any(feature = "multi", target_family = "wasm"))]
use std::sync::Arc;

use foundation_auth::{AuthCredential, ConfidentialText};
#[cfg(any(feature = "multi", target_family = "wasm"))]
use foundation_compact::SendWrapper;
use foundation_context::Ctx;
#[cfg(any(feature = "multi", target_family = "wasm"))]
use foundation_core::valtron::{
    execute, from_future, DrivenStreamIterator, FutureTask, WakeCallback, WakeResult,
    WakeableStream,
};
use foundation_core::valtron::{Stream, StreamSpread};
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

/// Cloudflare Workers AI REST API base URL.
pub const WORKERS_AI_BASE_URL: &str = "https://api.cloudflare.com";

/// `Authorization: Bearer <CLOUDFLARE_API_TOKEN>` — the Worker's API token,
/// injected through config, never hardcoded in the bundle.
const WORKERS_AI_PROVIDER_ID: &str = "workers-ai";

// ============================================================================
// Workers AI Configuration
// ============================================================================

/// Configuration for the Workers AI provider.
#[derive(Debug)]
pub struct WorkersAiConfig {
    pub account_id: String,
    pub base_url: String,
    pub timeout_secs: u64,
    pub streaming: bool,
    /// At most this many bytes of a non-2xx response body are read to form the
    /// error message. Default is 64 KiB, the error-drain limit Go `net/http`
    /// uses before it closes a response body it will not use.
    pub max_error_body: usize,
    pub auth: Option<AuthCredential>,
}

impl Clone for WorkersAiConfig {
    fn clone(&self) -> Self {
        // `AuthCredential` is not `Clone`; config clones drop the credential —
        // `WorkersAiProvider::create` already extracted it into `api_token`.
        Self {
            account_id: self.account_id.clone(),
            base_url: self.base_url.clone(),
            timeout_secs: self.timeout_secs,
            streaming: self.streaming,
            max_error_body: self.max_error_body,
            auth: None,
        }
    }
}

impl Default for WorkersAiConfig {
    fn default() -> Self {
        Self {
            account_id: String::new(),
            base_url: String::from(WORKERS_AI_BASE_URL),
            timeout_secs: 30,
            streaming: true,
            max_error_body: 64 * 1024,
            auth: None,
        }
    }
}

impl WorkersAiConfig {
    /// A config authenticated with a Cloudflare API token
    /// (`AuthCredential::SecretOnly`).
    #[must_use]
    pub fn api_token(token: impl Into<String>) -> Self {
        Self::new().with_auth(AuthCredential::SecretOnly(ConfidentialText::new(
            token.into(),
        )))
    }

    /// [`api_token`](Self::api_token) plus the account id, from the
    /// `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` environment variables.
    ///
    /// # Errors
    /// [`std::env::VarError`] when either variable is unset or not unicode.
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self::api_token(std::env::var("CLOUDFLARE_API_TOKEN")?)
            .with_account_id(std::env::var("CLOUDFLARE_ACCOUNT_ID")?))
    }

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_account_id(mut self, account_id: impl Into<String>) -> Self {
        self.account_id = account_id.into();
        self
    }

    #[must_use]
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    #[must_use]
    pub fn with_timeout_secs(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    #[must_use]
    pub fn with_streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    #[must_use]
    pub fn with_max_error_body(mut self, bytes: usize) -> Self {
        self.max_error_body = bytes;
        self
    }

    #[must_use]
    pub fn with_auth(mut self, auth: AuthCredential) -> Self {
        self.auth = Some(auth);
        self
    }
}

impl AuthProvider for WorkersAiConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        self.auth.as_ref()
    }
}

// ============================================================================
// Workers AI Provider
// ============================================================================

/// Cloudflare Workers AI provider implementing [`ModelProvider`].
pub struct WorkersAiProvider {
    config: WorkersAiConfig,
    api_token: Option<ConfidentialText>,
    http_client: Option<DynNetClient>,
    /// The context. Every message this provider emits reads its clock from it.
    ctx: Ctx,
}

impl WorkersAiProvider {
    #[must_use]
    pub fn new(ctx: Ctx) -> Self {
        Self {
            config: WorkersAiConfig::default(),
            api_token: None,
            http_client: None,
            ctx,
        }
    }

    /// A provider authenticated with a Cloudflare API token.
    #[must_use]
    pub fn api_token(token: impl Into<String>, ctx: Ctx) -> Self {
        Self::with_config(WorkersAiConfig::api_token(token), ctx)
    }

    #[must_use]
    pub fn with_config(config: WorkersAiConfig, ctx: Ctx) -> Self {
        Self {
            config,
            api_token: None,
            http_client: None,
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
            config: WorkersAiConfig::default(),
            api_token: None,
            http_client: Some(client),
            ctx,
        }
    }

    /// [`Self::with_http_client`] with a config.
    #[must_use]
    pub fn with_http_client_and_config(
        client: DynNetClient,
        config: WorkersAiConfig,
        ctx: Ctx,
    ) -> Self {
        Self {
            config,
            api_token: None,
            http_client: Some(client),
            ctx,
        }
    }
}

impl ModelProvider for WorkersAiProvider {
    type Config = WorkersAiConfig;
    type Model = WorkersAiModel;

    fn create(mut self, config: Option<Self::Config>) -> ModelProviderResult<Self> {
        if let Some(cfg) = config {
            if let Some(cred) = cfg.auth() {
                match cred {
                    AuthCredential::SecretOnly(key) => {
                        self.api_token = Some(key.clone());
                    }
                    AuthCredential::ClientSecret {
                        client_id: _,
                        client_secret,
                    } => {
                        self.api_token = Some(client_secret.clone());
                    }
                    AuthCredential::OAuth(cred) => {
                        self.api_token = Some(cred.access_token.clone());
                    }
                    AuthCredential::EmailAuth { .. }
                    | AuthCredential::UsernameAndPassword { .. } => {
                        return Err(ModelProviderErrors::NotFound(
                            "Workers AI requires SecretOnly, ClientSecret, or OAuth credentials"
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
            id: WORKERS_AI_PROVIDER_ID,
            name: "Workers AI",
            reasoning: false,
            api: ModelAPI::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
            base_url: None,
            inputs: MessageType::Text,
            cost: ModelUsageCosting::default(),
            context_window: 0,
            max_tokens: 0,
        })
    }

    fn get_model(&self, model_id: ModelId) -> ModelProviderResult<Self::Model> {
        let model_name = model_id_to_string(&model_id);
        Ok(WorkersAiModel {
            config: self.config.clone(),
            model_id,
            model_name,
            api_token: self.api_token.clone(),
            http_client: self.http_client.clone(),
            pricing: ModelUsageCosting::default(),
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
        // Workers AI model names are known strings (`@cf/meta/llama-3.1-8b-instruct`),
        // not a fetched catalogue. Synthesise a pass-through spec so `get_one`/
        // `serves` keep working without a round-trip.
        let name = model_id_to_string(&model_id);
        Ok(vec![ModelSpec {
            name,
            id: model_id,
            devices: None,
            model_location: None,
            lora_location: None,
        }])
    }
}

// ============================================================================
// Workers AI Model
// ============================================================================

/// A model handle for the Workers AI provider implementing [`Model`].
pub struct WorkersAiModel {
    config: WorkersAiConfig,
    model_id: ModelId,
    model_name: String,
    api_token: Option<ConfidentialText>,
    http_client: Option<DynNetClient>,
    pricing: ModelUsageCosting,
    /// The context. Every message this model emits reads its clock from it.
    ctx: Ctx,
}

impl WorkersAiModel {
    /// The REST endpoint for a single `ai/run` call.
    fn build_url(&self) -> String {
        format!(
            "{}/client/v4/accounts/{}/ai/run/{}",
            self.config.base_url.trim_end_matches('/'),
            self.config.account_id,
            self.model_name
        )
    }

    fn auth_headers(&self) -> SimpleHeaders {
        let mut headers = SimpleHeaders::new();
        if let Some(token) = &self.api_token {
            headers.insert(
                SimpleHeader::AUTHORIZATION,
                vec![format!("Bearer {}", token.expose())],
            );
        }
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![String::from("application/json")],
        );
        headers
    }

    fn build_prepared_request(&self, url: &str, body: &str) -> GenerationResult<PreparedRequest> {
        let mut headers = self.auth_headers();
        headers.insert(SimpleHeader::ACCEPT, vec![String::from("application/json")]);
        prepared_request(SimpleMethod::POST, url, headers, body)
    }

    fn build_sse_request(&self, url: &str, body: &str) -> GenerationResult<PreparedRequest> {
        let mut headers = self.auth_headers();
        headers.insert(
            SimpleHeader::ACCEPT,
            vec![String::from("text/event-stream")],
        );
        prepared_request(SimpleMethod::POST, url, headers, body)
    }

    /// Execute a single non-streaming request (no retry: wasm has no `thread`).
    fn do_request<T: for<'de> Deserialize<'de>>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<T> {
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_prepared_request(url, body)?;
        let response = client
            .send(req)
            .map_err(|e| GenerationError::Backend(format!("Request failed: {e}")))?;

        let (status, _headers, body) = response.into_parts();
        let status_code: usize = status.into();

        if !(200..=299).contains(&status_code) {
            // Status first; cap the error body so a huge reply is not buffered.
            let body_text = capped_error_body(body, self.config.max_error_body);
            return Err(GenerationError::Backend(format!(
                "Workers AI request failed with status {status_code}: {body_text}"
            )));
        }

        let body_text = collect_strings_from_send_safe(body)
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))?;

        serde_json::from_str(&body_text)
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))
    }

    /// Async single request over [`HttpClient::send_async`]; yields on wasm.
    async fn do_request_async<T: for<'de> Deserialize<'de>>(
        &self,
        url: &str,
        body: &str,
    ) -> GenerationResult<T> {
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_prepared_request(url, body)?;
        let response = client
            .send_async(req)
            .await
            .map_err(|e| GenerationError::Backend(format!("Request failed: {e}")))?;

        let (status, _headers, body) = response.into_async_parts();
        let status_code: usize = status.into();

        if !(200..=299).contains(&status_code) {
            // Status first; cap the error body so a huge reply is not buffered.
            let bytes = collect_bytes_bounded(body, self.config.max_error_body).await;
            let body_text = String::from_utf8_lossy(&bytes);
            return Err(GenerationError::Backend(format!(
                "Workers AI request failed with status {status_code}: {body_text}"
            )));
        }

        let body_text = collect_string_async(body)
            .await
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))?;

        serde_json::from_str(&body_text)
            .map_err(|e| GenerationError::Generic(format!("Parse error: {e}")))
    }
}

#[async_trait::async_trait]
impl Model for WorkersAiModel {
    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        // Workers AI tool calling is OpenAI-compatible.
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
            id: WORKERS_AI_PROVIDER_ID,
            name: "Workers AI",
            reasoning: false,
            api: ModelAPI::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
            base_url: None,
            inputs: MessageType::Text,
            cost: self.pricing,
            context_window: 0,
            max_tokens: 0,
        })
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        // Workers AI per-token pricing varies by model and is not modelled here.
        Ok(empty_usage_report())
    }

    fn generate(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        let params = specs.unwrap_or_default();
        let request = build_run_request(&interaction, &params, false);
        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url();
        let response: WorkersAiRunResponse = self.do_request(&url, &body)?;
        let text = response.result.response.unwrap_or_default();
        Ok(vec![assistant_message(
            &self.ctx,
            &self.model_id,
            text,
            StopReason::Stop,
            None,
        )])
    }

    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        let params = specs.unwrap_or_default();
        let request = build_run_request(&interaction, &params, false);
        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url();
        let response: WorkersAiRunResponse = self.do_request_async(&url, &body).await?;
        let text = response.result.response.unwrap_or_default();
        Ok(vec![assistant_message(
            &self.ctx,
            &self.model_id,
            text,
            StopReason::Stop,
            None,
        )])
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        let params = specs.unwrap_or_default();
        let request = build_run_request(&interaction, &params, true);
        let body = serde_json::to_string(&request)
            .map_err(|e| GenerationError::Generic(format!("Failed to serialize request: {e}")))?;

        let url = self.build_url();
        let client = self
            .http_client
            .as_ref()
            .ok_or_else(|| GenerationError::Generic("HTTP client not initialized".into()))?;

        let req = self.build_sse_request(&url, &body)?;
        let sse_iter = client
            .send_sse(req)
            .map_err(|e| GenerationError::Backend(format!("SSE request failed: {e}")))?;

        Ok(Box::new(WorkersAiStream {
            inner: sse_iter,
            model_id: self.model_id.clone(),
            accumulated_text: String::new(),
            done: false,
            ctx: self.ctx.clone(),
        }))
    }
}

// ============================================================================
// Streaming: SSE Parser
// ============================================================================

/// Streaming iterator that yields incremental `Messages` from a Workers AI SSE
/// stream.
///
/// Wraps a `BoxedSseIterator`. Each `Event::Message` carries a
/// `{"response": "<text so far>"}` chunk; `response` is cumulative, so it
/// replaces the accumulator and is yielded as `Stream::Next` (first token
/// arrives before the stream closes).
struct WorkersAiStream {
    inner: BoxedSseIterator,
    model_id: ModelId,
    accumulated_text: String,
    done: bool,
    ctx: Ctx,
}

/// Readiness comes from the underlying SSE stream: a consumer parked on this
/// stream's `Wait` is woken when the next SSE event (or end of stream) arrives.
impl foundation_core::valtron::WakeableStream for WorkersAiStream {
    fn wake(
        &mut self,
        cb: foundation_core::valtron::WakeCallback,
    ) -> foundation_core::valtron::WakeResult {
        self.inner.wake(cb)
    }
}

impl Iterator for WorkersAiStream {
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
                                    mapped.push(StreamSpread::Done(assistant_message(
                                        &self.ctx,
                                        &self.model_id,
                                        self.accumulated_text.clone(),
                                        StopReason::Stop,
                                        None,
                                    )));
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

impl WorkersAiStream {
    fn process_parse_result(&mut self, parse_result: &ParseResult) -> Stream<Messages, ModelState> {
        let Event::Message { data, .. } = &parse_result.event else {
            return Stream::Ignore;
        };

        // Workers AI streams have no `[DONE]` sentinel, but tolerate one anyway.
        if data.trim() == "[DONE]" {
            self.done = true;
            return Stream::Next(assistant_message(
                &self.ctx,
                &self.model_id,
                self.accumulated_text.clone(),
                StopReason::Stop,
                None,
            ));
        }

        let chunk: WorkersAiStreamChunk = if let Ok(chunk) = serde_json::from_str(data) {
            chunk
        } else {
            tracing::warn!(data = %data, "Failed to parse Workers AI SSE chunk");
            // Surface the bad chunk as a model error, not an empty assistant
            // message, so the loop ends the turn with a `FailedAction`.
            // Emit the partial text first, then the failure, in one `Spread`.
            return self.partial_then_error(format!("Failed to parse SSE chunk: {data}"));
        };

        match chunk.response {
            // Workers AI streams `response` as an incremental delta, not the
            // full text so far. Append it; the first and last chunks carry an
            // empty `response` (and `[DONE]` closes the stream), so replacing
            // here would drop every earlier token. Empty deltas are skipped, as
            // the OpenAI backend does, so the loop never sees a blank frame.
            Some(text) if !text.is_empty() => {
                self.accumulated_text.push_str(&text);
                Stream::Next(assistant_message(
                    &self.ctx,
                    &self.model_id,
                    self.accumulated_text.clone(),
                    StopReason::Stop,
                    None,
                ))
            }
            Some(_) | None => Stream::Ignore,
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

        let partial = assistant_message(
            &self.ctx,
            &self.model_id,
            self.accumulated_text.clone(),
            StopReason::Stop,
            None,
        );

        Stream::Spread(vec![
            StreamSpread::Done(partial),
            StreamSpread::Pending(ModelState::Error(message)),
        ])
    }
}

// ============================================================================
// Workers AI API Request/Response Types
// ============================================================================

/// One chat message of a Workers AI run.
#[derive(Debug, Clone, Serialize)]
pub struct AiBindingMessage {
    /// The role: `system`, `user` or `assistant`.
    pub role: String,
    /// The message text.
    pub content: String,
}

/// The input of one Workers AI run.
///
/// WHY: a typed value, not a `serde_json::Value`. The Worker binding
/// serializes its input with `serde_wasm_bindgen`, which turns a JSON map into
/// a JavaScript `Map`. The model schema reads a plain object, so a `Map` fails
/// its `oneOf` check. A struct becomes an object.
///
/// WHAT: the OpenAI-compatible `{messages, stream, max_tokens}` shape that both
/// the REST provider and the binding send.
#[derive(Debug, Clone, Serialize)]
pub struct AiBindingInput {
    /// The conversation messages.
    pub messages: Vec<AiBindingMessage>,
    /// Whether the answer streams. The binding answers one whole text, so it
    /// passes `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// The answer token cap, when the caller set one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct WorkersAiRunResponse {
    result: WorkersAiResult,
}

#[derive(Debug, Deserialize)]
struct WorkersAiResult {
    response: Option<String>,
}

/// One SSE `data:` payload — `response` is the cumulative text so far.
#[derive(Debug, Deserialize)]
struct WorkersAiStreamChunk {
    response: Option<String>,
}

// ============================================================================
// Helpers
// ============================================================================

/// Build a `{role, content}` chat request from a [`ModelInteraction`] (text only).
fn build_run_request(
    interaction: &ModelInteraction,
    params: &ModelParams,
    streaming: bool,
) -> AiBindingInput {
    let mut messages = Vec::new();

    let system_content = match (&interaction.system_prompt, &interaction.soul) {
        (Some(sys), Some(soul)) => Some(format!("{sys}\n\n{soul}")),
        (Some(sys), None) => Some(sys.clone()),
        (None, Some(soul)) => Some(soul.clone()),
        (None, None) => None,
    };
    if let Some(content) = system_content {
        if !content.is_empty() {
            messages.push(AiBindingMessage {
                role: String::from("system"),
                content,
            });
        }
    }

    for msg in &interaction.messages {
        match msg {
            Messages::User {
                content: UserModelContent::Text(tc),
                ..
            } => messages.push(AiBindingMessage {
                role: String::from("user"),
                content: tc.content.clone(),
            }),
            Messages::Assistant {
                content: ModelOutput::Text(tc),
                ..
            } => messages.push(AiBindingMessage {
                role: String::from("assistant"),
                content: tc.content.clone(),
            }),
            // Images and tool results are not part of the text-only Workers AI
            // surface exercised here.
            _ => {}
        }
    }

    AiBindingInput {
        messages,
        stream: Some(streaming),
        max_tokens: if params.max_tokens > 0 {
            Some(params.max_tokens)
        } else {
            None
        },
    }
}

/// Build a `Messages::Assistant` text message for the Workers AI provider.
fn assistant_message(
    ctx: &Ctx,
    model_id: &ModelId,
    content: String,
    stop_reason: StopReason,
    error_detail: Option<String>,
) -> Messages {
    Messages::Assistant {
        id: foundation_compact::ids::new_scru128(),
        model: model_id.clone(),
        timestamp: ctx.clock().wall_now(),
        usage: empty_usage_report(),
        content: ModelOutput::Text(TextContent {
            content,
            signature: None,
        }),
        stop_reason,
        provider: ModelProviders::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
        error_detail,
        signature: None,
        metadata: None,
    }
}

// ============================================================================
// Cloudflare Worker `AI` binding (issue #1359)
// ============================================================================

/// A Cloudflare Worker `AI` binding.
///
/// WHY: a Worker that binds `AI` runs a model turn inside the Worker. It needs
/// no account id and no API token. This trait keeps every `worker` type out of
/// `foundation_ai`: a Worker host implements it over `worker::Ai`, and a test
/// implements it with a fake.
///
/// WHAT: one async call, [`AiBinding::run`], that takes a model name and an
/// [`AiBindingInput`] and returns the answer text.
///
/// HOW: the host adapter awaits `ai.run(model, input)` on the Worker coroutine
/// and returns `result.response`. The input is a typed struct, because the
/// binding serializes it into a JavaScript object and a JSON map becomes a
/// `Map` that the model schema refuses. The future must be `Send` on native.
/// On wasm a `!Send` JavaScript future goes inside
/// [`foundation_compact::SendWrapper`].
#[async_trait::async_trait]
#[cfg(any(feature = "multi", target_family = "wasm"))]
pub trait AiBinding: Send + Sync {
    /// Run `model` with `input` and return its answer text.
    ///
    /// # Errors
    ///
    /// Returns the platform message when the binding refuses the run.
    async fn run(&self, model: &str, input: AiBindingInput) -> Result<String, String>;
}

/// Configuration for [`BindingAiProvider`].
///
/// The binding is the credential: the Worker already holds the `AI` binding, so
/// this config carries no token, account id or base URL.
#[derive(Clone, Copy, Debug, Default)]
#[cfg(any(feature = "multi", target_family = "wasm"))]
pub struct BindingAiConfig;

#[cfg(any(feature = "multi", target_family = "wasm"))]
impl AuthProvider for BindingAiConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        None
    }
}

/// A [`ModelProvider`] over a Worker `AI` binding.
///
/// The provider is generic over [`AiBinding`], so core logic never names a
/// `worker` type and a test swaps in a fake.
#[cfg(any(feature = "multi", target_family = "wasm"))]
pub struct BindingAiProvider<B: AiBinding> {
    binding: Arc<B>,
    ctx: Ctx,
}

#[cfg(any(feature = "multi", target_family = "wasm"))]
impl<B: AiBinding> BindingAiProvider<B> {
    /// A provider over `binding`. Every message it emits reads its clock from
    /// `ctx`.
    #[must_use]
    pub fn new(binding: Arc<B>, ctx: Ctx) -> Self {
        Self { binding, ctx }
    }

    fn model(&self, model_id: ModelId) -> BindingAiModel<B> {
        let model_name = model_id_to_string(&model_id);
        BindingAiModel {
            binding: Arc::clone(&self.binding),
            model_id,
            model_name,
            ctx: self.ctx.clone(),
        }
    }
}

#[cfg(any(feature = "multi", target_family = "wasm"))]
impl<B: AiBinding + 'static> ModelProvider for BindingAiProvider<B> {
    type Config = BindingAiConfig;
    type Model = BindingAiModel<B>;

    fn create(self, _config: Option<Self::Config>) -> ModelProviderResult<Self> {
        Ok(self)
    }

    fn describe(&self) -> ModelProviderResult<ModelProviderDescriptor> {
        Ok(binding_descriptor())
    }

    fn get_model(&self, model_id: ModelId) -> ModelProviderResult<Self::Model> {
        Ok(self.model(model_id))
    }

    fn get_model_by_spec(&self, spec: ModelSpec) -> ModelProviderResult<Self::Model> {
        Ok(self.model(spec.id))
    }

    fn get_one(&self, model_id: ModelId) -> ModelProviderResult<ModelSpec> {
        Ok(binding_spec(model_id))
    }

    fn get_all(&self, model_id: ModelId) -> ModelProviderResult<Vec<ModelSpec>> {
        // A binding names models by a known string (for example
        // `@cf/meta/llama-3.1-8b-instruct`), not by a fetched catalogue.
        Ok(vec![binding_spec(model_id)])
    }
}

/// The descriptor of the binding provider.
#[cfg(any(feature = "multi", target_family = "wasm"))]
fn binding_descriptor() -> ModelProviderDescriptor {
    ModelProviderDescriptor {
        id: WORKERS_AI_PROVIDER_ID,
        name: "Workers AI",
        reasoning: false,
        api: ModelAPI::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
        provider: ModelProviders::Custom(WORKERS_AI_PROVIDER_ID.to_string()),
        base_url: None,
        inputs: MessageType::Text,
        cost: ModelUsageCosting::default(),
        context_window: 0,
        max_tokens: 0,
    }
}

/// A pass-through spec for one binding model name.
#[cfg(any(feature = "multi", target_family = "wasm"))]
fn binding_spec(model_id: ModelId) -> ModelSpec {
    let name = model_id_to_string(&model_id);
    ModelSpec {
        name,
        id: model_id,
        devices: None,
        model_location: None,
        lora_location: None,
    }
}

/// A model handle that drives one Worker `AI` binding.
#[cfg(any(feature = "multi", target_family = "wasm"))]
pub struct BindingAiModel<B: AiBinding> {
    binding: Arc<B>,
    model_id: ModelId,
    model_name: String,
    ctx: Ctx,
}

#[cfg(any(feature = "multi", target_family = "wasm"))]
impl<B: AiBinding> BindingAiModel<B> {
    /// Build the binding input from an interaction.
    fn request(&self, interaction: &ModelInteraction, params: &ModelParams) -> AiBindingInput {
        build_run_request(interaction, params, false)
    }
}

#[async_trait::async_trait]
#[cfg(any(feature = "multi", target_family = "wasm"))]
impl<B: AiBinding + 'static> Model for BindingAiModel<B> {
    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        // Workers AI tool calling is OpenAI-compatible.
        Box::new(OpenAIFormatter)
    }

    fn spec(&self) -> ModelSpec {
        binding_spec(self.model_id.clone())
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        Some(binding_descriptor())
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        Ok(empty_usage_report())
    }

    fn generate(
        &self,
        _interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        // A synchronous call cannot wait on a binding promise that settles on
        // the Worker coroutine.
        Err(GenerationError::Generic(
            "the Workers AI binding is asynchronous; call generate_async or stream".into(),
        ))
    }

    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        let params = specs.unwrap_or_default();
        let input = self.request(&interaction, &params);
        let text = self
            .binding
            .run(&self.model_name, input)
            .await
            .map_err(|e| GenerationError::Backend(format!("Workers AI binding failed: {e}")))?;
        Ok(vec![assistant_message(
            &self.ctx,
            &self.model_id,
            text,
            StopReason::Stop,
            None,
        )])
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        let params = specs.unwrap_or_default();
        let input = self.request(&interaction, &params);
        let binding = Arc::clone(&self.binding);
        let model_name = self.model_name.clone();
        let future: BindingFuture = Box::pin(async move { binding.run(&model_name, input).await });
        // The future settles on the Worker coroutine. Schedule it on valtron so
        // the returned stream owns it and the parking adapters await it; this
        // is not a detached task.
        let driven = execute(from_future(future), None).map_err(|e| {
            GenerationError::Backend(format!("the valtron executor is not available: {e}"))
        })?;
        Ok(Box::new(BindingAnswerStream {
            inner: SendWrapper::new(driven),
            ctx: self.ctx.clone(),
            model_id: self.model_id.clone(),
            done: false,
        }))
    }
}

/// The boxed future of one binding call.
#[cfg(any(feature = "multi", target_family = "wasm"))]
type BindingFuture = Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'static>>;

/// The valtron driver of one binding call.
#[cfg(any(feature = "multi", target_family = "wasm"))]
type BindingIterator = DrivenStreamIterator<FutureTask<BindingFuture>>;

/// One model answer produced by a binding call.
///
/// The binding returns the whole answer, not deltas, so the stream yields one
/// `Next` message and ends. `SendWrapper` keeps the value `Send` on wasm, where
/// a host future may be `!Send`.
#[cfg(any(feature = "multi", target_family = "wasm"))]
struct BindingAnswerStream {
    inner: SendWrapper<BindingIterator>,
    ctx: Ctx,
    model_id: ModelId,
    done: bool,
}

#[cfg(any(feature = "multi", target_family = "wasm"))]
impl Iterator for BindingAnswerStream {
    type Item = Stream<Messages, ModelState>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let item = self.inner.next()?;
        Some(match item {
            Stream::Next(Ok(text)) => {
                self.done = true;
                Stream::Next(assistant_message(
                    &self.ctx,
                    &self.model_id,
                    text,
                    StopReason::Stop,
                    None,
                ))
            }
            Stream::Next(Err(error)) => {
                self.done = true;
                Stream::Pending(ModelState::Error(error))
            }
            Stream::Pending(()) => Stream::Pending(ModelState::GeneratingTokens(None)),
            Stream::Spread(items) => Stream::Spread(
                items
                    .into_iter()
                    .map(|item| match item {
                        StreamSpread::Done(Ok(text)) => StreamSpread::Done(assistant_message(
                            &self.ctx,
                            &self.model_id,
                            text,
                            StopReason::Stop,
                            None,
                        )),
                        StreamSpread::Done(Err(error)) => {
                            StreamSpread::Pending(ModelState::Error(error))
                        }
                        StreamSpread::Pending(()) => {
                            StreamSpread::Pending(ModelState::GeneratingTokens(None))
                        }
                    })
                    .collect(),
            ),
            Stream::Delayed(delay) => Stream::Delayed(delay),
            Stream::Init => Stream::Init,
            Stream::Ignore => Stream::Ignore,
            Stream::Wait => Stream::Wait,
        })
    }
}

#[cfg(any(feature = "multi", target_family = "wasm"))]
impl WakeableStream for BindingAnswerStream {
    fn wake(&mut self, callback: WakeCallback) -> WakeResult {
        self.inner.wake(callback)
    }

    fn drives_its_producer(&self) -> bool {
        self.inner.drives_its_producer()
    }

    fn can_make_progress(&self) -> bool {
        self.inner.can_make_progress()
    }

    fn announce(&mut self) {
        self.inner.announce();
    }
}
