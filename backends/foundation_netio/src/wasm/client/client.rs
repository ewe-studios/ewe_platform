//! Fetch-based HTTP client for wasm32 (browser + CF Workers).
//!
//! WHY: AI providers and other HTTP consumers need to work on wasm32.
//! The native `NativeHttpClient` uses TCP sockets — unavailable in
//! browsers and CF Workers. The `fetch()` Web API is the standard
//! HTTP primitive on these platforms.
//!
//! WHAT: `FetchHttpClient` implements the `HttpClient` trait using
//! the JS `fetch()` API. One implementation covers both browser
//! (`window.fetch`) and CF Workers (`global.fetch`) via runtime
//! detection of `ServiceWorkerGlobalScope`.
//!
//! HOW: Converts `PreparedRequest` → `web_sys::Request`, calls
//! `fetch()`, converts the `Response` back to `SimpleResponse`.
//! SSE responses use `WasmSseIterator` from the `stream` module.
//! Streaming request bodies are bridged to JS `ReadableStream` via
//! valtron's `iterator_to_readable_stream`.
//! Async methods are canonical. The sync `send_sse` returns a lazy stream that
//! starts and polls the fetch on demand; its promise waker reaches the valtron
//! consumer that parks on it. The sync `send` is unsupported (it would block the
//! isolate) and returns an error pointing at `send_async`.

use core::task::Poll;
use std::sync::Arc;

use foundation_compact::SendWrapper;
use foundation_core::io::readers::Data;
use foundation_core::valtron::js_stream;
use foundation_core::valtron::{
    Stream, StreamIteratorExt, WakeCallback, WakeResult, WakeableStream,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, Response};

use crate::event_source::ParseResult;
use crate::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient, SseProgress,
};
use crate::shared::client::request::PreparedRequest;
use crate::shared::client::request_task::HttpExchangeClientTask;
use crate::shared::client::ClientConfig;
use crate::shared::http::{
    HttpClientError, LineFeed, SendSafeBody, SimpleHeader, SimpleMethod, SimpleResponse, Status,
};

use super::headers::{simple_headers_to_web_sys, web_sys_headers_to_simple};
use super::host_future::InlineHostFuture;
use super::stream::{WasmByteStream, WasmSseIterator};
use super::tasks::WasmHttpExchangeTask;

/// Fetch-based HTTP client for wasm32 (browser + Cloudflare Workers).
///
/// F51 Stage 2: carries a [`ClientConfig`] so the same `HttpClientBuilder`
/// surface works on both native and wasm. Fields the browser owns (pool, TLS,
/// DNS) are documented no-ops; the client honours timeouts, redirect policy,
/// default headers, and max body size where the platform allows.
pub struct FetchHttpClient {
    config: ClientConfig,
}

impl FetchHttpClient {
    /// Create a fetch client with default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: ClientConfig::default(),
        }
    }

    /// Create a fetch client with a specific configuration.
    #[must_use]
    pub fn with_config(config: ClientConfig) -> Self {
        Self { config }
    }

    /// Return a reference to the current configuration.
    #[must_use]
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }
}

impl Default for FetchHttpClient {
    fn default() -> Self {
        Self::new()
    }
}

// -- private helpers --------------------------------------------------

impl FetchHttpClient {
    /// Merge client-level default headers into a request.
    ///
    /// Request headers take precedence over client defaults — if the request
    /// already sets a header key present in the client config, the request's
    /// value is kept.
    fn merge_default_headers(&self, mut req: PreparedRequest) -> PreparedRequest {
        if let Some(ref defaults) = self.config.headers_to_add {
            for (key, values) in defaults {
                req.headers
                    .entry(key.clone())
                    .or_insert_with(|| values.clone());
            }
        }
        req
    }
}

// SAFETY: wasm32 is single-threaded.
unsafe impl Send for FetchHttpClient {}
unsafe impl Sync for FetchHttpClient {}

