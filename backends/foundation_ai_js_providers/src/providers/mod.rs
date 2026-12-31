//! Official JavaScript (JS) vendor Software Development Kit (SDK) providers.
//!
//! Exposes `AnthropicJsProvider`, `OpenAiJsProvider`, and `GeminiJsProvider`
//! built on the shared host-agnostic `providers.bundle.mjs` package. Each
//! provider enforces explicit authentication modes, strict per-provider host
//! isolation, secret redaction, and standard `foundation_ai` `Model`,
//! `ModelProvider`, `AuthProvider`, and `RoutableProvider` traits.

pub mod anthropic;
pub mod gemini;
pub mod openai;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use foundation_ai::errors::{
    GenerationError, GenerationResult, ModelErrors, ModelProviderErrors, ModelProviderResult,
};
use foundation_ai::types::{
    CostStatus, ExecutionHint, MessageRole, MessageType, Messages, ModelAPI, ModelId,
    ModelInteraction, ModelOutput, ModelParams, ModelProviderDescriptor, ModelProviders, ModelSpec,
    ModelStreamBox, ModelUsageCosting, ProviderRouterBuilder, RoutableProvider, StopReason,
    TextBasedFormatter, TextContent, ToolArguments, ToolChoice, ToolFormatter, UsageCosting,
    UsageReport, UserModelContent,
};
use foundation_auth::{AuthCredential, ConfidentialText};
use foundation_context::env::{CounterSource, IdSource};
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::auth::{AuthMode, AuthModeKind};
use crate::config::{ExecutionLimits, ExecutionRequest};
use crate::error::{ErrorCategory, StructuredError};
use crate::host::AdapterSource;
use crate::permissions::{PermissionProfile, ProviderConfig};
use crate::state::StreamEventPayload;
use crate::stream::JsExecutionStream;
use crate::JsProviderRuntime;

pub use anthropic::{AnthropicJsConfig, AnthropicJsModel, AnthropicJsProvider};
pub use gemini::{GeminiJsConfig, GeminiJsModel, GeminiJsProvider};
pub use openai::{OpenAiJsConfig, OpenAiJsModel, OpenAiJsProvider};

/// Module filename used when evaluating the shared official SDK ESM bundle.
pub const OFFICIAL_SDK_BUNDLE_NAME: &str = "providers.bundle.mjs";

/// Compiled zero-Node-builtin ESM bundle containing `@anthropic-ai/sdk`,
/// `openai`, and `@google/genai/web`.
pub const OFFICIAL_SDK_BUNDLE_SOURCE: &str = include_str!("../../js/dist/providers.bundle.mjs");

/// Returns the default `AdapterSource` referencing the embedded official SDK bundle.
#[must_use]
pub fn official_sdk_adapter_source() -> AdapterSource {
    AdapterSource::inline_script(OFFICIAL_SDK_BUNDLE_NAME, OFFICIAL_SDK_BUNDLE_SOURCE)
}

/// Official vendor kind supported by the shared JS SDK bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfficialProviderKind {
    /// Anthropic Claude via `@anthropic-ai/sdk`.
    Anthropic,
    /// `OpenAI` GPT / reasoning models via `openai`.
    OpenAi,
    /// Google Gemini via `@google/genai/web`.
    Gemini,
}

