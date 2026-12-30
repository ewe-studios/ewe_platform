//! Native embedded V8 runtime built on `deno_core` `0.414.0`.
//!
//! Each execution creates one fresh `JsRuntime` isolate with no shared globals,
//! timers, or credentials. Forbidden host extensions (`deno_fs`, `deno_process`,
//! `deno_ffi`, `deno_webstorage`, `deno_crypto`) are omitted by construction,
//! and custom `#[op2]` operations enforce permission snapshots, secret
//! redaction, bounded backpressure, and preemptive V8 termination.

#![cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::net::SocketAddr;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use async_trait::async_trait;
use deno_core::{
    op2, Extension, JsRuntime, ModuleLoadOptions, ModuleLoadReferrer, ModuleLoadResponse,
    ModuleLoader, ModuleSpecifier, OpState, PollEventLoopOptions, ResolutionKind, RuntimeOptions,
};
use deno_error::JsErrorBox;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::config::RuntimeConfig;
use crate::error::{parse_retry_after_ms_i64, ErrorCategory, StructuredError};
use crate::host::{
    AdapterSource, DnsResolver, ExecutionPlan, GuardedHttpClient, HttpRequest, HttpResponse,
    NetworkTransport, RuntimeBackend, SystemDnsResolver,
};
use crate::permissions::PermissionSnapshot;
use crate::state::{
    AbortToken, ExecutionChannel, ResourceSnapshot, RuntimeResourceCounters, StreamEventPayload,
    TimerGuard,
};
use crate::stream::JsExecutionStream;

/// Installs the rustls `aws-lc-rs` crypto provider once per process.
fn install_crypto_provider() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}

