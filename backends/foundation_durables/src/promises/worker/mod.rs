//! Cloudflare Workers and Durable Objects host (`wasm32` only).
//!
//! This module provides five reusable building blocks:
//! - [`StubTransport`]: a [`foundation_connectrpc::Transport`] adapter over `worker::Stub`.
//! - [`PromiseWorkerHost`]: a [`CfServe`] adapter on [`CfHttpApp`] serving both `ConnectRPC` and
//!   plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes.
//! - [`PromiseServerDo`]: a reusable authoritative promise server Durable Object (DO) backed by
//!   [`CfDoPromiseStore`].
//! - [`PromiseWorkerDo`]: a reusable worker pool DO using [`DurableWorker`] and
//!   [`RemotePromiseTransport`] over [`StubTransport`].
//! - [`PromiseEdgeRouter`]: a generic edge Worker router forwarding traffic to [`PromiseServerDo`]
//!   and [`PromiseWorkerDo`] bindings.

use crate::promises::client::{RemotePromiseTransport, RemotePromiseTransportConfig};
use crate::promises::core::config::{
    PromiseServerConfig, PromiseServerError, RegisterWorkerPayload, WorkerRegistration,
};
use crate::promises::core::rpc::promise_router;
use crate::promises::core::server::{PromiseServer, WorkerNotifier};
use crate::promises::http::{HttpJsonResponse, PromiseJsonRouter, HTTP_JSON_ROUTES};
use crate::promises::proto::v1::promise_service::procedure;
use async_trait::async_trait;
use buffa::bytes::Bytes;
use foundation_compact::crypto::{ActorSigner, SignatureVerifier};
use foundation_compact::SendWrapper;
use foundation_connectrpc::shared::transport::{
    BodyStream, HeadStream, SendBody, SendBodyFuture, TransportCapabilities, TransportError,
    TransportStream,
};
use foundation_connectrpc::{
    request_body_from_stream, CallHooks, ConnectRpcHandler, ConnectSink, RequestBody, Transport,
};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    ActionRegistry, DurableWorker, Promise, PromiseConfig, PromiseId, PromiseStore,
    PromiseStoreError, PromiseTransport, SignedRequest, WorkerConfig,
};
use foundation_core::valtron::Pipe;
use foundation_db::stores::durable_promises::{new_cf_do_promise_store, CfDoPromiseStore};
use foundation_db::{DoSqlStore, WorkerDoSql};
use foundation_errstacks::ErrorTrace;
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::serve::ServeError;
use foundation_http::wasm::bridge::cf::CfHttpApp;
use foundation_http::wasm::cf_conn::{CfConn, CfConnectionResult};
use foundation_http::wasm::serve_cf::{CfServe, CfServeFactory};
use foundation_netio::shared::http::{
    Extensions, Proto, RequestDescriptor, SimpleHeader, SimpleHeaders, SimpleIncomingRequest,
    SimpleMethod, Status,
};
use futures::channel::oneshot;
use futures::future::BoxFuture;
use futures::{stream, StreamExt};
use js_sys::Uint8Array;
use serde_json::json;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use wasm_bindgen::{JsCast, JsError, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};

/// Default base Uniform Resource Locator (URL) for internal Durable Object stub requests.
pub const DEFAULT_STUB_BASE_URL: &str = "https://promise-coordinator.internal";

/// Default Cloudflare binding name for the authoritative promise server Durable Object namespace.
pub const DEFAULT_SERVER_BINDING: &str = "PROMISE_SERVER";

/// Default logical object name for the singleton authoritative promise server Durable Object.
pub const DEFAULT_SERVER_NAME: &str = "server";

/// Default Cloudflare binding name for the worker pool Durable Object namespace.
pub const DEFAULT_WORKER_BINDING: &str = "PROMISE_WORKERS";

const PROMISE_PROCEDURES: &[&str] = &[
    procedure::CREATE_PROMISE,
    procedure::CREATE_TASK,
    procedure::GET_BY_ID,
    procedure::GET_BY_NAME,
    procedure::LOCK_TASK,
    procedure::HEARTBEAT_TASK,
    procedure::UNLOCK_TASK,
    procedure::EXPIRE_LEASE,
    procedure::SETTLE_PROMISE,
    procedure::SETTLE_TASK,
    procedure::CANCEL_PROMISE,
    procedure::EXPIRE_DEADLINE,
    procedure::UPDATE_DOCUMENT,
    procedure::LIST_AUDIT_EVENTS,
    procedure::REGISTER_WORKER,
    procedure::LIST_WORKER_CAPABILITIES,
    procedure::POLL_PENDING_TASK,
    procedure::WATCH_PROMISE,
    procedure::CREATE_SCHEDULE,
    procedure::GET_SCHEDULE_BY_ID,
    procedure::GET_SCHEDULE_BY_NAME,
    procedure::PAUSE_SCHEDULE,
    procedure::RESUME_SCHEDULE,
    procedure::DELETE_SCHEDULE,
    procedure::LIST_SCHEDULES,
    procedure::TICK_SCHEDULES,
    procedure::GET_QUARANTINE,
    procedure::LIST_QUARANTINES,
    procedure::CLEAR_QUARANTINE,
    procedure::GET_ANCESTRY_LATEST,
    procedure::TRIGGER_PROMISE,
    procedure::GET_OPERATIONAL_METRICS,
    procedure::LIST_DEAD_LETTERS,
    procedure::GET_APPROVAL_REQUEST,
    procedure::DECIDE_APPROVAL,
];

/// Configurable request and response limits for [`PromiseWorkerHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerServeLimits {
    /// Maximum incoming `ConnectRPC` request body size in bytes.
    ///
    /// Defaults to `4_194_304` bytes (4 MiB), matching the standard gRPC message receive limit.
    pub max_request_bytes: usize,
    /// Bounded queue depth for streaming response chunks.
    ///
    /// Defaults to `32`.
    pub response_queue: usize,
    /// Maximum incoming plain HTTP/JSON request body size in bytes.
    ///
    /// Defaults to `1_048_576` bytes (1 MiB), matching nginx default client body size.
    pub max_json_body_bytes: usize,
}