#[async_trait::async_trait]
impl HttpClient for FetchHttpClient {
    async fn send_async(
        &self,
        req: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        // Merge client-level default headers into the request (request headers
        // take precedence over client defaults).
        let req = self.merge_default_headers(req);
        let max_redirects = self.config.max_redirects;
        let body_queue_chunks = self.config.body_queue_chunks;
        let max_body_size = super::stream::usize_limit(self.config.max_body_size);
        SendWrapper::new(fetch_and_read(
            req,
            max_redirects,
            body_queue_chunks,
            max_body_size,
        ))
        .await
    }

    async fn send_sse_async(
        &self,
        req: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        let max_redirects = self.config.max_redirects;
        let body_queue_chunks = self.config.body_queue_chunks;
        let max_body_size = self.config.max_body_size;
        SendWrapper::new(async move {
            let iter = fetch_sse(req, max_redirects, body_queue_chunks, max_body_size).await?;
            // `into_future_stream` (not the raw `into_pure_future_stream`) parks on
            // the in-band `Wait`/`Pending` states via `WasmSseIterator`'s
            // `WakeableStream` impl, so an `.await` consumer yields to the JS event
            // loop instead of busy-polling.
            let future_stream = iter.into_future_stream();
            Ok(Box::pin(future_stream) as BoxedSseFutureStream)
        })
        .await
    }

    /// Synchronous one-shot requests are not supported on wasm.
    ///
    /// WHY: a sync `send` has to wait for the `fetch` promise before returning,
    /// and the single-threaded wasm isolate cannot wait: the only way to "block"
    /// is to spin the valtron executor inline (the old `block_on_collect` call),
    /// which never yields to the JS event loop, so the promise never resolves and
    /// the whole isolate freezes. Failing fast keeps the isolate alive and tells
    /// the caller to use [`HttpClient::send_async`] (or the lazy `send_sse`).
    fn send(&self, req: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Err(HttpClientError::Reason(format!(
            "synchronous HttpClient::send is unsupported on wasm (it would block the JS event \
             loop); use send_async or send_sse instead (request: {} {})",
            method_str(&req.method),
            req.url
        )))
    }

    fn send_sse(&self, req: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        let max_redirects = self.config.max_redirects;
        let body_queue_chunks = self.config.body_queue_chunks;
        let max_body_size = self.config.max_body_size;
        // Lazy: the fetch starts on the first poll and is polled inline with a
        // registry-backed waker, so the single-threaded wasm isolate is never
        // blocked waiting on the fetch and the promise wake reaches the caller.
        Ok(Box::new(LazySseIterator::new(
            req,
            max_redirects,
            body_queue_chunks,
            max_body_size,
        )) as BoxedSseIterator)
    }

    fn open_exchange(&self, req: PreparedRequest) -> HttpExchangeClientTask {
        // The exchange task calls `send_async` on this client, not on a fresh
        // default client. A clone shares the caller's configuration, and a
        // custom `NetClient` supplies its own `open_exchange`.
        let client: Arc<dyn HttpClient> =
            Arc::new(FetchHttpClient::with_config(self.config.clone()));
        let task = WasmHttpExchangeTask::new(client, req);
        Box::new(task)
    }
}

/// Fetch an SSE stream and return the body iterator, without blocking.
///
/// Builds the web request, performs the `fetch`, checks the status, and wraps the
/// response body in a [`WasmSseIterator`]. Extracted as a free async fn so the async
/// `send_sse_async` seam and the lazy `send_sse` (`LazySseIterator` polls it
/// inline) drive the identical path. It holds `web_sys` types across `.await`s,
/// so the future is `!Send` — `send_sse_async` wraps it in `SendWrapper`, while
/// the inline poll keeps it on the one wasm thread.
async fn fetch_sse(
    req: PreparedRequest,
    max_redirects: u8,
    body_queue_chunks: usize,
    max_body_size: Option<u64>,
) -> Result<WasmSseIterator, HttpClientError> {
    let ws_req = build_web_request(req, max_redirects)?;
    let resp = do_fetch(&ws_req).await?;

    let status_code = resp.status();
    if !(200..=299).contains(&status_code) {
        return Err(HttpClientError::Reason(format!(
            "SSE request failed with status {status_code}"
        )));
    }

    let body = resp
        .body()
        .ok_or_else(|| HttpClientError::Reason("SSE response has no body".into()))?;

    Ok(WasmSseIterator::new_with_limits(
        body,
        body_queue_chunks,
        max_body_size,
    ))
}

