//! Native embedded V8 runtime built on `deno_core` `0.414.0`.
//!
//! Each execution creates one fresh `JsRuntime` isolate with no shared globals,
//! timers, or credentials. Forbidden host extensions (`deno_fs`, `deno_process`,
//! `deno_ffi`, `deno_webstorage`, `deno_crypto`) are omitted by construction,
//! and custom `#[op2]` operations enforce permission snapshots, secret
//! redaction, incremental Hypertext Transfer Protocol (HTTP) and Transport
//! Layer Security (TLS) streaming, bounded backpressure, and preemptive V8
//! termination.

#![cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::net::SocketAddr;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, Once};
use std::task::{Context, Poll};
use std::time::Duration;

use async_trait::async_trait;
use deno_core::{
    op2, Extension, JsRuntime, ModuleLoadOptions, ModuleLoadReferrer, ModuleLoadResponse,
    ModuleLoader, ModuleSpecifier, OpState, PollEventLoopOptions, ResolutionKind, RuntimeOptions,
    ToJsBuffer,
};
use deno_error::JsErrorBox;
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use crate::config::{RedactionConfig, RuntimeConfig};
use crate::error::{parse_retry_after_ms_i64, ErrorCategory, StructuredError};
use crate::host::{
    AdapterSource, DnsResolver, ExecutionPlan, GuardedHttpClient, HttpRequest, HttpResponse,
    NetworkTransport, RuntimeBackend, SystemDnsResolver,
};
use crate::permissions::{PermissionSnapshot, ValidatedTarget};
use crate::redaction::SecretRedactor;
use crate::state::{
    AbortToken, ExecutionChannel, NetworkHandleGuard, ResourceSnapshot, RuntimeResourceCounters,
    StreamEventPayload, TimerGuard,
};
use crate::stream::JsExecutionStream;

/// Installs the rustls `aws-lc-rs` crypto provider once per process.
fn install_crypto_provider() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}

/// Builds a rustls client configuration backed by Mozilla `WebPKI` root certificates.
fn build_tls_client_config() -> Arc<rustls::ClientConfig> {
    install_crypto_provider();
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    Arc::new(config)
}

