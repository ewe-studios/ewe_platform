//! The two model paths of the demo.
//!
//! | Tab | Path | How |
//! |---|---|---|
//! | 1, 3 | Cloudflare Workers AI | The `AI` binding of the Worker; no key in the page |
//! | 2 | OpenRouter | A direct `fetch` to `https://openrouter.ai/api` with the Worker secret |
//!
//! A path whose secret or binding is absent answers a message that names the
//! missing value, so a tab and the live test show it plainly.
//!
//! The OpenRouter call does not use the agent-rpc catalog in this demo. The
//! streaming path of the catalog burns the Worker central processing unit
//! (CPU) time limit on wasm (issue #1327), so the demo calls the endpoint with
//! the host `fetch` instead.
//!
//! A third path, an agent-rpc container host that serves a GGUF file, waits for
//! issue #1276.

use futures::StreamExt;
use worker::{Env, Method, Request, Response};

use crate::config::DemoConfig;
use crate::sandbox;

/// The most bytes of one OpenRouter error text that the demo reads.
const ERROR_BODY_MAX_BYTES: usize = 2 * 1024;

/// The model path of one tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelPath {
    /// The Cloudflare Workers AI binding.
    WorkersAi,
    /// OpenRouter through a direct Worker fetch.
    OpenRouter,
}

impl ModelPath {
    /// The path of a stable name, when the name is one of the two paths.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "workers-ai" => Some(Self::WorkersAi),
            "openrouter" => Some(Self::OpenRouter),
            _ => None,
        }
    }

    /// The stable name that the API and the live test read.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WorkersAi => "workers-ai",
            Self::OpenRouter => "openrouter",
        }
    }

    /// The label that the page shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::WorkersAi => "Cloudflare Workers AI (AI binding)",
            Self::OpenRouter => "OpenRouter (direct fetch)",
        }
    }

    /// The model id, from configuration.
    #[must_use]
    pub fn model_name(self, config: &DemoConfig) -> String {
        match self {
            Self::WorkersAi => config.workers_ai_model.clone(),
            Self::OpenRouter => config.openrouter_model.clone(),
        }
    }

    /// The service that runs the model. The page shows this in the answer
    /// metadata line.
    #[must_use]
    pub fn service(self) -> &'static str {
        match self {
            Self::WorkersAi => "Workers AI",
            Self::OpenRouter => "OpenRouter",
        }
    }

    /// The address that the path calls. The Workers AI path calls the Worker
    /// binding, so its address is the binding, not a URL.
    #[must_use]
    pub fn address(self, config: &DemoConfig) -> String {
        match self {
            Self::WorkersAi => format!("binding {}", config.ai_binding),
            Self::OpenRouter => openrouter_address(&config.openrouter_base_url),
        }
    }

    /// The protocol of the address. The OpenRouter protocol follows the
    /// configured base URL.
    #[must_use]
    pub fn protocol(self, config: &DemoConfig) -> &'static str {
        match self {
            Self::WorkersAi => "HTTPS",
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

/// The endpoint of one chat completion.
fn completions_url(base: &str) -> String {
    let base = openrouter_address(base);
    format!("{base}/chat/completions")
}

/// One chat message of a Workers AI request.
#[derive(serde::Serialize)]
struct AiMessage<'a> {
    /// The role of the message.
    role: &'a str,
    /// The text of the message.
    content: &'a str,
}

/// The body of one Workers AI chat request.
#[derive(serde::Serialize)]
struct AiChat<'a> {
    /// The messages of the conversation.
    messages: [AiMessage<'a>; 1],
}

/// One message of an OpenRouter request.
#[derive(serde::Serialize)]
struct RequestMessage<'a> {
    /// The role of the message.
    role: &'a str,
    /// The text of the message.
    content: &'a str,
}

/// The body of one OpenRouter chat completion request.
#[derive(serde::Serialize)]
struct ChatCompletionRequest<'a> {
    /// The model id.
    model: &'a str,
    /// The messages of the conversation.
    messages: Vec<RequestMessage<'a>>,
}

/// The answer of one OpenRouter chat completion.
#[derive(serde::Deserialize)]
struct ChatCompletionAnswer {
    /// The choices of the answer.
    #[serde(default)]
    choices: Vec<ChatChoice>,
}

