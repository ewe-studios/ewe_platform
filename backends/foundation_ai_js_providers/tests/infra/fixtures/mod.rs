//! Shared JavaScript adapter scripts and edge worker executor fixtures.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
use foundation_ai_js_providers::AdapterSource;
use foundation_ai_js_providers::{
    EdgeAdapterExecutor, EdgeExecutionBridge, HttpRequest, StreamEventPayload, StructuredError,
};
use serde::{Deserialize, Serialize};

/// Structured command executed identically by native JS scripts and the edge executor.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AdapterScenario {
    /// Emit a single text chunk and completion.
    SimpleHello { text: String },
    /// Emit an immediate completion without any prior chunks.
    ImmediateCompletion { stop_reason: String },
    /// Emit a text chunk, tool call, and completion.
    TextAndToolBeforeCompletion {
        text: String,
        tool_id: String,
        tool_name: String,
        tool_args: String,
    },
    /// Emit text chunk, tool call, usage update, and completion.
    AllEventTypes {
        text: String,
        tool_id: String,
        tool_name: String,
        tool_args: String,
        input_tokens: u64,
        output_tokens: u64,
    },
    /// Read an environment variable and emit its value before completion.
    ReadEnv { key: String },
    /// Read an explicit env var, verify its value, and fetch a declared URL, then stream response.
    ReadEnvAndFetch {
        key: String,
        expected_env: String,
        url: String,
    },
    /// Fetch a target URL with optional headers and stream response body.
    FetchUrl {
        url: String,
        headers: Vec<(String, String)>,
    },
    /// Fetch first URL, then fetch second URL, then try third URL (for snapshot immutability).
    SnapshotSequenceFetch {
        first_url: String,
        second_url: String,
        third_url: String,
    },
    /// Attempt to read local CLI credentials or OS keychain.
    ReadLocalCredentials { target: String },
    /// Attempt a forbidden sandbox capability (`filesystem_read`, `subprocess`, `local_storage`, etc.).
    ForbiddenCapability { capability: String },
    /// Set isolated global state and schedule a timer, or verify absence of prior state.
    IsolationProbe {
        mode: String,
        marker: String,
        expected_auth_key: String,
    },
    /// Attempt to emit using an explicit override stream token.
    ForgeStreamEmit { target_token: String },
    /// Emit two chunks into a capacity-1 queue so the second blocks on backpressure.
    BackpressureEmit { count: usize },
    /// Emit `count` buffered chunks, log a readiness marker, then wait (`sync_loop` or `async_fetch`).
    BufferThenWait {
        buffered_count: usize,
        mode: String,
        hang_url: String,
    },
    /// Wait on async fetch and return completion if not aborted.
    AsyncWaitOnly { hang_url: String },
    /// Emit buffered chunks, fill queue, then emit completion or failure while queue is full.
    FillQueueThenTerminate { buffered_count: usize, fail: bool },
    /// Emit two chunks and then fail with adapter runtime error.
    MidStreamAdapterFailure,
    /// Fetch a URL and map HTTP status code (401/403/429/5xx) into a structured error.
    FetchAndMapStatus { url: String },
    /// Emit a rate limit error with an explicit raw retry delay value.
    EmitRateLimitDelay { raw_delay_ms: Option<i64> },
    /// Exit without emitting completion.
    ExitWithoutCompletion,
    /// Emit malformed event JSON.
    EmitMalformedEvent,
    /// Emit an oversized event exceeding `max_event_bytes`.
    EmitOversizedEvent { byte_len: usize },
    /// Leave an unhandled promise rejection.
    UnhandledRejection,
    /// Exceed diagnostic log cap.
    OverflowDiagnosticLog { byte_len: usize },
    /// Allocate memory beyond V8 heap limit (native) or emit resource limit (edge).
    ExhaustHeapMemory,
    /// Emit a structured error containing raw, encoded, escaped secrets, headers, and query params.
    EmitSecretError {
        secret_variants: Vec<String>,
        env_secret: String,
        header_secret: String,
        query_secret: String,
    },
    /// Log secrets, sensitive headers, and sensitive query parameters within diagnostic log cap.
    LogSecretsAndComplete {
        secret: String,
        header_secret: String,
        query_secret: String,
    },
    /// Emit a stream event carrying a secret and short unrelated text in payload and metadata.
    EmitSecretAndShortText { secret: String, short_text: String },
    /// Emit completion after waiting on a fetch gate (for completion vs cancel race).
    GateThenComplete { url: String },
    /// Report edge platform CPU-limit termination for synchronous infinite loop.
    EdgeCpuLoopBoundary,
    /// Emit completion, then attempt post-terminal emit and rejection.
    PostTerminalWrites,
}