/// Bootstrap script installed into every fresh native V8 isolate.
///
/// Loads allowed Web globals including `ReadableStream`, `TransformStream`,
/// `Headers`, `Request`, `Response`, `AbortController`, and `AbortSignal`.
/// Replaces `fetch` and `console` with guarded ops, exposes
/// `globalThis.__eweProvider`, and blocks forbidden dynamic evaluation,
/// storage, worker, filesystem, subprocess, FFI, socket, and keychain APIs.
const NATIVE_BOOTSTRAP_JS: &str = r#"
((globalThis) => {
  const core = globalThis.Deno.core;
  const load = core.loadExtScript;
  const ops = core.ops;

  const domEx = load("ext:deno_web/01_dom_exception.js");
  const eventMod = load("ext:deno_web/02_event.js");
  const enc = load("ext:deno_web/08_text_encoding.js");
  const timers = load("ext:deno_web/02_timers.js");
  const url = load("ext:deno_web/00_url.js");
  const abortMod = load("ext:deno_web/03_abort_signal.js");
  const base64Mod = load("ext:deno_web/05_base64.js");
  const streamsMod = load("ext:deno_web/06_streams.js");
  const fileMod = load("ext:deno_web/09_file.js");
  const perfMod = load("ext:deno_web/15_performance.js");
  const cloneMod = load("ext:deno_web/02_structured_clone.js");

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
  const formDataMod = load("ext:deno_fetch/21_formdata.js");
  const requestMod = load("ext:deno_fetch/23_request.js");
  const responseMod = load("ext:deno_fetch/23_response.js");

  const rawContext = JSON.parse(ops.op_provider_context());
  const abortController = new abortMod.AbortController();
  const utf8Decoder = new enc.TextDecoder();
  const utf8Encoder = new enc.TextEncoder();

  function makeAbortError(reason) {
    if (reason instanceof Error) {
      return reason;
    }
    return new domEx.DOMException(
      typeof reason === "string" && reason.length > 0
        ? reason
        : "The operation was aborted.",
      "AbortError",
    );
  }

  async function serializeFetchBody(input, init) {
    let rawBody = init && init.body !== undefined ? init.body : undefined;
    if (rawBody === undefined && input && typeof input === "object" && "body" in input && input.body !== null) {
      if (typeof input.text === "function") {
        return await input.text();
      }
      rawBody = input.body;
    }
    if (rawBody === undefined || rawBody === null) {
      return null;
    }
    if (typeof rawBody === "string") {
      return rawBody;
    }
    if (rawBody instanceof url.URLSearchParams) {
      return rawBody.toString();
    }
    if (rawBody instanceof Uint8Array) {
      return utf8Decoder.decode(rawBody);
    }
    if (ArrayBuffer.isView(rawBody)) {
      return utf8Decoder.decode(new Uint8Array(rawBody.buffer, rawBody.byteOffset, rawBody.byteLength));
    }
    if (rawBody instanceof ArrayBuffer) {
      return utf8Decoder.decode(new Uint8Array(rawBody));
    }
    if (typeof rawBody.text === "function") {
      return await rawBody.text();
    }
    return String(rawBody);
  }

  async function guardedFetch(input, init = {}) {
    const signal = (init && init.signal) || (input && typeof input === "object" ? input.signal : undefined);
    if (signal && signal.aborted) {
      throw makeAbortError(signal.reason);
    }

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
          if (v !== undefined && v !== null) {
            hdrPairs.push([String(k), String(v)]);
          }
        }
      }
    }
    const bodyText = await serializeFetchBody(input, init);

    const startJson = await ops.op_provider_fetch_start(JSON.stringify({
      url: reqUrl,
      method,
      headers: hdrPairs,
      body: bodyText,
    }));
    const meta = JSON.parse(startJson);
    const streamId = meta.streamId;

    if (signal && signal.aborted) {
      ops.op_provider_fetch_cancel(streamId);
      throw makeAbortError(signal.reason);
    }

    const respHeaders = new headersMod.Headers(meta.headers || []);
    const isNullBodyStatus = meta.status === 204 || meta.status === 205 || meta.status === 304;
    let closed = false;
    const onAbort = () => {
      if (!closed) {
        closed = true;
        ops.op_provider_fetch_cancel(streamId);
      }
    };
    if (signal && typeof signal.addEventListener === "function") {
      signal.addEventListener("abort", onAbort, { once: true });
    }

    let bodyStream = null;
    if (isNullBodyStatus) {
      closed = true;
      ops.op_provider_fetch_cancel(streamId);
    } else {
      bodyStream = new streamsMod.ReadableStream({
        async pull(controller) {
          if (signal && signal.aborted) {
            onAbort();
            controller.error(makeAbortError(signal.reason));
            return;
          }
          try {
            const chunk = await ops.op_provider_fetch_read(streamId);
            if (chunk === null || chunk === undefined) {
              closed = true;
              if (signal && typeof signal.removeEventListener === "function") {
                signal.removeEventListener("abort", onAbort);
              }
              controller.close();
              return;
            }
            const bytes = chunk instanceof Uint8Array ? chunk : new Uint8Array(chunk);
            if (bytes.byteLength > 0) {
              controller.enqueue(bytes);
            }
          } catch (err) {
            closed = true;
            if (signal && typeof signal.removeEventListener === "function") {
              signal.removeEventListener("abort", onAbort);
            }
            controller.error(err);
          }
        },
        cancel() {
          if (!closed) {
            closed = true;
            ops.op_provider_fetch_cancel(streamId);
          }
          if (signal && typeof signal.removeEventListener === "function") {
            signal.removeEventListener("abort", onAbort);
          }
        },
      });
    }

    const response = new responseMod.Response(bodyStream, {
      status: meta.status,
      statusText: meta.statusText || "",
      headers: respHeaders,
    });
    try {
      Object.defineProperty(response, "url", {
        value: meta.url || reqUrl,
        writable: false,
        enumerable: true,
        configurable: true,
      });
    } catch {
      // Response URL getter may be non-configurable in some builds; preserve default.
    }
    return response;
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
    DOMException: domEx.DOMException,
    Event: eventMod.Event,
    EventTarget: eventMod.EventTarget,
    CustomEvent: eventMod.CustomEvent,
    atob: base64Mod.atob,
    btoa: base64Mod.btoa,
    ReadableStream: streamsMod.ReadableStream,
    WritableStream: streamsMod.WritableStream,
    TransformStream: streamsMod.TransformStream,
    ByteLengthQueuingStrategy: streamsMod.ByteLengthQueuingStrategy,
    CountQueuingStrategy: streamsMod.CountQueuingStrategy,
    Blob: fileMod.Blob,
    File: fileMod.File,
    FormData: formDataMod.FormData,
    performance: perfMod.performance,
    Performance: perfMod.Performance,
    structuredClone: cloneMod.structuredClone,
    TextEncoder: enc.TextEncoder,
    TextDecoder: enc.TextDecoder,
    TextEncoderStream: enc.TextEncoderStream,
    TextDecoderStream: enc.TextDecoderStream,
    setTimeout: timers.setTimeout,
    setInterval: timers.setInterval,
    clearTimeout: timers.clearTimeout,
    clearInterval: timers.clearInterval,
    queueMicrotask: globalThis.queueMicrotask || ((fn) => Promise.resolve().then(fn)),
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

  // Web Crypto getRandomValues and randomUUID backed by injected entropy (without deno_crypto).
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
    randomUUID() {
      const bytes = new Uint8Array(16);
      ops.op_provider_get_random_values(bytes);
      bytes[6] = (bytes[6] & 0x0f) | 0x40;
      bytes[8] = (bytes[8] & 0x3f) | 0x80;
      const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
      return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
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

  // Silence unused encoder warning while ensuring utf8Encoder is warm.
  void utf8Encoder;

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
        kind: ResolutionKind,
    ) -> Result<ModuleSpecifier, deno_core::error::ModuleLoaderError> {
        if kind == ResolutionKind::MainModule {
            return ModuleSpecifier::parse(specifier).map_err(|err| {
                JsErrorBox::new(
                    "PermissionDenied",
                    format!("invalid main module specifier '{specifier}': {err}"),
                )
            });
        }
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

/// Active socket underlying an incremental HTTP/1.1 or HTTPS response stream.
enum NativeSocket {
    Plain(TcpStream),
    Tls(Box<tokio_rustls::client::TlsStream<TcpStream>>),
}

impl AsyncRead for NativeSocket {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_read(cx, buf),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for NativeSocket {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_write(cx, buf),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_write(cx, buf),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_flush(cx),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_flush(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_shutdown(cx),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_shutdown(cx),
        }
    }
}

/// Body framing strategy parsed from HTTP/1.1 response headers.
enum BodyFraming {
    /// `Transfer-Encoding: chunked` decoded incrementally.
    Chunked {
        remaining_in_chunk: usize,
        expect_chunk_crlf: bool,
        finished: bool,
    },
    /// Fixed `Content-Length` byte count.
    Fixed { remaining: usize },
    /// Stream until remote socket closes.
    UntilEof,
}

/// Live incremental HTTP/1.1 body reader backed by a plain or TLS socket.
struct LiveHttpBodyStream {
    socket: NativeSocket,
    pending: Vec<u8>,
    framing: BodyFraming,
    total_read: usize,
    max_response_bytes: usize,
    read_chunk_bytes: usize,
    abort: AbortToken,
    _handle_guard: NetworkHandleGuard,
}

impl LiveHttpBodyStream {
    async fn read_socket_more(&mut self) -> Result<usize, StructuredError> {
        let mut buf = vec![0u8; self.read_chunk_bytes];
        let n = tokio::select! {
            () = self.abort.aborted() => {
                return Err(StructuredError::cancellation("HTTP body read cancelled"));
            }
            res = self.socket.read(&mut buf) => {
                res.map_err(|err| {
                    StructuredError::network_transport(format!("HTTP body read failed: {err}"))
                })?
            }
        };
        if n > 0 {
            self.pending.extend_from_slice(&buf[..n]);
        }
        Ok(n)
    }

    fn check_limit(&mut self, added: usize) -> Result<(), StructuredError> {
        let next = self.total_read.saturating_add(added);
        if next > self.max_response_bytes {
            return Err(StructuredError::resource_limit(format!(
                "HTTP response exceeded configured {} byte limit",
                self.max_response_bytes
            )));
        }
        self.total_read = next;
        Ok(())
    }

    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, StructuredError> {
        if self.abort.is_aborted() {
            return Err(StructuredError::cancellation("HTTP body read cancelled"));
        }

        match &mut self.framing {
            BodyFraming::UntilEof => {
                if !self.pending.is_empty() {
                    let out = std::mem::take(&mut self.pending);
                    self.check_limit(out.len())?;
                    return Ok(Some(out));
                }
                let n = self.read_socket_more().await?;
                if n == 0 {
                    return Ok(None);
                }
                let out = std::mem::take(&mut self.pending);
                self.check_limit(out.len())?;
                Ok(Some(out))
            }
            BodyFraming::Fixed { remaining } => {
                let left = *remaining;
                if left == 0 {
                    return Ok(None);
                }
                if self.pending.is_empty() {
                    let n = self.read_socket_more().await?;
                    if n == 0 {
                        self.framing = BodyFraming::Fixed { remaining: 0 };
                        return Ok(None);
                    }
                }
                let take = left.min(self.pending.len());
                let out: Vec<u8> = self.pending.drain(..take).collect();
                self.framing = BodyFraming::Fixed {
                    remaining: left - out.len(),
                };
                self.check_limit(out.len())?;
                Ok(Some(out))
            }
            BodyFraming::Chunked { .. } => self.next_chunked_piece().await,
        }
    }

    async fn next_chunked_piece(&mut self) -> Result<Option<Vec<u8>>, StructuredError> {
        loop {
            let BodyFraming::Chunked {
                remaining_in_chunk,
                expect_chunk_crlf: expect_crlf,
                finished,
            } = self.framing
            else {
                return Ok(None);
            };
            if finished {
                return Ok(None);
            }

            if expect_crlf {
                while self.pending.len() < 2 {
                    if self.read_socket_more().await? == 0 {
                        self.framing = BodyFraming::Chunked {
                            remaining_in_chunk: 0,
                            expect_chunk_crlf: false,
                            finished: true,
                        };
                        return Ok(None);
                    }
                }
                if &self.pending[..2] == b"\r\n" {
                    self.pending.drain(..2);
                }
                self.framing = BodyFraming::Chunked {
                    remaining_in_chunk: 0,
                    expect_chunk_crlf: false,
                    finished: false,
                };
                continue;
            }

            if remaining_in_chunk > 0 {
                if self.pending.is_empty() && self.read_socket_more().await? == 0 {
                    return Err(StructuredError::network_transport(
                        "unexpected EOF while reading chunked HTTP body",
                    ));
                }
                let take = remaining_in_chunk.min(self.pending.len());
                let out: Vec<u8> = self.pending.drain(..take).collect();
                let left = remaining_in_chunk - out.len();
                self.framing = BodyFraming::Chunked {
                    remaining_in_chunk: left,
                    expect_chunk_crlf: left == 0,
                    finished: false,
                };
                self.check_limit(out.len())?;
                return Ok(Some(out));
            }

            // Read next chunk size header line ending in \r\n.
            let line_end = loop {
                if let Some(pos) = self.pending.windows(2).position(|w| w == b"\r\n") {
                    break pos;
                }
                if self.pending.len() > 4096 {
                    return Err(StructuredError::network_transport(
                        "malformed chunked HTTP size line",
                    ));
                }
                if self.read_socket_more().await? == 0 {
                    self.framing = BodyFraming::Chunked {
                        remaining_in_chunk: 0,
                        expect_chunk_crlf: false,
                        finished: true,
                    };
                    return Ok(None);
                }
            };

            let line_bytes: Vec<u8> = self.pending.drain(..line_end).collect();
            self.pending.drain(..2);
            let line_str = std::str::from_utf8(&line_bytes).map_err(|err| {
                StructuredError::network_transport(format!(
                    "invalid UTF-8 in chunked size line: {err}"
                ))
            })?;
            let hex_part = line_str.split(';').next().unwrap_or("").trim();
            let chunk_size = usize::from_str_radix(hex_part, 16).map_err(|err| {
                StructuredError::network_transport(format!(
                    "invalid chunk size '{hex_part}': {err}"
                ))
            })?;

            if chunk_size == 0 {
                self.framing = BodyFraming::Chunked {
                    remaining_in_chunk: 0,
                    expect_chunk_crlf: false,
                    finished: true,
                };
                return Ok(None);
            }

            self.framing = BodyFraming::Chunked {
                remaining_in_chunk: chunk_size,
                expect_chunk_crlf: false,
                finished: false,
            };
        }
    }
}

/// Active response body stream stored in V8 `OpState` while JS reads chunks.
enum ActiveFetchStream {
    Live(LiveHttpBodyStream),
    Buffered(Option<Vec<u8>>),
}

impl ActiveFetchStream {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, StructuredError> {
        match self {
            Self::Live(live) => live.next_chunk().await,
            Self::Buffered(slot) => Ok(slot.take().filter(|bytes| !bytes.is_empty())),
        }
    }
}

/// Response metadata returned immediately to V8 before body streaming begins.
struct OpenedHttpStream {
    status: u16,
    status_text: String,
    url: String,
    headers: Vec<(String, String)>,
    body: ActiveFetchStream,
}

impl OpenedHttpStream {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Per-execution state stored inside V8 `OpState` for `#[op2]` host callbacks.
#[derive(Clone)]
struct ExecutionOpState {
    channel: Arc<ExecutionChannel>,
    permissions: PermissionSnapshot,
    dns: Arc<dyn DnsResolver>,
    http_client: GuardedHttpClient,
    streaming_transport: Option<NativeHttpTransport>,
    redaction_config: RedactionConfig,
    redactor: Arc<SecretRedactor>,
    counters: Arc<RuntimeResourceCounters>,
    recorded_error: Arc<Mutex<Option<StructuredError>>>,
    context_json: String,
    ctx: foundation_context::Ctx,
    next_stream_id: Arc<AtomicU32>,
    active_streams: Arc<Mutex<HashMap<u32, Arc<tokio::sync::Mutex<ActiveFetchStream>>>>>,
    in_flight_fetches: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,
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
#[serde(rename_all = "camelCase")]
struct JsFetchStartResponse {
    stream_id: u32,
    status: u16,
    status_text: String,
    url: String,
    headers: Vec<(String, String)>,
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
async fn op_provider_fetch_start(
    state: Rc<RefCell<OpState>>,
    #[string] req_json: String,
) -> Result<String, JsErrorBox> {
    let exec = {
        let borrowed = state.borrow();
        borrowed.borrow::<ExecutionOpState>().clone()
    };
    let abort = exec.channel.abort_token();

    let req: JsFetchRequest = serde_json::from_str(&req_json).map_err(|err| {
        let structured =
            StructuredError::adapter_runtime(format!("invalid fetch request JSON: {err}"));
        record_first_error(&exec.recorded_error, structured.clone());
        JsErrorBox::new("AdapterRuntime", structured.message)
    })?;

    let http_req = HttpRequest {
        method: req.method,
        url: req.url,
        headers: req.headers,
        body: req.body.map(String::into_bytes),
        resolved_ips: Vec::new(),
    };

    let (tx, rx) = tokio::sync::oneshot::channel();
    let permissions = exec.permissions.clone();
    let dns = Arc::clone(&exec.dns);
    let streaming_transport = exec.streaming_transport.clone();
    let redaction_config = exec.redaction_config.clone();
    let redactor = Arc::clone(&exec.redactor);
    let counters = Arc::clone(&exec.counters);
    let http_client = exec.http_client.clone();

    // Run network execution on a spawned task so V8 preemption cannot drop pending abort futures.
    let fetch_handle = tokio::spawn(async move {
        let outcome = if let Some(native_transport) = streaming_transport {
            execute_guarded_streaming(
                &permissions,
                &dns,
                &native_transport,
                &redaction_config,
                &redactor,
                &counters,
                http_req,
                abort,
            )
            .await
        } else {
            let target_url = http_req.url.clone();
            http_client
                .execute(http_req, abort)
                .await
                .map(|response| OpenedHttpStream {
                    status: response.status,
                    status_text: String::new(),
                    url: target_url,
                    headers: response.headers,
                    body: ActiveFetchStream::Buffered(Some(response.body)),
                })
        };
        let _ = tx.send(outcome);
    });
    {
        let mut fetches = recover_lock!(exec.in_flight_fetches.lock());
        fetches.retain(|handle| !handle.is_finished());
        fetches.push(fetch_handle);
    }

    let opened = rx
        .await
        .map_err(|_| {
            let structured =
                StructuredError::adapter_runtime("fetch task exited before returning a response");
            record_first_error(&exec.recorded_error, structured.clone());
            JsErrorBox::new("AdapterRuntime", structured.message)
        })?
        .map_err(|err| {
            record_first_error(&exec.recorded_error, err.clone());
            let name = if err.category == ErrorCategory::PermissionDenial {
                "PermissionDenied"
            } else {
                err.category.as_code()
            };
            JsErrorBox::new(name, err.message)
        })?;

    let stream_id = exec.next_stream_id.fetch_add(1, Ordering::SeqCst);
    {
        let mut streams = recover_lock!(exec.active_streams.lock());
        streams.insert(stream_id, Arc::new(tokio::sync::Mutex::new(opened.body)));
    }

    let payload = JsFetchStartResponse {
        stream_id,
        status: opened.status,
        status_text: opened.status_text,
        url: opened.url,
        headers: opened.headers,
    };
    serde_json::to_string(&payload).map_err(|err| JsErrorBox::generic(err.to_string()))
}

#[op2]
#[serde]
#[allow(clippy::await_holding_refcell_ref)]
async fn op_provider_fetch_read(
    state: Rc<RefCell<OpState>>,
    #[smi] stream_id: u32,
) -> Result<Option<ToJsBuffer>, JsErrorBox> {
    let (active_streams, redactor, recorded_error) = {
        let borrowed = state.borrow();
        let exec = borrowed.borrow::<ExecutionOpState>();
        (
            Arc::clone(&exec.active_streams),
            Arc::clone(&exec.redactor),
            Arc::clone(&exec.recorded_error),
        )
    };

    let stream_arc = {
        let streams = recover_lock!(active_streams.lock());
        streams.get(&stream_id).cloned()
    };

    let Some(stream_arc) = stream_arc else {
        return Ok(None);
    };

    let mut guard = stream_arc.lock().await;
    match guard.next_chunk().await {
        Ok(Some(bytes)) => Ok(Some(bytes.into())),
        Ok(None) => {
            drop(guard);
            let mut streams = recover_lock!(active_streams.lock());
            streams.remove(&stream_id);
            Ok(None)
        }
        Err(err) => {
            drop(guard);
            let mut streams = recover_lock!(active_streams.lock());
            streams.remove(&stream_id);
            let redacted = redactor.redact_error(err);
            record_first_error(&recorded_error, redacted.clone());
            Err(JsErrorBox::new(
                redacted.category.as_code(),
                redacted.message,
            ))
        }
    }
}

#[op2(fast)]
fn op_provider_fetch_cancel(state: &mut OpState, #[smi] stream_id: u32) {
    let exec = state.borrow::<ExecutionOpState>();
    let mut streams = recover_lock!(exec.active_streams.lock());
    streams.remove(&stream_id);
}

#[allow(clippy::too_many_arguments)]
async fn execute_guarded_streaming(
    permissions: &PermissionSnapshot,
    dns: &Arc<dyn DnsResolver>,
    transport: &NativeHttpTransport,
    redaction_config: &RedactionConfig,
    redactor: &Arc<SecretRedactor>,
    counters: &Arc<RuntimeResourceCounters>,
    mut request: HttpRequest,
    abort: AbortToken,
) -> Result<OpenedHttpStream, StructuredError> {
    if abort.is_aborted() {
        return Err(StructuredError::cancellation(
            "HTTP request cancelled before dispatch",
        ));
    }

    let mut target: ValidatedTarget = permissions
        .validate_url(&request.url)
        .map_err(|err| redactor.redact_error(err))?;

    let mut hop: usize = 0;
    loop {
        if abort.is_aborted() {
            return Err(StructuredError::cancellation(
                "HTTP request cancelled before send",
            ));
        }

        let resolved_ips = dns
            .resolve(&target.canonical_host, target.port)
            .await
            .map_err(|err| redactor.redact_error(err))?;

        permissions
            .validate_resolved_ips(&target, &resolved_ips)
            .map_err(|err| redactor.redact_error(err))?;

        request.url = target.url.to_string();
        request.resolved_ips = resolved_ips;

        let handle_guard = NetworkHandleGuard::acquire(Arc::clone(counters));
        let opened = transport
            .open_stream(request.clone(), abort.clone(), handle_guard)
            .await
            .map_err(|err| redactor.redact_error(err))?;

        if matches!(opened.status, 301 | 302 | 303 | 307 | 308) {
            let Some(location) = opened.header("location").map(str::to_string) else {
                return Ok(opened);
            };
            let status = opened.status;
            drop(opened);
            let next_target = permissions
                .validate_redirect(
                    &target,
                    &location,
                    hop,
                    &mut request.headers,
                    &redaction_config.sensitive_headers,
                )
                .map_err(|err| redactor.redact_error(err))?;

            if status == 303 {
                request.method = "GET".to_string();
                request.body = None;
            }
            target = next_target;
            hop = hop.saturating_add(1);
            continue;
        }

        return Ok(opened);
    }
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
        op_provider_fetch_start,
        op_provider_fetch_read,
        op_provider_fetch_cancel,
    ],
    options = { exec: ExecutionOpState },
    state = |state, options| {
        state.put(options.exec);
    },
);

/// Native HTTP/1.1 and HTTPS transport connecting directly to DNS-pinned addresses.
///
/// Uses `tokio-rustls` and `webpki-roots` for `https://` with Server Name
/// Indication (SNI) bound to the validated canonical host while connecting to
/// the DNS-pinned IP address. Supports loopback `http://` only after
/// `PermissionSnapshot` validation. Enforces configurable header, chunk, and
/// response size bounds plus immediate cancellation on `AbortToken`.
#[derive(Clone)]
pub struct NativeHttpTransport {
    max_response_bytes: usize,
    max_header_bytes: usize,
    read_chunk_bytes: usize,
    tls_config: Arc<rustls::ClientConfig>,
}

impl std::fmt::Debug for NativeHttpTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeHttpTransport")
            .field("max_response_bytes", &self.max_response_bytes)
            .field("max_header_bytes", &self.max_header_bytes)
            .field("read_chunk_bytes", &self.read_chunk_bytes)
            .finish_non_exhaustive()
    }
}

impl Default for NativeHttpTransport {
    fn default() -> Self {
        Self {
            // Default 4 mebibytes matching ExecutionLimits::default().max_payload_bytes.
            max_response_bytes: 4 * 1024 * 1024,
            // Default 64 kibibytes matching nginx/Go net/http header limits.
            max_header_bytes: 64 * 1024,
            // Default 8 kibibytes per incremental socket read.
            read_chunk_bytes: 8 * 1024,
            tls_config: build_tls_client_config(),
        }
    }
}

impl NativeHttpTransport {
    /// Creates a native transport with a configurable maximum response body size.
    #[must_use]
    pub fn with_max_response_bytes(max_response_bytes: usize) -> Self {
        Self {
            max_response_bytes,
            ..Self::default()
        }
    }

    /// Sets the maximum HTTP response header block size in bytes.
    #[must_use]
    pub const fn with_max_header_bytes(mut self, max_header_bytes: usize) -> Self {
        self.max_header_bytes = max_header_bytes;
        self
    }

    /// Sets the socket read buffer size in bytes for incremental body streaming.
    #[must_use]
    pub const fn with_read_chunk_bytes(mut self, read_chunk_bytes: usize) -> Self {
        self.read_chunk_bytes = read_chunk_bytes;
        self
    }

    async fn connect_socket(
        &self,
        parsed: &url::Url,
        addr: SocketAddr,
        abort: &AbortToken,
    ) -> Result<NativeSocket, StructuredError> {
        let tcp = tokio::select! {
            () = abort.aborted() => {
                return Err(StructuredError::cancellation("HTTP connect cancelled"));
            }
            conn = TcpStream::connect(addr) => {
                conn.map_err(|err| {
                    StructuredError::network_transport(format!("TCP connect to {addr} failed: {err}"))
                })?
            }
        };

        match parsed.scheme() {
            "http" => Ok(NativeSocket::Plain(tcp)),
            "https" => {
                let host = parsed.host_str().ok_or_else(|| {
                    StructuredError::network_transport("HTTPS URL missing hostname for TLS SNI")
                })?;
                let server_name = ServerName::try_from(host.to_string()).map_err(|err| {
                    StructuredError::network_transport(format!(
                        "invalid TLS server name '{host}': {err}"
                    ))
                })?;
                let connector = TlsConnector::from(Arc::clone(&self.tls_config));
                let tls_stream = tokio::select! {
                    () = abort.aborted() => {
                        return Err(StructuredError::cancellation("TLS handshake cancelled"));
                    }
                    hs = connector.connect(server_name, tcp) => {
                        hs.map_err(|err| {
                            StructuredError::network_transport(format!("TLS handshake with '{host}' failed: {err}"))
                        })?
                    }
                };
                Ok(NativeSocket::Tls(Box::new(tls_stream)))
            }
            other => Err(StructuredError::network_transport(format!(
                "unsupported URL scheme '{other}' in native transport"
            ))),
        }
    }

    async fn open_stream(
        &self,
        request: HttpRequest,
        abort: AbortToken,
        handle_guard: NetworkHandleGuard,
    ) -> Result<OpenedHttpStream, StructuredError> {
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

        let mut socket = self.connect_socket(&parsed, addr, &abort).await?;
        let body_bytes = request.body.unwrap_or_default();
        let raw_req = format_http1_request_head(
            &parsed,
            port,
            &request.method,
            &request.headers,
            body_bytes.len(),
        );

        write_http1_request(&mut socket, &raw_req, &body_bytes, &abort).await?;
        let (head_bytes, pending) = self.read_http1_head(&mut socket, &abort).await?;
        let (status, status_text, headers) = parse_http1_head(&head_bytes)?;
        let framing = detect_body_framing(&headers);

        let body = ActiveFetchStream::Live(LiveHttpBodyStream {
            socket,
            pending,
            framing,
            total_read: 0,
            max_response_bytes: self.max_response_bytes,
            read_chunk_bytes: self.read_chunk_bytes,
            abort,
            _handle_guard: handle_guard,
        });

        Ok(OpenedHttpStream {
            status,
            status_text,
            url: request.url,
            headers,
            body,
        })
    }

    async fn read_http1_head(
        &self,
        socket: &mut NativeSocket,
        abort: &AbortToken,
    ) -> Result<(Vec<u8>, Vec<u8>), StructuredError> {
        let mut head_buf = Vec::new();
        let mut tmp = vec![0u8; self.read_chunk_bytes.clamp(512, 4096)];
        let header_end = loop {
            if let Some(pos) = head_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
            if head_buf.len() > self.max_header_bytes {
                return Err(StructuredError::resource_limit(format!(
                    "HTTP response headers exceeded configured {} byte limit",
                    self.max_header_bytes
                )));
            }
            let n = tokio::select! {
                () = abort.aborted() => {
                    return Err(StructuredError::cancellation("HTTP header read cancelled"));
                }
                read_res = socket.read(&mut tmp) => {
                    read_res.map_err(|err| {
                        StructuredError::network_transport(format!("HTTP read failed: {err}"))
                    })?
                }
            };
            if n == 0 {
                return Err(StructuredError::network_transport(
                    "malformed HTTP response: EOF before header terminator",
                ));
            }
            head_buf.extend_from_slice(&tmp[..n]);
        };
        let pending = head_buf[header_end + 4..].to_vec();
        head_buf.truncate(header_end);
        Ok((head_buf, pending))
    }
}

#[async_trait]
impl NetworkTransport for NativeHttpTransport {
    async fn send(
        &self,
        request: HttpRequest,
        abort: AbortToken,
    ) -> Result<HttpResponse, StructuredError> {
        let counters = Arc::new(RuntimeResourceCounters::new());
        let guard = NetworkHandleGuard::acquire(counters);
        let mut opened = self.open_stream(request, abort, guard).await?;
        let mut body = Vec::new();
        while let Some(chunk) = opened.body.next_chunk().await? {
            body.extend_from_slice(&chunk);
        }
        Ok(HttpResponse {
            status: opened.status,
            headers: opened.headers,
            body,
        })
    }
}

type ParsedHttpHead = (u16, String, Vec<(String, String)>);

fn format_http1_request_head(
    parsed: &url::Url,
    port: u16,
    method: &str,
    headers: &[(String, String)],
    body_len: usize,
) -> String {
    let host_str = parsed.host_str().unwrap_or("localhost");
    let is_default_port =
        (parsed.scheme() == "https" && port == 443) || (parsed.scheme() == "http" && port == 80);
    let host_header = if is_default_port {
        host_str.to_string()
    } else {
        format!("{host_str}:{port}")
    };
    let path_and_query = match parsed.query() {
        Some(q) => format!("{}?{q}", parsed.path()),
        None => parsed.path().to_string(),
    };

    let mut raw_req = format!(
        "{method} {path_and_query} HTTP/1.1\r\nHost: {host_header}\r\nConnection: close\r\n"
    );
    let mut has_content_len = false;
    let mut has_accept_encoding = false;
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("host") || name.eq_ignore_ascii_case("connection") {
            continue;
        }
        if name.eq_ignore_ascii_case("content-length") {
            has_content_len = true;
        }
        if name.eq_ignore_ascii_case("accept-encoding") {
            has_accept_encoding = true;
        }
        raw_req.push_str(name);
        raw_req.push_str(": ");
        raw_req.push_str(value);
        raw_req.push_str("\r\n");
    }
    if !has_accept_encoding {
        raw_req.push_str("Accept-Encoding: identity\r\n");
    }
    if body_len > 0 && !has_content_len {
        let _ = write!(raw_req, "Content-Length: {body_len}\r\n");
    }
    raw_req.push_str("\r\n");
    raw_req
}