/// Bootstrap script installed into every fresh native V8 isolate.
///
/// Loads allowed Web globals, replaces `fetch` and `console` with guarded ops,
/// exposes `globalThis.__eweProvider`, and blocks forbidden dynamic evaluation,
/// storage, worker, filesystem, subprocess, FFI, socket, and keychain APIs.
const NATIVE_BOOTSTRAP_JS: &str = r#"
((globalThis) => {
  const core = globalThis.Deno.core;
  const load = core.loadExtScript;
  const ops = core.ops;

  const enc = load("ext:deno_web/08_text_encoding.js");
  const timers = load("ext:deno_web/02_timers.js");
  const url = load("ext:deno_web/00_url.js");
  const abortMod = load("ext:deno_web/03_abort_signal.js");

  const internals = globalThis.__bootstrap.internals;
  internals.__telemetry ??= {
    TRACING_ENABLED: false,
    PROPAGATORS: [],
    builtinTracer: () => ({ startSpan: () => ({ end() {}, setAttribute() {}, recordException() {}, setStatus() {} }) }),
    ContextManager: undefined,
    enterSpan: () => undefined,
    exitSpan: () => undefined,
  };
  internals.__telemetryUtil ??= {
    updateSpanFromClientResponse() {},
    updateSpanFromError() {},
    updateSpanFromRequest() {},
  };

  const headersMod = load("ext:deno_fetch/20_headers.js");
  const requestMod = load("ext:deno_fetch/23_request.js");
  const responseMod = load("ext:deno_fetch/23_response.js");

  const rawContext = JSON.parse(ops.op_provider_context());
  const abortController = new abortMod.AbortController();

  async function guardedFetch(input, init = {}) {
    const reqUrl = typeof input === "string"
      ? input
      : (input && typeof input.url === "string" ? input.url : String(input));
    const method = (init && init.method)
      ? String(init.method)
      : (input && input.method ? String(input.method) : "GET");
    const hdrPairs = [];
    const rawHeaders = (init && init.headers) || (input && input.headers);
    if (rawHeaders) {
      if (Array.isArray(rawHeaders)) {
        for (const entry of rawHeaders) {
          if (Array.isArray(entry) && entry.length >= 2) {
            hdrPairs.push([String(entry[0]), String(entry[1])]);
          }
        }
      } else if (typeof rawHeaders.forEach === "function") {
        rawHeaders.forEach((v, k) => hdrPairs.push([String(k), String(v)]));
      } else if (typeof rawHeaders === "object") {
        for (const [k, v] of Object.entries(rawHeaders)) {
          hdrPairs.push([String(k), String(v)]);
        }
      }
    }
    let bodyText = null;
    if (init && init.body !== undefined && init.body !== null) {
      bodyText = typeof init.body === "string" ? init.body : String(init.body);
    }

    const resJson = await ops.op_provider_fetch(JSON.stringify({
      url: reqUrl,
      method,
      headers: hdrPairs,
      body: bodyText,
    }));
    const res = JSON.parse(resJson);
    const respHeaders = new headersMod.Headers(res.headers || []);
    return {
      status: res.status,
      ok: res.status >= 200 && res.status < 300,
      headers: respHeaders,
      async text() { return res.body; },
      async json() { return JSON.parse(res.body); },
    };
  }

  function makeLogFn(level) {
    return (...args) => {
      const msg = args.map((a) => {
        if (typeof a === "string") return a;
        try { return JSON.stringify(a); } catch { return String(a); }
      }).join(" ");
      ops.op_provider_log(level, msg);
    };
  }

  const guardedConsole = Object.freeze({
    log: makeLogFn("info"),
    info: makeLogFn("info"),
    warn: makeLogFn("warn"),
    error: makeLogFn("error"),
    debug: makeLogFn("debug"),
  });

  Object.assign(globalThis, {
    TextEncoder: enc.TextEncoder,
    TextDecoder: enc.TextDecoder,
    TextEncoderStream: enc.TextEncoderStream,
    TextDecoderStream: enc.TextDecoderStream,
    setTimeout: timers.setTimeout,
    setInterval: timers.setInterval,
    clearTimeout: timers.clearTimeout,
    clearInterval: timers.clearInterval,
    URL: url.URL,
    URLSearchParams: url.URLSearchParams,
    AbortController: abortMod.AbortController,
    AbortSignal: abortMod.AbortSignal,
    Headers: headersMod.Headers,
    Request: requestMod.Request,
    Response: responseMod.Response,
    fetch: guardedFetch,
    console: guardedConsole,
  });

  // Web Crypto getRandomValues backed by injected entropy (without deno_crypto).
  const cryptoObj = {
    getRandomValues(view) {
      if (
        !ArrayBuffer.isView(view) || view instanceof DataView ||
        view instanceof Float32Array || view instanceof Float64Array
      ) {
        throw new TypeError("crypto.getRandomValues expects an integer TypedArray");
      }
      if (view.byteLength > 65536) {
        const err = new Error("crypto.getRandomValues exceeded 65536-byte quota");
        err.name = "QuotaExceededError";
        throw err;
      }
      ops.op_provider_get_random_values(new Uint8Array(view.buffer, view.byteOffset, view.byteLength));
      return view;
    },
  };
  Object.defineProperty(globalThis, "crypto", {
    value: Object.freeze(cryptoObj),
    writable: false,
    configurable: false,
    enumerable: false,
  });

  function denyCapability(capability) {
    return function denied() {
      ops.op_provider_forbidden(capability);
    };
  }

  // Block dynamic code evaluation.
  Object.defineProperty(globalThis, "eval", {
    value: denyCapability("dynamic_code_eval"),
    writable: false,
    configurable: false,
  });
  const ForbiddenFunction = new Proxy(Function, {
    apply() { ops.op_provider_forbidden("dynamic_code_eval"); },
    construct() { ops.op_provider_forbidden("dynamic_code_eval"); },
  });
  Object.defineProperty(globalThis, "Function", {
    value: ForbiddenFunction,
    writable: false,
    configurable: false,
  });
  const AsyncFunctionCtor = Object.getPrototypeOf(async function () {}).constructor;
  Object.defineProperty(AsyncFunctionCtor.prototype, "constructor", {
    value: ForbiddenFunction,
    writable: false,
    configurable: false,
  });
  Object.defineProperty(Function.prototype, "constructor", {
    value: ForbiddenFunction,
    writable: false,
    configurable: false,
  });

  // Block persistent storage, shared memory, and Web Workers.
  for (const [name, cap] of [
    ["localStorage", "persistent_storage"],
    ["sessionStorage", "persistent_storage"],
    ["indexedDB", "persistent_storage"],
    ["caches", "persistent_storage"],
    ["SharedArrayBuffer", "shared_memory"],
    ["Worker", "web_worker"],
    ["SharedWorker", "web_worker"],
  ]) {
    Object.defineProperty(globalThis, name, {
      get() { ops.op_provider_forbidden(cap); },
      configurable: false,
    });
  }

  // Install deny shims on Deno host namespace for filesystem, subprocess, FFI, sockets, sysinfo, keychain, and exit.
  const denoEnv = Object.freeze({
    get(key) {
      return ops.op_provider_get_env(String(key));
    },
    set: denyCapability("env_write"),
    delete: denyCapability("env_write"),
    toObject: denyCapability("env_enumerate"),
  });
  Object.defineProperty(globalThis.Deno, "env", {
    value: denoEnv,
    writable: false,
    configurable: false,
  });

  const deniedDenoApis = [
    ["readFile", "filesystem"],
    ["readFileSync", "filesystem"],
    ["readTextFile", "filesystem"],
    ["readTextFileSync", "filesystem"],
    ["writeFile", "filesystem"],
    ["writeFileSync", "filesystem"],
    ["writeTextFile", "filesystem"],
    ["writeTextFileSync", "filesystem"],
    ["remove", "filesystem"],
    ["removeSync", "filesystem"],
    ["stat", "filesystem"],
    ["statSync", "filesystem"],
    ["lstat", "filesystem"],
    ["lstatSync", "filesystem"],
    ["readDir", "filesystem"],
    ["readDirSync", "filesystem"],
    ["open", "filesystem"],
    ["openSync", "filesystem"],
    ["mkdir", "filesystem"],
    ["mkdirSync", "filesystem"],
    ["Command", "subprocess"],
    ["run", "subprocess"],
    ["dlopen", "ffi"],
    ["osRelease", "system_info"],
    ["systemMemoryInfo", "system_info"],
    ["networkInterfaces", "system_info"],
    ["hostname", "system_info"],
    ["uid", "system_info"],
    ["gid", "system_info"],
    ["loadavg", "system_info"],
    ["listen", "raw_socket"],
    ["listenTls", "raw_socket"],
    ["listenDatagram", "raw_socket"],
    ["connect", "raw_socket"],
    ["connectTls", "raw_socket"],
    ["exit", "process_exit"],
    ["readKeychain", "credential_store"],
    ["readCliCredentials", "credential_store"],
  ];
  for (const [api, cap] of deniedDenoApis) {
    Object.defineProperty(globalThis.Deno, api, {
      value: denyCapability(cap),
      writable: false,
      configurable: false,
    });
  }

  // Expose the adapter host bridge.
  const providerBridge = Object.freeze({
    providerId: rawContext.providerId,
    token: rawContext.token,
    payload: rawContext.payload,
    auth: rawContext.auth,
    signal: abortController.signal,
    async emit(event, overrideToken) {
      const tok = overrideToken !== undefined ? String(overrideToken) : rawContext.token;
      await ops.op_provider_emit(tok, JSON.stringify(event));
    },
    getEnv(name) {
      return ops.op_provider_get_env(String(name));
    },
    fetch: guardedFetch,
    log(level, msg) {
      ops.op_provider_log(String(level), String(msg));
    },
    fail(category, message, retryAfterMs) {
      const delay = (typeof retryAfterMs === "number" && Number.isFinite(retryAfterMs))
        ? retryAfterMs
        : -1;
      ops.op_provider_fail(String(category), String(message), delay);
    },
    readKeychain: denyCapability("credential_store"),
    readCliCredentials: denyCapability("credential_store"),
  });

  Object.defineProperty(globalThis, "__eweProvider", {
    value: providerBridge,
    writable: false,
    configurable: false,
    enumerable: true,
  });
})(globalThis);
"#;

