//! The configuration and the limits of the demo (root rule 8).
//!
//! Every value reads a Worker var. The default is documented on the field. A
//! bad value stops the first request with a message that names the var, never
//! a secret value.

use worker::Env;

/// The settings of one demo request.
#[derive(Clone, Debug)]
pub struct DemoConfig {
    /// The most sandboxes that the page and the live test may create at once.
    /// Default 3: the page shows three sandboxes at most.
    pub max_sandboxes: usize,
    /// The time limit of one command. Default 60 s: nginx's default
    /// `proxy_read_timeout`.
    pub exec_timeout_ms: u64,
    /// The most bytes that one file write accepts. Default 64 KiB: one nginx
    /// `large_client_header_buffers` buffer.
    pub file_max_bytes: usize,
    /// The most bytes of one prompt. Default 4 KiB: the gRPC default receive
    /// message size is 4 MiB, but a demo prompt is short.
    pub prompt_max_bytes: usize,
    /// The wait for the local model to load. Default 60 seconds.
    pub model_ready_timeout_ms: u64,
    /// The time between model readiness checks. Default 250 milliseconds.
    pub model_ready_retry_ms: u64,
    /// The most tokens in a local model reply. Default 64 for a short demo answer.
    pub local_model_reply_tokens: u32,
    /// The most arguments in one command. Default 32: the conventional
    /// `argv` bound of a small shell tool.
    pub command_max_argv: usize,
    /// The most bytes of one command. Default 4 KiB.
    pub command_max_bytes: usize,
    /// The most bytes of one control API JSON body. Default 128 KiB.
    pub control_body_max_bytes: usize,
    /// The most bytes of one error or unary answer that the demo reads.
    /// Default 2 KiB: enough for one Connect error message.
    pub error_text_max_bytes: usize,
    /// The Workers AI model id. Default
    /// `@cf/meta/llama-3.3-70b-instruct-fp8-fast`: a current fast model that
    /// answers a `messages` request.
    pub workers_ai_model: String,
    /// The OpenRouter base URL. Default `https://openrouter.ai/api`: the
    /// provider appends `/v1/chat/completions`.
    pub openrouter_base_url: String,
    /// The OpenRouter model id. Default `google/gemma-3-27b-it`: a paid,
    /// stable model at 0.08 USD per million input tokens and 0.16 USD per
    /// million output tokens. The free `baidu/ernie-5.5-flash-preview:free`
    /// model is rate-limited upstream (HTTP 429), so a live demo cannot rely
    /// on it.
    pub openrouter_model: String,
    /// The system prompt of the OpenRouter conversation. Default: one short
    /// sentence.
    pub agent_system_prompt: String,
    /// The Worker secret that holds the OpenRouter key.
    pub openrouter_secret: String,
    /// The `AI` binding name of the Worker. Default `AI`.
    pub ai_binding: String,
    /// The forwarded principal that the Worker gives the sandbox Durable
    /// Object (DO) on an agent-rpc call. Default `sandbox-demo`. The Worker
    /// writes it after its own check, and the DO trusts it.
    pub agent_principal: String,
}

impl Default for DemoConfig {
    fn default() -> Self {
        Self {
            max_sandboxes: 3,
            exec_timeout_ms: 60_000,
            file_max_bytes: 64 * 1024,
            prompt_max_bytes: 4 * 1024,
            model_ready_timeout_ms: 60_000,
            model_ready_retry_ms: 250,
            local_model_reply_tokens: 64,
            command_max_argv: 32,
            command_max_bytes: 4 * 1024,
            control_body_max_bytes: 128 * 1024,
            error_text_max_bytes: 2 * 1024,
            workers_ai_model: "@cf/meta/llama-3.3-70b-instruct-fp8-fast".to_string(),
            openrouter_base_url: "https://openrouter.ai/api".to_string(),
            openrouter_model: "google/gemma-3-27b-it".to_string(),
            agent_system_prompt: "You are a concise assistant. Answer in one short sentence."
                .to_string(),
            openrouter_secret: "OPENROUTER_API_KEY".to_string(),
            ai_binding: "AI".to_string(),
            agent_principal: "sandbox-demo".to_string(),
        }
    }
}

impl DemoConfig {
    /// The configuration from the Worker vars.
    ///
    /// # Errors
    /// A message that names the bad var.
    pub fn from_env(env: &Env) -> Result<Self, String> {
        let defaults = Self::default();
        Ok(Self {
            max_sandboxes: number(env, "MAX_SANDBOXES", defaults.max_sandboxes)?,
            exec_timeout_ms: number(env, "EXEC_TIMEOUT_MS", defaults.exec_timeout_ms as usize)?
                as u64,
            file_max_bytes: number(env, "FILE_MAX_BYTES", defaults.file_max_bytes)?,
            prompt_max_bytes: number(env, "PROMPT_MAX_BYTES", defaults.prompt_max_bytes)?,
            model_ready_timeout_ms: number(
                env,
                "MODEL_READY_TIMEOUT_MS",
                defaults.model_ready_timeout_ms as usize,
            )? as u64,
            model_ready_retry_ms: number(
                env,
                "MODEL_READY_RETRY_MS",
                defaults.model_ready_retry_ms as usize,
            )? as u64,
            local_model_reply_tokens: u32::try_from(number(
                env,
                "LOCAL_MODEL_REPLY_TOKENS",
                defaults.local_model_reply_tokens as usize,
            )?)
            .map_err(|_| "LOCAL_MODEL_REPLY_TOKENS is too large")?,
            command_max_argv: number(env, "COMMAND_MAX_ARGV", defaults.command_max_argv)?,
            command_max_bytes: number(env, "COMMAND_MAX_BYTES", defaults.command_max_bytes)?,
            control_body_max_bytes: number(
                env,
                "CONTROL_BODY_MAX_BYTES",
                defaults.control_body_max_bytes,
            )?,
            error_text_max_bytes: number(
                env,
                "ERROR_TEXT_MAX_BYTES",
                defaults.error_text_max_bytes,
            )?,
            workers_ai_model: text(env, "WORKERS_AI_MODEL", defaults.workers_ai_model),
            openrouter_base_url: text(env, "OPENROUTER_BASE_URL", defaults.openrouter_base_url),
            openrouter_model: text(env, "OPENROUTER_MODEL", defaults.openrouter_model),
            agent_system_prompt: text(env, "AGENT_SYSTEM_PROMPT", defaults.agent_system_prompt),
            openrouter_secret: text(env, "OPENROUTER_SECRET", defaults.openrouter_secret),
            ai_binding: text(env, "AI_BINDING", defaults.ai_binding),
            agent_principal: text(env, "AGENT_RPC_LOCAL_PRINCIPAL", defaults.agent_principal),
        })
    }
}

/// A text var, or `default` when it is absent or empty.
fn text(env: &Env, name: &str, default: String) -> String {
    env.var(name)
        .map(|value| value.to_string())
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or(default)
}

/// A number var, or `default` when it is absent.
fn number(env: &Env, name: &str, default: usize) -> Result<usize, String> {
    let Some(value) = env.var(name).map(|value| value.to_string()).ok() else {
        return Ok(default);
    };
    value
        .trim()
        .parse::<usize>()
        .map_err(|error| format!("the Worker var {name} is not a number: {error}"))
}
