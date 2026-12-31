//! Transport port trait and native `stdio` subprocess driver for the Agent Client Protocol (ACP).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_core::valtron::{EventQueue, SendWakeCallback, WakeCallback, WakeResult};
use serde_json::{json, Value};

/// Thread-safe one-shot wake callback registry that stays `Send + Sync` on both native and `wasm32`.
#[derive(Default)]
pub struct SendWakeRegistry {
    #[cfg(all(not(feature = "multi"), target_family = "wasm"))]
    local_callbacks: Mutex<Vec<foundation_compact::SendWrapper<WakeCallback>>>,
    send_callbacks: Mutex<Vec<SendWakeCallback>>,
}

impl std::fmt::Debug for SendWakeRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendWakeRegistry").finish_non_exhaustive()
    }
}

impl SendWakeRegistry {
    /// Creates an empty wake callback registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a [`WakeCallback`] fired once on the next readiness transition.
    ///
    /// Returns [`WakeResult::NotSupported`] on native builds without `multi`,
    /// where callers use [`Self::register_send`] instead.
    #[must_use]
    pub fn register(&self, cb: WakeCallback) -> WakeResult {
        #[cfg(feature = "multi")]
        {
            self.register_send(Box::new(cb));
            WakeResult::Successful
        }
        #[cfg(all(not(feature = "multi"), target_family = "wasm"))]
        {
            if let Ok(mut guard) = self.local_callbacks.lock() {
                guard.push(foundation_compact::SendWrapper::new(cb));
            }
            WakeResult::Successful
        }
        #[cfg(all(not(feature = "multi"), not(target_family = "wasm")))]
        {
            let _ = cb;
            WakeResult::NotSupported
        }
    }

    /// Registers a [`SendWakeCallback`] that may be fired from any thread.
    pub fn register_send(&self, cb: SendWakeCallback) {
        if let Ok(mut guard) = self.send_callbacks.lock() {
            guard.push(cb);
        }
    }

    /// Fires all registered callbacks once outside the lock.
    pub fn fire(&self) {
        let send_cbs = self
            .send_callbacks
            .lock()
            .map_or_default(|mut g| std::mem::take(&mut *g));
        for cb in send_cbs {
            cb();
        }
        #[cfg(all(not(feature = "multi"), target_family = "wasm"))]
        {
            let local_cbs = self
                .local_callbacks
                .lock()
                .map_or_default(|mut g| std::mem::take(&mut *g));
            for cb in local_cbs {
                (*cb)();
            }
        }
    }
}

use crate::types::base_types::{
    Messages, ModelId, ModelInteraction, ModelParams, UserModelContent,
};

use super::config::AcpConfig;
#[cfg(not(target_family = "wasm"))]
use super::config::AcpProtocolDialect;
use super::error::AcpError;
use super::jsonrpc::AcpSessionUpdate;

/// One item delivered from an ACP transport into the Valtron [`EventQueue`].
#[derive(Debug, Clone, PartialEq)]
pub enum AcpStreamItem {
    /// Incremental session update event.
    Update(AcpSessionUpdate),
    /// Prompt turn finished cleanly.
    Completed {
        /// Final stop reason.
        stop_reason: String,
    },
    /// Terminal structured error.
    Error(AcpError),
}

/// Active ACP prompt session handle backed by a bounded Valtron [`EventQueue`] and [`SendWakeRegistry`].
pub struct AcpSessionHandle {
    /// Session identifier assigned by `session/new` (or a placeholder while handshaking).
    pub session_id: String,
    /// Bounded queue receiving incremental ACP stream items.
    pub queue: EventQueue<AcpStreamItem>,
    /// Readiness registry woken whenever an item is pushed or the queue closes.
    pub wake_registry: Arc<SendWakeRegistry>,
    /// Shared cancellation flag.
    pub cancelled: Arc<AtomicBool>,
    /// Callback invoked on cancellation to forward `session/cancel` and kill the child process.
    cancel_hook: Arc<dyn Fn() + Send + Sync>,
    /// Observable count of active child processes owned by the transport.
    pub active_processes: Arc<AtomicUsize>,
}

impl std::fmt::Debug for AcpSessionHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AcpSessionHandle")
            .field("session_id", &self.session_id)
            .field("queue_len", &self.queue.len())
            .field("queue_closed", &self.queue.is_closed())
            .field("cancelled", &self.cancelled.load(Ordering::SeqCst))
            .field(
                "active_processes",
                &self.active_processes.load(Ordering::SeqCst),
            )
            .finish_non_exhaustive()
    }
}

impl AcpSessionHandle {
    /// Creates a new session handle wired to a bounded [`EventQueue`], [`SendWakeRegistry`], and cancel callback.
    #[must_use]
    pub fn new(
        session_id: impl Into<String>,
        queue: EventQueue<AcpStreamItem>,
        wake_registry: Arc<SendWakeRegistry>,
        cancelled: Arc<AtomicBool>,
        cancel_hook: Arc<dyn Fn() + Send + Sync>,
        active_processes: Arc<AtomicUsize>,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            queue,
            wake_registry,
            cancelled,
            cancel_hook,
            active_processes,
        }
    }

    /// Cancels the active ACP session idempotently, forwarding `session/cancel` and triggering cleanup.
    pub fn cancel(&self) {
        if !self.cancelled.swap(true, Ordering::SeqCst) {
            (self.cancel_hook)();
        }
    }

    /// Returns `true` when cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Returns the count of live subprocesses currently owned by the transport.
    #[must_use]
    pub fn active_process_count(&self) -> usize {
        self.active_processes.load(Ordering::SeqCst)
    }
}