/// Module loader that denies all filesystem and remote module imports inside provider sandboxes.
struct DenyModuleLoader {
    recorded_error: Arc<Mutex<Option<StructuredError>>>,
}

impl ModuleLoader for DenyModuleLoader {
    fn resolve(
        &self,
        specifier: &str,
        _referrer: &str,
        _kind: ResolutionKind,
    ) -> Result<ModuleSpecifier, deno_core::error::ModuleLoaderError> {
        record_first_error(
            &self.recorded_error,
            StructuredError::permission_denial(format!(
                "module import '{specifier}' is forbidden in provider sandbox"
            )),
        );
        Err(JsErrorBox::new(
            "PermissionDenied",
            format!("module import '{specifier}' is forbidden in provider sandbox"),
        ))
    }

    fn load(
        &self,
        module_specifier: &ModuleSpecifier,
        _maybe_referrer: Option<&ModuleLoadReferrer>,
        _options: ModuleLoadOptions,
    ) -> ModuleLoadResponse {
        record_first_error(
            &self.recorded_error,
            StructuredError::permission_denial(format!(
                "module load '{module_specifier}' is forbidden in provider sandbox"
            )),
        );
        ModuleLoadResponse::Sync(Err(JsErrorBox::new(
            "PermissionDenied",
            format!("module load '{module_specifier}' is forbidden in provider sandbox"),
        )))
    }
}

/// Per-execution state stored inside V8 `OpState` for `#[op2]` host callbacks.
#[derive(Clone)]
struct ExecutionOpState {
    channel: Arc<ExecutionChannel>,
    permissions: PermissionSnapshot,
    http_client: GuardedHttpClient,
    recorded_error: Arc<Mutex<Option<StructuredError>>>,
    context_json: String,
    ctx: foundation_context::Ctx,
}

fn record_first_error(slot: &Arc<Mutex<Option<StructuredError>>>, err: StructuredError) {
    let mut guard = slot
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if guard.is_none() {
        *guard = Some(err);
    }
}

#[derive(serde::Deserialize)]
struct JsEmitEnvelope {
    payload: StreamEventPayload,
    #[serde(default)]
    metadata: BTreeMap<String, String>,
}

#[derive(serde::Deserialize)]
struct JsFetchRequest {
    url: String,
    #[serde(default = "default_get")]
    method: String,
    #[serde(default)]
    headers: Vec<(String, String)>,
    #[serde(default)]
    body: Option<String>,
}