impl Default for WorkerServeLimits {
    fn default() -> Self {
        Self {
            max_request_bytes: 4 * 1024 * 1024,
            response_queue: 32,
            max_json_body_bytes: 1_048_576,
        }
    }
}

impl WorkerServeLimits {
    /// Overrides the maximum incoming `ConnectRPC` request body size in bytes.
    #[must_use]
    pub const fn with_max_request_bytes(mut self, max_request_bytes: usize) -> Self {
        self.max_request_bytes = max_request_bytes;
        self
    }

    /// Overrides the bounded response chunk queue depth.
    #[must_use]
    pub const fn with_response_queue(mut self, response_queue: usize) -> Self {
        self.response_queue = response_queue;
        self
    }

    /// Overrides the maximum plain HTTP/JSON request body size in bytes.
    #[must_use]
    pub const fn with_max_json_body_bytes(mut self, max_json_body_bytes: usize) -> Self {
        self.max_json_body_bytes = max_json_body_bytes;
        self
    }
}

/// Request-body sink that starts closed because the full body was supplied at open time.
struct ClosedSendBody;

impl SendBody for ClosedSendBody {
    fn try_send(&self, _item: Bytes) -> Result<(), ()> {
        Err(())
    }

    fn send_async(&self, _item: Bytes) -> SendBodyFuture<'_> {
        Box::pin(std::future::ready(Err(())))
    }

    fn close(&self) {}

    fn is_closed(&self) -> bool {
        true
    }
}

type ReadyBody = oneshot::Sender<Result<Bytes, TransportError>>;

/// Bounded request-body collector used when a caller invokes [`Transport::open`] directly.
struct BufferedSendBody {
    limit: usize,
    slot: Mutex<Option<(ReadyBody, Vec<u8>)>>,
}

impl SendBody for BufferedSendBody {
    fn try_send(&self, item: Bytes) -> Result<(), ()> {
        let mut guard = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        let (_, buf) = guard.as_mut().ok_or(())?;
        if item.len() > self.limit.saturating_sub(buf.len()) {
            if let Some((tx, _)) = guard.take() {
                drop(tx.send(Err(TransportError::Protocol(String::from(
                    "request body exceeds stub transport limit",
                )))));
            }
            return Err(());
        }
        buf.extend_from_slice(&item);
        Ok(())
    }

    fn send_async(&self, item: Bytes) -> SendBodyFuture<'_> {
        Box::pin(std::future::ready(self.try_send(item)))
    }

    fn close(&self) {
        if let Some((tx, buf)) = self
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            drop(tx.send(Ok(Bytes::from(buf))));
        }
    }

    fn is_closed(&self) -> bool {
        self.slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_none()
    }
}

/// [`Transport`] adapter that sends `ConnectRPC` calls to a Cloudflare Durable Object via
/// `worker::Stub`.
pub struct StubTransport {
    stub: Arc<SendWrapper<worker::Stub>>,
    base_url: String,
    max_request_bytes: usize,
}

impl StubTransport {
    /// Wraps an existing `worker::Stub` in a [`StubTransport`].
    #[must_use]
    pub fn new(stub: worker::Stub) -> Self {
        Self {
            stub: Arc::new(SendWrapper::new(stub)),
            base_url: String::from(DEFAULT_STUB_BASE_URL),
            max_request_bytes: 4 * 1024 * 1024,
        }
    }

    /// Resolves a Durable Object stub from `env` by namespace `binding` and `object_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError::InvalidRequest`] if the binding or stub lookup fails.
    pub fn from_env(
        env: &worker::Env,
        binding: &str,
        object_name: &str,
    ) -> Result<Self, PromiseServerError> {
        let namespace = env.durable_object(binding).map_err(|err| {
            PromiseServerError::InvalidRequest(format!(
                "missing durable object binding {binding}: {err}"
            ))
        })?;
        let id = namespace.id_from_name(object_name).map_err(|err| {
            PromiseServerError::InvalidRequest(format!(
                "invalid durable object name {object_name}: {err}"
            ))
        })?;
        let stub = id.get_stub().map_err(|err| {
            PromiseServerError::InvalidRequest(format!(
                "failed to open durable object stub {object_name}: {err}"
            ))
        })?;
        Ok(Self::new(stub))
    }

    /// Overrides the internal base URL used when building stub requests.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Overrides the maximum buffered request body size for [`Transport::open`].
    #[must_use]
    pub const fn with_max_request_bytes(mut self, max_request_bytes: usize) -> Self {
        self.max_request_bytes = max_request_bytes;
        self
    }

    fn build_request_url(&self, request: &RequestDescriptor) -> String {
        let url = request.request_url.url.as_str();
        if url.starts_with("http://") || url.starts_with("https://") {
            return url.to_owned();
        }
        let base = self.base_url.trim_end_matches('/');
        let path = request.request_uri.path();
        if let Some(query) = request.request_uri.query() {
            format!("{base}{path}?{query}")
        } else {
            format!("{base}{path}")
        }
    }

    fn build_web_request(
        &self,
        request: &RequestDescriptor,
        body: &Bytes,
    ) -> Result<SendWrapper<web_sys::Request>, TransportError> {
        let headers = web_sys::Headers::new().map_err(|err| {
            TransportError::Protocol(format!("failed to create request headers: {err:?}"))
        })?;
        for (name, values) in &request.headers {
            let key = name.to_string();
            for value in values {
                headers.append(&key, value).map_err(|err| {
                    TransportError::Protocol(format!("failed to set header {key}: {err:?}"))
                })?;
            }
        }

        let init = web_sys::RequestInit::new();
        init.set_method(&request.method.to_string());
        init.set_headers(&headers);
        if !body.is_empty() {
            let bytes = Uint8Array::from(body.as_ref());
            init.set_body(&bytes.into());
        }

        let url = self.build_request_url(request);
        let web_req = web_sys::Request::new_with_str_and_init(&url, &init).map_err(|err| {
            TransportError::Protocol(format!("failed to build stub request for {url}: {err:?}"))
        })?;
        Ok(SendWrapper::new(web_req))
    }

