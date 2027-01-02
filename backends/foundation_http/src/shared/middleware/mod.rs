//! Protocol-safe async HTTP middleware and backward-compatible sync request
//! middleware.
//!
//! [`HttpMiddleware`] defines three lifecycle hooks that work identically across
//! HTTP/1.1, HTTP/2, HTTP/3, Cloudflare Workers, and browser WebAssembly:
//! - [`HttpMiddleware::on_request`] runs asynchronously before route dispatch.
//! - [`HttpMiddleware::on_response_head`] inspects or modifies response headers
//!   and can attach a streaming [`StreamingBodyEncoder`] without buffering the
//!   body.
//! - [`HttpMiddleware::on_response_complete`] observes final status, bytes
//!   written, and elapsed time from the injected clock.

use std::future::Future;
use std::io;
use std::pin::Pin;
#[cfg(not(target_family = "wasm"))]
use std::sync::Mutex;
use std::sync::Arc;

use foundation_netio::shared::http::{
    SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod, SimpleOutgoingResponse,
    Status,
};

use crate::shared::context::Ctx;

/// A boxed, sendable future used by async middleware hooks.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

// ---------------------------------------------------------------------------
// Legacy synchronous RequestMiddleware (kept backward-compatible via blanket impl)

/// Result of synchronous [`RequestMiddleware`] execution.
pub enum MiddlewareResult {
    /// Continue to the next middleware or handler.
    Continue,
    /// Short-circuit with a response and skip remaining middleware and handler.
    Response(SimpleOutgoingResponse),
    /// Render an interim response immediately and continue the chain.
    InterimResponse(SimpleOutgoingResponse),
}

/// Synchronous request middleware.
///
/// Any type implementing `RequestMiddleware` automatically implements
/// [`HttpMiddleware`] through the blanket implementation in this module.
pub trait RequestMiddleware: Send + Sync + 'static {
    /// Handle an incoming request.
    fn handle(&self, ctx: &Ctx, req: &mut SimpleIncomingRequest) -> MiddlewareResult;
}

// ---------------------------------------------------------------------------
// Protocol-safe async HttpMiddleware types

/// Outcome of [`HttpMiddleware::on_request`].
pub enum RequestAction {
    /// Continue to the next middleware or route handler.
    Continue,
    /// Short-circuit the chain and send the given response immediately.
    ShortCircuit(SimpleOutgoingResponse),
    /// Emit an interim response (such as `100 Continue`) and continue running.
    Interim(SimpleOutgoingResponse),
}

/// Streaming body encoder returned by [`HttpMiddleware::on_response_head`].
///
/// Implementations transform response chunks incrementally without buffering the
/// full response body in memory.
pub trait StreamingBodyEncoder: Send {
    /// Encode one uncompressed chunk and return any encoded bytes ready to send.
    ///
    /// # Errors
    /// Returns an I/O error if the underlying encoder fails.
    fn encode(&mut self, chunk: &[u8]) -> io::Result<Vec<u8>>;

    /// Finalize the stream and return any trailing bytes (for example, a gzip trailer).
    ///
    /// # Errors
    /// Returns an I/O error if finalizing the encoder fails.
    fn finish(self: Box<Self>) -> io::Result<Vec<u8>>;
}

/// Composes multiple [`StreamingBodyEncoder`] layers in pipeline order.
pub struct ChainedBodyEncoder {
    encoders: Vec<Box<dyn StreamingBodyEncoder + Send>>,
}

impl ChainedBodyEncoder {
    /// Create a chained encoder from one or more streaming encoders.
    #[must_use]
    pub fn new(encoders: Vec<Box<dyn StreamingBodyEncoder + Send>>) -> Self {
        Self { encoders }
    }
}

impl StreamingBodyEncoder for ChainedBodyEncoder {
    fn encode(&mut self, chunk: &[u8]) -> io::Result<Vec<u8>> {
        let mut data = chunk.to_vec();
        for encoder in &mut self.encoders {
            data = encoder.encode(&data)?;
        }
        Ok(data)
    }

    fn finish(self: Box<Self>) -> io::Result<Vec<u8>> {
        let mut data = Vec::new();
        for mut encoder in self.encoders {
            let mut stage_out = if data.is_empty() {
                Vec::new()
            } else {
                encoder.encode(&data)?
            };
            let tail = encoder.finish()?;
            stage_out.extend_from_slice(&tail);
            data = stage_out;
        }
        Ok(data)
    }
}

/// Body transformation requested by [`HttpMiddleware::on_response_head`].
pub enum BodyTransform {
    /// Leave the response body bytes unchanged.
    Passthrough,
    /// Wrap the response body stream with a [`StreamingBodyEncoder`].
    Wrap(Box<dyn StreamingBodyEncoder + Send>),
}

/// Mutable response head passed to [`HttpMiddleware::on_response_head`].
#[derive(Clone, Debug)]
pub struct ResponseHead {
    pub status: Status,
    pub headers: SimpleHeaders,
}