impl OfficialProviderKind {
    /// Wire identifier sent to `providers.bundle.mjs`.
    #[must_use]
    pub const fn wire_name(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
            Self::Gemini => "gemini",
        }
    }

    /// Canonical default HTTPS host for this vendor.
    #[must_use]
    pub const fn default_host(self) -> &'static str {
        match self {
            Self::Anthropic => "api.anthropic.com",
            Self::OpenAi => "api.openai.com",
            Self::Gemini => "generativelanguage.googleapis.com",
        }
    }

    /// Default HTTPS API base URL for this vendor.
    #[must_use]
    pub const fn default_base_url(self) -> &'static str {
        match self {
            Self::Anthropic => "https://api.anthropic.com",
            Self::OpenAi => "https://api.openai.com/v1",
            Self::Gemini => "https://generativelanguage.googleapis.com",
        }
    }

    /// Matching `foundation_ai` `ModelProviders` variant.
    #[must_use]
    pub const fn model_provider(self) -> ModelProviders {
        match self {
            Self::Anthropic => ModelProviders::ANTHROPIC,
            Self::OpenAi => ModelProviders::OPENAI,
            Self::Gemini => ModelProviders::GOOGLE,
        }
    }

    /// Matching `foundation_ai` `ModelAPI` variant.
    #[must_use]
    pub const fn model_api(self) -> ModelAPI {
        match self {
            Self::Anthropic => ModelAPI::AnthropicMessages,
            Self::OpenAi => ModelAPI::OpenAICompletions,
            Self::Gemini => ModelAPI::GoogleGenerativeAi,
        }
    }
}

/// Serialized tool call attached to an assistant turn in `WireRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireToolCallMessage {
    /// Provider-assigned or synthetic tool call identifier.
    pub id: String,
    /// Tool function name.
    pub name: String,
    /// JSON-encoded tool arguments object.
    pub arguments: String,
}

/// Serialized conversation message in `WireRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum WireMessage {
    /// System instruction turn.
    System {
        /// Plain text system content.
        content: String,
    },
    /// Human or agent user turn.
    User {
        /// Plain text user content.
        content: String,
    },
    /// Assistant response turn with optional text and tool calls.
    Assistant {
        /// Optional assistant text content.
        #[serde(skip_serializing_if = "Option::is_none")]
        content: Option<String>,
        /// Optional assistant tool invocations.
        #[serde(rename = "toolCalls", skip_serializing_if = "Option::is_none")]
        tool_calls: Option<Vec<WireToolCallMessage>>,
    },
    /// Tool execution output turn.
    Tool {
        /// Correlated tool call identifier.
        #[serde(rename = "toolCallId")]
        tool_call_id: String,
        /// Tool function name.
        name: String,
        /// Tool result text or JSON payload.
        content: String,
        /// Indicates whether the tool reported an error.
        #[serde(rename = "isError", skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
    },
}

/// Serialized tool schema declaration in `WireRequest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WireTool {
    /// Function name registered in the tool shed.
    pub name: String,
    /// Human-readable description shown to the model.
    pub description: String,
    /// JSON Schema describing expected arguments.
    pub parameters: serde_json::Value,
}

/// Serialized tool selection strategy in `WireRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WireToolChoice {
    /// Allow the model to choose whether to call a tool.
    Auto,
    /// Disallow tool calls for this turn.
    None,
    /// Require at least one tool call.
    Required,
    /// Force a specific named function call.
    Function {
        /// Required function name.
        name: String,
    },
}

/// Serialized generation parameters in `WireRequest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireParams {
    /// Maximum output tokens requested from the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<usize>,
    /// Sampling temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Nucleus sampling threshold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    /// Optional stop sequences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequences: Option<Vec<String>>,
}

/// Shared JSON request payload sent to `providers.bundle.mjs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireRequest {
    /// Target vendor kind (`"anthropic"`, `"openai"`, `"gemini"`).
    pub provider: String,
    /// Target model name.
    pub model: String,
    /// Optional API base URL override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Optional API version header override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
    /// Optional interaction environment override for agent requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_environment: Option<String>,
    /// Optional combined system prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    /// Ordered conversation history.
    pub messages: Vec<WireMessage>,
    /// Optional tool declarations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<WireTool>>,
    /// Optional tool choice directive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<WireToolChoice>,
    /// Optional generation parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WireParams>,
}