fn default_get() -> String {
    "GET".to_string()
}

#[derive(serde::Serialize)]
struct JsFetchResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

#[op2(fast)]
fn op_provider_get_random_values(
    state: &mut OpState,
    #[buffer] buf: &mut [u8],
) -> Result<(), JsErrorBox> {
    let exec = state.borrow::<ExecutionOpState>();
    let env = exec.ctx.env().ok_or_else(|| {
        JsErrorBox::generic("missing injected Env bundle for crypto.getRandomValues")
    })?;
    env.entropy()
        .fill(buf)
        .map_err(|err| JsErrorBox::generic(format!("op_provider_get_random_values: {err}")))?;
    Ok(())
}

#[op2]
#[string]
fn op_provider_context(state: &mut OpState) -> String {
    let exec = state.borrow::<ExecutionOpState>();
    exec.context_json.clone()
}

#[op2]
#[string]
#[allow(clippy::needless_pass_by_value)]
fn op_provider_get_env(state: &mut OpState, #[string] key: String) -> Result<String, JsErrorBox> {
    let exec = state.borrow::<ExecutionOpState>();
    match exec.permissions.get_env(&key) {
        Ok(val) => Ok(val.to_string()),
        Err(err) => {
            record_first_error(&exec.recorded_error, err.clone());
            Err(JsErrorBox::new("PermissionDenied", err.message))
        }
    }
}

#[op2(fast)]
#[allow(clippy::needless_pass_by_value)]
fn op_provider_log(
    state: &mut OpState,
    #[string] level: String,
    #[string] message: String,
) -> Result<(), JsErrorBox> {
    let exec = state.borrow::<ExecutionOpState>();
    let formatted = format!("[{level}] {message}");
    if let Err(err) = exec.channel.record_diagnostic_log(&formatted) {
        record_first_error(&exec.recorded_error, err.clone());
        return Err(JsErrorBox::new("ResourceLimit", err.message));
    }
    Ok(())
}

#[op2(fast)]
#[allow(clippy::needless_pass_by_value)]
fn op_provider_forbidden(
    state: &mut OpState,
    #[string] capability: String,
) -> Result<(), JsErrorBox> {
    let exec = state.borrow::<ExecutionOpState>();
    let err = StructuredError::permission_denial(format!(
        "capability '{capability}' is forbidden in provider sandbox"
    ));
    record_first_error(&exec.recorded_error, err.clone());
    Err(JsErrorBox::new("PermissionDenied", err.message))
}

#[op2(fast)]
#[allow(clippy::needless_pass_by_value, clippy::cast_possible_truncation)]
fn op_provider_fail(
    state: &mut OpState,
    #[string] category: String,
    #[string] message: String,
    retry_after_ms: f64,
) -> Result<(), JsErrorBox> {
    let exec = state.borrow::<ExecutionOpState>();
    let cat = ErrorCategory::from_code(&category);
    let err = if cat == ErrorCategory::RateLimit {
        // 9_007_199_254_740_991 is JavaScript Number.MAX_SAFE_INTEGER (2^53 - 1).
        let delay = if retry_after_ms.is_finite()
            && retry_after_ms > 0.0
            && retry_after_ms.fract() == 0.0
            && retry_after_ms <= 9_007_199_254_740_991.0
        {
            parse_retry_after_ms_i64(retry_after_ms as i64)
        } else {
            None
        };
        StructuredError::rate_limit(message, delay)
    } else {
        StructuredError::new(cat, message)
    };
    let redacted = exec.channel.redactor().redact_error(err);
    record_first_error(&exec.recorded_error, redacted.clone());
    Err(JsErrorBox::new(cat.as_code(), redacted.message))
}

#[op2]
#[allow(clippy::needless_pass_by_value, clippy::await_holding_refcell_ref)]
async fn op_provider_emit(
    state: Rc<RefCell<OpState>>,
    #[string] token: String,
    #[string] event_json: String,
) -> Result<(), JsErrorBox> {
    let (channel, recorded_error) = {
        let borrowed = state.borrow();
        let exec = borrowed.borrow::<ExecutionOpState>();
        (Arc::clone(&exec.channel), Arc::clone(&exec.recorded_error))
    };

    if event_json.len() > channel.limits().max_event_bytes {
        let err = StructuredError::adapter_runtime(format!(
            "stream event size {} exceeds configured {} byte limit",
            event_json.len(),
            channel.limits().max_event_bytes
        ));
        record_first_error(&recorded_error, err.clone());
        return Err(JsErrorBox::new("AdapterRuntime", err.message));
    }

    let envelope: JsEmitEnvelope = match serde_json::from_str(&event_json) {
        Ok(env) => env,
        Err(parse_err) => {
            let err = StructuredError::adapter_runtime(format!(
                "malformed stream event payload: {parse_err}"
            ));
            record_first_error(&recorded_error, err.clone());
            return Err(JsErrorBox::new("AdapterRuntime", err.message));
        }
    };

    match channel
        .emit_event(&token, envelope.payload, envelope.metadata)
        .await
    {
        Ok(_) => Ok(()),
        Err(err) => {
            record_first_error(&recorded_error, err.clone());
            Err(JsErrorBox::new(err.category.as_code(), err.message))
        }
    }
}