/// Lazy SSE iterator for the wasm sync `send_sse` path.
///
/// WHY: `send_sse` must not block the single-threaded wasm isolate. It returns
/// this iterator immediately and starts the fetch on the first poll, so the JS
/// event loop keeps turning while the fetch is in flight.
///
/// WHAT: On first `next()` it starts the fetch and yields
/// `Pending(Connecting)`; then `Wait` until the fetch resolves, then flattens the
/// body [`WasmSseIterator`]. A fetch failure surfaces as `Pending(Failed(msg))`
/// then `None`.
///
/// HOW: The fetch future is polled inline by [`InlineHostFuture`], whose waker
/// fires a `WakeRegistry`. `wake` registers on that registry before the body
/// exists, and delegates to the body iterator's registry after. The promise wake
/// therefore reaches the valtron task that parked on this iterator.
struct LazySseIterator {
    req: Option<PreparedRequest>,
    max_redirects: u8,
    body_queue_chunks: usize,
    max_body_size: Option<u64>,
    fetch: Option<InlineHostFuture<Result<WasmSseIterator, HttpClientError>>>,
    inner: Option<WasmSseIterator>,
    started: bool,
    failed: Option<String>,
}

impl LazySseIterator {
    fn new(
        req: PreparedRequest,
        max_redirects: u8,
        body_queue_chunks: usize,
        max_body_size: Option<u64>,
    ) -> Self {
        Self {
            req: Some(req),
            max_redirects,
            body_queue_chunks,
            max_body_size,
            fetch: None,
            inner: None,
            started: false,
            failed: None,
        }
    }

    fn start_fetch(&mut self) {
        let req = self
            .req
            .take()
            .expect("LazySseIterator fetch started twice");
        self.fetch = Some(InlineHostFuture::new(fetch_sse(
            req,
            self.max_redirects,
            self.body_queue_chunks,
            self.max_body_size,
        )));
    }

    /// Poll the fetch. Returns the stream item when it produced one, or `None`
    /// while the fetch is still in flight.
    fn poll_fetch(&mut self) -> Option<Stream<ParseResult, SseProgress>> {
        let polled = self.fetch.as_mut()?.poll();
        match polled {
            Poll::Ready(Ok(iter)) => {
                self.fetch = None;
                self.inner = Some(iter);
                self.inner.as_mut().and_then(|inner| inner.next())
            }
            Poll::Ready(Err(error)) => {
                self.fetch = None;
                let msg = error.to_string();
                self.failed = Some(msg.clone());
                Some(Stream::Pending(SseProgress::Failed(msg)))
            }
            Poll::Pending => None,
        }
    }
}

// SAFETY: wasm32 is single-threaded; the `!Send` fetch future and the
// `WakeRegistry` callbacks are only ever touched from that one thread.
unsafe impl Send for LazySseIterator {}

impl Iterator for LazySseIterator {
    type Item = Stream<ParseResult, SseProgress>;

    fn next(&mut self) -> Option<Self::Item> {
        // Terminal: a fetch failure has already been surfaced as `Failed`.
        if self.failed.is_some() {
            return None;
        }

        // Fetch resolved successfully: flatten the body iterator.
        if let Some(inner) = &mut self.inner {
            return inner.next();
        }

        // First poll: start the fetch and report "connecting". The poll below
        // primes the request and registers the promise waker.
        if !self.started {
            self.started = true;
            self.start_fetch();
            return self
                .poll_fetch()
                .or(Some(Stream::Pending(SseProgress::Connecting)));
        }

        // Later polls: a resolved fetch yields its first body item; otherwise
        // the iterator parks on the fetch's wake registry.
        self.poll_fetch().or(Some(Stream::Wait))
    }
}