/// Builds a shared `WireRequest` from a `foundation_ai` `ModelInteraction` and `ModelParams`.
///
/// # Errors
///
/// Returns `InvalidRequest` when the model identifier is empty.
pub fn build_wire_request(
    kind: OfficialProviderKind,
    model_id: &ModelId,
    base_url: Option<&str>,
    api_version: Option<&str>,
    interaction: &ModelInteraction,
    params: Option<&ModelParams>,
) -> Result<WireRequest, StructuredError> {
    let model_name = model_id.name().trim();
    if model_name.is_empty() {
        return Err(StructuredError::invalid_request(
            "model identifier must not be empty",
        ));
    }

    let system_prompt = match (&interaction.system_prompt, &interaction.soul) {
        (Some(sys), Some(soul)) if !sys.trim().is_empty() && !soul.trim().is_empty() => {
            Some(format!("{sys}\n\n{soul}"))
        }
        (Some(sys), _) if !sys.trim().is_empty() => Some(sys.clone()),
        (_, Some(soul)) if !soul.trim().is_empty() => Some(soul.clone()),
        _ => None,
    };

    let messages = map_wire_messages(&interaction.messages);
    let tools = map_wire_tools(&interaction.tools_shed);
    let tool_choice = map_wire_tool_choice(interaction.tool_choice.as_ref());
    let wire_params = params.map(|p| WireParams {
        max_tokens: Some(p.max_tokens),
        temperature: Some(p.temperature),
        top_p: Some(p.top_p),
        stop_sequences: if p.stop_tokens.is_empty() {
            None
        } else {
            Some(p.stop_tokens.clone())
        },
    });

    Ok(WireRequest {
        provider: kind.wire_name().to_string(),
        model: model_name.to_string(),
        base_url: base_url.map(str::to_string),
        api_version: api_version.map(str::to_string),
        interaction_environment: None,
        system_prompt,
        messages,
        tools,
        tool_choice,
        params: wire_params,
    })
}

fn map_wire_messages(items: &[Messages]) -> Vec<WireMessage> {
    let mut messages = Vec::with_capacity(items.len());
    for msg in items {
        match msg {
            Messages::User { role, content, .. } => {
                let text = user_content_to_text(content);
                if matches!(role, MessageRole::System) {
                    messages.push(WireMessage::System { content: text });
                } else {
                    messages.push(WireMessage::User { content: text });
                }
            }
            Messages::Assistant { content, .. } => match content {
                ModelOutput::Text(text) => {
                    messages.push(WireMessage::Assistant {
                        content: Some(text.content.clone()),
                        tool_calls: None,
                    });
                }
                ModelOutput::ToolCall {
                    id,
                    name,
                    arguments,
                    ..
                } => {
                    let args_json = arguments.as_ref().map_or_else(
                        || "{}".to_string(),
                        |map| serde_json::to_string(map).unwrap_or_else(|_| "{}".to_string()),
                    );
                    messages.push(WireMessage::Assistant {
                        content: None,
                        tool_calls: Some(vec![WireToolCallMessage {
                            id: id.clone(),
                            name: name.clone(),
                            arguments: args_json,
                        }]),
                    });
                }
                ModelOutput::ThinkingContent { thinking, .. } => {
                    messages.push(WireMessage::Assistant {
                        content: Some(thinking.clone()),
                        tool_calls: None,
                    });
                }
                ModelOutput::Image(_) | ModelOutput::Embedding { .. } => {}
            },
            Messages::ToolResult {
                tool_call_id,
                name,
                content,
                error_detail,
                ..
            } => {
                messages.push(WireMessage::Tool {
                    tool_call_id: tool_call_id.clone(),
                    name: name.clone(),
                    content: user_content_to_text(content),
                    is_error: Some(error_detail.is_some()),
                });
            }
        }
    }
    messages
}

fn map_wire_tools(shed: &foundation_ai::types::ToolDeclarations) -> Option<Vec<WireTool>> {
    let declared = shed.all_tools();
    if declared.is_empty() {
        None
    } else {
        Some(
            declared
                .into_iter()
                .map(|tool| {
                    let spec = tool.function_spec();
                    WireTool {
                        name: spec.name,
                        description: spec.description,
                        parameters: spec.parameters,
                    }
                })
                .collect(),
        )
    }
}