#[op2]
#[string]
#[allow(clippy::needless_pass_by_value, clippy::await_holding_refcell_ref)]
async fn op_provider_fetch(
    state: Rc<RefCell<OpState>>,
    #[string] req_json: String,
) -> Result<String, JsErrorBox> {
    let (http_client, abort, recorded_error) = {
        let borrowed = state.borrow();
        let exec = borrowed.borrow::<ExecutionOpState>();
        (
            exec.http_client.clone(),
            exec.channel.abort_token(),
            Arc::clone(&exec.recorded_error),
        )
    };

    let req: JsFetchRequest = serde_json::from_str(&req_json).map_err(|err| {
        let structured =
            StructuredError::adapter_runtime(format!("invalid fetch request JSON: {err}"));
        record_first_error(&recorded_error, structured.clone());
        JsErrorBox::new("AdapterRuntime", structured.message)
    })?;

    let http_req = HttpRequest {
        method: req.method,
        url: req.url,
        headers: req.headers,
        body: req.body.map(String::into_bytes),
        resolved_ips: Vec::new(),
    };

    let response = http_client.execute(http_req, abort).await.map_err(|err| {
        record_first_error(&recorded_error, err.clone());
        JsErrorBox::new(err.category.as_code(), err.message)
    })?;

    let body_text = String::from_utf8_lossy(&response.body).into_owned();
    let payload = JsFetchResponse {
        status: response.status,
        headers: response.headers,
        body: body_text,
    };
    serde_json::to_string(&payload).map_err(|err| JsErrorBox::generic(err.to_string()))
}

deno_core::extension!(
    ewe_provider_ops,
    ops = [
        op_provider_get_random_values,
        op_provider_context,
        op_provider_get_env,
        op_provider_log,
        op_provider_forbidden,
        op_provider_fail,
        op_provider_emit,
        op_provider_fetch,
    ],
    options = { exec: ExecutionOpState },
    state = |state, options| {
        state.put(options.exec);
    },
);

/// Default native HTTP/1.1 transport connecting directly to DNS-pinned addresses.
///
/// Supports plain HTTP for loopback test servers (already gated by
/// `GuardedHttpClient`) and enforces configurable response size bounds plus
/// immediate cancellation on `AbortToken`.
#[derive(Debug, Clone)]
pub struct NativeHttpTransport {
    max_response_bytes: usize,
}

impl Default for NativeHttpTransport {
    fn default() -> Self {
        Self {
            // Default 4 mebibytes matching ExecutionLimits::default().max_payload_bytes.
            max_response_bytes: 4 * 1024 * 1024,
        }
    }
}

impl NativeHttpTransport {
    /// Creates a native transport with a configurable maximum response body size.
    #[must_use]
    pub const fn with_max_response_bytes(max_response_bytes: usize) -> Self {
        Self { max_response_bytes }
    }
}