impl WakeableStream for LazySseIterator {
    /// `next()` polls the fetch future, so a `Wait` means the host promise is
    /// still in flight and the async consumer must re-drive within its budget
    /// before it parks on the wake.
    fn drives_its_producer(&self) -> bool {
        true
    }

    /// A re-poll advances the fetch only when its promise settled; the budget in
    /// the parking adapter bounds the re-polls.
    fn can_make_progress(&self) -> bool {
        true
    }

    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        if let Some(inner) = &mut self.inner {
            inner.wake(cb)
        } else if let Some(fetch) = &self.fetch {
            fetch.register(cb);
            WakeResult::Successful
        } else {
            // No fetch is in flight and the stream has not failed. A wake cannot
            // be delivered, so the caller must re-poll instead of parking.
            let _ = cb;
            WakeResult::NotSupported
        }
    }
}

/// Convert a `PreparedRequest` into a `web_sys::Request` for `fetch()`.
///
/// Handles all `SendSafeBody` variants:
/// - `None` → no body
/// - `Text` → JS string
/// - `Bytes` → `Uint8Array`
/// - `Stream` / `ChunkedStream` / `LineFeedStream` / `SseStream` →
///   JS `ReadableStream` via valtron's `iterator_to_readable_stream`
/// Perform one fetch and return the response head with a streaming body.
///
/// WHY: Extracted as a free async fn over owned data so the `send_async` future
/// does not borrow `&FetchHttpClient`. The body is not read here (root rule 4):
/// the caller reads [`WasmByteStream`] chunk by chunk.
async fn fetch_and_read(
    req: PreparedRequest,
    max_redirects: u8,
    body_queue_chunks: usize,
    max_body_size: Option<usize>,
) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
    let ws_req = build_web_request(req, max_redirects)?;
    let resp = do_fetch(&ws_req).await?;
    response_from_web(&resp, body_queue_chunks, max_body_size)
}

/// Build a `SimpleResponse` from a JS `Response` without reading its body.
///
/// The status and headers come first (rule 2). `Response::body()` is `None` for
/// a 204, a 304 and a `HEAD` answer; that is not an error and stays
/// [`SendSafeBody::None`]. Any other body becomes a [`WasmByteStream`], bounded
/// by `body_queue_chunks` and `max_body_size`.
pub(crate) fn response_from_web(
    resp: &Response,
    body_queue_chunks: usize,
    max_body_size: Option<usize>,
) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
    let status = Status::from(resp.status().to_string());
    let mut headers = web_sys_headers_to_simple(&resp.headers());
    // A fetch response body is already decoded: the host applies
    // `Content-Encoding` and hands the caller plain bytes. Drop the stale header
    // so a typed caller does not decompress the body a second time (measured on
    // Chromium against the testbed's gzip response, spec 88 feature 03 case 14).
    headers.remove(&SimpleHeader::from("content-encoding".to_string()));

    // Attach the read loop's wake registry, so an async collector parks on the
    // host promise instead of self-waking (issue #1357).
    let (body, read_wake) = match resp.body() {
        Some(stream) => {
            let bytes = WasmByteStream::new(stream, body_queue_chunks, max_body_size);
            let source = bytes.read_wake_source();
            (SendSafeBody::Stream(Some(Box::new(bytes))), Some(source))
        }
        None => (SendSafeBody::None, None),
    };

    Ok(SimpleResponse::with_read_wake(
        status, headers, body, read_wake,
    ))
}