/// Immutable request metadata available to response-phase middleware hooks.
#[derive(Clone, Debug)]
pub struct RequestMeta {
    pub method: SimpleMethod,
    pub path: String,
    pub accept_encoding: Option<String>,
    pub origin: Option<String>,
}

impl RequestMeta {
    /// Extract [`RequestMeta`] from an incoming HTTP request.
    #[must_use]
    pub fn from_request(req: &SimpleIncomingRequest) -> Self {
        let accept_encoding = find_header_value(&req.headers, "accept-encoding");
        let origin = find_header_value(&req.headers, "origin");
        let path = req
            .request_url
            .url
            .split('?')
            .next()
            .unwrap_or(&req.request_url.url)
            .to_string();
        Self {
            method: req.method.clone(),
            path,
            accept_encoding,
            origin,
        }
    }

    /// Extract [`RequestMeta`] from method, path, and header map.
    #[must_use]
    pub fn from_parts(method: SimpleMethod, path: &str, headers: &SimpleHeaders) -> Self {
        let clean_path = path.split('?').next().unwrap_or(path).to_string();
        Self {
            method,
            path: clean_path,
            accept_encoding: find_header_value(headers, "accept-encoding"),
            origin: find_header_value(headers, "origin"),
        }
    }
}

/// Summary passed to [`HttpMiddleware::on_response_complete`] after response finish.
#[derive(Clone, Debug)]
pub struct ResponseSummary {
    pub status: Status,
    pub bytes_written: u64,
    pub elapsed_ms: u64,
    pub error: Option<String>,
}

/// Protocol-safe asynchronous HTTP middleware trait.
///
/// Works uniformly across HTTP/1.1, HTTP/2, HTTP/3, Cloudflare Workers, and
/// browser WebAssembly without buffering response bodies or breaking protocol
/// upgrades (`101 Switching Protocols`).
pub trait HttpMiddleware: Send + Sync + 'static {
    /// Inspect or mutate a request before route dispatch, or short-circuit.
    fn on_request<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        let _ = (ctx, req);
        Box::pin(std::future::ready(RequestAction::Continue))
    }

    /// Inspect or modify the response status and headers before writing the body.
    ///
    /// Return [`BodyTransform::Wrap`] to stream-encode the response body.
    fn on_response_head(
        &self,
        ctx: &Ctx,
        req: &RequestMeta,
        head: &mut ResponseHead,
    ) -> BodyTransform {
        let _ = (ctx, req, head);
        BodyTransform::Passthrough
    }

    /// Observe the final response status, written byte count, and elapsed time.
    fn on_response_complete(&self, ctx: &Ctx, summary: &ResponseSummary) {
        let _ = (ctx, summary);
    }
}

impl<T: RequestMiddleware> HttpMiddleware for T {
    fn on_request<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        let action = match self.handle(ctx, req) {
            MiddlewareResult::Continue => RequestAction::Continue,
            MiddlewareResult::Response(resp) => RequestAction::ShortCircuit(resp),
            MiddlewareResult::InterimResponse(resp) => RequestAction::Interim(resp),
        };
        Box::pin(std::future::ready(action))
    }
}

// ---------------------------------------------------------------------------
// Internal helpers shared by protocol dispatchers (H1, H2, H3, CF, Web, Writer)

/// Find the first header value matching `name` case-insensitively.
#[must_use]
pub(crate) fn find_header_value(headers: &SimpleHeaders, name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(k, _)| format!("{k}").eq_ignore_ascii_case(name))
        .and_then(|(_, vals)| vals.first().cloned())
}

/// Remove every header entry matching `name` case-insensitively.
pub(crate) fn remove_header_ci(headers: &mut SimpleHeaders, name: &str) {
    let keys: Vec<SimpleHeader> = headers
        .keys()
        .filter(|k| format!("{k}").eq_ignore_ascii_case(name))
        .cloned()
        .collect();
    for key in keys {
        headers.remove(&key);
    }
}

/// Set a header value, replacing any existing case-insensitive match.
pub(crate) fn set_header_ci(headers: &mut SimpleHeaders, name: &str, value: String) {
    remove_header_ci(headers, name);
    headers.insert(SimpleHeader::custom(name), vec![value]);
}

/// Append a token to a comma-separated header (such as `Vary`) without duplicates.
pub(crate) fn append_vary_token(headers: &mut SimpleHeaders, token: &str) {
    if let Some((_, vals)) = headers
        .iter_mut()
        .find(|(k, _)| format!("{k}").eq_ignore_ascii_case("vary"))
    {
        let already_present = vals.iter().any(|v| {
            v.split(',')
                .any(|part| part.trim().eq_ignore_ascii_case(token))
        });
        if !already_present {
            if let Some(first) = vals.first_mut() {
                if first.is_empty() {
                    first.push_str(token);
                } else {
                    first.push_str(", ");
                    first.push_str(token);
                }
            } else {
                vals.push(token.to_string());
            }
        }
    } else {
        headers.insert(SimpleHeader::custom("Vary"), vec![token.to_string()]);
    }
}

