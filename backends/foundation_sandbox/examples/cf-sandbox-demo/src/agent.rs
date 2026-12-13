//! The two model paths of the demo.
//!
//! | Tab | Path | How |
//! |---|---|---|
//! | 1, 3 | Cloudflare Workers AI | The `AI` binding, as an `AiBinding` adapter over `foundation_ai` |
//! | 2 | OpenRouter | An `AgentSession` turn over a `RemoteCatalog` model |
//!
//! A path whose secret or binding is absent answers a message that names the
//! missing value, so a tab and the live test show it plainly.
//!
//! The OpenRouter turn holds no hand-written HTTP: `RemoteCatalog` builds the
//! OpenAI-compatible provider, and the agent session consumes its streaming
//! turn. The Workers AI turn is the same `AgentSession` over a
//! [`BindingAiProvider`]: the `AI` binding enters only as the small
//! [`WorkerAiBinding`] adapter, and the turn itself goes through
//! `foundation_ai` (issue #1369). That adapter is the only demo code that
//! names the Worker AI type or obtains the binding.
//!
//! A third path, an agent-rpc container host that serves a GGUF file, waits for
//! issue #1276.

use std::sync::Arc;

use foundation_ai::agentic::{AgentSession, TurnTextEvent};
use foundation_ai::backends::workers_ai::{AiBinding, AiBindingInput, BindingAiProvider};
use foundation_ai::types::{ModelId, ProviderRouter, RoutableProviderBox};
use foundation_ai_agentrpc::core::model::{ApiModelConfig, RemoteCatalog};
use foundation_netio::HttpClientBuilder;
use futures::StreamExt;
use worker::{Env, Response};

use crate::config::DemoConfig;
use crate::sandbox;

/// The catalog name of the single OpenRouter model.
const OPENROUTER_MODEL_NAME: &str = "openrouter";

/// The model path of one tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelPath {
    /// The Cloudflare Workers AI binding.
    WorkersAi,
    /// OpenRouter through a direct Worker fetch.
    OpenRouter,
    /// The native model in the chosen sandbox container.
    LocalGguf,
}

impl ModelPath {
    /// The path of a stable name, when the name is one of the two paths.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "workers-ai" => Some(Self::WorkersAi),
            "openrouter" => Some(Self::OpenRouter),
            "local-gguf" => Some(Self::LocalGguf),
            _ => None,
        }
    }

    /// The stable name that the API and the live test read.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WorkersAi => "workers-ai",
            Self::OpenRouter => "openrouter",
            Self::LocalGguf => "local-gguf",
        }
    }

    /// The label that the page shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::WorkersAi => "Cloudflare Workers AI (AI binding)",
            Self::OpenRouter => "OpenRouter (agent catalog)",
            Self::LocalGguf => "Local model (sandbox container)",
        }
    }

    /// The model id, from configuration.
    #[must_use]
    pub fn model_name(self, config: &DemoConfig) -> String {
        match self {
            Self::WorkersAi => config.workers_ai_model.clone(),
            Self::OpenRouter => config.openrouter_model.clone(),
            Self::LocalGguf => crate::container_agent::MODEL_NAME.into(),
        }
    }

    /// The service that runs the model. The page shows this in the answer
    /// metadata line.
    #[must_use]
    pub fn service(self) -> &'static str {
        match self {
            Self::WorkersAi => "Workers AI",
            Self::OpenRouter => "OpenRouter",
            Self::LocalGguf => "llama.cpp in the sandbox container",
        }
    }

    /// The address that the path calls. The Workers AI path calls the Worker
    /// binding, so its address is the binding, not a URL.
    #[must_use]
    pub fn address(self, config: &DemoConfig) -> String {
        match self {
            Self::WorkersAi => format!("binding {}", config.ai_binding),
            Self::OpenRouter => openrouter_address(&config.openrouter_base_url),
            Self::LocalGguf => "selected sandbox".into(),
        }
    }

    /// The protocol of the address. The OpenRouter protocol follows the
    /// configured base URL.
    #[must_use]
    pub fn protocol(self, config: &DemoConfig) -> &'static str {
        match self {
            Self::WorkersAi => "HTTPS",
            Self::LocalGguf => "Connect RPC",
            Self::OpenRouter => {
                if config.openrouter_base_url.starts_with("http://") {
                    "HTTP"
                } else {
                    "HTTPS"
                }
            }
        }
    }
}

/// The OpenRouter endpoint without the provider suffix. The provider adds
/// `/v1/chat/completions`, so the base ends at `/v1`.
fn openrouter_address(base: &str) -> String {
    let base = base.trim_end_matches('/');
    if base.ends_with("/v1") {
        base.to_string()
    } else {
        format!("{base}/v1")
    }
}

/// The small [`AiBinding`] adapter over one `worker::Ai`.
///
/// It is the only code in the demo that names the `worker::Ai` type or calls
/// `env.ai()`. The adapter holds the binding so the turn above can stay on the
/// `foundation_ai` types.
struct WorkerAiBinding {
    ai: worker::Ai,
}

impl WorkerAiBinding {
    /// The adapter over the named binding of `env`.
    ///
    /// # Errors
    /// A message that names the missing binding.
    fn from_env(env: &Env, binding: &str) -> Result<Self, String> {
        let ai = env
            .ai(binding)
            .map_err(|error| format!("the {binding} binding is absent: {error}"))?;
        Ok(Self { ai })
    }
}