pub(crate) fn build_web_request(
    req: PreparedRequest,
    max_redirects: u8,
) -> Result<Request, HttpClientError> {
    let init = RequestInit::new();
    init.set_method(method_str(&req.method));

    // Map max_redirects → fetch redirect mode.
    // 0 = manual (no redirects); >0 = follow (browser handles redirects).
    // Set via `Reflect` (the `RequestInit.redirect` field) rather than a typed
    // web-sys setter — the setter's name/signature drifts across web-sys patch
    // releases, and the string form is what the fetch API consumes regardless.
    let redirect_mode = if max_redirects == 0 {
        "manual"
    } else {
        "follow"
    };
    let _ = js_sys::Reflect::set(
        init.as_ref(),
        &JsValue::from_str("redirect"),
        &JsValue::from_str(redirect_mode),
    );

    let body_js = send_safe_body_to_js(req.body, req.body_readiness)?;
    if !body_js.is_undefined() {
        // A browser requires `duplex: "half"` for a streaming request body.
        // Without it, `new Request(...)` throws a `TypeError` (measured on
        // Chromium 157, spec 88 feature 03). Set it through `Reflect`, because
        // the `RequestInit.duplex` setter is still experimental in web-sys.
        if body_js.dyn_ref::<web_sys::ReadableStream>().is_some() {
            let _ = js_sys::Reflect::set(
                init.as_ref(),
                &JsValue::from_str("duplex"),
                &JsValue::from_str("half"),
            );
        }
        init.set_body(&body_js);
    }

    let ws_headers = simple_headers_to_web_sys(&req.headers)
        .map_err(|e| HttpClientError::Reason(format!("headers conversion failed: {e:?}")))?;
    init.set_headers(&ws_headers.into());

    let url_str = req.url.to_string();
    Request::new_with_str_and_init(&url_str, &init)
        .map_err(|e| HttpClientError::Reason(format!("request creation failed: {e:?}")))
}

/// Convert a `SendSafeBody` into a `JsValue` suitable for `RequestInit.body`.
///
/// Returns `JsValue::UNDEFINED` for `None` (no body set on the request).
fn send_safe_body_to_js(
    body: SendSafeBody,
    readiness: Option<crate::shared::http::BodyReadiness>,
) -> Result<JsValue, HttpClientError> {
    use js_stream::JsStreamItem;
    match body {
        SendSafeBody::None => Ok(JsValue::UNDEFINED),
        SendSafeBody::Text(text) => Ok(JsValue::from_str(&text)),
        SendSafeBody::Bytes(bytes) => {
            let array = js_sys::Uint8Array::from(bytes.as_slice());
            Ok(array.into())
        }
        SendSafeBody::Stream(opt_iter) => {
            let iter = opt_iter
                .ok_or_else(|| HttpClientError::Reason("stream body already consumed".into()))?;
            // A `Retry` item becomes `Pending`, so the pull parks. It must not
            // call `next()` again in the same pull: on one wasm thread that
            // spins forever and the producer never runs.
            let items = Box::new(iter.map(|result| match result {
                Ok(Data::Bytes(bytes)) => JsStreamItem::Chunk(bytes),
                Ok(Data::Retry) => JsStreamItem::Pending,
                Err(error) => JsStreamItem::Error(error.to_string()),
            }));
            let stream = js_stream::iterator_to_readable_stream(items, readiness).map_err(|e| {
                HttpClientError::Reason(format!("ReadableStream creation failed: {e:?}"))
            })?;
            Ok(stream.into())
        }
        SendSafeBody::ChunkedStream(opt_iter) => {
            let iter = opt_iter.ok_or_else(|| {
                HttpClientError::Reason("chunked stream body already consumed".into())
            })?;
            let items = Box::new(iter.filter_map(|result| match result {
                Ok(mut chunk) => {
                    let bytes = chunk.into_bytes();
                    (!bytes.is_empty()).then_some(JsStreamItem::Chunk(bytes))
                }
                Err(error) => Some(JsStreamItem::Error(error.to_string())),
            }));
            let stream = js_stream::iterator_to_readable_stream(items, readiness).map_err(|e| {
                HttpClientError::Reason(format!("ReadableStream creation failed: {e:?}"))
            })?;
            Ok(stream.into())
        }
        SendSafeBody::LineFeedStream(opt_iter) => {
            let iter = opt_iter.ok_or_else(|| {
                HttpClientError::Reason("line feed stream body already consumed".into())
            })?;
            let items = Box::new(iter.filter_map(|result| match result {
                Ok(LineFeed::Line(line)) => {
                    Some(JsStreamItem::Chunk(format!("{line}\n").into_bytes()))
                }
                Ok(LineFeed::END) | Ok(LineFeed::SKIP) => None,
                Err(error) => Some(JsStreamItem::Error(error.to_string())),
            }));
            let stream = js_stream::iterator_to_readable_stream(items, readiness).map_err(|e| {
                HttpClientError::Reason(format!("ReadableStream creation failed: {e:?}"))
            })?;
            Ok(stream.into())
        }
        SendSafeBody::SseStream(opt_iter) => {
            let iter = opt_iter.ok_or_else(|| {
                HttpClientError::Reason("SSE stream body already consumed".into())
            })?;
            let items = Box::new(iter.filter_map(|result| match result {
                Ok(parse_result) => {
                    use crate::event_source::Event;
                    let mut buf = String::new();
                    match &parse_result.event {
                        Event::Message {
                            id,
                            event_type,
                            data,
                            retry,
                        } => {
                            if let Some(id) = id {
                                buf.push_str(&format!("id: {id}\n"));
                            }
                            if let Some(et) = event_type {
                                buf.push_str(&format!("event: {et}\n"));
                            }
                            for line in data.lines() {
                                buf.push_str(&format!("data: {line}\n"));
                            }
                            if let Some(r) = retry {
                                buf.push_str(&format!("retry: {r}\n"));
                            }
                            buf.push('\n');
                        }
                        Event::Comment(text) => {
                            buf.push_str(&format!(": {text}\n\n"));
                        }
                        Event::Reconnect => {}
                    }
                    if buf.is_empty() {
                        None
                    } else {
                        Some(JsStreamItem::Chunk(buf.into_bytes()))
                    }
                }
                Err(error) => Some(JsStreamItem::Error(error.to_string())),
            }));
            let stream = js_stream::iterator_to_readable_stream(items, readiness).map_err(|e| {
                HttpClientError::Reason(format!("ReadableStream creation failed: {e:?}"))
            })?;
            Ok(stream.into())
        }
    }
}