fn map_wire_tool_choice(choice: Option<&ToolChoice>) -> Option<WireToolChoice> {
    choice.map(|c| match c {
        ToolChoice::Auto => WireToolChoice::Auto,
        ToolChoice::None => WireToolChoice::None,
        ToolChoice::Required => WireToolChoice::Required,
        ToolChoice::Function(func) => WireToolChoice::Function {
            name: func.function.name.clone(),
        },
    })
}

fn user_content_to_text(content: &UserModelContent) -> String {
    match content {
        UserModelContent::Text(t) => t.content.clone(),
        UserModelContent::Image(_) => "[image]".to_string(),
    }
}

/// Builds a strict per-provider `PermissionProfile` permitting only the vendor host
/// (or an explicit opted-in local loopback test port).
///
/// # Errors
///
/// Returns `PermissionDenial` when `base_url` is malformed, uses plain HTTP
/// without loopback opt-in, or targets a disallowed IP or host.
pub fn build_provider_permission_profile(
    default_host: &str,
    base_url: Option<&str>,
    allow_loopback_http: bool,
    max_redirect_hops: usize,
) -> Result<PermissionProfile, StructuredError> {
    let mut profile = PermissionProfile::new().with_max_redirect_hops(max_redirect_hops);
    let Some(raw_url) = base_url else {
        return profile.allow_https_default_port(default_host);
    };

    let parsed = Url::parse(raw_url).map_err(|err| {
        StructuredError::permission_denial(format!("invalid provider base_url '{raw_url}': {err}"))
    })?;
    let port = parsed.port_or_known_default().ok_or_else(|| {
        StructuredError::permission_denial(format!("provider base_url '{raw_url}' missing port"))
    })?;

    match parsed.scheme() {
        "https" => {
            let host = parsed.host_str().ok_or_else(|| {
                StructuredError::permission_denial("provider base_url missing host")
            })?;
            profile.allow_https_host(host, port)
        }
        "http" => {
            let is_loopback = match parsed.host() {
                Some(Host::Domain(d)) => d.eq_ignore_ascii_case("localhost"),
                Some(Host::Ipv4(v4)) => v4.is_loopback(),
                Some(Host::Ipv6(v6)) => v6.is_loopback(),
                None => false,
            };
            if !allow_loopback_http || !is_loopback {
                return Err(StructuredError::permission_denial(format!(
                    "plain HTTP base_url '{raw_url}' requires explicit loopback opt-in"
                )));
            }
            profile = profile.with_loopback_http(vec![port]);
            Ok(profile)
        }
        other => Err(StructuredError::permission_denial(format!(
            "unsupported base_url scheme '{other}'"
        ))),
    }
}

/// Converts an explicit `AuthMode` into `foundation_auth::AuthCredential` for `AuthProvider`.
#[must_use]
pub fn auth_mode_to_credential(auth: &AuthMode) -> AuthCredential {
    match auth {
        AuthMode::ApiKey { key } => AuthCredential::SecretOnly(ConfidentialText::new(key.clone())),
        AuthMode::BearerToken { token } => {
            AuthCredential::SecretOnly(ConfidentialText::new(token.clone()))
        }
        AuthMode::CloudCredentials(creds) => {
            let secret = creds
                .session_token
                .clone()
                .or_else(|| creds.secret_access_key.clone())
                .or_else(|| creds.private_key.clone())
                .unwrap_or_default();
            AuthCredential::ClientSecret {
                client_id: ConfidentialText::new(creds.access_key_id.clone()),
                client_secret: ConfidentialText::new(secret),
            }
        }
    }
}

/// Converts a `StructuredError` into a `foundation_ai::errors::GenerationError`.
#[must_use]
pub fn structured_to_generation_error(err: &StructuredError) -> GenerationError {
    let summary = match err.retry_after_ms {
        Some(ms) => format!("{} (retry_after_ms={ms}): {}", err.category, err.message),
        None => format!("{}: {}", err.category, err.message),
    };
    match err.category {
        ErrorCategory::InvalidRequest | ErrorCategory::UnknownProvider => {
            GenerationError::Generic(summary)
        }
        _ => GenerationError::Backend(summary),
    }
}