#[async_trait]
impl NetworkTransport for NativeHttpTransport {
    async fn send(
        &self,
        request: HttpRequest,
        abort: AbortToken,
    ) -> Result<HttpResponse, StructuredError> {
        let parsed = url::Url::parse(&request.url).map_err(|err| {
            StructuredError::network_transport(format!("invalid URL in transport: {err}"))
        })?;
        let port = parsed
            .port_or_known_default()
            .ok_or_else(|| StructuredError::network_transport("URL missing known port"))?;
        let ip = *request.resolved_ips.first().ok_or_else(|| {
            StructuredError::network_transport("no DNS-pinned IP address provided")
        })?;
        let addr = SocketAddr::new(ip, port);

        if parsed.scheme() != "http" {
            return Err(StructuredError::network_transport(format!(
                "default loopback transport requires an injected TLS transport for scheme '{}'",
                parsed.scheme()
            )));
        }

        let mut stream = tokio::select! {
            () = abort.aborted() => {
                return Err(StructuredError::cancellation("HTTP connect cancelled"));
            }
            conn = TcpStream::connect(addr) => {
                conn.map_err(|err| {
                    StructuredError::network_transport(format!("TCP connect to {addr} failed: {err}"))
                })?
            }
        };

        let host_header = parsed.host_str().unwrap_or("localhost");
        let path_and_query = match parsed.query() {
            Some(q) => format!("{}?{q}", parsed.path()),
            None => parsed.path().to_string(),
        };
        let body_bytes = request.body.unwrap_or_default();

        let mut raw_req = format!(
            "{} {} HTTP/1.1\r\nHost: {host_header}:{port}\r\nConnection: close\r\n",
            request.method, path_and_query
        );
        let mut has_content_len = false;
        for (name, value) in &request.headers {
            if name.eq_ignore_ascii_case("content-length") {
                has_content_len = true;
            }
            raw_req.push_str(name);
            raw_req.push_str(": ");
            raw_req.push_str(value);
            raw_req.push_str("\r\n");
        }
        if !body_bytes.is_empty() && !has_content_len {
            let _ = write!(raw_req, "Content-Length: {}\r\n", body_bytes.len());
        }
        raw_req.push_str("\r\n");

        tokio::select! {
            () = abort.aborted() => {
                return Err(StructuredError::cancellation("HTTP write cancelled"));
            }
            res = async {
                stream.write_all(raw_req.as_bytes()).await?;
                if !body_bytes.is_empty() {
                    stream.write_all(&body_bytes).await?;
                }
                stream.flush().await
            } => {
                res.map_err(|err| {
                    StructuredError::network_transport(format!("HTTP write failed: {err}"))
                })?;
            }
        }

        let mut raw_resp = Vec::new();
        let mut chunk = [0u8; 4096];
        let max_total = self.max_response_bytes.saturating_add(65_536);
        loop {
            let n = tokio::select! {
                () = abort.aborted() => {
                    return Err(StructuredError::cancellation("HTTP read cancelled"));
                }
                read_res = stream.read(&mut chunk) => {
                    read_res.map_err(|err| {
                        StructuredError::network_transport(format!("HTTP read failed: {err}"))
                    })?
                }
            };
            if n == 0 {
                break;
            }
            if raw_resp.len().saturating_add(n) > max_total {
                return Err(StructuredError::resource_limit(format!(
                    "HTTP response exceeded configured {} byte limit",
                    self.max_response_bytes
                )));
            }
            raw_resp.extend_from_slice(&chunk[..n]);
        }

        parse_http1_response(&raw_resp)
    }
}

fn parse_http1_response(raw: &[u8]) -> Result<HttpResponse, StructuredError> {
    let header_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| {
            StructuredError::network_transport("malformed HTTP response: missing header terminator")
        })?;
    let head_str = std::str::from_utf8(&raw[..header_end]).map_err(|err| {
        StructuredError::network_transport(format!("invalid UTF-8 in HTTP headers: {err}"))
    })?;
    let mut lines = head_str.split("\r\n");
    let status_line = lines
        .next()
        .ok_or_else(|| StructuredError::network_transport("empty HTTP status line"))?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| {
            StructuredError::network_transport(format!("invalid HTTP status line '{status_line}'"))
        })?;

    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    let body = raw[header_end + 4..].to_vec();
    Ok(HttpResponse {
        status,
        headers,
        body,
    })
}

/// Native embedded `deno_core` runtime backend.
///
/// Spawns one fresh V8 isolate per execution with preemptive termination on
/// cancel, consumer drop, total deadline, active idle-chunk timeout, and V8
/// near-heap-limit exhaustion.
pub struct NativeDenoBackend {
    config: RuntimeConfig,
    dns: Arc<dyn DnsResolver>,
    transport: Arc<dyn NetworkTransport>,
    counters: Arc<RuntimeResourceCounters>,
}

impl std::fmt::Debug for NativeDenoBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeDenoBackend")
            .field("config", &self.config)
            .field("counters", &self.counters)
            .finish_non_exhaustive()
    }
}

impl NativeDenoBackend {
    /// Creates a native Deno backend using system DNS and default loopback HTTP transport.
    #[must_use]
    pub fn new(config: RuntimeConfig) -> Self {
        let max_resp = config.default_limits.max_payload_bytes;
        Self {
            config,
            dns: Arc::new(SystemDnsResolver),
            transport: Arc::new(NativeHttpTransport::with_max_response_bytes(max_resp)),
            counters: Arc::new(RuntimeResourceCounters::new()),
        }
    }

    /// Creates a native Deno backend with injected DNS resolver and HTTP transport.
    #[must_use]
    pub fn with_transport(
        config: RuntimeConfig,
        dns: Arc<dyn DnsResolver>,
        transport: Arc<dyn NetworkTransport>,
    ) -> Self {
        Self {
            config,
            dns,
            transport,
            counters: Arc::new(RuntimeResourceCounters::new()),
        }
    }
}