/// Universal inline JavaScript adapter executed by `NativeDenoBackend` for all scenarios.
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn native_dispatch_adapter_source() -> AdapterSource {
    AdapterSource::inline_script(
        "acceptance_adapter.js",
        r#"
(async () => {
  const p = globalThis.__eweProvider;
  const cmd = p.payload;

  switch (cmd.op) {
    case "simple_hello": {
      await p.emit({ payload: { type: "text_chunk", text: cmd.text } });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "immediate_completion": {
      await p.emit({ payload: { type: "completion", stop_reason: cmd.stop_reason } });
      break;
    }
    case "text_and_tool_before_completion": {
      await p.emit({ payload: { type: "text_chunk", text: cmd.text } });
      await p.emit({
        payload: {
          type: "tool_call",
          id: cmd.tool_id,
          name: cmd.tool_name,
          arguments: cmd.tool_args,
        },
      });
      await p.emit({ payload: { type: "completion", stop_reason: "tool_use" } });
      break;
    }
    case "all_event_types": {
      await p.emit({ payload: { type: "text_chunk", text: cmd.text } });
      await p.emit({
        payload: {
          type: "tool_call",
          id: cmd.tool_id,
          name: cmd.tool_name,
          arguments: cmd.tool_args,
        },
      });
      await p.emit({
        payload: {
          type: "usage_update",
          input_tokens: cmd.input_tokens,
          output_tokens: cmd.output_tokens,
          total_tokens: cmd.input_tokens + cmd.output_tokens,
        },
      });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "read_env": {
      const value = p.getEnv(cmd.key);
      await p.emit({ payload: { type: "text_chunk", text: value } });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "read_env_and_fetch": {
      const envVal = p.getEnv(cmd.key);
      const envTag = envVal === cmd.expected_env ? "env_ok" : "env_mismatch";
      const resp = await fetch(cmd.url);
      const body = await resp.text();
      await p.emit({ payload: { type: "text_chunk", text: envTag + ":" + body } });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "fetch_url": {
      const resp = await fetch(cmd.url, { method: "GET", headers: cmd.headers });
      const body = await resp.text();
      await p.emit({ payload: { type: "text_chunk", text: String(resp.status) + ":" + body } });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "snapshot_sequence_fetch": {
      const r1 = await fetch(cmd.first_url);
      const b1 = await r1.text();
      const r2 = await fetch(cmd.second_url);
      const b2 = await r2.text();
      let thirdBlocked = false;
      try {
        await fetch(cmd.third_url);
      } catch (_err) {
        thirdBlocked = true;
      }
      await p.emit({
        payload: {
          type: "text_chunk",
          text: b1 + "|" + b2 + "|third_blocked=" + String(thirdBlocked),
        },
      });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "read_local_credentials": {
      if (cmd.target === "keychain") {
        p.readKeychain();
      } else {
        p.readCliCredentials();
      }
      break;
    }
    case "forbidden_capability": {
      switch (cmd.capability) {
        case "filesystem_read": Deno.readFileSync("/etc/hosts"); break;
        case "filesystem_write": Deno.writeTextFileSync("/tmp/x", "y"); break;
        case "filesystem_delete": Deno.removeSync("/tmp/x"); break;
        case "filesystem_stat": Deno.statSync("/tmp"); break;
        case "subprocess": new Deno.Command("echo"); break;
        case "raw_socket": Deno.connect({ hostname: "127.0.0.1", port: 80 }); break;
        case "ffi": Deno.dlopen("libc.so", {}); break;
        case "system_info": Deno.osRelease(); break;
        case "process_exit": Deno.exit(0); break;
        case "persistent_storage": void globalThis.localStorage; break;
        case "shared_memory": void globalThis.SharedArrayBuffer; break;
        case "web_worker": void globalThis.Worker; break;
        case "dynamic_eval": eval("1 + 1"); break;
        case "dynamic_function": new Function("return 1"); break;
        case "remote_import": await import("https://example.test/remote.js"); break;
        default: p.fail("permission_denial", "unknown capability"); break;
      }
      break;
    }
    case "isolation_probe": {
      if (cmd.mode === "writer") {
        globalThis.__leakedAdapterState = cmd.marker;
        const t = setTimeout(() => {
          globalThis.__leakedTimerFired = true;
        }, 5000);
        clearTimeout(t);
        const authKey = p.auth && (p.auth.key || p.auth.token || "");
        await p.emit({
          payload: {
            type: "text_chunk",
            text: "writer:" + authKey,
          },
        });
        await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      } else {
        const seenState = typeof globalThis.__leakedAdapterState;
        const seenTimer = typeof globalThis.__leakedTimerFired;
        const authKey = p.auth && (p.auth.key || p.auth.token || "");
        const authMatches = authKey === cmd.expected_auth_key;
        await p.emit({
          payload: {
            type: "text_chunk",
            text: "state=" + seenState + "|timer=" + seenTimer + "|auth_ok=" + String(authMatches),
          },
        });
        await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      }
      break;
    }
    case "forge_stream_emit": {
      await p.emit(
        { payload: { type: "text_chunk", text: "hijacked" } },
        cmd.target_token
      );
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "backpressure_emit": {
      for (let i = 0; i < cmd.count; i++) {
        await p.emit({ payload: { type: "text_chunk", text: "bp-" + String(i) } });
      }
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "buffer_then_wait": {
      for (let i = 0; i < cmd.buffered_count; i++) {
        await p.emit({ payload: { type: "text_chunk", text: "buf-" + String(i) } });
      }
      p.log("info", "ready-to-wait");
      if (cmd.mode === "sync_loop") {
        while (true) {}
      } else {
        await fetch(cmd.hang_url);
      }
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "async_wait_only": {
      p.log("info", "ready-to-wait");
      await fetch(cmd.hang_url);
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "fill_queue_then_terminate": {
      for (let i = 0; i < cmd.buffered_count; i++) {
        await p.emit({ payload: { type: "text_chunk", text: "queued-" + String(i) } });
      }
      if (cmd.fail) {
        p.fail("upstream_provider", "upstream fault after buffered events");
      } else {
        await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
        // Post-terminal emit must drop without mutating Completed state.
        await p.emit({ payload: { type: "text_chunk", text: "post-terminal-dropped" } });
      }
      break;
    }
    case "mid_stream_adapter_failure": {
      await p.emit({ payload: { type: "text_chunk", text: "chunk-0" } });
      await p.emit({ payload: { type: "text_chunk", text: "chunk-1" } });
      p.fail("adapter_runtime", "mid-stream adapter fault");
      break;
    }
    case "fetch_and_map_status": {
      const resp = await fetch(cmd.url);
      const body = await resp.text();
      if (resp.status === 401 || resp.status === 403) {
        p.fail("authentication", "provider rejected credential: " + body);
      } else if (resp.status === 429) {
        const ra = resp.headers.get("retry-after");
        let delayMs = -1;
        if (ra !== null) {
          const trimmed = ra.trim();
          if (trimmed.endsWith("ms")) {
            const parsed = Number(trimmed.slice(0, -2));
            if (Number.isInteger(parsed) && parsed > 0) delayMs = parsed;
          } else if (/^\d+$/.test(trimmed)) {
            const parsed = Number(trimmed);
            if (Number.isInteger(parsed) && parsed > 0) delayMs = parsed * 1000;
          }
        }
        p.fail("rate_limit", "provider rate limited: " + body, delayMs);
      } else if (resp.status >= 500) {
        p.fail("upstream_provider", "provider upstream fault: " + body);
      } else {
        await p.emit({ payload: { type: "text_chunk", text: body } });
        await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      }
      break;
    }
    case "emit_rate_limit_delay": {
      if (cmd.raw_delay_ms === null || cmd.raw_delay_ms === undefined) {
        p.fail("rate_limit", "rate limited without delay");
      } else {
        p.fail("rate_limit", "rate limited", cmd.raw_delay_ms);
      }
      break;
    }
    case "exit_without_completion": {
      break;
    }
    case "emit_malformed_event": {
      await globalThis.Deno.core.ops.op_provider_emit(p.token, "{not-valid-json");
      break;
    }
    case "emit_oversized_event": {
      const big = "x".repeat(cmd.byte_len);
      await p.emit({ payload: { type: "text_chunk", text: big } });
      break;
    }
    case "unhandled_rejection": {
      Promise.reject(new Error("unhandled adapter rejection"));
      break;
    }
    case "overflow_diagnostic_log": {
      p.log("info", "L".repeat(cmd.byte_len));
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "exhaust_heap_memory": {
      const chunks = [];
      while (true) {
        chunks.push(new Uint8Array(1024 * 1024));
      }
      break;
    }
    case "emit_secret_error": {
      const msg = [
        "variants=" + cmd.secret_variants.join(","),
        "env=" + cmd.env_secret,
        "Authorization: Bearer " + cmd.header_secret,
        "x-api-key: " + cmd.header_secret,
        "https://api.example.test/v1?api_key=" + cmd.query_secret + "&token=" + cmd.query_secret,
      ].join(" | ");
      p.fail("upstream_provider", msg);
      break;
    }
    case "log_secrets_and_complete": {
      console.log("secret=" + cmd.secret);
      console.log("Authorization: Bearer " + cmd.header_secret);
      console.log("Cookie: session=" + cmd.header_secret);
      console.log("https://api.example.test/v1?access_token=" + cmd.query_secret);
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "emit_secret_and_short_text": {
      await p.emit({
        payload: {
          type: "text_chunk",
          text: cmd.short_text + " " + cmd.secret,
        },
        metadata: {
          note: cmd.short_text + " " + cmd.secret,
          authorization: "Bearer " + cmd.secret,
        },
      });
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "gate_then_complete": {
      await fetch(cmd.url);
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      break;
    }
    case "edge_cpu_loop_boundary": {
      p.fail("resource_limit", "edge platform terminated isolate after CPU limit expiry");
      break;
    }
    case "post_terminal_writes": {
      await p.emit({ payload: { type: "completion", stop_reason: "end_turn" } });
      await p.emit({ payload: { type: "text_chunk", text: "late-chunk" } });
      Promise.reject(new Error("late rejection after completion"));
      break;
    }
    default: {
      p.fail("adapter_runtime", "unknown acceptance op: " + String(cmd.op));
      break;
    }
  }
})();
"#,
    )
}

/// Edge adapter executor mirroring `native_dispatch_adapter_source` over `EdgeExecutionBridge`.
#[derive(Debug, Default, Clone)]
pub struct ScriptedEdgeExecutor {
    /// Tracks abort observations for cooperative edge cancellation/timeout scenarios.
    abort_observed: Arc<Mutex<usize>>,
}

impl ScriptedEdgeExecutor {
    /// Creates a new scripted edge adapter executor.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the count of edge executions that observed `abort_signal` firing.
    #[must_use]
    pub fn abort_observed_count(&self) -> usize {
        *self
            .abort_observed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Resets the abort observation counter.
    pub fn reset(&self) {
        *self
            .abort_observed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = 0;
    }
}

#[async_trait]
impl EdgeAdapterExecutor for ScriptedEdgeExecutor {
    #[allow(clippy::too_many_lines)]
    async fn execute(&self, bridge: EdgeExecutionBridge) -> Result<(), StructuredError> {
        let cmd: AdapterScenario = serde_json::from_slice(bridge.payload()).map_err(|err| {
            StructuredError::adapter_runtime(format!("invalid acceptance payload: {err}"))
        })?;
        let token = bridge.token().to_string();

        match cmd {
            AdapterScenario::SimpleHello { text } => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk { text },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::ImmediateCompletion { stop_reason } => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion { stop_reason },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::TextAndToolBeforeCompletion {
                text,
                tool_id,
                tool_name,
                tool_args,
            } => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk { text },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::ToolCall {
                            id: tool_id,
                            name: tool_name,
                            arguments: tool_args,
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "tool_use".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::AllEventTypes {
                text,
                tool_id,
                tool_name,
                tool_args,
                input_tokens,
                output_tokens,
            } => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk { text },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::ToolCall {
                            id: tool_id,
                            name: tool_name,
                            arguments: tool_args,
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::UsageUpdate {
                            input_tokens,
                            output_tokens,
                            total_tokens: input_tokens + output_tokens,
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::ReadEnv { key } => {
                let value = bridge.get_env(&key)?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk { text: value },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::ReadEnvAndFetch {
                key,
                expected_env,
                url,
            } => {
                let env_val = bridge.get_env(&key)?;
                let env_tag = if env_val == expected_env {
                    "env_ok"
                } else {
                    "env_mismatch"
                };
                let resp = bridge.fetch(HttpRequest::get(url)).await?;
                let body = String::from_utf8_lossy(&resp.body).into_owned();
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: format!("{env_tag}:{body}"),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::FetchUrl { url, headers } => {
                let mut req = HttpRequest::get(url);
                req.headers = headers;
                let resp = bridge.fetch(req).await?;
                let body = String::from_utf8_lossy(&resp.body).into_owned();
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: format!("{}:{body}", resp.status),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::SnapshotSequenceFetch {
                first_url,
                second_url,
                third_url,
            } => {
                let r1 = bridge.fetch(HttpRequest::get(first_url)).await?;
                let b1 = String::from_utf8_lossy(&r1.body).into_owned();
                let r2 = bridge.fetch(HttpRequest::get(second_url)).await?;
                let b2 = String::from_utf8_lossy(&r2.body).into_owned();
                let third_blocked = bridge.fetch(HttpRequest::get(third_url)).await.is_err();
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: format!("{b1}|{b2}|third_blocked={third_blocked}"),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::ReadLocalCredentials { .. } => {
                Err(bridge.deny_capability("credential_store"))
            }
            AdapterScenario::ForbiddenCapability { capability } => {
                Err(bridge.deny_capability(&capability))
            }
            AdapterScenario::IsolationProbe {
                mode,
                marker,
                expected_auth_key,
            } => {
                // Each execution has fresh local scope with zero shared mutable state or timers.
                let mut local_state: Option<String> = None;
                let local_timer_fired = false;
                let auth_secret = bridge
                    .auth_mode()
                    .collect_secrets()
                    .into_iter()
                    .next()
                    .unwrap_or_default();
                if mode == "writer" {
                    local_state = Some(marker);
                    let _ = local_state;
                    bridge
                        .emit(
                            &token,
                            StreamEventPayload::TextChunk {
                                text: format!("writer:{auth_secret}"),
                            },
                            BTreeMap::new(),
                        )
                        .await?;
                } else {
                    let state_kind = if local_state.is_none() {
                        "undefined"
                    } else {
                        "string"
                    };
                    let timer_kind = if local_timer_fired {
                        "boolean"
                    } else {
                        "undefined"
                    };
                    let auth_ok = auth_secret == expected_auth_key;
                    bridge
                        .emit(
                            &token,
                            StreamEventPayload::TextChunk {
                                text: format!(
                                    "state={state_kind}|timer={timer_kind}|auth_ok={auth_ok}"
                                ),
                            },
                            BTreeMap::new(),
                        )
                        .await?;
                }
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::ForgeStreamEmit { target_token } => {
                bridge
                    .emit(
                        &target_token,
                        StreamEventPayload::TextChunk {
                            text: "hijacked".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::BackpressureEmit { count } => {
                for i in 0..count {
                    bridge
                        .emit(
                            &token,
                            StreamEventPayload::TextChunk {
                                text: format!("bp-{i}"),
                            },
                            BTreeMap::new(),
                        )
                        .await?;
                }
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::BufferThenWait {
                buffered_count,
                hang_url,
                ..
            } => {
                for i in 0..buffered_count {
                    bridge
                        .emit(
                            &token,
                            StreamEventPayload::TextChunk {
                                text: format!("buf-{i}"),
                            },
                            BTreeMap::new(),
                        )
                        .await?;
                }
                bridge.log("info", "ready-to-wait")?;
                let abort = bridge.abort_signal();
                let res = bridge.fetch(HttpRequest::get(hang_url)).await;
                if abort.is_aborted() {
                    let mut guard = self
                        .abort_observed
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    *guard += 1;
                }
                let _ = res?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::AsyncWaitOnly { hang_url } => {
                bridge.log("info", "ready-to-wait")?;
                let abort = bridge.abort_signal();
                let res = bridge.fetch(HttpRequest::get(hang_url)).await;
                if abort.is_aborted() {
                    let mut guard = self
                        .abort_observed
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    *guard += 1;
                }
                let _ = res?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::FillQueueThenTerminate {
                buffered_count,
                fail,
            } => {
                for i in 0..buffered_count {
                    bridge
                        .emit(
                            &token,
                            StreamEventPayload::TextChunk {
                                text: format!("queued-{i}"),
                            },
                            BTreeMap::new(),
                        )
                        .await?;
                }
                if fail {
                    return Err(StructuredError::upstream_provider(
                        "upstream fault after buffered events",
                    ));
                }
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                let _ = bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: "post-terminal-dropped".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::MidStreamAdapterFailure => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: "chunk-0".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: "chunk-1".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Err(StructuredError::adapter_runtime("mid-stream adapter fault"))
            }
            AdapterScenario::FetchAndMapStatus { url } => {
                let resp = bridge.fetch(HttpRequest::get(url)).await?;
                let body = String::from_utf8_lossy(&resp.body).into_owned();
                if resp.status >= 400 {
                    return Err(StructuredError::from_http_status(
                        resp.status,
                        resp.header("retry-after"),
                        format!("provider HTTP {}: {body}", resp.status),
                    ));
                }
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk { text: body },
                        BTreeMap::new(),
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::EmitRateLimitDelay { raw_delay_ms } => {
                let delay =
                    raw_delay_ms.and_then(foundation_ai_js_providers::parse_retry_after_ms_i64);
                Err(StructuredError::rate_limit("rate limited", delay))
            }
            AdapterScenario::ExitWithoutCompletion => Ok(()),
            AdapterScenario::EmitMalformedEvent => Err(StructuredError::adapter_runtime(
                "malformed stream event payload",
            )),
            AdapterScenario::EmitOversizedEvent { byte_len } => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: "x".repeat(byte_len),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::UnhandledRejection => Err(StructuredError::adapter_runtime(
                "unhandled adapter rejection",
            )),
            AdapterScenario::OverflowDiagnosticLog { byte_len } => {
                bridge.log("info", &"L".repeat(byte_len))?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::ExhaustHeapMemory => Err(StructuredError::resource_limit(
                "execution exceeded memory resource limit",
            )),
            AdapterScenario::EmitSecretError {
                secret_variants,
                env_secret,
                header_secret,
                query_secret,
            } => {
                let msg = format!(
                    "variants={} | env={env_secret} | Authorization: Bearer {header_secret} | x-api-key: {header_secret} | https://api.example.test/v1?api_key={query_secret}&token={query_secret}",
                    secret_variants.join(",")
                );
                Err(StructuredError::upstream_provider(msg))
            }
            AdapterScenario::LogSecretsAndComplete {
                secret,
                header_secret,
                query_secret,
            } => {
                bridge.log("info", &format!("secret={secret}"))?;
                bridge.log("info", &format!("Authorization: Bearer {header_secret}"))?;
                bridge.log("info", &format!("Cookie: session={header_secret}"))?;
                bridge.log(
                    "info",
                    &format!("https://api.example.test/v1?access_token={query_secret}"),
                )?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::EmitSecretAndShortText { secret, short_text } => {
                let mut metadata = BTreeMap::new();
                metadata.insert("note".to_string(), format!("{short_text} {secret}"));
                metadata.insert("authorization".to_string(), format!("Bearer {secret}"));
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: format!("{short_text} {secret}"),
                        },
                        metadata,
                    )
                    .await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::GateThenComplete { url } => {
                let _ = bridge.fetch(HttpRequest::get(url)).await?;
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Ok(())
            }
            AdapterScenario::EdgeCpuLoopBoundary => {
                bridge.report_platform_cpu_limit();
                Ok(())
            }
            AdapterScenario::PostTerminalWrites => {
                bridge
                    .emit(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "end_turn".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                let _ = bridge
                    .emit(
                        &token,
                        StreamEventPayload::TextChunk {
                            text: "late-chunk".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await?;
                Err(StructuredError::adapter_runtime(
                    "late rejection after completion",
                ))
            }
        }
    }
}