    fn start_exchange(
        stub: Arc<SendWrapper<worker::Stub>>,
        web_req_fut: BoxFuture<'static, Result<SendWrapper<web_sys::Request>, TransportError>>,
        send_body: Arc<dyn SendBody>,
    ) -> TransportStream {
        let (resp_tx, resp_rx) =
            oneshot::channel::<Result<SendWrapper<web_sys::Response>, TransportError>>();

        let head: HeadStream = Box::pin(stream::once(async move {
            let web_req = match web_req_fut.await {
                Ok(req) => req,
                Err(err) => {
                    drop(resp_tx.send(Err(TransportError::Canceled)));
                    return Err(err);
                }
            };
            let worker_req = worker::Request::from(web_req.into_inner());
            let worker_resp = SendWrapper::new(stub.fetch_with_request(worker_req))
                .await
                .map_err(|err| {
                    TransportError::Io(Arc::new(io::Error::other(format!(
                        "durable object stub fetch failed: {err}"
                    ))))
                });
            let worker_resp = match worker_resp {
                Ok(resp) => resp,
                Err(err) => {
                    drop(resp_tx.send(Err(TransportError::Canceled)));
                    return Err(err);
                }
            };

            let web_resp: web_sys::Response = worker_resp.into();
            let status = Status::from(web_resp.status().to_string());
            let headers = headers_from_web(&web_resp.headers());
            drop(resp_tx.send(Ok(SendWrapper::new(web_resp))));
            Ok((status, headers))
        }));

        let recv_body: BodyStream = Box::pin(stream::try_unfold(
            StubBodyState::Waiting(resp_rx),
            |state| async move {
                match state {
                    StubBodyState::Waiting(rx) => {
                        let web_resp = rx
                            .await
                            .map_err(|_| TransportError::Canceled)??
                            .into_inner();
                        let Some(stream) = web_resp.body() else {
                            return Ok(None);
                        };
                        let reader = stream
                            .get_reader()
                            .unchecked_into::<web_sys::ReadableStreamDefaultReader>();
                        read_next_chunk(SendWrapper::new(reader)).await
                    }
                    StubBodyState::Reading(reader) => read_next_chunk(reader).await,
                }
            },
        ));

        let (trailers_tx, trailers_rx) = Pipe::with_depth(1);
        drop(trailers_tx);

        TransportStream {
            send_body,
            head,
            recv_body,
            trailers: trailers_rx,
        }
    }
}

enum StubBodyState {
    Waiting(oneshot::Receiver<Result<SendWrapper<web_sys::Response>, TransportError>>),
    Reading(SendWrapper<web_sys::ReadableStreamDefaultReader>),
}

async fn read_next_chunk(
    reader: SendWrapper<web_sys::ReadableStreamDefaultReader>,
) -> Result<Option<(Bytes, StubBodyState)>, TransportError> {
    loop {
        let item = SendWrapper::new(JsFuture::from(reader.read()))
            .await
            .map_err(|err| {
                TransportError::Io(Arc::new(io::Error::other(format!(
                    "stub response stream read failed: {err:?}"
                ))))
            })?;
        let done = js_sys::Reflect::get(&item, &JsValue::from_str("done"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        if done {
            return Ok(None);
        }
        let value = js_sys::Reflect::get(&item, &JsValue::from_str("value")).map_err(|err| {
            TransportError::Protocol(format!("stub response chunk missing value: {err:?}"))
        })?;
        let bytes = Uint8Array::new(&value).to_vec();
        if bytes.is_empty() {
            continue;
        }
        return Ok(Some((Bytes::from(bytes), StubBodyState::Reading(reader))));
    }
}

fn headers_from_web(headers: &web_sys::Headers) -> SimpleHeaders {
    let mut out = SimpleHeaders::new();
    let entries = js_sys::Array::from(&headers.entries());
    for entry in entries.iter() {
        let pair = js_sys::Array::from(&entry);
        if let (Some(key), Some(value)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
            out.entry(SimpleHeader::from(key)).or_default().push(value);
        }
    }
    out
}

impl Transport for StubTransport {
    fn capabilities(&self) -> TransportCapabilities {
        TransportCapabilities {
            request_streaming: false,
            full_duplex: false,
            h2_trailers: false,
            http_versions: &[Proto::HTTP11],
            multiplexed: false,
        }
    }

    fn streams_in_request(&self) -> bool {
        true
    }

    fn uses_fixed_request_body(&self) -> bool {
        true
    }

    fn open(&self, request: RequestDescriptor) -> Result<TransportStream, TransportError> {
        let (tx, rx) = oneshot::channel();
        let send_body: Arc<dyn SendBody> = Arc::new(BufferedSendBody {
            limit: self.max_request_bytes,
            slot: Mutex::new(Some((tx, Vec::new()))),
        });
        let stub = Arc::clone(&self.stub);
        let base_url = self.base_url.clone();
        let max_request_bytes = self.max_request_bytes;
        let req_fut = Box::pin(async move {
            let body = rx.await.map_err(|_| TransportError::Canceled)??;
            let helper = Self {
                stub: Arc::clone(&stub),
                base_url,
                max_request_bytes,
            };
            helper.build_web_request(&request, &body)
        });
        Ok(Self::start_exchange(
            Arc::clone(&self.stub),
            req_fut,
            send_body,
        ))
    }

    fn open_with_body(
        &self,
        request: RequestDescriptor,
        body: Bytes,
    ) -> Result<TransportStream, TransportError> {
        let web_req = self.build_web_request(&request, &body)?;
        let req_fut = Box::pin(std::future::ready(Ok(web_req)));
        Ok(Self::start_exchange(
            Arc::clone(&self.stub),
            req_fut,
            Arc::new(ClosedSendBody),
        ))
    }
}

/// Request body holder placed inside [`SimpleIncomingRequest`] extensions.
struct IncomingBody(Mutex<Option<RequestBody<'static>>>);

impl IncomingBody {
    fn new(body: RequestBody<'static>) -> Self {
        Self(Mutex::new(Some(body)))
    }

    fn take(&self) -> Option<RequestBody<'static>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// Type-erased plain HTTP/JSON dispatcher stored inside [`ServedPromise`].
trait JsonDispatch: Send + Sync + 'static {
    fn handle<'a>(
        &'a self,
        method: &'a str,
        path: &'a str,
        query: Option<&'a str>,
        body: &'a [u8],
    ) -> BoxFuture<'a, HttpJsonResponse>;
}

struct JsonRouterAdapter<S: PromiseStore + 'static>(PromiseJsonRouter<S>);

impl<S: PromiseStore + 'static> JsonDispatch for JsonRouterAdapter<S> {
    fn handle<'a>(
        &'a self,
        method: &'a str,
        path: &'a str,
        query: Option<&'a str>,
        body: &'a [u8],
    ) -> BoxFuture<'a, HttpJsonResponse> {
        Box::pin(self.0.handle_request(method, path, query, body))
    }
}