/// Converts a `StructuredError` into a `foundation_ai::errors::ModelProviderErrors`.
#[must_use]
pub fn structured_to_provider_error(err: StructuredError) -> ModelProviderErrors {
    match err.category {
        ErrorCategory::UnknownProvider => ModelProviderErrors::NotFound(err.message),
        _ => ModelProviderErrors::ModelErrors(ModelErrors::FailedLoading(Box::new(err))),
    }
}

/// Builds a `ProviderConfig` ready for registration inside `JsProviderRuntime`.
///
/// # Errors
///
/// Returns `PermissionDenial` or `InvalidRequest` when the profile or provider ID is invalid.
pub fn build_provider_config(
    provider_id: &str,
    default_host: &str,
    allowed_auth_modes: BTreeSet<AuthModeKind>,
    base_url: Option<&str>,
    allow_loopback_http: bool,
    max_redirect_hops: usize,
    adapter_source: AdapterSource,
) -> Result<ProviderConfig, StructuredError> {
    let profile = build_provider_permission_profile(
        default_host,
        base_url,
        allow_loopback_http,
        max_redirect_hops,
    )?;
    let cfg = ProviderConfig::new(provider_id, allowed_auth_modes, profile)
        .with_default_adapter(adapter_source);
    cfg.validate()?;
    Ok(cfg)
}

/// Builds a static `ModelProviderDescriptor` for an official JS SDK provider.
#[must_use]
pub const fn make_provider_descriptor(
    id: &'static str,
    name: &'static str,
    kind: OfficialProviderKind,
    context_window: u32,
    max_tokens: u32,
) -> ModelProviderDescriptor {
    ModelProviderDescriptor {
        id,
        name,
        reasoning: true,
        api: kind.model_api(),
        provider: kind.model_provider(),
        base_url: Some(kind.default_base_url()),
        inputs: MessageType::Text,
        cost: ModelUsageCosting {
            input: 0.0,
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
        },
        context_window,
        max_tokens,
    }
}

/// Builds a `ModelSpec` for a catalog or dynamically requested vendor model name.
#[must_use]
pub fn make_model_spec(model_id: ModelId) -> ModelSpec {
    ModelSpec {
        name: model_id.name().to_string(),
        id: model_id,
        devices: None,
        model_location: None,
        lora_location: None,
    }
}

/// Shared execution core backing `AnthropicJsModel`, `OpenAiJsModel`, and `GeminiJsModel`.
#[derive(Clone)]
pub(crate) struct JsOfficialModelCore {
    pub kind: OfficialProviderKind,
    pub provider_id: String,
    pub runtime: Arc<JsProviderRuntime>,
    pub auth_mode: AuthMode,
    pub base_url: Option<String>,
    pub api_version: Option<String>,
    pub limits: Option<ExecutionLimits>,
    pub adapter_source: AdapterSource,
    pub spec: ModelSpec,
    pub descriptor: ModelProviderDescriptor,
    pub ctx: Ctx,
    pub last_usage: Arc<Mutex<UsageReport>>,
}

impl std::fmt::Debug for JsOfficialModelCore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsOfficialModelCore")
            .field("kind", &self.kind)
            .field("provider_id", &self.provider_id)
            .field("auth_mode", &self.auth_mode)
            .field("base_url", &self.base_url)
            .field("spec", &self.spec)
            .finish_non_exhaustive()
    }
}

impl JsOfficialModelCore {
    #[must_use]
    pub fn zero_usage() -> UsageReport {
        UsageReport {
            input: 0.0,
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: 0.0,
            cost: UsageCosting::zero(CostStatus::Unknown),
        }
    }

    pub fn tool_formatter() -> Box<dyn ToolFormatter> {
        Box::new(TextBasedFormatter)
    }

    pub fn costing(&self) -> UsageReport {
        recover_lock!(self.last_usage.lock()).clone()
    }

    pub fn start_execution_stream(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
    ) -> Result<JsExecutionStream, StructuredError> {
        self.start_execution_stream_with_env(interaction, params, None)
    }