async fn write_http1_request(
    socket: &mut NativeSocket,
    raw_req: &str,
    body_bytes: &[u8],
    abort: &AbortToken,
) -> Result<(), StructuredError> {
    tokio::select! {
        () = abort.aborted() => Err(StructuredError::cancellation("HTTP write cancelled")),
        res = async {
            socket.write_all(raw_req.as_bytes()).await?;
            if !body_bytes.is_empty() {
                socket.write_all(body_bytes).await?;
            }
            socket.flush().await
        } => {
            res.map_err(|err| {
                StructuredError::network_transport(format!("HTTP write failed: {err}"))
            })
        }
    }
}

fn parse_http1_head(head_bytes: &[u8]) -> Result<ParsedHttpHead, StructuredError> {
    let head_str = std::str::from_utf8(head_bytes).map_err(|err| {
        StructuredError::network_transport(format!("invalid UTF-8 in HTTP headers: {err}"))
    })?;
    let mut lines = head_str.split("\r\n");
    let status_line = lines
        .next()
        .ok_or_else(|| StructuredError::network_transport("empty HTTP status line"))?;
    let mut parts = status_line.splitn(3, ' ');
    let _version = parts.next();
    let status = parts
        .next()
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| {
            StructuredError::network_transport(format!("invalid HTTP status line '{status_line}'"))
        })?;
    let status_text = parts.next().unwrap_or("").trim().to_string();

    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    Ok((status, status_text, headers))
}