/// Shared service bundle stored in `Ctx` for [`PromiseConnectService`] and [`PromiseJsonService`].
struct ServedPromise {
    handler: Arc<ConnectRpcHandler>,
    json: Arc<dyn JsonDispatch>,
    limits: WorkerServeLimits,
}

fn incoming_from_web_request(
    req: &web_sys::Request,
    limits: &WorkerServeLimits,
) -> Result<SimpleIncomingRequest, JsError> {
    let url = req.url();
    let request_uri = foundation_http::wasm::bridge::parse_request_uri(&url)
        .map_err(|error| JsError::new(&error))?;
    let method = SimpleMethod::from(req.method());
    let headers = headers_from_web(&req.headers());

    let mut extensions = Extensions::default();
    if let Some(stream) = req.body() {
        extensions.insert(IncomingBody::new(request_body_from_stream(
            stream,
            limits.response_queue,
            Some(limits.max_request_bytes),
        )));
    }

    SimpleIncomingRequest::builder()
        .with_parsed_url(url)
        .with_uri(request_uri)
        .with_method(method)
        .with_proto(Proto::HTTP11)
        .with_headers(headers)
        .with_extensions(extensions)
        .build()
        .map_err(|error| JsError::new(&format!("failed to build request: {error}")))
}

struct PromiseConnectService;

impl CfServeFactory for PromiseConnectService {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

#[async_trait(?Send)]
impl CfServe for PromiseConnectService {
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        let Some(served) = ctx.get::<ServedPromise>() else {
            conn.set_status(500);
            conn.set_header("content-type", "text/plain; charset=utf-8");
            conn.set_body(b"Ctx holds no served promise handler".to_vec());
            return CfConnectionResult::Ok;
        };

        let body = req
            .extensions
            .as_ref()
            .and_then(|ext| ext.get::<IncomingBody>())
            .and_then(IncomingBody::take)
            .unwrap_or_else(|| Box::pin(futures::stream::empty()));

        let (sink, handle) = ConnectSink::new_pair_with_capacity(served.limits.response_queue);
        let handler = Arc::clone(&served.handler);
        let streaming = req.request_uri.path().ends_with("/WatchPromise");
        if streaming {
            spawn_local(async move {
                if let Err(error) = handler
                    .dispatch_to(ctx, req, body, Box::new(sink), CallHooks::default())
                    .await
                {
                    tracing::debug!(%error, "ConnectRPC watch sink closed");
                }
            });
        } else if let Err(error) = handler
            .dispatch_to(ctx, req, body, Box::new(sink), CallHooks::default())
            .await
        {
            tracing::debug!(%error, "ConnectRPC unary sink closed");
        }

        let response = if streaming {
            handle.wait_response().await
        } else {
            handle.into_response()
        };
        if let Some(response) = response {
            conn.set_response(response);
            CfConnectionResult::Ok
        } else {
            let error = ServeError::InternalError {
                status: 500,
                reason: String::from("ConnectRPC handler produced no response"),
            };
            CfConnectionResult::Close(Some(ErrorTrace::new(error)))
        }
    }
}

struct PromiseJsonService;

impl CfServeFactory for PromiseJsonService {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

#[async_trait(?Send)]
impl CfServe for PromiseJsonService {
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        let Some(served) = ctx.get::<ServedPromise>() else {
            conn.set_status(500);
            conn.set_header("content-type", "text/plain; charset=utf-8");
            conn.set_body(b"Ctx holds no served promise router".to_vec());
            return CfConnectionResult::Ok;
        };

        let max_bytes = served.limits.max_json_body_bytes;
        let mut body_bytes = Vec::new();
        if let Some(mut stream) = req
            .extensions
            .as_ref()
            .and_then(|ext| ext.get::<IncomingBody>())
            .and_then(IncomingBody::take)
        {
            while let Some(chunk_res) = stream.next().await {
                match chunk_res {
                    Ok(chunk) => {
                        if body_bytes.len().saturating_add(chunk.len()) > max_bytes {
                            let resp = json!({
                                "code": "payload_too_large",
                                "message": format!("request body exceeds limit of {max_bytes} bytes"),
                                "detail": { "max_json_body_bytes": max_bytes },
                            });
                            conn.set_status(413);
                            conn.set_header("content-type", "application/json");
                            conn.set_body(serde_json::to_vec(&resp).unwrap_or_default());
                            return CfConnectionResult::Ok;
                        }
                        body_bytes.extend_from_slice(&chunk);
                    }
                    Err(err) => {
                        let resp = json!({
                            "code": "invalid_request",
                            "message": format!("failed to read request body: {err}"),
                            "detail": null,
                        });
                        conn.set_status(400);
                        conn.set_header("content-type", "application/json");
                        conn.set_body(serde_json::to_vec(&resp).unwrap_or_default());
                        return CfConnectionResult::Ok;
                    }
                }
            }
        }