/// Port trait abstracting ACP session transport for real `stdio` processes and deterministic tests.
pub trait AcpTransport: Send + Sync {
    /// Starts one ACP prompt execution (`initialize` -> `session/new` -> `session/prompt`) and
    /// returns an incremental [`AcpSessionHandle`] backed by Valtron [`EventQueue`].
    ///
    /// # Errors
    ///
    /// Returns [`AcpError`] when preflight validation or process launch fails immediately.
    fn open_prompt_stream(
        &self,
        config: &AcpConfig,
        model_id: &ModelId,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
        ctx: &Ctx,
    ) -> Result<AcpSessionHandle, AcpError>;

    /// Returns the number of live child processes currently managed by this transport.
    fn active_process_count(&self) -> usize;
}

/// Serializes a [`ModelInteraction`] into ACP `session/prompt` parameters.
#[must_use]
pub fn build_prompt_params(
    session_id: &str,
    model_id: &ModelId,
    interaction: &ModelInteraction,
    params: Option<&ModelParams>,
) -> Value {
    let prompt_blocks: Vec<Value> = interaction
        .messages
        .iter()
        .map(|msg| match msg {
            Messages::User { role, content, .. } => {
                let text = match content {
                    UserModelContent::Text(t) => t.content.clone(),
                    UserModelContent::Image(img) => {
                        format!("[image:{:?}:{} bytes]", img.mime_type, img.b64.len())
                    }
                };
                json!({
                    "role": role.as_wire(),
                    "type": "text",
                    "text": text,
                })
            }
            Messages::Assistant { content, .. } => {
                let text = match content {
                    crate::types::base_types::ModelOutput::Text(t) => t.content.clone(),
                    other => format!("{other:?}"),
                };
                json!({
                    "role": "assistant",
                    "type": "text",
                    "text": text,
                })
            }
            Messages::ToolResult {
                tool_call_id,
                name,
                content,
                ..
            } => {
                let text = match content {
                    UserModelContent::Text(t) => t.content.clone(),
                    UserModelContent::Image(_) => String::from("[image]"),
                };
                json!({
                    "role": "tool",
                    "toolCallId": tool_call_id,
                    "name": name,
                    "type": "text",
                    "text": text,
                })
            }
        })
        .collect();

    let mut payload = json!({
        "sessionId": session_id,
        "model": model_id.name(),
        "prompt": prompt_blocks,
    });
    if let Some(system_prompt) = &interaction.system_prompt {
        payload["systemPrompt"] = Value::String(system_prompt.clone());
    }
    if let Some(model_params) = params {
        payload["maxTokens"] = json!(model_params.max_tokens);
        payload["temperature"] = json!(model_params.temperature);
    }
    payload
}

// ============================================================================
// Native `stdio` child-process transport
// ============================================================================

/// Fixed allowlist of non-secret operating system (OS) runtime locator variables.
#[cfg(not(target_family = "wasm"))]
const HOST_RUNTIME_ENV_ALLOWLIST: &[&str] = &[
    "HOME",
    "USER",
    "TMPDIR",
    "LANG",
    "XDG_CONFIG_HOME",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
];