    #[tracing::instrument(skip(self, interaction, params), fields(provider = %self.provider_id, model = %self.spec.name))]
    pub fn start_execution_stream_with_env(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
        interaction_environment: Option<&str>,
    ) -> Result<JsExecutionStream, StructuredError> {
        let mut wire = build_wire_request(
            self.kind,
            &self.spec.id,
            self.base_url.as_deref(),
            self.api_version.as_deref(),
            interaction,
            params,
        )?;
        wire.interaction_environment = interaction_environment.map(str::to_string);
        let payload = serde_json::to_vec(&wire).map_err(|err| {
            StructuredError::invalid_request(format!("failed to serialize wire request: {err}"))
        })?;

        let mut req = ExecutionRequest::new(&self.provider_id, payload)
            .with_auth_mode(self.auth_mode.clone())
            .with_adapter_source(self.adapter_source.clone());
        if let Some(limits) = &self.limits {
            req = req.with_limits(limits.clone());
        }
        self.runtime.start_execution(req)
    }

    pub fn stream_model(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        self.stream_model_with_env(interaction, params, None)
    }

    pub fn stream_model_with_env(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
        interaction_environment: Option<&str>,
    ) -> GenerationResult<ModelStreamBox> {
        let exec_stream = self
            .start_execution_stream_with_env(interaction, params, interaction_environment)
            .map_err(|err| structured_to_generation_error(&err))?;
        Ok(exec_stream.into_model_stream_box(self.spec.id.clone(), self.kind.model_provider()))
    }

    pub async fn generate_async(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        self.generate_async_with_env(interaction, params, None)
            .await
    }

    #[allow(clippy::cast_precision_loss)]
    pub async fn generate_async_with_env(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
        interaction_environment: Option<&str>,
    ) -> GenerationResult<Vec<Messages>> {
        let mut exec_stream = self
            .start_execution_stream_with_env(interaction, params, interaction_environment)
            .map_err(|err| structured_to_generation_error(&err))?;

        let ids: Arc<dyn IdSource> = self.ctx.env().map_or_else(
            || Arc::new(CounterSource::new(0)) as Arc<dyn IdSource>,
            |env| env.ids(),
        );

        let mut text_buffer = String::new();
        let mut tool_messages = Vec::new();
        let mut usage = Self::zero_usage();
        let mut stop_reason = StopReason::Stop;

        while let Some(item) = exec_stream.next_event().await {
            match item {
                Ok(event) => match event.payload {
                    StreamEventPayload::TextChunk { text } => text_buffer.push_str(&text),
                    StreamEventPayload::ToolCall {
                        id,
                        name,
                        arguments,
                    } => {
                        let parsed_args: Option<ToolArguments> =
                            serde_json::from_str::<serde_json::Value>(&arguments)
                                .ok()
                                .and_then(|v| v.as_object().cloned());
                        tool_messages.push(Messages::Assistant {
                            id: ids.next_id(),
                            model: self.spec.id.clone(),
                            timestamp: self.ctx.clock().wall_now(),
                            usage: usage.clone(),
                            content: ModelOutput::ToolCall {
                                id,
                                name,
                                arguments: parsed_args,
                                signature: None,
                                depends_on: Vec::new(),
                                execution_hint: ExecutionHint::Unspecified,
                            },
                            stop_reason: StopReason::ToolUse,
                            provider: self.kind.model_provider(),
                            error_detail: None,
                            signature: None,
                            metadata: None,
                        });
                    }
                    StreamEventPayload::UsageUpdate {
                        input_tokens,
                        output_tokens,
                        total_tokens,
                    } => {
                        usage = UsageReport {
                            input: input_tokens as f64,
                            output: output_tokens as f64,
                            cache_read: 0.0,
                            cache_write: 0.0,
                            total_tokens: total_tokens as f64,
                            cost: UsageCosting::zero(CostStatus::Unknown),
                        };
                    }
                    StreamEventPayload::Completion {
                        stop_reason: raw_reason,
                    } => {
                        stop_reason = StopReason::from(raw_reason);
                    }
                },
                Err(err) => {
                    tracing::warn!(
                        provider = %self.provider_id,
                        category = %err.category,
                        "official JS SDK execution failed"
                    );
                    return Err(structured_to_generation_error(&err));
                }
            }
        }

        {
            let mut guard = recover_lock!(self.last_usage.lock());
            *guard = usage.clone();
        }

        let mut output = Vec::new();
        if !text_buffer.is_empty() || tool_messages.is_empty() {
            output.push(Messages::Assistant {
                id: ids.next_id(),
                model: self.spec.id.clone(),
                timestamp: self.ctx.clock().wall_now(),
                usage: usage.clone(),
                content: ModelOutput::Text(TextContent {
                    content: text_buffer,
                    signature: None,
                }),
                stop_reason,
                provider: self.kind.model_provider(),
                error_detail: None,
                signature: None,
                metadata: None,
            });
        }
        output.extend(tool_messages);
        Ok(output)
    }