        let method = req.method.to_string();
        let path = req.request_uri.path().to_owned();
        let query = req.request_uri.query();
        let resp = served
            .json
            .handle(&method, &path, query.as_deref(), &body_bytes)
            .await;
        conn.set_status(resp.status);
        conn.set_header("content-type", &resp.content_type);
        conn.set_body(resp.body);
        CfConnectionResult::Ok
    }
}

/// Cloudflare Worker host adapter serving `ConnectRPC` and plain HTTP/JSON routes on [`CfHttpApp`].
pub struct PromiseWorkerHost {
    ctx: Ctx,
    app: CfHttpApp,
    limits: WorkerServeLimits,
}

impl PromiseWorkerHost {
    /// Builds a [`PromiseWorkerHost`] mounted over `server`.
    #[must_use]
    pub fn new<S: PromiseStore + 'static>(
        server: Arc<PromiseServer<S>>,
        ctx: Ctx,
        limits: WorkerServeLimits,
    ) -> Self {
        let handler = Arc::new(promise_router(Arc::clone(&server)).into_handler());
        let json: Arc<dyn JsonDispatch> =
            Arc::new(JsonRouterAdapter(PromiseJsonRouter::new(server)));

        let app_ctx = ctx.fork();
        app_ctx.store(ServedPromise {
            handler,
            json,
            limits: limits.clone(),
        });

        let mut app = HttpApp::<Arc<dyn CfServe>>::with_ctx(app_ctx.clone());
        for path in PROMISE_PROCEDURES {
            app.route_any_cf::<PromiseConnectService>(path);
        }
        for path in HTTP_JSON_ROUTES {
            app.route_any_cf::<PromiseJsonService>(path);
        }

        Self {
            ctx: app_ctx,
            app: CfHttpApp::from_app(app),
            limits,
        }
    }

    /// Serves one Cloudflare Worker request through the configured [`CfHttpApp`].
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if request conversion or dispatch fails.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        let incoming = incoming_from_web_request(req.inner(), &self.limits)
            .map_err(|error| worker::Error::RustError(format!("invalid request: {error:?}")))?;
        let response = self
            .app
            .dispatch(self.ctx.fork(), incoming)
            .await
            .map_err(|error| worker::Error::RustError(format!("dispatch failed: {error:?}")))?;
        Ok(worker::Response::from(response))
    }
}

/// Default low-frequency Durable Object alarm interval in milliseconds for spot-check recovery.
pub const DEFAULT_RECOVERY_ALARM_INTERVAL_MS: i64 = 30_000;

/// [`WorkerNotifier`] that wakes a Cloudflare Worker Durable Object via `do://<binding>/<id>`.
pub struct StubWorkerNotifier {
    env: SendWrapper<worker::Env>,
}

impl StubWorkerNotifier {
    /// Creates a new [`StubWorkerNotifier`] backed by `env`.
    #[must_use]
    pub fn new(env: worker::Env) -> Self {
        Self {
            env: SendWrapper::new(env),
        }
    }
}

impl WorkerNotifier for StubWorkerNotifier {
    fn notify_task_ready<'a>(
        &'a self,
        notify_endpoint: &'a str,
        promise_id: PromiseId,
    ) -> BoxFuture<'a, ()> {
        Box::pin(SendWrapper::new(async move {
            let Some(rest) = notify_endpoint.strip_prefix("do://") else {
                return;
            };
            let Some((binding, worker_id)) = rest.split_once('/') else {
                return;
            };
            if binding.is_empty() || worker_id.is_empty() {
                return;
            }
            let Ok(namespace) = self.env.durable_object(binding) else {
                return;
            };
            let Ok(id) = namespace.id_from_name(worker_id) else {
                return;
            };
            let Ok(stub) = id.get_stub() else {
                return;
            };
            let url =
                format!("https://promise-worker.internal/__worker/notify?promise_id={promise_id}");
            let _ = stub.fetch_with_str(&url).await;
        }))
    }
}

struct ServerInner {
    server: Arc<PromiseServer<CfDoPromiseStore>>,
    host: PromiseWorkerHost,
}

/// Reusable authoritative promise server Durable Object backed by [`CfDoPromiseStore`].
pub struct PromiseServerDo {
    state: worker::State,
    env: worker::Env,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    store_config: PromiseConfig,
    server_config: PromiseServerConfig,
    limits: WorkerServeLimits,
    inner: Mutex<Option<Arc<ServerInner>>>,
}

impl PromiseServerDo {
    /// Builds a new [`PromiseServerDo`] for one Durable Object instance.
    #[must_use]
    pub fn new(
        state: worker::State,
        env: worker::Env,
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
    ) -> Self {
        Self {
            state,
            env,
            ctx,
            verifier,
            store_config: PromiseConfig::default(),
            server_config: PromiseServerConfig::default(),
            limits: WorkerServeLimits::default(),
            inner: Mutex::new(None),
        }
    }

    /// Overrides the [`PromiseConfig`] used by [`CfDoPromiseStore`].
    #[must_use]
    pub fn with_store_config(mut self, store_config: PromiseConfig) -> Self {
        self.store_config = store_config;
        self
    }

    /// Overrides the [`PromiseServerConfig`] used by [`PromiseServer`].
    #[must_use]
    pub fn with_server_config(mut self, server_config: PromiseServerConfig) -> Self {
        self.server_config = server_config;
        self
    }