impl RuntimeBackend for NativeDenoBackend {
    #[tracing::instrument(skip(self, plan), fields(provider_id = %plan.provider_id))]
    fn start(&self, plan: ExecutionPlan) -> Result<JsExecutionStream, StructuredError> {
        let (script_name, script_source) = match &plan.adapter_source {
            AdapterSource::InlineScript { name, source } => (name.clone(), source.clone()),
            AdapterSource::PrebuiltHandler { name } => {
                return Err(StructuredError::adapter_runtime(format!(
                    "native Deno backend requires inline JavaScript source, got prebuilt handler '{name}'"
                )));
            }
        };

        self.counters
            .try_acquire_execution(self.config.max_concurrent_executions)?;

        let channel = ExecutionChannel::new(
            plan.execution_token.clone(),
            plan.limits.clone(),
            Arc::clone(&plan.redactor),
            plan.ctx.clock(),
            Arc::clone(&self.counters),
        );

        let stream = JsExecutionStream::new(Arc::clone(&channel), plan.ctx.clone());

        let http_client = GuardedHttpClient::new(
            plan.permissions.clone(),
            Arc::clone(&self.dns),
            Arc::clone(&self.transport),
            plan.redaction_config.clone(),
            Arc::clone(&plan.redactor),
            Arc::clone(&self.counters),
        );

        let payload_value = serde_json::from_slice::<serde_json::Value>(&plan.payload)
            .unwrap_or_else(|_| {
                serde_json::Value::String(String::from_utf8_lossy(&plan.payload).into_owned())
            });
        let auth_value = serde_json::to_value(&plan.auth_mode).unwrap_or(serde_json::Value::Null);
        let context_json = serde_json::json!({
            "providerId": plan.provider_id,
            "token": plan.execution_token,
            "payload": payload_value,
            "auth": auth_value,
        })
        .to_string();

        let config = self.config.clone();
        let permissions = plan.permissions;
        let ctx = plan.ctx;
        let worker_channel = Arc::clone(&channel);

        let spawn_result = std::thread::Builder::new()
            .name(format!("ewe-js-{}", plan.provider_id))
            .spawn(move || {
                run_isolated_v8_execution(
                    &worker_channel,
                    permissions,
                    http_client,
                    context_json,
                    script_name,
                    script_source,
                    &config,
                    ctx,
                );
            });

        if let Err(err) = spawn_result {
            channel.mark_isolate_reclaimed();
            return Err(StructuredError::resource_limit(format!(
                "failed to spawn native JS execution thread: {err}"
            )));
        }

        Ok(stream)
    }

    fn resource_snapshot(&self) -> ResourceSnapshot {
        self.counters.snapshot(true, true)
    }
}

/// Callback data passed to V8 near-heap-limit hook so memory exhaustion terminates cleanly.
struct HeapLimitGuard {
    isolate_handle: deno_core::v8::IsolateHandle,
    hit_limit: Arc<AtomicBool>,
}

#[allow(unsafe_code)]
unsafe extern "C" fn on_v8_near_heap_limit(
    data: *mut std::ffi::c_void,
    current_heap_limit: usize,
    _initial_heap_limit: usize,
) -> usize {
    // SAFETY: `data` points to a Box<HeapLimitGuard> kept alive for the lifetime of the isolate.
    let guard = unsafe { &*(data.cast::<HeapLimitGuard>()) };
    guard.hit_limit.store(true, Ordering::SeqCst);
    let _ = guard.isolate_handle.terminate_execution();
    // Temporarily grant headroom so V8 unwinds via termination exception instead of process abort.
    current_heap_limit.saturating_add(4 * 1024 * 1024)
}