fn detect_body_framing(headers: &[(String, String)]) -> BodyFraming {
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("transfer-encoding")
            && value.to_ascii_lowercase().contains("chunked")
        {
            return BodyFraming::Chunked {
                remaining_in_chunk: 0,
                expect_chunk_crlf: false,
                finished: false,
            };
        }
    }
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("content-length") {
            if let Ok(len) = value.trim().parse::<usize>() {
                return BodyFraming::Fixed { remaining: len };
            }
        }
    }
    BodyFraming::UntilEof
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
    streaming_transport: Option<NativeHttpTransport>,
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
    /// Creates a native Deno backend using system DNS and streaming HTTP/HTTPS transport.
    #[must_use]
    pub fn new(config: RuntimeConfig) -> Self {
        let max_resp = config.default_limits.max_payload_bytes;
        let native_transport = NativeHttpTransport::with_max_response_bytes(max_resp);
        Self {
            config,
            dns: Arc::new(SystemDnsResolver),
            transport: Arc::new(native_transport.clone()),
            streaming_transport: Some(native_transport),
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
            streaming_transport: None,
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
        let redaction_config = plan.redaction_config;
        let redactor = plan.redactor;
        let dns = Arc::clone(&self.dns);
        let streaming_transport = self.streaming_transport.clone();
        let counters = Arc::clone(&self.counters);
        let ctx = plan.ctx;
        let worker_channel = Arc::clone(&channel);

        let spawn_result = std::thread::Builder::new()
            .name(format!("ewe-js-{}", plan.provider_id))
            .spawn(move || {
                run_isolated_v8_execution(
                    &worker_channel,
                    permissions,
                    dns,
                    http_client,
                    streaming_transport,
                    redaction_config,
                    redactor,
                    counters,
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
    dns: Arc<dyn DnsResolver>,
    http_client: GuardedHttpClient,
    streaming_transport: Option<NativeHttpTransport>,
    redaction_config: RedactionConfig,
    redactor: Arc<SecretRedactor>,
    counters: Arc<RuntimeResourceCounters>,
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
    let active_streams: Arc<Mutex<HashMap<u32, Arc<tokio::sync::Mutex<ActiveFetchStream>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let in_flight_fetches: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>> =
        Arc::new(Mutex::new(Vec::new()));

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
                dns,
                http_client,
                streaming_transport,
                redaction_config,
                redactor,
                counters,
                recorded_error: Arc::clone(&recorded_error),
                context_json,
                ctx,
                next_stream_id: Arc::new(AtomicU32::new(1)),
                active_streams: Arc::clone(&active_streams),
                in_flight_fetches: Arc::clone(&in_flight_fetches),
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

        let run_result: Result<(), String> =
            execute_script_or_module(&mut runtime, script_name, script_source).await;

        watchdog_done.store(true, Ordering::SeqCst);
        if let Ok(handle) = watchdog_thread {
            let _ = handle.join();
        }

        // Let aborted fetch tasks finish cooperative cancellation before runtime teardown.
        let fetch_handles = {
            let mut fetches = recover_lock!(in_flight_fetches.lock());
            std::mem::take(&mut *fetches)
        };
        if channel.abort_token().is_aborted() {
            for handle in fetch_handles {
                let _ = handle.await;
            }
        } else {
            for handle in fetch_handles {
                handle.abort();
            }
        }

        // Release any unclosed streaming fetch handles before dropping the runtime.
        {
            let mut streams = recover_lock!(active_streams.lock());
            streams.clear();
        }

        // Drop V8 runtime inside Tokio context before releasing heap_guard_box.
        drop(runtime);
        drop(heap_guard_box);

        run_result
    });

    finalize_v8_outcome(channel, &heap_limit_hit, &recorded_error, outcome);
    channel.mark_isolate_reclaimed();
}

async fn execute_script_or_module(
    runtime: &mut JsRuntime,
    script_name: String,
    script_source: String,
) -> Result<(), String> {
    runtime
        .execute_script(
            "ext:foundation_ai_js_providers/bootstrap.js",
            NATIVE_BOOTSTRAP_JS,
        )
        .map_err(|err| err.to_string())?;

    let is_esm = std::path::Path::new(&script_name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mjs"));

    if is_esm {
        let sanitized = script_name.trim_start_matches('/');
        let specifier =
            ModuleSpecifier::parse(&format!("file:///{sanitized}")).unwrap_or_else(|_| {
                ModuleSpecifier::parse("file:///provider.mjs")
                    .expect("static fallback module specifier must parse")
            });
        let mod_id = runtime
            .load_main_es_module_from_code(&specifier, script_source)
            .await
            .map_err(|err| err.to_string())?;
        let eval_fut = runtime.mod_evaluate(mod_id);
        runtime
            .run_event_loop(PollEventLoopOptions::default())
            .await
            .map_err(|err| err.to_string())?;
        eval_fut.await.map_err(|err| err.to_string())?;
    } else {
        runtime
            .execute_script(script_name, script_source)
            .map_err(|err| err.to_string())?;
        runtime
            .run_event_loop(PollEventLoopOptions::default())
            .await
            .map_err(|err| err.to_string())?;
    }
    Ok(())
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