    /// Overrides the [`WorkerServeLimits`] used by [`PromiseWorkerHost`].
    #[must_use]
    pub fn with_limits(mut self, limits: WorkerServeLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Returns a reference to the Cloudflare Worker environment bindings.
    #[must_use]
    pub const fn env(&self) -> &worker::Env {
        &self.env
    }

    #[allow(
        clippy::arc_with_non_send_sync,
        reason = "Cloudflare Durable Objects run on a single wasm thread"
    )]
    async fn inner(&self) -> Result<Arc<ServerInner>, PromiseServerError> {
        if let Some(existing) = self
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .cloned()
        {
            return Ok(existing);
        }

        let sql = Arc::new(WorkerDoSql::new(self.state.storage().sql()));
        let query_store = Arc::new(DoSqlStore::new(sql, "durable_promises"));
        let store = Arc::new(new_cf_do_promise_store(
            query_store,
            self.ctx.fork(),
            Arc::clone(&self.verifier),
            self.store_config.clone(),
        )?);
        store.migrate().await.map_err(|err| {
            PromiseServerError::Store(PromiseStoreError::Storage(err.to_string()))
        })?;

        let notifier: Arc<dyn WorkerNotifier> = Arc::new(StubWorkerNotifier::new(self.env.clone()));
        let server = Arc::new(
            PromiseServer::new(
                store,
                self.ctx.fork(),
                Arc::clone(&self.verifier),
                self.server_config.clone(),
            )
            .with_notifier(notifier),
        );
        let host =
            PromiseWorkerHost::new(Arc::clone(&server), self.ctx.fork(), self.limits.clone());
        let built = Arc::new(ServerInner { server, host });
        let mut slot = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(Arc::clone(slot.get_or_insert_with(|| Arc::clone(&built))))
    }

    /// Initializes the SQLite schema on first use and returns the inner [`PromiseServer`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] if store setup or migration fails.
    pub async fn server(&self) -> Result<Arc<PromiseServer<CfDoPromiseStore>>, PromiseServerError> {
        Ok(Arc::clone(&self.inner().await?.server))
    }

    async fn arm_alarm_for_wake(&self, next_wake_at: Option<u64>) {
        if let Some(wake_ts) = next_wake_at {
            let now_ms = u64::try_from(foundation_compact::time::unix_millis(
                self.ctx.clock().wall_now(),
            ))
            .unwrap_or(0);
            let target_ms = if wake_ts <= now_ms {
                now_ms.saturating_add(50)
            } else {
                wake_ts
            };
            #[allow(clippy::cast_precision_loss)]
            let date = js_sys::Date::new(&js_sys::Number::from(target_ms as f64));
            let scheduled = worker::ScheduledTime::new(date);
            let _ = self.state.storage().set_alarm(scheduled).await;
        } else {
            let _ = self.state.storage().delete_alarm().await;
        }
    }

    fn should_sync_alarm(method: &worker::Method, path: &str) -> bool {
        if matches!(
            path,
            procedure::CREATE_TASK
                | procedure::SETTLE_TASK
                | procedure::TRIGGER_PROMISE
                | procedure::CREATE_SCHEDULE
                | procedure::RESUME_SCHEDULE
                | procedure::PAUSE_SCHEDULE
                | procedure::DELETE_SCHEDULE
                | procedure::TICK_SCHEDULES
        ) {
            return true;
        }
        if *method != worker::Method::Post {
            return false;
        }
        let clean = path.trim_end_matches('/');
        clean == "/v1/tasks"
            || (clean.starts_with("/v1/tasks/") && clean.ends_with("/settle"))
            || (clean.starts_with("/v1/promises/") && clean.ends_with("/trigger"))
            || clean == "/v1/schedules"
            || clean == "/v1/schedules/tick"
            || (clean.starts_with("/v1/schedules/")
                && (clean.ends_with("/pause")
                    || clean.ends_with("/resume")
                    || clean.ends_with("/delete")))
    }

    /// Handles one incoming `ConnectRPC` or plain HTTP/JSON request.
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if initialization or dispatch fails.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        let inner = self.inner().await.map_err(|err| {
            worker::Error::RustError(format!("promise server init failed: {err}"))
        })?;
        let sync_alarm = Self::should_sync_alarm(&req.method(), &req.path());
        let response = inner.host.fetch(req).await?;
        if sync_alarm && (200..300).contains(&response.status_code()) {
            if let Ok(report) = inner.server.tick_schedules().await {
                self.arm_alarm_for_wake(report.next_wake_at).await;
            }
        }
        Ok(response)
    }

    /// Handles a Cloudflare Durable Object alarm by ticking due schedules and re-arming the alarm.
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if initialization, ticking, or JSON encoding fails.
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        let inner = self.inner().await.map_err(|err| {
            worker::Error::RustError(format!("promise server init failed: {err}"))
        })?;
        let report = inner.server.tick_schedules().await.map_err(|err| {
            worker::Error::RustError(format!("promise server alarm tick failed: {err}"))
        })?;
        self.arm_alarm_for_wake(report.next_wake_at).await;
        worker::Response::from_json(&report)
    }
}

/// Reusable worker pool Durable Object that registers capabilities, wakes immediately on
/// server-push notifications, and runs low-frequency alarm spot-check recovery over
/// [`StubTransport`].
pub struct PromiseWorkerDo {
    state: worker::State,
    env: worker::Env,
    ctx: Ctx,
    worker_id: String,
    server_binding: String,
    server_name: String,
    worker_binding: String,
    notify_endpoint: Option<String>,
    signer: Arc<dyn ActorSigner>,
    registry: ActionRegistry,
    worker_config: WorkerConfig,
    capability_ttl_ms: Option<u64>,
    alarm_interval_ms: Option<i64>,
}

impl PromiseWorkerDo {
    /// Builds a new [`PromiseWorkerDo`] bound to `worker_id`, `signer`, and `registry`.
    #[must_use]
    pub fn new(
        state: worker::State,
        env: worker::Env,
        ctx: Ctx,
        worker_id: impl Into<String>,
        signer: Arc<dyn ActorSigner>,
        registry: ActionRegistry,
    ) -> Self {
        Self {
            state,
            env,
            ctx,
            worker_id: worker_id.into(),
            server_binding: String::from(DEFAULT_SERVER_BINDING),
            server_name: String::from(DEFAULT_SERVER_NAME),
            worker_binding: String::from(DEFAULT_WORKER_BINDING),
            notify_endpoint: None,
            signer,
            registry,
            worker_config: WorkerConfig::default(),
            capability_ttl_ms: None,
            alarm_interval_ms: Some(DEFAULT_RECOVERY_ALARM_INTERVAL_MS),
        }
    }