#[allow(clippy::too_many_arguments)]
fn run_isolated_v8_execution(
    channel: &Arc<ExecutionChannel>,
    permissions: PermissionSnapshot,
    http_client: GuardedHttpClient,
    context_json: String,
    script_name: String,
    script_source: String,
    config: &RuntimeConfig,
    ctx: foundation_context::Ctx,
) {
    install_crypto_provider();

    let recorded_error: Arc<Mutex<Option<StructuredError>>> = Arc::new(Mutex::new(None));
    let heap_limit_hit = Arc::new(AtomicBool::new(false));
    let watchdog_done = Arc::new(AtomicBool::new(false));

    let tokio_rt = match tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            let _ = channel.commit_failure(StructuredError::adapter_runtime(format!(
                "failed to create execution event loop: {err}"
            )));
            channel.mark_isolate_reclaimed();
            return;
        }
    };

    let outcome: Result<(), String> = tokio_rt.block_on(async {
        let mut runtime = build_isolated_js_runtime(
            ExecutionOpState {
                channel: Arc::clone(channel),
                permissions,
                http_client,
                recorded_error: Arc::clone(&recorded_error),
                context_json,
                ctx,
            },
            Arc::clone(&recorded_error),
            config.max_v8_heap_bytes,
        );

        let isolate_handle = runtime.v8_isolate().thread_safe_handle();
        let heap_guard_box = Box::new(HeapLimitGuard {
            isolate_handle: isolate_handle.clone(),
            hit_limit: Arc::clone(&heap_limit_hit),
        });
        let heap_guard_ptr = (&raw const *heap_guard_box)
            .cast_mut()
            .cast::<std::ffi::c_void>();
        runtime
            .v8_isolate()
            .add_near_heap_limit_callback(on_v8_near_heap_limit, heap_guard_ptr);

        let abort_handle = isolate_handle.clone();
        channel.abort_token().on_abort(move || {
            let _ = abort_handle.terminate_execution();
        });

        let watchdog_thread = spawn_v8_watchdog(
            Arc::clone(channel),
            Arc::clone(&watchdog_done),
            config.watchdog_poll_interval_ms,
        );

        let run_result: Result<(), String> = async {
            runtime
                .execute_script(
                    "ext:foundation_ai_js_providers/bootstrap.js",
                    NATIVE_BOOTSTRAP_JS,
                )
                .map_err(|err| err.to_string())?;
            runtime
                .execute_script(script_name, script_source)
                .map_err(|err| err.to_string())?;
            runtime
                .run_event_loop(PollEventLoopOptions::default())
                .await
                .map_err(|err| err.to_string())?;
            Ok(())
        }
        .await;

        watchdog_done.store(true, Ordering::SeqCst);
        if let Ok(handle) = watchdog_thread {
            let _ = handle.join();
        }

        // Drop V8 runtime inside Tokio context before releasing heap_guard_box.
        drop(runtime);
        drop(heap_guard_box);

        run_result
    });

    finalize_v8_outcome(channel, &heap_limit_hit, &recorded_error, outcome);
    channel.mark_isolate_reclaimed();
}

fn build_isolated_js_runtime(
    op_state_payload: ExecutionOpState,
    recorded_error: Arc<Mutex<Option<StructuredError>>>,
    max_v8_heap_bytes: usize,
) -> JsRuntime {
    let extensions: Vec<Extension> = vec![
        deno_webidl::deno_webidl::init(),
        deno_web::deno_web::init(
            Arc::new(deno_web::BlobStore::default()),
            None,
            false,
            deno_web::InMemoryBroadcastChannel::default(),
        ),
        deno_net::deno_net::init(None, None),
        deno_fetch::deno_fetch::init(deno_fetch::Options::default()),
        ewe_provider_ops::init(op_state_payload),
    ];

    let create_params = deno_core::v8::CreateParams::default().heap_limits(0, max_v8_heap_bytes);
    let runtime = JsRuntime::new(RuntimeOptions {
        module_loader: Some(Rc::new(DenyModuleLoader { recorded_error })),
        extensions,
        create_params: Some(create_params),
        ..Default::default()
    });

    let parser = Arc::new(deno_permissions::RuntimePermissionDescriptorParser::new(
        sys_traits::impls::RealSys,
    ));
    runtime
        .op_state()
        .borrow_mut()
        .put(deno_permissions::PermissionsContainer::new(
            parser,
            deno_permissions::Permissions::none_without_prompt(),
        ));
    runtime
}

fn spawn_v8_watchdog(
    watchdog_channel: Arc<ExecutionChannel>,
    watchdog_done_flag: Arc<AtomicBool>,
    poll_ms: u64,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    let timer_guard = TimerGuard::acquire(Arc::clone(watchdog_channel.counters()));
    std::thread::Builder::new()
        .name("ewe-js-watchdog".to_string())
        .spawn(move || {
            let _timer = timer_guard;
            let poll_interval = Duration::from_millis(poll_ms);
            while !watchdog_done_flag.load(Ordering::SeqCst)
                && !watchdog_channel.state().is_terminal()
            {
                if let Some(timeout_err) = watchdog_channel.check_timeouts() {
                    let _ = watchdog_channel.commit_timeout(timeout_err);
                    break;
                }
                std::thread::sleep(poll_interval);
            }
        })
}

fn finalize_v8_outcome(
    channel: &Arc<ExecutionChannel>,
    heap_limit_hit: &Arc<AtomicBool>,
    recorded_error: &Arc<Mutex<Option<StructuredError>>>,
    outcome: Result<(), String>,
) {
    if channel.state().is_terminal() {
        return;
    }
    if heap_limit_hit.load(Ordering::SeqCst) {
        let _ = channel.commit_failure(StructuredError::resource_limit(
            "V8 isolate exceeded configured memory heap limit",
        ));
        return;
    }
    if let Some(recorded) = recorded_error
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
    {
        let _ = channel.commit_failure(recorded);
        return;
    }
    match outcome {
        Ok(()) => {
            let _ = channel.commit_failure(StructuredError::adapter_runtime(
                "adapter exited without emitting a completion event",
            ));
        }
        Err(js_err) => {
            let _ = channel.commit_failure(StructuredError::adapter_runtime(format!(
                "adapter runtime error: {js_err}"
            )));
        }
    }
}