/// Call `fetch()`, detecting service worker (CF Workers) vs browser context.
async fn do_fetch(req: &Request) -> Result<Response, HttpClientError> {
    let promise = js_fetch(req);
    let js_value = JsFuture::from(promise)
        .await
        .map_err(|e| HttpClientError::Reason(format!("fetch failed: {e:?}")))?;
    js_value
        .dyn_into::<Response>()
        .map_err(|_| HttpClientError::Reason("fetch returned non-Response".into()))
}

/// Runtime detection: CF Workers have `ServiceWorkerGlobalScope`, a browser has
/// `window`, and a test runtime such as Deno has only the global object with a
/// `fetch` function. Call `fetch` on whichever is available.
fn js_fetch(req: &Request) -> js_sys::Promise {
    let global = js_sys::global();

    if let Ok(true) = js_sys::Reflect::has(&global, &JsValue::from_str("ServiceWorkerGlobalScope"))
    {
        return global
            .unchecked_into::<web_sys::ServiceWorkerGlobalScope>()
            .fetch_with_request(req);
    }

    if let Some(window) = web_sys::window() {
        return window.fetch_with_request(req);
    }

    // Deno and other hosts expose `fetch` on the global object but no
    // `window`. `web_sys::Window` is a thin wrapper over that object, so its
    // `fetch_with_request` reads `globalThis.fetch`.
    global
        .unchecked_into::<web_sys::Window>()
        .fetch_with_request(req)
}

fn method_str(method: &SimpleMethod) -> &'static str {
    match method {
        SimpleMethod::GET => "GET",
        SimpleMethod::POST => "POST",
        SimpleMethod::PUT => "PUT",
        SimpleMethod::DELETE => "DELETE",
        SimpleMethod::PATCH => "PATCH",
        SimpleMethod::HEAD => "HEAD",
        SimpleMethod::OPTIONS => "OPTIONS",
        _ => "GET",
    }
}

/// Create a wasm `HttpClient` with default settings.
#[must_use]
pub fn default_http_client() -> Arc<dyn HttpClient> {
    Arc::new(FetchHttpClient::new())
}