    pub fn generate_sync(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        self.generate_sync_with_env(interaction, params, None)
    }

    pub fn generate_sync_with_env(
        &self,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
        interaction_environment: Option<&str>,
    ) -> GenerationResult<Vec<Messages>> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            futures_lite::future::block_on(self.generate_async_with_env(
                interaction,
                params,
                interaction_environment,
            ))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (interaction, params, interaction_environment);
            Err(GenerationError::Backend(
                "synchronous generate() is unsupported on wasm32; use generate_async() or stream()"
                    .to_string(),
            ))
        }
    }
}

/// Extension trait for registering official JS SDK providers into `ProviderRouterBuilder`.
pub trait JsProviderRouterExt: Sized {
    /// Registers any `RoutableProvider` (including `AnthropicJsProvider`,
    /// `OpenAiJsProvider`, and `GeminiJsProvider`) in one call.
    #[must_use]
    fn with_js_provider<P>(self, provider: P) -> Self
    where
        P: RoutableProvider + 'static;
}

impl JsProviderRouterExt for ProviderRouterBuilder {
    fn with_js_provider<P>(self, provider: P) -> Self
    where
        P: RoutableProvider + 'static,
    {
        self.add_provider(Box::new(provider))
    }
}

/// Registers an official JS SDK provider onto a `ProviderRouterBuilder`.
#[must_use]
pub fn register_js_provider<P>(builder: ProviderRouterBuilder, provider: P) -> ProviderRouterBuilder
where
    P: RoutableProvider + 'static,
{
    builder.add_provider(Box::new(provider))
}

/// Matches a requested `ModelId` against a provider's supported prefix list or catalog.
#[must_use]
pub fn matches_model_prefixes(model_id: &ModelId, prefixes: &[&str], catalog: &[&str]) -> bool {
    let name = model_id.name().trim();
    if name.is_empty() {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    catalog.iter().any(|c| c.eq_ignore_ascii_case(name))
        || prefixes.iter().any(|prefix| lower.starts_with(prefix))
}

/// Filters catalog models matching an optional `ModelId` query string.
#[must_use]
pub fn filter_catalog_specs(model_id: &ModelId, catalog: &[&str]) -> Vec<ModelSpec> {
    let query = model_id.name().trim().to_ascii_lowercase();
    catalog
        .iter()
        .filter(|name| query.is_empty() || name.to_ascii_lowercase().contains(&query))
        .map(|name| make_model_spec(ModelId::from(*name)))
        .collect()
}

/// Resolves a single `ModelSpec` for a provider when its model name matches.
///
/// # Errors
///
/// Returns `ModelProviderErrors::NotFound` when the model belongs to another vendor.
pub fn resolve_model_spec(
    provider_label: &str,
    model_id: ModelId,
    prefixes: &[&str],
    catalog: &[&str],
) -> ModelProviderResult<ModelSpec> {
    if matches_model_prefixes(&model_id, prefixes, catalog) {
        Ok(make_model_spec(model_id))
    } else {
        Err(ModelProviderErrors::NotFound(format!(
            "{provider_label} does not serve model '{}'",
            model_id.name()
        )))
    }
}