/// Extracts an optional sub-model identifier from a routed ACP model name.
#[cfg(not(target_family = "wasm"))]
fn extract_sub_model_id(harness_name: &str, model_name: &str) -> Option<String> {
    let prefixes = [
        format!("acp:{harness_name}/"),
        format!("acp/{harness_name}/"),
        format!("{harness_name}/"),
    ];
    for prefix in &prefixes {
        if let Some(rest) = model_name.strip_prefix(prefix.as_str()) {
            let trimmed = rest.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Flattens a [`ModelInteraction`] into a single prompt string for `turn/start`.
#[cfg(not(target_family = "wasm"))]
fn flatten_interaction_prompt(interaction: &ModelInteraction) -> String {
    if interaction.messages.len() == 1 {
        if let Messages::User {
            content: UserModelContent::Text(t),
            ..
        } = &interaction.messages[0]
        {
            return t.content.clone();
        }
    }
    interaction
        .messages
        .iter()
        .map(|msg| match msg {
            Messages::User { role, content, .. } => {
                let text = match content {
                    UserModelContent::Text(t) => t.content.clone(),
                    UserModelContent::Image(img) => {
                        format!("[image:{:?}:{} bytes]", img.mime_type, img.b64.len())
                    }
                };
                format!("{}: {text}", role.as_wire())
            }
            Messages::Assistant { content, .. } => {
                let text = match content {
                    crate::types::base_types::ModelOutput::Text(t) => t.content.clone(),
                    other => format!("{other:?}"),
                };
                format!("assistant: {text}")
            }
            Messages::ToolResult { name, content, .. } => {
                let text = match content {
                    UserModelContent::Text(t) => t.content.clone(),
                    UserModelContent::Image(_) => String::from("[image]"),
                };
                format!("tool({name}): {text}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Extracts a human-readable error message from a Codex App-Server error value.
#[cfg(not(target_family = "wasm"))]
fn extract_codex_error_message(error_val: Option<&Value>, fallback: &str) -> String {
    let Some(val) = error_val else {
        return String::from(fallback);
    };
    if let Some(msg) = val.get("message").and_then(Value::as_str) {
        if !msg.trim().is_empty() {
            return msg.to_string();
        }
    }
    if let Some(s) = val.as_str() {
        if !s.trim().is_empty() {
            return s.to_string();
        }
    }
    if val.is_null() {
        return String::from(fallback);
    }
    val.to_string()
}

/// Extracts token usage counters from a Codex App-Server `thread/tokenUsage/updated` payload.
#[cfg(not(target_family = "wasm"))]
fn extract_codex_usage(params: &Value) -> Option<(u64, u64, u64)> {
    let token_usage = params
        .get("tokenUsage")
        .or_else(|| params.get("token_usage"))
        .and_then(Value::as_object)?;
    let usage_obj = token_usage
        .get("last")
        .and_then(Value::as_object)
        .or_else(|| token_usage.get("total").and_then(Value::as_object))?;
    let input = usage_obj
        .get("inputTokens")
        .or_else(|| usage_obj.get("input_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let output = usage_obj
        .get("outputTokens")
        .or_else(|| usage_obj.get("output_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let total = usage_obj
        .get("totalTokens")
        .or_else(|| usage_obj.get("total_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or_else(|| input.saturating_add(output));
    Some((input, output, total))
}

/// Drives the native `OpenAI` Codex App-Server JSON-RPC session over `stdio`.
#[cfg(not(target_family = "wasm"))]
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn run_codex_app_server_protocol<W, R, P>(
    worker_config: &AcpConfig,
    worker_model_id: &ModelId,
    worker_interaction: &ModelInteraction,
    worker_session_id: &Arc<Mutex<String>>,
    worker_codex_turn: &Arc<Mutex<(Option<String>, Option<String>)>>,
    redactor: &super::error::AcpRedactor,
    write_msg: &W,
    read_next_message: &mut R,
    push_item: &P,
) -> Result<String, AcpError>
where
    W: Fn(&super::jsonrpc::JsonRpcMessage) -> Result<(), AcpError>,
    R: FnMut() -> Result<Option<super::jsonrpc::JsonRpcMessage>, AcpError>,
    P: Fn(AcpStreamItem) -> bool,
{
    use std::collections::VecDeque;

    use super::jsonrpc::{JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcRequest};

    // Step 1: initialize
    let init_id = JsonRpcId::Number(1);
    let init_req = JsonRpcMessage::Request(JsonRpcRequest::new(
        init_id.clone(),
        "initialize",
        Some(json!({
            "clientInfo": {
                "name": "foundation_ai",
                "version": env!("CARGO_PKG_VERSION"),
            }
        })),
    ));
    write_msg(&init_req)?;

    loop {
        let Some(msg) = read_next_message()? else {
            return Err(AcpError::ProtocolViolation {
                message: String::from("codex app-server closed stdout before initialize response"),
            });
        };
        if let JsonRpcMessage::Response(resp) = msg {
            if resp.id == init_id {
                if let Some(err) = resp.error {
                    return Err(redactor.redact_error(AcpError::JsonRpc {
                        code: err.code,
                        message: err.message,
                    }));
                }
                break;
            }
        }
    }

    // Step 2: initialized notification
    let initialized_note =
        JsonRpcMessage::Notification(JsonRpcNotification::new("initialized", None));
    write_msg(&initialized_note)?;

    // Step 3: thread/start
    let thread_req_id = JsonRpcId::Number(2);
    let cwd = worker_config
        .working_dir
        .clone()
        .or_else(|| std::env::current_dir().ok())
        .map(|p| p.display().to_string());
    let sub_model = extract_sub_model_id(worker_config.harness.name(), worker_model_id.name());
    let mut thread_params = json!({
        "approvalPolicy": "never",
        "sandbox": "read-only",
        "ephemeral": true,
    });
    if let Some(dir) = cwd {
        thread_params["cwd"] = Value::String(dir);
    }
    if let Some(ref model_name) = sub_model {
        thread_params["model"] = Value::String(model_name.clone());
    }
    if let Some(ref system_prompt) = worker_interaction.system_prompt {
        if !system_prompt.trim().is_empty() {
            thread_params["baseInstructions"] = Value::String(system_prompt.clone());
        }
    }
    let thread_req = JsonRpcMessage::Request(JsonRpcRequest::new(
        thread_req_id.clone(),
        "thread/start",
        Some(thread_params),
    ));
    write_msg(&thread_req)?;

    let thread_id = loop {
        let Some(msg) = read_next_message()? else {
            return Err(AcpError::ProtocolViolation {
                message: String::from(
                    "codex app-server closed stdout before thread/start response",
                ),
            });
        };
        if let JsonRpcMessage::Response(resp) = msg {
            if resp.id == thread_req_id {
                if let Some(err) = resp.error {
                    return Err(redactor.redact_error(AcpError::JsonRpc {
                        code: err.code,
                        message: err.message,
                    }));
                }
                let tid = resp
                    .result
                    .as_ref()
                    .and_then(|v| v.get("thread"))
                    .and_then(|t| t.get("id"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| AcpError::ProtocolViolation {
                        message: String::from("thread/start response missing result.thread.id"),
                    })?
                    .to_string();
                break tid;
            }
        }
    };

    if let Ok(mut guard) = worker_session_id.lock() {
        (*guard).clone_from(&thread_id);
    }
    if let Ok(mut guard) = worker_codex_turn.lock() {
        guard.0 = Some(thread_id.clone());
    }

    // Step 4: turn/start (buffer interleaved notifications until response arrives)
    let turn_req_id = JsonRpcId::Number(3);
    let prompt_text = flatten_interaction_prompt(worker_interaction);
    let mut turn_params = json!({
        "threadId": thread_id,
        "input": [{ "type": "text", "text": prompt_text }],
    });
    if let Some(ref model_name) = sub_model {
        turn_params["model"] = Value::String(model_name.clone());
    }
    let turn_req = JsonRpcMessage::Request(JsonRpcRequest::new(
        turn_req_id.clone(),
        "turn/start",
        Some(turn_params),
    ));
    write_msg(&turn_req)?;

    let mut buffered_notifications = VecDeque::<JsonRpcNotification>::new();
    let turn_id = loop {
        let Some(msg) = read_next_message()? else {
            return Err(AcpError::ProtocolViolation {
                message: String::from("codex app-server closed stdout before turn/start response"),
            });
        };
        match msg {
            JsonRpcMessage::Response(resp) if resp.id == turn_req_id => {
                if let Some(err) = resp.error {
                    return Err(redactor.redact_error(AcpError::JsonRpc {
                        code: err.code,
                        message: err.message,
                    }));
                }
                let tid = resp
                    .result
                    .as_ref()
                    .and_then(|v| v.get("turn"))
                    .and_then(|t| t.get("id"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| AcpError::ProtocolViolation {
                        message: String::from("turn/start response missing result.turn.id"),
                    })?
                    .to_string();
                break tid;
            }
            JsonRpcMessage::Notification(note) => {
                buffered_notifications.push_back(note);
            }
            _ => {}
        }
    };

    if let Ok(mut guard) = worker_codex_turn.lock() {
        guard.1 = Some(turn_id);
    }

    // Step 6: stream notifications until turn/completed or terminal error
    loop {
        let note = if let Some(buffered) = buffered_notifications.pop_front() {
            buffered
        } else {
            let Some(msg) = read_next_message()? else {
                return Err(AcpError::ProtocolViolation {
                    message: String::from(
                        "codex app-server closed stdout before turn/completed notification",
                    ),
                });
            };
            match msg {
                JsonRpcMessage::Notification(n) => n,
                JsonRpcMessage::Request(_) | JsonRpcMessage::Response(_) => continue,
            }
        };

        let params = note.params.as_ref();
        match note.method.as_str() {
            "item/agentMessage/delta" => {
                if let Some(delta) = params
                    .and_then(|p| p.get("delta"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    if !push_item(AcpStreamItem::Update(AcpSessionUpdate::TextDelta {
                        session_id: thread_id.clone(),
                        text: delta.to_string(),
                    })) {
                        return Err(AcpError::Cancelled {
                            message: String::from("stream consumer closed"),
                        });
                    }
                }
            }
            "item/reasoning/textDelta" | "item/reasoning/summaryTextDelta" => {
                if let Some(delta) = params
                    .and_then(|p| p.get("delta"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    if !push_item(AcpStreamItem::Update(AcpSessionUpdate::ThoughtDelta {
                        session_id: thread_id.clone(),
                        text: delta.to_string(),
                    })) {
                        return Err(AcpError::Cancelled {
                            message: String::from("stream consumer closed"),
                        });
                    }
                }
            }
            "thread/tokenUsage/updated" => {
                if let Some((input_tokens, output_tokens, total_tokens)) =
                    params.and_then(extract_codex_usage)
                {
                    if !push_item(AcpStreamItem::Update(AcpSessionUpdate::Usage {
                        session_id: thread_id.clone(),
                        input_tokens,
                        output_tokens,
                        total_tokens,
                    })) {
                        return Err(AcpError::Cancelled {
                            message: String::from("stream consumer closed"),
                        });
                    }
                }
            }
            "turn/completed" => {
                let turn_obj = params.and_then(|p| p.get("turn"));
                let status = turn_obj
                    .and_then(|t| t.get("status"))
                    .and_then(Value::as_str)
                    .unwrap_or("completed");
                match status {
                    "completed" => return Ok(String::from("end_turn")),
                    "interrupted" => {
                        return Err(AcpError::Cancelled {
                            message: String::from("codex turn interrupted"),
                        });
                    }
                    "failed" => {
                        let err_val = turn_obj.and_then(|t| t.get("error"));
                        let message = extract_codex_error_message(err_val, "codex turn failed");
                        return Err(redactor.redact_error(AcpError::JsonRpc {
                            code: -32000,
                            message,
                        }));
                    }
                    other => return Ok(other.to_string()),
                }
            }
            "error" => {
                let will_retry = params
                    .and_then(|p| p.get("willRetry"))
                    .and_then(Value::as_bool);
                if will_retry == Some(true) {
                    tracing::debug!("skipping retryable codex app-server error notification");
                } else {
                    let err_val = params.and_then(|p| p.get("error")).or(params);
                    let message = extract_codex_error_message(err_val, "codex app-server error");
                    return Err(redactor.redact_error(AcpError::JsonRpc {
                        code: -32000,
                        message,
                    }));
                }
            }
            other => {
                tracing::debug!(
                    method = %other,
                    "skipping informational codex app-server notification"
                );
            }
        }
    }
}

/// Native `stdio` child-process transport speaking JSON-RPC 2.0 to an external ACP harness.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug, Default)]
pub struct StdioProcessTransport {
    active_processes: Arc<AtomicUsize>,
}

#[cfg(not(target_family = "wasm"))]
impl StdioProcessTransport {
    /// Creates a new native `stdio` process transport with zero active child processes.
    #[must_use]
    pub fn new() -> Self {
        Self {
            active_processes: Arc::new(AtomicUsize::new(0)),
        }
    }
}

#[cfg(not(target_family = "wasm"))]
impl AcpTransport for StdioProcessTransport {
    #[tracing::instrument(skip(self, config, interaction, params, ctx), fields(harness = config.harness.name(), model = model_id.name()))]
    fn open_prompt_stream(
        &self,
        config: &AcpConfig,
        model_id: &ModelId,
        interaction: &ModelInteraction,
        params: Option<&ModelParams>,
        ctx: &Ctx,
    ) -> Result<AcpSessionHandle, AcpError> {
        use std::io::{Read, Write};
        use std::process::{Child, ChildStdin, Command, Stdio};
        use std::sync::{Condvar, Mutex};
        use std::time::Duration;

        use super::jsonrpc::{
            FrameEncoder, IncrementalFrameDecoder, JsonRpcId, JsonRpcMessage, JsonRpcNotification,
            JsonRpcRequest,
        };

        config.validate()?;
        let redactor = config.build_redactor();
        let command_bin = config.resolved_command().to_string();
        let command_args = config.resolved_args();

        let mut cmd = Command::new(&command_bin);
        cmd.args(&command_args)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if config.inherit_path {
            if let Ok(path_var) = std::env::var("PATH") {
                cmd.env("PATH", path_var);
            }
        }
        if config.inherit_host_runtime_env {
            for key in HOST_RUNTIME_ENV_ALLOWLIST {
                if let Ok(value) = std::env::var(key) {
                    cmd.env(key, value);
                }
            }
        }
        for (key, value) in config.child_environment() {
            cmd.env(key, value);
        }
        if let Some(dir) = &config.working_dir {
            cmd.current_dir(dir);
        }

        tracing::info!(
            command = %command_bin,
            harness = config.harness.name(),
            "spawning ACP stdio child process"
        );

        let mut child = cmd.spawn().map_err(|error| {
            redactor.redact_error(AcpError::Transport {
                message: format!("failed to spawn ACP command '{command_bin}': {error}"),
            })
        })?;

        self.active_processes.fetch_add(1, Ordering::SeqCst);

        let stdin = child.stdin.take().ok_or_else(|| AcpError::Transport {
            message: String::from("ACP child process missing piped stdin"),
        })?;
        let stdout = child.stdout.take().ok_or_else(|| AcpError::Transport {
            message: String::from("ACP child process missing piped stdout"),
        })?;
        let stderr = child.stderr.take().ok_or_else(|| AcpError::Transport {
            message: String::from("ACP child process missing piped stderr"),
        })?;

        let queue = EventQueue::<AcpStreamItem>::bounded(config.queue_capacity);
        let wake_registry = Arc::new(SendWakeRegistry::new());
        let cancelled = Arc::new(AtomicBool::new(false));
        let timed_out = Arc::new(AtomicBool::new(false));
        let terminal_emitted = Arc::new(AtomicBool::new(false));
        let session_id_shared = Arc::new(Mutex::new(String::from("pending")));
        let codex_turn_state: Arc<Mutex<(Option<String>, Option<String>)>> =
            Arc::new(Mutex::new((None, None)));

        let child_slot: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(Some(child)));
        let stdin_slot: Arc<Mutex<Option<ChildStdin>>> = Arc::new(Mutex::new(Some(stdin)));
        let done_signal = Arc::new((Mutex::new(false), Condvar::new()));
        let cancel_signal = Arc::new((Mutex::new(false), Condvar::new()));

        let stderr_buffer = Arc::new(Mutex::new(Vec::<u8>::new()));
        let max_stderr_bytes = config.max_stderr_bytes;
        let stderr_buf_reader = Arc::clone(&stderr_buffer);
        std::thread::spawn(move || {
            let mut reader = stderr;
            let mut chunk = [0u8; 4096];
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if let Ok(mut guard) = stderr_buf_reader.lock() {
                            let room = max_stderr_bytes.saturating_sub(guard.len());
                            if room > 0 {
                                let take = n.min(room);
                                guard.extend_from_slice(&chunk[..take]);
                            }
                        }
                    }
                }
            }
        });

        let send_cancel_notification = {
            let stdin_slot = Arc::clone(&stdin_slot);
            let session_id_shared = Arc::clone(&session_id_shared);
            let codex_turn_state = Arc::clone(&codex_turn_state);
            let protocol_dialect = config.protocol_dialect;
            let framing = config.framing;
            let max_frame_bytes = config.max_frame_bytes;
            Arc::new(move || match protocol_dialect {
                AcpProtocolDialect::CodexAppServer => {
                    let ids = codex_turn_state
                        .lock()
                        .map_or((None, None), |guard| guard.clone());
                    if let (Some(thread_id), Some(turn_id)) = ids {
                        let req = JsonRpcMessage::Request(JsonRpcRequest::new(
                            JsonRpcId::Number(999),
                            "turn/interrupt",
                            Some(json!({
                                "threadId": thread_id,
                                "turnId": turn_id,
                            })),
                        ));
                        if let Ok(bytes) = FrameEncoder::encode(framing, &req, max_frame_bytes) {
                            if let Ok(mut guard) = stdin_slot.lock() {
                                if let Some(ref mut writer) = *guard {
                                    let _ = writer.write_all(&bytes);
                                    let _ = writer.flush();
                                }
                            }
                        }
                    } else if let Ok(mut guard) = stdin_slot.lock() {
                        let _ = guard.take();
                    }
                }
                AcpProtocolDialect::Acp => {
                    let sid = session_id_shared
                        .lock()
                        .map_or_else(|_| String::from("pending"), |g| g.clone());
                    let note = JsonRpcMessage::Notification(JsonRpcNotification::new(
                        "session/cancel",
                        Some(json!({ "sessionId": sid })),
                    ));
                    if let Ok(bytes) = FrameEncoder::encode(framing, &note, max_frame_bytes) {
                        if let Ok(mut guard) = stdin_slot.lock() {
                            if let Some(ref mut writer) = *guard {
                                let _ = writer.write_all(&bytes);
                                let _ = writer.flush();
                            }
                        }
                    }
                }
            })
        };

        let kill_and_reap = {
            let child_slot = Arc::clone(&child_slot);
            let stdin_slot = Arc::clone(&stdin_slot);
            let active_processes = Arc::clone(&self.active_processes);
            Arc::new(move || -> Option<i32> {
                if let Ok(mut guard) = stdin_slot.lock() {
                    let _ = guard.take();
                }
                let maybe_child = child_slot.lock().ok().and_then(|mut guard| guard.take());
                if let Some(mut child_proc) = maybe_child {
                    let code = if let Ok(Some(status)) = child_proc.try_wait() {
                        status.code()
                    } else {
                        let _ = child_proc.kill();
                        child_proc.wait().ok().and_then(|s| s.code())
                    };
                    active_processes.fetch_sub(1, Ordering::SeqCst);
                    tracing::debug!(exit_code = ?code, "reaped ACP child process");
                    code
                } else {
                    None
                }
            })
        };

        let cancel_hook = {
            let send_cancel = Arc::clone(&send_cancel_notification);
            let cancel_signal = Arc::clone(&cancel_signal);
            let queue_c = queue.clone();
            let wake_c = Arc::clone(&wake_registry);
            let terminal_c = Arc::clone(&terminal_emitted);
            Arc::new(move || {
                tracing::debug!("forwarding ACP session/cancel to child process");
                send_cancel();
                if !terminal_c.swap(true, Ordering::SeqCst) {
                    // Drain buffered unread items and deliver Cancelled promptly.
                    while queue_c.pop().is_ok() {}
                    let _ = queue_c.push(AcpStreamItem::Error(AcpError::Cancelled {
                        message: String::from("session cancelled by caller"),
                    }));
                    let _ = queue_c.close();
                    wake_c.fire();
                }
                if let Ok(mut flag) = cancel_signal.0.lock() {
                    *flag = true;
                    cancel_signal.1.notify_all();
                }
            })
        };

        // Watchdog thread enforces prompt timeout and cancel grace before forced kill + wait.
        let watchdog_done = Arc::clone(&done_signal);
        let watchdog_cancel = Arc::clone(&cancel_signal);
        let watchdog_cancelled = Arc::clone(&cancelled);
        let watchdog_timed_out = Arc::clone(&timed_out);
        let watchdog_terminal = Arc::clone(&terminal_emitted);
        let watchdog_queue = queue.clone();
        let watchdog_wake = Arc::clone(&wake_registry);
        let watchdog_send_cancel = Arc::clone(&send_cancel_notification);
        let watchdog_kill = Arc::clone(&kill_and_reap);
        let total_timeout_ms = config
            .initialize_timeout_ms
            .saturating_add(config.prompt_timeout_ms);
        let cancel_grace_ms = config.cancel_grace_ms;

        std::thread::spawn(move || {
            let deadline_dur = Duration::from_millis(total_timeout_ms);
            let mut started_cancel = false;
            if let Ok(guard) = watchdog_cancel.0.lock() {
                if *guard {
                    started_cancel = true;
                } else {
                    let (g, wait_res) = watchdog_cancel
                        .1
                        .wait_timeout_while(guard, deadline_dur, |flag| {
                            !*flag && !watchdog_done.0.lock().map_or(true, |d| *d)
                        })
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    started_cancel = *g;
                    if wait_res.timed_out() && !watchdog_done.0.lock().map_or(true, |d| *d) {
                        watchdog_timed_out.store(true, Ordering::SeqCst);
                        tracing::warn!(timeout_ms = total_timeout_ms, "ACP session timed out");
                        watchdog_send_cancel();
                        if !watchdog_terminal.swap(true, Ordering::SeqCst) {
                            while watchdog_queue.pop().is_ok() {}
                            let _ = watchdog_queue.push(AcpStreamItem::Error(AcpError::Timeout {
                                phase: String::from("session/prompt"),
                                timeout_ms: total_timeout_ms,
                            }));
                            let _ = watchdog_queue.close();
                            watchdog_wake.fire();
                        }
                    }
                }
            }

            let is_done = watchdog_done.0.lock().map_or(true, |d| *d);
            if !is_done
                && (started_cancel
                    || watchdog_cancelled.load(Ordering::SeqCst)
                    || watchdog_timed_out.load(Ordering::SeqCst))
            {
                if let Ok(guard) = watchdog_done.0.lock() {
                    let _ = watchdog_done.1.wait_timeout_while(
                        guard,
                        Duration::from_millis(cancel_grace_ms),
                        |done| !*done,
                    );
                }
                let _ = watchdog_kill();
            }
        });

        // Main ACP protocol worker thread: handshake -> prompt -> incremental streaming -> cleanup.
        let worker_config = config.clone();
        let worker_model_id = model_id.clone();
        let worker_interaction = interaction.clone();
        let worker_params = params.cloned();
        let worker_queue = queue.clone();
        let worker_wake = Arc::clone(&wake_registry);
        let worker_cancelled = Arc::clone(&cancelled);
        let worker_timed_out = Arc::clone(&timed_out);
        let worker_terminal = Arc::clone(&terminal_emitted);
        let worker_session_id = Arc::clone(&session_id_shared);
        let worker_codex_turn = Arc::clone(&codex_turn_state);
        let worker_stdin = Arc::clone(&stdin_slot);
        let worker_stderr = Arc::clone(&stderr_buffer);
        let worker_kill = Arc::clone(&kill_and_reap);
        let worker_done = Arc::clone(&done_signal);
        let worker_cancel_sig = Arc::clone(&cancel_signal);
        let _clock = ctx.clock();

        std::thread::spawn(move || {
            let push_item = |item: AcpStreamItem| -> bool {
                let mut pending = item;
                loop {
                    if worker_cancelled.load(Ordering::SeqCst)
                        || worker_timed_out.load(Ordering::SeqCst)
                    {
                        return false;
                    }
                    match worker_queue.push(pending) {
                        Ok(()) => {
                            worker_wake.fire();
                            return true;
                        }
                        Err(err) => {
                            if err.is_closed() {
                                return false;
                            }
                            pending = err.into_inner();
                            std::thread::sleep(Duration::from_millis(1));
                        }
                    }
                }
            };

            let write_msg = |msg: &JsonRpcMessage| -> Result<(), AcpError> {
                let bytes = FrameEncoder::encode(
                    worker_config.framing,
                    msg,
                    worker_config.max_frame_bytes,
                )?;
                let mut guard = worker_stdin.lock().map_err(|_| AcpError::Transport {
                    message: String::from("ACP stdin lock poisoned"),
                })?;
                let Some(ref mut writer) = *guard else {
                    return Err(AcpError::Transport {
                        message: String::from("ACP stdin already closed"),
                    });
                };
                writer
                    .write_all(&bytes)
                    .and_then(|()| writer.flush())
                    .map_err(|error| {
                        redactor.redact_error(AcpError::Transport {
                            message: format!("failed to write to ACP stdin: {error}"),
                        })
                    })
            };

            let mut decoder = IncrementalFrameDecoder::new_with_dialect(
                worker_config.framing,
                worker_config.max_frame_bytes,
                worker_config.protocol_dialect,
            );
            let mut stdout_reader = stdout;
            let mut read_buf = [0u8; 4096];
            let mut pending_msgs = std::collections::VecDeque::<JsonRpcMessage>::new();

            let mut read_next_message = || -> Result<Option<JsonRpcMessage>, AcpError> {
                loop {
                    if let Some(msg) = pending_msgs.pop_front() {
                        return Ok(Some(msg));
                    }
                    if worker_cancelled.load(Ordering::SeqCst) {
                        return Err(AcpError::Cancelled {
                            message: String::from("session cancelled"),
                        });
                    }
                    if worker_timed_out.load(Ordering::SeqCst) {
                        return Err(AcpError::Timeout {
                            phase: String::from("session/prompt"),
                            timeout_ms: total_timeout_ms,
                        });
                    }
                    match stdout_reader.read(&mut read_buf) {
                        Ok(0) => return Ok(None),
                        Ok(n) => {
                            let parsed_msgs = decoder.push_bytes(&read_buf[..n])?;
                            pending_msgs.extend(parsed_msgs);
                        }
                        Err(error) => {
                            return Err(redactor.redact_error(AcpError::Transport {
                                message: format!("failed reading ACP stdout: {error}"),
                            }));
                        }
                    }
                }
            };

            let mut run_protocol = || -> Result<String, AcpError> {
                let mut next_id: i64 = 1;

                // Step 1: initialize
                let init_id = JsonRpcId::Number(next_id);
                next_id += 1;
                let init_req = JsonRpcMessage::Request(JsonRpcRequest::new(
                    init_id.clone(),
                    "initialize",
                    Some(json!({
                        "protocolVersion": 1,
                        "clientInfo": {
                            "name": "foundation_ai",
                            "version": env!("CARGO_PKG_VERSION"),
                        },
                        "capabilities": {
                            "streaming": true,
                        }
                    })),
                ));
                write_msg(&init_req)?;

                loop {
                    let Some(msg) = read_next_message()? else {
                        return Err(AcpError::ProtocolViolation {
                            message: String::from(
                                "ACP process closed stdout before initialize response",
                            ),
                        });
                    };
                    if let JsonRpcMessage::Response(resp) = msg {
                        if resp.id == init_id {
                            if let Some(err) = resp.error {
                                return Err(redactor.redact_error(AcpError::JsonRpc {
                                    code: err.code,
                                    message: err.message,
                                }));
                            }
                            break;
                        }
                    }
                }

                // Step 2: session/new
                let new_id = JsonRpcId::Number(next_id);
                next_id += 1;
                let cwd = worker_config
                    .working_dir
                    .clone()
                    .or_else(|| std::env::current_dir().ok())
                    .map(|p| p.display().to_string());
                let new_req = JsonRpcMessage::Request(JsonRpcRequest::new(
                    new_id.clone(),
                    "session/new",
                    Some(json!({
                        "model": worker_model_id.name(),
                        "cwd": cwd,
                        "mcpServers": [],
                    })),
                ));
                write_msg(&new_req)?;

                let session_id = loop {
                    let Some(msg) = read_next_message()? else {
                        return Err(AcpError::ProtocolViolation {
                            message: String::from(
                                "ACP process closed stdout before session/new response",
                            ),
                        });
                    };
                    if let JsonRpcMessage::Response(resp) = msg {
                        if resp.id == new_id {
                            if let Some(err) = resp.error {
                                return Err(redactor.redact_error(AcpError::JsonRpc {
                                    code: err.code,
                                    message: err.message,
                                }));
                            }
                            let sid = resp
                                .result
                                .as_ref()
                                .and_then(|v| {
                                    v.get("sessionId")
                                        .or_else(|| v.get("session_id"))
                                        .and_then(Value::as_str)
                                })
                                .ok_or_else(|| AcpError::ProtocolViolation {
                                    message: String::from("session/new response missing sessionId"),
                                })?
                                .to_string();
                            break sid;
                        }
                    }
                };

                if let Ok(mut guard) = worker_session_id.lock() {
                    (*guard).clone_from(&session_id);
                }

                // Step 2b: optional session/set_model when model_id selects a harness sub-model
                if let Some(sub_model) =
                    extract_sub_model_id(worker_config.harness.name(), worker_model_id.name())
                {
                    let set_model_id = JsonRpcId::Number(next_id);
                    next_id += 1;
                    let set_model_req = JsonRpcMessage::Request(JsonRpcRequest::new(
                        set_model_id.clone(),
                        "session/set_model",
                        Some(json!({
                            "sessionId": session_id,
                            "modelId": sub_model,
                        })),
                    ));
                    write_msg(&set_model_req)?;

                    loop {
                        let Some(msg) = read_next_message()? else {
                            return Err(AcpError::ProtocolViolation {
                                message: String::from(
                                    "ACP process closed stdout before session/set_model response",
                                ),
                            });
                        };
                        if let JsonRpcMessage::Response(resp) = msg {
                            if resp.id == set_model_id {
                                if let Some(err) = resp.error {
                                    return Err(redactor.redact_error(AcpError::JsonRpc {
                                        code: err.code,
                                        message: err.message,
                                    }));
                                }
                                break;
                            }
                        }
                    }
                }

                // Step 3: session/prompt
                let prompt_id = JsonRpcId::Number(next_id);
                let prompt_params = build_prompt_params(
                    &session_id,
                    &worker_model_id,
                    &worker_interaction,
                    worker_params.as_ref(),
                );
                let prompt_req = JsonRpcMessage::Request(JsonRpcRequest::new(
                    prompt_id.clone(),
                    "session/prompt",
                    Some(prompt_params),
                ));
                write_msg(&prompt_req)?;

                // Step 4: stream incremental session/update notifications until prompt response
                loop {
                    let Some(msg) = read_next_message()? else {
                        return Err(AcpError::ProtocolViolation {
                            message: String::from(
                                "ACP process closed stdout before prompt completion",
                            ),
                        });
                    };
                    match msg {
                        JsonRpcMessage::Notification(note) if note.method == "session/update" => {
                            let update = AcpSessionUpdate::from_notification(&note)?;
                            match update {
                                AcpSessionUpdate::Error { code, message, .. } => {
                                    return Err(
                                        redactor.redact_error(AcpError::JsonRpc { code, message })
                                    );
                                }
                                AcpSessionUpdate::Completed { stop_reason, .. } => {
                                    return Ok(stop_reason);
                                }
                                AcpSessionUpdate::Metadata { kind, .. } => {
                                    tracing::debug!(
                                        kind = %kind,
                                        "skipping informational ACP session update"
                                    );
                                }
                                other => {
                                    if !push_item(AcpStreamItem::Update(other)) {
                                        return Err(AcpError::Cancelled {
                                            message: String::from("stream consumer closed"),
                                        });
                                    }
                                }
                            }
                        }
                        JsonRpcMessage::Response(resp) if resp.id == prompt_id => {
                            if let Some(err) = resp.error {
                                return Err(redactor.redact_error(AcpError::JsonRpc {
                                    code: err.code,
                                    message: err.message,
                                }));
                            }
                            if let Some(usage_obj) = resp
                                .result
                                .as_ref()
                                .and_then(|v| v.get("usage"))
                                .and_then(Value::as_object)
                            {
                                let input_tokens = usage_obj
                                    .get("inputTokens")
                                    .or_else(|| usage_obj.get("input_tokens"))
                                    .and_then(Value::as_u64)
                                    .unwrap_or(0);
                                let output_tokens = usage_obj
                                    .get("outputTokens")
                                    .or_else(|| usage_obj.get("output_tokens"))
                                    .and_then(Value::as_u64)
                                    .unwrap_or(0);
                                let total_tokens = usage_obj
                                    .get("totalTokens")
                                    .or_else(|| usage_obj.get("total_tokens"))
                                    .and_then(Value::as_u64)
                                    .unwrap_or_else(|| input_tokens.saturating_add(output_tokens));
                                let _ = push_item(AcpStreamItem::Update(AcpSessionUpdate::Usage {
                                    session_id: session_id.clone(),
                                    input_tokens,
                                    output_tokens,
                                    total_tokens,
                                }));
                            }
                            let stop_reason = resp
                                .result
                                .as_ref()
                                .and_then(|v| {
                                    v.get("stopReason")
                                        .or_else(|| v.get("stop_reason"))
                                        .and_then(Value::as_str)
                                })
                                .unwrap_or("end_turn")
                                .to_string();
                            return Ok(stop_reason);
                        }
                        _ => {}
                    }
                }
            };

            let outcome = match worker_config.protocol_dialect {
                AcpProtocolDialect::Acp => run_protocol(),
                AcpProtocolDialect::CodexAppServer => run_codex_app_server_protocol(
                    &worker_config,
                    &worker_model_id,
                    &worker_interaction,
                    &worker_session_id,
                    &worker_codex_turn,
                    &redactor,
                    &write_msg,
                    &mut read_next_message,
                    &push_item,
                ),
            };
            let exit_code = worker_kill();

            if let Ok(mut done) = worker_done.0.lock() {
                *done = true;
                worker_done.1.notify_all();
            }
            if let Ok(mut flag) = worker_cancel_sig.0.lock() {
                *flag = true;
                worker_cancel_sig.1.notify_all();
            }

            if !worker_terminal.swap(true, Ordering::SeqCst) {
                match outcome {
                    Ok(stop_reason) => {
                        let _ = push_item(AcpStreamItem::Completed { stop_reason });
                    }
                    Err(error) => {
                        let stderr_raw = worker_stderr
                            .lock()
                            .map_or_default(|b| String::from_utf8_lossy(&b).into_owned());
                        let final_err = if !stderr_raw.trim().is_empty()
                            && matches!(
                                error,
                                AcpError::ProtocolViolation { .. } | AcpError::Transport { .. }
                            ) {
                            AcpError::ProcessExit {
                                code: exit_code,
                                stderr: redactor.redact(&stderr_raw),
                            }
                        } else {
                            redactor.redact_error(error)
                        };
                        let _ = worker_queue.push(AcpStreamItem::Error(final_err));
                    }
                }
                let _ = worker_queue.close();
                worker_wake.fire();
            }
        });

        Ok(AcpSessionHandle::new(
            "pending",
            queue,
            wake_registry,
            cancelled,
            cancel_hook,
            Arc::clone(&self.active_processes),
        ))
    }

    fn active_process_count(&self) -> usize {
        self.active_processes.load(Ordering::SeqCst)
    }
}

/// WebAssembly (`wasm32`) placeholder transport that cleanly reports `stdio` processes are unavailable.
#[cfg(target_family = "wasm")]
#[derive(Debug, Default)]
pub struct UnsupportedWasmStdioTransport;

#[cfg(target_family = "wasm")]
impl UnsupportedWasmStdioTransport {
    /// Creates a new WebAssembly placeholder transport.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_family = "wasm")]
impl AcpTransport for UnsupportedWasmStdioTransport {
    fn open_prompt_stream(
        &self,
        config: &AcpConfig,
        _model_id: &ModelId,
        _interaction: &ModelInteraction,
        _params: Option<&ModelParams>,
        _ctx: &Ctx,
    ) -> Result<AcpSessionHandle, AcpError> {
        config.validate()?;
        Err(AcpError::UnsupportedPlatform {
            message: String::from("wasm32 targets cannot spawn native stdio child processes"),
        })
    }

    fn active_process_count(&self) -> usize {
        0
    }
}