/// One choice of an OpenRouter answer.
#[derive(serde::Deserialize)]
struct ChatChoice {
    /// The assistant message of the choice.
    message: AnswerMessage,
}

/// The assistant message of one choice.
#[derive(serde::Deserialize)]
struct AnswerMessage {
    /// The text of the message.
    #[serde(default)]
    content: Option<String>,
}

/// One agent turn on the Workers AI binding. The binding answers one whole
/// text, so the response holds one chunk.
///
/// The input is a typed struct, not a `serde_json::Value`. The binding
/// serializes the input with `serde_wasm_bindgen`, which turns a JSON map into
/// a JavaScript `Map`. The model schema reads a plain object, so a `Map` fails
/// its `oneOf` check.
///
/// # Errors
/// A message that names the missing binding or the failed turn.
pub async fn workers_ai_turn(
    env: &Env,
    config: &DemoConfig,
    prompt: &str,
) -> Result<Response, String> {
    let ai = env
        .ai(&config.ai_binding)
        .map_err(|error| format!("the {} binding is absent: {error}", config.ai_binding))?;
    // The current Workers AI models take a chat `messages` list. The legacy
    // `prompt` field is gone from the models that are still in the catalog.
    let input = AiChat {
        messages: [AiMessage {
            role: "user",
            content: prompt,
        }],
    };
    let output: serde_json::Value = ai
        .run(&config.workers_ai_model, input)
        .await
        .map_err(|error| format!("the Workers AI turn failed: {error}"))?;
    let text = output
        .get("response")
        .and_then(serde_json::Value::as_str)
        .map_or_else(|| output.to_string(), str::to_string);
    // A silent model must not answer an empty chat turn. The page has no other
    // signal that the turn produced no text.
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

/// One agent turn through a direct OpenRouter `fetch`. The answer streams as
/// one chunk, because the endpoint answers one small JSON object.
///
/// # Errors
/// A message that names the missing secret, the provider status or the failed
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
    let body = serde_json::to_string(&ChatCompletionRequest {
        model: &config.openrouter_model,
        messages: vec![
            RequestMessage {
                role: "system",
                content: &config.agent_system_prompt,
            },
            RequestMessage {
                role: "user",
                content: prompt,
            },
        ],
    })
    .map_err(|error| format!("the OpenRouter request: {error}"))?;

    let headers = worker::Headers::new();
    headers
        .set("content-type", "application/json")
        .map_err(|error| format!("the OpenRouter request header: {error}"))?;
    headers
        .set("authorization", &format!("Bearer {key}"))
        .map_err(|error| format!("the OpenRouter authorization header: {error}"))?;
    let mut init = worker::RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(worker::wasm_bindgen::JsValue::from_str(&body)));
    let request = Request::new_with_init(&completions_url(&config.openrouter_base_url), &init)
        .map_err(|error| format!("the OpenRouter request: {error}"))?;
    let mut response = worker::Fetch::Request(request)
        .send()
        .await
        .map_err(|error| format!("the OpenRouter fetch: {error}"))?;
    let status = response.status_code();
    if !(200..300).contains(&status) {
        let detail = bounded_error_text(&mut response, ERROR_BODY_MAX_BYTES).await;
        return Err(format!(
            "the OpenRouter turn answered status {status}: {detail}"
        ));
    }
    let answer: ChatCompletionAnswer = response
        .json()
        .await
        .map_err(|error| format!("the OpenRouter answer: {error}"))?;
    let text = answer
        .choices
        .first()
        .and_then(|choice| choice.message.content.clone())
        .unwrap_or_default();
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

/// Reads at most `max` bytes of an error body.
async fn bounded_error_text(response: &mut Response, max: usize) -> String {
    let Ok(mut body) = response.stream() else {
        return String::new();
    };
    let mut out = Vec::new();
    while let Some(chunk) = body.next().await {
        let Ok(chunk) = chunk else {
            break;
        };
        let room = max.saturating_sub(out.len());
        if chunk.len() >= room {
            out.extend_from_slice(&chunk[..room]);
            break;
        }
        out.extend_from_slice(&chunk);
    }
    String::from_utf8_lossy(&out).into_owned()
}