    /// Overrides the authoritative promise server Durable Object namespace binding name.
    #[must_use]
    pub fn with_server_binding(mut self, binding: impl Into<String>) -> Self {
        self.server_binding = binding.into();
        self
    }

    /// Overrides the authoritative promise server Durable Object instance name.
    #[must_use]
    pub fn with_server_name(mut self, name: impl Into<String>) -> Self {
        self.server_name = name.into();
        self
    }

    /// Overrides this worker's Durable Object namespace binding name used in `do://` wakeup
    /// endpoints.
    #[must_use]
    pub fn with_worker_binding(mut self, binding: impl Into<String>) -> Self {
        self.worker_binding = binding.into();
        self
    }

    /// Overrides the server-push wakeup endpoint advertised during `RegisterWorker`.
    #[must_use]
    pub fn with_notify_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.notify_endpoint = Some(endpoint.into());
        self
    }

    /// Overrides the [`WorkerConfig`] used by [`DurableWorker`].
    #[must_use]
    pub fn with_worker_config(mut self, worker_config: WorkerConfig) -> Self {
        self.worker_config = worker_config;
        self
    }

    /// Overrides the requested worker capability registration Time To Live (TTL) in milliseconds.
    #[must_use]
    pub const fn with_capability_ttl_ms(mut self, ttl_ms: u64) -> Self {
        self.capability_ttl_ms = Some(ttl_ms);
        self
    }

    /// Configures a positive interval in milliseconds for low-frequency Durable Object alarm
    /// spot-check recovery, or `None` to disable automatic alarm scheduling.
    #[must_use]
    pub const fn with_alarm_interval_ms(mut self, interval_ms: Option<i64>) -> Self {
        self.alarm_interval_ms = interval_ms;
        self
    }

    fn effective_notify_endpoint(&self) -> String {
        self.notify_endpoint
            .clone()
            .unwrap_or_else(|| format!("do://{}/{}", self.worker_binding, self.worker_id))
    }

    async fn schedule_recovery_alarm(&self) {
        if let Some(interval_ms) = self.alarm_interval_ms {
            if interval_ms > 0 {
                let _ = self.state.storage().set_alarm(interval_ms).await;
            }
        }
    }

    fn build_transport(&self) -> Result<Arc<RemotePromiseTransport>, PromiseServerError> {
        let stub = StubTransport::from_env(&self.env, &self.server_binding, &self.server_name)?;
        let config = RemotePromiseTransportConfig::default().with_base_url(DEFAULT_STUB_BASE_URL);
        Ok(Arc::new(RemotePromiseTransport::new(
            Arc::new(stub),
            config,
        )))
    }

    /// Registers this worker's [`ActionRegistry`] capabilities and wakeup endpoint with the
    /// promise server.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] if signing or the remote registration RPC fails.
    pub async fn register_capabilities(&self) -> Result<WorkerRegistration, PromiseServerError> {
        let transport = self.build_transport()?;
        let payload = RegisterWorkerPayload {
            worker_id: self.worker_id.clone(),
            capabilities: self.registry.capabilities(),
            ttl_ms: self.capability_ttl_ms,
        };
        let signed = SignedRequest::sign(self.signer.as_ref(), payload)
            .map_err(|_| PromiseServerError::Store(PromiseStoreError::InvalidSignature))?;
        let reg = transport
            .register_worker_with_endpoint(signed, Some(self.effective_notify_endpoint()))
            .await?;
        self.schedule_recovery_alarm().await;
        Ok(reg)
    }

    /// Polls the promise server for one pending task matching registered capabilities and runs it.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] if polling or task execution fails.
    pub async fn tick(&self) -> Result<Option<Promise>, PromiseServerError> {
        let transport = self.build_transport()?;
        let capabilities = self.registry.capabilities();
        let Some(pending) = transport.poll_pending_task(&capabilities).await? else {
            return Ok(None);
        };
        let dyn_transport: Arc<dyn PromiseTransport> = transport;
        let worker = DurableWorker::new(
            dyn_transport,
            Arc::clone(&self.signer),
            self.ctx.fork(),
            self.registry.clone(),
            self.worker_config.clone(),
        );
        let settled = worker
            .dispatch_promise(pending.id)
            .await
            .map_err(|err| PromiseServerError::InvalidRequest(err.to_string()))?;
        Ok(Some(settled))
    }

    /// Serves worker control routes (`/__worker/register`, `/__worker/notify`, `/__worker/tick`,
    /// `/__worker/healthz`).
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] when building the response fails.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        let path = req.path();
        let clean = path.trim_end_matches('/');
        if clean.ends_with("/healthz") {
            return worker::Response::from_json(&json!({
                "status": "ok",
                "worker_id": self.worker_id,
                "notify_endpoint": self.effective_notify_endpoint(),
                "capabilities": self.registry.capabilities(),
            }));
        }
        if clean.ends_with("/register") {
            return match self.register_capabilities().await {
                Ok(registration) => worker::Response::from_json(&json!({
                    "worker_id": self.worker_id,
                    "registration": registration,
                })),
                Err(err) => json_error_response(500, &err.to_string()),
            };
        }
        if clean.ends_with("/notify") {
            self.schedule_recovery_alarm().await;
            return match self.tick().await {
                Ok(Some(promise)) => worker::Response::from_json(&json!({
                    "worker_id": self.worker_id,
                    "notified": true,
                    "dispatched": true,
                    "promise": promise,
                })),
                Ok(None) => worker::Response::from_json(&json!({
                    "worker_id": self.worker_id,
                    "notified": true,
                    "dispatched": false,
                    "promise": null,
                })),
                Err(err) => json_error_response(500, &err.to_string()),
            };
        }
        if clean.ends_with("/tick") {
            let _ = self.register_capabilities().await;
            return match self.tick().await {
                Ok(Some(promise)) => worker::Response::from_json(&json!({
                    "worker_id": self.worker_id,
                    "dispatched": true,
                    "promise": promise,
                })),
                Ok(None) => worker::Response::from_json(&json!({
                    "worker_id": self.worker_id,
                    "dispatched": false,
                    "promise": null,
                })),
                Err(err) => json_error_response(500, &err.to_string()),
            };
        }
        json_error_response(404, &format!("unknown worker route: {path}"))
    }

    /// Handles a low-frequency Cloudflare Durable Object alarm for spot-check recovery.
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if response encoding fails.
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        let _ = self.register_capabilities().await;
        let result = self.tick().await;
        self.schedule_recovery_alarm().await;
        match result {
            Ok(Some(promise)) => worker::Response::from_json(&json!({
                "worker_id": self.worker_id,
                "dispatched": true,
                "promise": promise,
            })),
            Ok(None) => worker::Response::from_json(&json!({
                "worker_id": self.worker_id,
                "dispatched": false,
                "promise": null,
            })),
            Err(err) => json_error_response(500, &err.to_string()),
        }
    }
}