#[async_trait::async_trait]
impl AiBinding for WorkerAiBinding {
    async fn run(&self, model: &str, input: AiBindingInput) -> Result<String, String> {
        let output: serde_json::Value = self
            .ai
            .run(model, input)
            .await
            .map_err(|error| error.to_string())?;
        output
            .get("response")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("the Workers AI model {model} returned no text"))
    }
}

/// One agent turn on the Workers AI binding, through `foundation_ai`.
///
/// The `AI` binding enters only as the small [`AiBinding`] adapter. The turn
/// then runs as an [`AgentSession`] over a [`BindingAiProvider`], exactly as
/// the OpenRouter turn runs over the catalog.
///
/// # Errors
/// A message that names the missing binding or the failed turn.
pub async fn workers_ai_turn(
    env: &Env,
    config: &DemoConfig,
    prompt: &str,
) -> Result<Response, String> {
    let ai = WorkerAiBinding::from_env(env, &config.ai_binding)?;
    let ctx = crate::ctx();
    let provider = BindingAiProvider::new(Arc::new(ai), ctx.clone());
    let router = ProviderRouter::single(Box::new(RoutableProviderBox::new(provider)));
    let model_id = ModelId::Name(config.workers_ai_model.clone(), None);
    let session = AgentSession::builder(router, ctx)
        .with_model(model_id)
        .with_system_prompt(config.agent_system_prompt.clone())
        .build()
        .await
        .map_err(|error| format!("the Workers AI session: {error}"))?;
    let turn = session
        .run_turn_stream(prompt)
        .map_err(|error| format!("the Workers AI turn: {error}"))?;
    let mut text_stream = turn.into_text_stream();
    let mut text = String::new();
    while let Some(event) = text_stream.next().await {
        match event {
            TurnTextEvent::Text(chunk) => text.push_str(&chunk),
            TurnTextEvent::Done(_) => break,
            TurnTextEvent::Failed(error) => {
                return Err(format!("the Workers AI turn failed: {error}"));
            }
            _ => {}
        }
    }
    if text.trim().is_empty() {
        return Err(format!(
            "the Workers AI model {} returned no text",
            config.workers_ai_model
        ));
    }
    let stream =
        futures::stream::once(async move { Ok::<Vec<u8>, worker::Error>(text.into_bytes()) });
    sandbox::text_response(stream)
}

/// One agent turn through the remote model catalog on OpenRouter.
///
/// The catalog builds the OpenAI-compatible provider from the Worker secret.
/// The agent session then consumes the streamed turn, so no request JSON, URL
/// or header is hand-written here.
///
/// # Errors
/// A message that names the missing secret, the catalog error or the failed
/// turn.
pub async fn openrouter_turn(
    env: &Env,
    config: &DemoConfig,
    prompt: &str,
) -> Result<Response, String> {
    let key = env
        .secret(&config.openrouter_secret)
        .map(|value| value.to_string())
        .map_err(|_| {
            format!(
                "the Worker secret {} is not set; set it with `wrangler secret put {}`",
                config.openrouter_secret, config.openrouter_secret
            )
        })?;
    if key.trim().is_empty() {
        return Err(format!(
            "the Worker secret {} is empty",
            config.openrouter_secret
        ));
    }

    let ctx = crate::ctx();
    let http = HttpClientBuilder::new().build();
    let model = ApiModelConfig {
        name: OPENROUTER_MODEL_NAME.to_string(),
        provider: "openrouter".to_string(),
        model_id: config.openrouter_model.clone(),
        base_url: Some(config.openrouter_base_url.clone()),
        api_key_secret: foundation_ai_agentrpc::core::config::SecretRef::WorkerSecret {
            name: config.openrouter_secret.clone(),
        },
        account_id: None,
    };
    let secret = config.openrouter_secret.clone();
    let catalog = RemoteCatalog::from_config(
        &[model],
        &|name| (name.binding() == secret).then(|| key.clone()),
        &http,
        &ctx,
    )
    .map_err(|error| format!("the OpenRouter model catalog: {error}"))?;
    let (_, handle) = catalog
        .entries()
        .first()
        .ok_or_else(|| "the model catalog is empty".to_string())?;

    let session = AgentSession::builder(handle.router(), ctx)
        .with_model(handle.model_id().clone())
        .with_system_prompt(config.agent_system_prompt.clone())
        .build()
        .await
        .map_err(|error| format!("the agent session: {error}"))?;
    let turn = session
        .run_turn_stream(prompt)
        .map_err(|error| format!("the OpenRouter turn: {error}"))?;
    let mut text_stream = turn.into_text_stream();
    let mut text = String::new();
    while let Some(event) = text_stream.next().await {
        match event {
            TurnTextEvent::Text(chunk) => text.push_str(&chunk),
            TurnTextEvent::Done(_) => break,
            TurnTextEvent::Failed(error) => {
                return Err(format!("the OpenRouter turn failed: {error}"));
            }
            _ => {}
        }
    }
    if text.trim().is_empty() {
        return Err(format!(
            "the OpenRouter model {} returned no text",
            config.openrouter_model
        ));
    }
    let stream =
        futures::stream::once(async move { Ok::<Vec<u8>, worker::Error>(text.into_bytes()) });
    sandbox::text_response(stream)
}