/// Run [`HttpMiddleware::on_response_head`] across a middleware chain in reverse
/// registration order and return an optional combined streaming encoder.
pub(crate) fn apply_response_head_hooks(
    chain: &[Arc<dyn HttpMiddleware>],
    ctx: &Ctx,
    req_meta: &RequestMeta,
    head: &mut ResponseHead,
) -> Option<Box<dyn StreamingBodyEncoder + Send>> {
    let mut encoders: Vec<Box<dyn StreamingBodyEncoder + Send>> = Vec::new();
    for mw in chain.iter().rev() {
        if let BodyTransform::Wrap(encoder) = mw.on_response_head(ctx, req_meta, head) {
            encoders.push(encoder);
        }
    }
    match encoders.len() {
        0 => None,
        1 => encoders.pop(),
        _ => Some(Box::new(ChainedBodyEncoder::new(encoders))),
    }
}

/// Encode a complete in-memory response body through an optional streaming encoder.
///
/// # Errors
/// Returns an I/O error if encoding or finalizing fails.
pub(crate) fn encode_in_memory_body(
    encoder: Option<Box<dyn StreamingBodyEncoder + Send>>,
    body: Vec<u8>,
) -> io::Result<Vec<u8>> {
    let Some(mut enc) = encoder else {
        return Ok(body);
    };
    let mut encoded = if body.is_empty() {
        Vec::new()
    } else {
        enc.encode(&body)?
    };
    let tail = enc.finish()?;
    encoded.extend_from_slice(&tail);
    Ok(encoded)
}

/// Notify every middleware in `chain` that a response has completed.
pub(crate) fn notify_response_complete(
    chain: &[Arc<dyn HttpMiddleware>],
    ctx: &Ctx,
    summary: &ResponseSummary,
) {
    for mw in chain.iter().rev() {
        mw.on_response_complete(ctx, summary);
    }
}

/// Per-request response hook state carried inside [`Ctx`] for native HTTP/1.1
/// handlers writing through `ResponseWriter`.
#[cfg(not(target_family = "wasm"))]
#[derive(Clone)]
pub(crate) struct ResponseMiddlewareHook {
    pub chain: Arc<[Arc<dyn HttpMiddleware>]>,
    pub req_meta: RequestMeta,
    pub state: Arc<Mutex<ResponseHookState>>,
}

/// Mutable completion tracker shared between `ResponseWriter` and `ConnectionHandler`.
#[cfg(not(target_family = "wasm"))]
#[derive(Default)]
pub(crate) struct ResponseHookState {
    pub status: Option<Status>,
    pub bytes_written: u64,
    pub error: Option<String>,
    pub completed: bool,
}

#[cfg(not(target_family = "wasm"))]
impl ResponseMiddlewareHook {
    /// Create a new per-request hook for the given middleware slice and metadata.
    #[must_use]
    pub(crate) fn new(chain: &[Arc<dyn HttpMiddleware>], req_meta: RequestMeta) -> Self {
        Self {
            chain: Arc::from(chain),
            req_meta,
            state: Arc::new(Mutex::new(ResponseHookState::default())),
        }
    }

    /// Record the observed status and add to the written byte counter.
    pub(crate) fn record_progress(&self, status: Option<Status>, bytes: u64) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(st) = status {
            guard.status = Some(st);
        }
        guard.bytes_written = guard.bytes_written.saturating_add(bytes);
    }

    /// Record an error string if the response failed.
    pub(crate) fn record_error(&self, err: String) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.error = Some(err);
    }

    /// Fire `on_response_complete` exactly once with the elapsed milliseconds.
    pub(crate) fn complete_once(&self, ctx: &Ctx, elapsed_ms: u64, fallback_status: Status) {
        let summary = {
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if guard.completed {
                return;
            }
            guard.completed = true;
            ResponseSummary {
                status: guard.status.clone().unwrap_or(fallback_status),
                bytes_written: guard.bytes_written,
                elapsed_ms,
                error: guard.error.clone(),
            }
        };
        notify_response_complete(&self.chain, ctx, &summary);
    }
}

// Built-in middleware modules
mod auth;
mod body_limit;
mod compression;
mod cors;
mod csrf;
mod logger;

// Re-export middleware types
pub use auth::{AuthConfig, AuthMiddleware, AuthResult};
pub use body_limit::BodyLimitMiddleware;
pub use compression::{
    CompressionAlgorithm, CompressionConfig, CompressionMiddleware, DeflateStreamingEncoder,
    GzipStreamingEncoder,
};
#[cfg(feature = "brotli")]
pub use compression::BrotliStreamingEncoder;
pub use cors::{CorsConfig, CorsMiddleware};
pub use csrf::{CsrfConfig, CsrfMiddleware};
pub use logger::{LogLevel, LoggerConfig, LoggerMiddleware};