/// Generic edge Worker router that forwards promise server and worker control routes to their
/// configured Cloudflare Durable Object bindings.
#[derive(Clone, Debug)]
pub struct PromiseEdgeRouter {
    server_binding: String,
    server_name: String,
    worker_binding: String,
    workers: usize,
}

impl Default for PromiseEdgeRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl PromiseEdgeRouter {
    /// Builds a [`PromiseEdgeRouter`] using default binding names (`PROMISE_SERVER`,
    /// `PROMISE_WORKERS`) and singleton server name (`"server"`).
    #[must_use]
    pub fn new() -> Self {
        Self {
            server_binding: String::from(DEFAULT_SERVER_BINDING),
            server_name: String::from(DEFAULT_SERVER_NAME),
            worker_binding: String::from(DEFAULT_WORKER_BINDING),
            workers: 0,
        }
    }

    /// Overrides the authoritative promise server Durable Object binding name.
    #[must_use]
    pub fn with_server_binding(mut self, binding: impl Into<String>) -> Self {
        self.server_binding = binding.into();
        self
    }

    /// Overrides the singleton promise server Durable Object instance name.
    #[must_use]
    pub fn with_server_name(mut self, name: impl Into<String>) -> Self {
        self.server_name = name.into();
        self
    }

    /// Overrides the worker pool Durable Object binding name.
    #[must_use]
    pub fn with_worker_binding(mut self, binding: impl Into<String>) -> Self {
        self.worker_binding = binding.into();
        self
    }

    /// Sets the number of workers (`worker-1` through `worker-{count}`) to register once per isolate
    /// on the first non-health, non-worker request.
    #[must_use]
    pub const fn with_workers(mut self, count: usize) -> Self {
        self.workers = count;
        self
    }

    /// Registers one worker Durable Object instance by `worker_id`.
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if stub lookup, request dispatch, or registration fails.
    pub async fn spawn_worker(&self, env: &worker::Env, worker_id: &str) -> worker::Result<()> {
        let namespace = env.durable_object(&self.worker_binding)?;
        let stub = namespace.id_from_name(worker_id)?.get_stub()?;
        let req = worker::Request::new("http://worker/__worker/register", worker::Method::Post)?;
        let resp = stub.fetch_with_request(req).await?;
        let status = resp.status_code();
        if !(200..300).contains(&status) {
            return Err(worker::Error::RustError(format!(
                "worker {worker_id} registration failed with status {status}"
            )));
        }
        Ok(())
    }

    /// Registers `count` numbered worker Durable Object instances (`worker-1` through
    /// `worker-{count}`).
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if any worker registration fails.
    pub async fn spawn_workers(&self, env: &worker::Env, count: usize) -> worker::Result<()> {
        for i in 1..=count {
            self.spawn_worker(env, &format!("worker-{i}")).await?;
        }
        Ok(())
    }

    /// Routes one incoming Cloudflare Worker request to either [`PromiseServerDo`] or
    /// [`PromiseWorkerDo`].
    ///
    /// - `/healthz`, `/v1/*`, and `/ewe.promise.v1.PromiseService/*` forward to [`PromiseServerDo`].
    /// - `/workers/:worker_id/register`, `/workers/:worker_id/tick`, and
    ///   `/workers/:worker_id/healthz` forward to [`PromiseWorkerDo`].
    ///
    /// # Errors
    ///
    /// Returns a [`worker::Error`] if Durable Object stub lookup or dispatch fails.
    pub async fn fetch(
        &self,
        env: &worker::Env,
        req: worker::Request,
    ) -> worker::Result<worker::Response> {
        static WORKERS_SPAWNED: AtomicBool = AtomicBool::new(false);
        let path = req.path();
        if self.workers > 0
            && !WORKERS_SPAWNED.load(Ordering::Acquire)
            && !path.starts_with("/workers/")
            && !path.starts_with("/healthz")
        {
            self.spawn_workers(env, self.workers).await?;
            WORKERS_SPAWNED.store(true, Ordering::Release);
        }
        if path == "/healthz"
            || path.starts_with("/v1/")
            || path.starts_with("/ewe.promise.v1.PromiseService/")
        {
            let namespace = env.durable_object(&self.server_binding)?;
            let stub = namespace.id_from_name(&self.server_name)?.get_stub()?;
            return stub.fetch_with_request(req).await;
        }
        if let Some(rest) = path.strip_prefix("/workers/") {
            let parts: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
            if let [worker_id, action @ ("register" | "tick" | "healthz")] = parts.as_slice() {
                let namespace = env.durable_object(&self.worker_binding)?;
                let stub = namespace.id_from_name(worker_id)?.get_stub()?;
                let url = format!("https://promise-worker.internal/__worker/{action}");
                return stub.fetch_with_str(&url).await;
            }
        }
        json_error_response(404, &format!("no route for {path}"))
    }
}

fn json_error_response(status: u16, message: &str) -> worker::Result<worker::Response> {
    let body = serde_json::to_string(&json!({
        "error": message,
    }))
    .unwrap_or_else(|_| String::from("{\"error\":\"serialization failed\"}"));
    let mut resp = worker::Response::error(body, status)?;
    resp.headers_mut().set("content-type", "application/json")?;
    Ok(resp)
}
