//! Serve typed fixture responses on a loopback address.
//!
//! Enable the `test-infrastructure` feature in a development dependency.
//! Each stub owns its routes and history. Start it with the test host's
//! effects and stop it before releasing the test context.

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub mod desktop;

#[cfg(all(feature = "tasks", target_os = "macos"))]
pub mod ios;
#[cfg(all(feature = "tasks", target_os = "macos"))]
mod ios_driver;

mod recovery;
use recovery::{Decision, LiveRoute};
pub use recovery::{RecoveryClient, RecoveryControl, RecoveryStatus};
mod remote;
pub use remote::{IndexRepresentation, RemoteApplication, RemoteFixture, RemoteObservation};

use std::{
    fmt::{self, Display},
    future::Future,
    io,
    net::TcpListener,
    sync::{Arc, Mutex, RwLock},
    thread::JoinHandle,
    time::Duration,
};

pub use foundation_context::Ctx;
use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use foundation_http::{
    native::{
        handlers::buffered::BufferedResponse,
        writer::{
            render_message, write_response, ResponseWriter, WriterConfig as ResponseWriterConfig,
        },
    },
    shared::{
        app::HttpApp,
        router::{MethodHandler, RouteOp, Router},
    },
    Connection, ConnectionResult, RouterHandle, Serve, ServeOutcome, ShutdownSignal,
    SimpleIncomingRequest, WeakRouterHandle,
};
use foundation_netio::{
    shared::http::{is_valid_header_value, HttpClientError, SimpleOutgoingResponse},
    PreparedRequestBuilder,
};
use foundation_ui_http::{
    live_stream::StreamHandler, ActionRegistryRouteHandler, FrameBody, Response, ViewError,
};
use foundation_ui_runtime::action::ActionRegistry;
use foundation_ui_wire::{writer::WriterConfig, StreamFrameWriter, WireLimits};
pub use foundation_wasm_ui::server::BacklogConfig;
use foundation_wasm_ui::server::{LiveChannel, LiveError};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};

pub use foundation_netio::shared::http::{
    RequestDescriptor, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, SimpleUrl, Status,
};
pub use foundation_ui_wire::MessageT;

const PREPARE_PATH: &str = "/__fixture/prepare";

/// Path prefix for prepared fixture assets.
pub const APP_ASSET_PREFIX: &str = "/app/";

/// One response to register through the fixture control route.
#[derive(Serialize, Deserialize)]
pub struct PreparedResponse {
    pub method: SimpleMethod,
    pub path: SimpleUrl,
    pub status: Status,
    pub headers: SimpleHeaders,
    body: Vec<u8>,
}

impl PreparedResponse {
    /// Build a reply for a method and target below `/app/`.
    #[must_use]
    pub fn new(method: SimpleMethod, path: SimpleUrl, response: SimpleResponse<Vec<u8>>) -> Self {
        let (status, headers, body) = response.into_parts();
        Self {
            method,
            path,
            status,
            headers,
            body,
        }
    }

    /// Build a successful GET reply for an asset below `/app/`.
    #[must_use]
    pub fn asset(name: &str, content_type: &str, body: Vec<u8>) -> Self {
        Self {
            method: SimpleMethod::GET,
            path: SimpleUrl::url_only(format!("{APP_ASSET_PREFIX}{name}")),
            status: Status::OK,
            headers: SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec![content_type.into()])]),
            body,
        }
    }

    fn register(self, router: &RouterHandle<Arc<dyn Serve>>) -> Result<(), String> {
        let path = self.path.path();
        if path
            .strip_prefix(APP_ASSET_PREFIX)
            .is_none_or(|suffix| suffix.trim_matches('/').is_empty())
        {
            return Err("Preparation requires an endpoint below /app/.".into());
        }
        if !(200..600).contains(&self.status.clone().into_usize()) {
            return Err("Preparation requires a final HTTP status.".into());
        }
        if self.headers.iter().any(|(name, values)| {
            matches!(
                name,
                SimpleHeader::CONTENT_LENGTH
                    | SimpleHeader::TRANSFER_ENCODING
                    | SimpleHeader::CONNECTION
            ) || values.iter().any(|value| !is_valid_header_value(value))
        }) {
            return Err("Invalid preparation header.".into());
        }
        let response = SimpleResponse::new(self.status, self.headers, Arc::<[u8]>::from(self.body));
        let handler = SelectedRoute::new(response, None)?;
        let mut table = router
            .write()
            .map_err(|_| "The fixture router lock failed.")?;
        table
            .at(path, MethodHandler::new(self.method, handler))
            .map_err(|error| error.to_string())
    }
}

fn add_route(
    router: &RouterHandle<Arc<dyn Serve>>,
    method: SimpleMethod,
    path: &str,
    handler: impl Serve,
) -> Result<(), StubError> {
    router
        .write()
        .expect("lock the fixture router")
        .at(path, MethodHandler::new(method, handler))
        .map_err(|error| StubError::InvalidRoute(error.to_string()))
}

async fn prepare_route(
    router: WeakRouterHandle<Arc<dyn Serve>>,
    ctx: Ctx,
    mut request: SimpleIncomingRequest,
    conn: Connection,
) -> ServeOutcome {
    let result = async {
        let mut body = request
            .take_async_body()
            .ok_or("Missing preparation body.")?;
        let limit = WireLimits::default().action_request_bytes();
        let mut bytes = Vec::new();
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(|error| error.to_string())?;
            if chunk.len() > limit.saturating_sub(bytes.len()) {
                return Err("Preparation body exceeds the limit.".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        let prepared: PreparedResponse =
            serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
        let router = router.upgrade().ok_or("The fixture router has closed.")?;
        prepared.register(&router)
    }
    .await;
    let response = match result {
        Ok(()) => text_response(Status::NoContent, ""),
        Err(error) => text_response(Status::BadRequest, &error),
    };
    await_response(serve_selected(ctx, request, conn, response)).await
}

/// A selected response with shared fixture bytes.
pub type TypedResponse = SimpleResponse<Arc<[u8]>>;

/// A failure while setting up, observing, or stopping a fixture.
#[derive(Debug)]
#[non_exhaustive]
pub enum StubError {
    Io(io::Error),
    InvalidResponse(String),
    InvalidRoute(String),
    Request(HttpClientError),
    Live(LiveError),
    MissingEffects,
    NoSubscription,
    GateUnavailable,
    TimedOut,
    Closed,
    WorkerPanicked,
}

impl fmt::Display for StubError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => Display::fmt(error, out),
            Self::InvalidResponse(error) | Self::InvalidRoute(error) => out.write_str(error),
            Self::Request(error) => Display::fmt(error, out),
            Self::Live(error) => Display::fmt(error, out),
            Self::MissingEffects => {
                out.write_str("Install the test host effects before starting the stub.")
            }
            Self::NoSubscription => out.write_str("The fixture has no live stream."),
            Self::GateUnavailable => {
                out.write_str("The response already has a release signal or its gate is closed.")
            }
            Self::TimedOut => {
                out.write_str("The fixture did not establish a subscription before the time limit.")
            }
            Self::Closed => out.write_str("The fixture has stopped."),
            Self::WorkerPanicked => out.write_str("The fixture server worker panicked."),
        }
    }
}

impl std::error::Error for StubError {}

/// The reply selected for an incoming request.
#[derive(Clone)]
pub enum Selection {
    Pending,
    Response(Arc<TypedResponse>),
    Subscription,
}

/// A fixture request and its current route selection.
#[derive(Clone)]
pub struct Exchange {
    pub request: RequestDescriptor,
    pub control: bool,
    selection: Selection,
}

impl Exchange {
    /// Returns the route selection recorded for the request.
    #[must_use]
    pub fn selection(&self) -> &Selection {
        &self.selection
    }
}

type SharedExchange = Arc<Mutex<Exchange>>;
type History = Arc<Mutex<Vec<SharedExchange>>>;

/// Messages submitted to the fixture stream and their assigned position.
#[derive(Clone)]
pub struct PublishedUpdate {
    pub sequence: u64,
    pub messages: Vec<MessageT>,
}

struct ExchangeSelection(SharedExchange);

fn select(ctx: &Ctx, selection: Selection) {
    let entry = ctx
        .get::<ExchangeSelection>()
        .expect("open a fixture exchange");
    entry
        .0
        .lock()
        .expect("lock the response selection")
        .selection = selection;
}

struct Dispatch {
    router: RouterHandle<Arc<dyn Serve>>,
    history: History,
}

impl Serve for Dispatch {
    fn serve(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let path = request.request_url.path();
        let entry = Arc::new(Mutex::new(Exchange {
            request: request.descriptor(),
            control: path == PREPARE_PATH,
            selection: Selection::Pending,
        }));
        self.history
            .lock()
            .expect("lock the fixture history")
            .push(Arc::clone(&entry));
        let ctx = ctx.fork();
        ctx.store(ExchangeSelection(entry));

        let outcome = {
            let table = self.router.read().expect("lock the fixture router");
            table
                .dispatch_result(&request.method, path)
                .map_err(|error| {
                    if matches!(error, RouteOp::MethodNotAllowed) {
                        Some(table.allowed_methods(path))
                    } else {
                        None
                    }
                })
        };
        match outcome {
            Ok(handler) => handler.serve(ctx, request, conn),
            Err(allowed) => {
                let response = if let Some(allowed) = allowed {
                    let mut response =
                        text_response(Status::MethodNotAllowed, "Method Not Allowed");
                    response
                        .get_headers_mut()
                        .insert(SimpleHeader::ALLOW, allowed);
                    response
                } else {
                    text_response(Status::NotFound, "Not Found")
                };
                ConnectionResult::Async(Box::pin(async move {
                    let outcome =
                        await_response(serve_selected(ctx, request, conn, response)).await;
                    match outcome {
                        ServeOutcome::Keep => ServeOutcome::Close(None),
                        other => other,
                    }
                }))
            }
        }
    }
}

fn text_response(status: Status, text: &str) -> TypedResponse {
    SimpleResponse::new(
        status,
        SimpleHeaders::from([
            (SimpleHeader::CONTENT_TYPE, vec!["text/plain".into()]),
            (SimpleHeader::CONNECTION, vec!["close".into()]),
        ]),
        Arc::from(text.as_bytes()),
    )
}

fn serve_selected(
    ctx: Ctx,
    request: SimpleIncomingRequest,
    conn: Connection,
    response: TypedResponse,
) -> ConnectionResult {
    SelectedRoute::new(response, None)
        .expect("encode the fixture response")
        .serve(ctx, request, conn)
}

async fn await_response(result: ConnectionResult) -> ServeOutcome {
    match result.split() {
        Ok(pending) => pending.await,
        Err(outcome) => outcome,
    }
}

struct SelectedRoute {
    response: Arc<TypedResponse>,
    handler: BufferedResponse<Arc<[u8]>>,
    release: Option<PipeReceiver<()>>,
}

impl SelectedRoute {
    fn new(response: TypedResponse, release: Option<PipeReceiver<()>>) -> Result<Self, String> {
        let (status, mut headers, body) = response.into_parts();
        headers.insert(SimpleHeader::CONTENT_LENGTH, vec![body.len().to_string()]);
        let handler = BufferedResponse::new(SimpleResponse::new(
            status.clone(),
            headers.clone(),
            Arc::clone(&body),
        ))?;
        Ok(Self {
            response: Arc::new(SimpleResponse::new(status, headers, body)),
            handler,
            release,
        })
    }
}

impl Serve for SelectedRoute {
    fn serve(
        &self,
        ctx: Ctx,
        _request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        self.send(ctx, conn)
    }
}

impl SelectedRoute {
    fn send(&self, ctx: Ctx, conn: Connection) -> ConnectionResult {
        let response = Arc::clone(&self.response);
        let Some(release) = self.release.clone() else {
            select(&ctx, Selection::Response(response));
            return self.handler.send(ctx, conn);
        };
        let handler = self.handler.clone();
        ConnectionResult::Async(Box::pin(async move {
            if release.receive().await.is_none() {
                return ServeOutcome::Close(None);
            }
            select(&ctx, Selection::Response(response));
            await_response(handler.send(ctx, conn)).await
        }))
    }
}

struct InterruptedRoute {
    response: Arc<TypedResponse>,
    head: Vec<u8>,
}

impl Serve for InterruptedRoute {
    fn serve(
        &self,
        ctx: Ctx,
        _request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        select(&ctx, Selection::Response(Arc::clone(&self.response)));
        let writer = ResponseWriter::new(conn, ResponseWriterConfig::default(), ctx);
        let head = self.head.clone();
        let response = Arc::clone(&self.response);
        ConnectionResult::Async(Box::pin(async move {
            match write_response(writer, head, response.get_body_ref()).await {
                ServeOutcome::Keep => ServeOutcome::Close(None),
                outcome => outcome,
            }
        }))
    }
}

struct ViewRoute<F> {
    recovery: RecoveryControl,
    respond: Arc<F>,
    release: Option<PipeReceiver<()>>,
}

impl<F, Fut, E> Serve for ViewRoute<F>
where
    F: Fn(Ctx, SimpleIncomingRequest) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<TypedResponse, E>> + Send + 'static,
    E: Display + Send + 'static,
{
    fn serve(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let snapshot = request.method == SimpleMethod::GET;
        let action =
            request.method == SimpleMethod::POST && request.request_url.path() == "/action";
        let recovery = self.recovery.request(&ctx, &request);
        let respond = Arc::clone(&self.respond);
        let release = self.release.clone();
        ConnectionResult::Async(Box::pin(async move {
            if action {
                match recovery.action().await {
                    Decision::Release => {}
                    Decision::Reject => {
                        let response =
                            text_response(Status::ServiceUnavailable, "Action unavailable");
                        let outcome =
                            await_response(serve_selected(ctx, request, conn, response)).await;
                        // The rejected action body was never read. Do not reuse its connection.
                        return match outcome {
                            ServeOutcome::Keep => ServeOutcome::Close(None),
                            other => other,
                        };
                    }
                    Decision::Close => return ServeOutcome::Close(None),
                }
            }
            let response = match respond(ctx.clone(), request).await {
                Ok(response) => response,
                Err(error) => text_response(Status::InternalServerError, &error.to_string()),
            };
            if snapshot && !matches!(recovery.snapshot().await, Decision::Release) {
                return ServeOutcome::Close(None);
            }
            if let Some(release) = release {
                return send_held_view(ctx, conn, response, release).await;
            }
            let handler = SelectedRoute::new(response, None).expect("encode the fixture view");
            await_response(handler.send(ctx, conn)).await
        }))
    }
}

async fn send_held_view(
    ctx: Ctx,
    conn: Connection,
    response: TypedResponse,
    release: PipeReceiver<()>,
) -> ServeOutcome {
    let (status, mut headers, body) = response.into_parts();
    headers.insert(SimpleHeader::CONTENT_LENGTH, vec![body.len().to_string()]);
    let head = SimpleOutgoingResponse::builder()
        .with_status(status.clone())
        .with_headers(headers.clone())
        .build()
        .map_err(|error| error.to_string())
        .and_then(render_message);
    let result = async {
        let head = head.map_err(io::Error::other)?;
        let mut writer = ResponseWriter::new(conn, ResponseWriterConfig::default(), ctx.clone());
        writer.write_all(&head).await?;
        writer.flush().await?;
        if release.receive().await.is_none() {
            return Ok(ServeOutcome::Close(None));
        }
        select(
            &ctx,
            Selection::Response(Arc::new(TypedResponse::new(
                status,
                headers,
                Arc::clone(&body),
            ))),
        );
        writer.write_all(&body).await?;
        writer.flush().await?;
        Ok(ServeOutcome::Keep)
    }
    .await;
    result.unwrap_or_else(|error: io::Error| {
        tracing::debug!(%error, "The held view response could not reach the client");
        ServeOutcome::Close(None)
    })
}

/// A loopback service for a test that drives an ordinary client.
pub struct ServerStub {
    endpoint: String,
    ctx: Ctx,
    router: RouterHandle<Arc<dyn Serve>>,
    history: History,
    recovery: RecoveryControl,
    initial_gate: PipeSender<()>,
    initial_release: PipeReceiver<()>,
    subscribed: PipeReceiver<()>,
    shutdown: Arc<ShutdownSignal>,
    worker: Option<JoinHandle<()>>,
    live: bool,
}

impl ServerStub {
    /// Bind the fixture to a free loopback port.
    ///
    /// Pass the installed test host context and an optional stream ID and path.
    ///
    /// # Errors
    /// Returns a host effect, bind, route, or worker error.
    ///
    /// # Panics
    /// Panics if the fixture route table lock is poisoned.
    pub fn start(ctx: Ctx, live: Option<(u64, &str)>) -> Result<Self, StubError> {
        Self::start_with_backlog(ctx, live, BacklogConfig::default())
    }

    /// Start a loopback stub with a configurable number of retained stream frames.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::start`].
    ///
    /// # Panics
    /// Panics if the route table lock is poisoned.
    pub fn start_with_backlog(
        ctx: Ctx,
        live: Option<(u64, &str)>,
        backlog: BacklogConfig,
    ) -> Result<Self, StubError> {
        Self::bind(ctx, live, backlog, false)
    }

    /// Serve explicit POST resume frames on the stream route.
    ///
    /// A client hello opens a managed delivery session. Clients without a hello use cursor replay.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::start`].
    pub fn start_with_delivery(
        ctx: Ctx,
        live: (u64, &str),
        backlog: BacklogConfig,
    ) -> Result<Self, StubError> {
        Self::bind(ctx, Some(live), backlog, true)
    }

    fn bind(
        ctx: Ctx,
        live: Option<(u64, &str)>,
        backlog: BacklogConfig,
        managed: bool,
    ) -> Result<Self, StubError> {
        if ctx.get::<foundation_core::env::Env>().is_none() {
            return Err(StubError::MissingEffects);
        }
        let mut app: HttpApp<Arc<dyn Serve>> = HttpApp::with_context(ctx.clone());
        let router = Arc::new(RwLock::new(Router::new()));
        let history = Arc::new(Mutex::new(Vec::new()));
        let dispatch: Arc<dyn Serve> = Arc::new(Dispatch {
            router: Arc::clone(&router),
            history: Arc::clone(&history),
        });
        app.router.add_route_any("/", &dispatch);
        app.router.set_fallback(dispatch);
        let (initial_gate, initial_release) = Pipe::with_depth(1);
        let (opened, subscribed) = Pipe::with_depth(1);
        let recovery = RecoveryControl::new(live.map(|(id, _)| id), backlog);
        if let Some((_, path)) = live {
            let route = LiveRoute::new(&ctx, recovery.clone(), opened, managed);
            if managed {
                add_route(&router, SimpleMethod::POST, path, route.clone())?;
            }
            add_route(&router, SimpleMethod::GET, path, route)?;
        }

        let control_router = Arc::downgrade(&router);
        router
            .write()
            .expect("lock the fixture router")
            .at(
                PREPARE_PATH,
                foundation_http::post(move |ctx, request, conn| {
                    prepare_route(control_router.clone(), ctx, request, conn)
                }),
            )
            .map_err(|error| StubError::InvalidRoute(error.to_string()))?;
        let listener = TcpListener::bind("127.0.0.1:0").map_err(StubError::Io)?;
        let address = listener.local_addr().map_err(StubError::Io)?;
        let server = app.server(&address.to_string());
        let shutdown = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&shutdown);
        let worker = std::thread::Builder::new()
            .name("foundation-test-server".into())
            .spawn(move || server.serve_with_listener(&listener, &signal))
            .map_err(StubError::Io)?;
        Ok(Self {
            endpoint: format!("http://{address}"),
            ctx,
            router,
            history,
            recovery,
            initial_gate,
            initial_release,
            subscribed,
            shutdown,
            worker: Some(worker),
            live: live.is_some(),
        })
    }

    /// Register a response before the client sends its request.
    ///
    /// A held response remains pending until the release signal.
    ///
    /// # Errors
    /// Returns an error if the route or response is invalid, or the stub stopped.
    pub fn register_response(
        &self,
        method: SimpleMethod,
        path: &str,
        response: TypedResponse,
        hold: bool,
    ) -> Result<(), StubError> {
        self.ensure_open()?;
        let handler = SelectedRoute::new(response, hold.then(|| self.initial_release.clone()))
            .map_err(StubError::InvalidResponse)?;
        add_route(&self.router, method, path, handler)
    }

    /// Declare the full response length, send a prefix, and close the connection.
    ///
    /// The response history records the declared length and the sent prefix.
    ///
    /// # Errors
    /// Returns an error for an invalid prefix, a response without a body, an invalid route,
    /// or a stopped stub.
    pub fn register_interrupted_response(
        &self,
        method: SimpleMethod,
        path: &str,
        response: TypedResponse,
        prefix_length: usize,
    ) -> Result<(), StubError> {
        self.ensure_open()?;
        let (status, mut headers, body) = response.into_parts();
        let code = status.clone().into_usize();
        if method == SimpleMethod::HEAD
            || !(200..600).contains(&code)
            || matches!(code, 204 | 205 | 304)
            || (method == SimpleMethod::CONNECT && code < 300)
        {
            return Err(StubError::InvalidResponse(
                "The interrupted response must permit a body.".into(),
            ));
        }
        if prefix_length == 0 || prefix_length >= body.len() {
            return Err(StubError::InvalidResponse(format!(
                "The prefix length {prefix_length} must be greater than zero and less than {} bytes.",
                body.len()
            )));
        }
        headers.remove(&SimpleHeader::TRANSFER_ENCODING);
        headers.insert(SimpleHeader::CONTENT_LENGTH, vec![body.len().to_string()]);
        headers.insert(SimpleHeader::CONNECTION, vec!["close".into()]);
        let head = SimpleOutgoingResponse::builder()
            .with_status(status.clone())
            .with_headers(headers.clone())
            .build()
            .map_err(|error| error.to_string())
            .and_then(render_message)
            .map_err(StubError::InvalidResponse)?;
        let response = Arc::new(SimpleResponse::new(
            status,
            headers,
            Arc::<[u8]>::from(&body[..prefix_length]),
        ));
        add_route(
            &self.router,
            method,
            path,
            InterruptedRoute { response, head },
        )
    }

    /// Register a responder that selects a typed reply from the real request.
    ///
    /// The stub uses the selected status, headers, and bytes for its reply.
    /// A held view sends its headers first. The release signal allows the body.
    ///
    /// # Errors
    /// Returns an error if the path is invalid or the stub stopped.
    pub fn register_view<F, Fut, E>(
        &self,
        method: SimpleMethod,
        path: &str,
        respond: F,
        hold: bool,
    ) -> Result<(), StubError>
    where
        F: Fn(Ctx, SimpleIncomingRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<TypedResponse, E>> + Send + 'static,
        E: Display + Send + 'static,
    {
        self.ensure_open()?;
        add_route(
            &self.router,
            method,
            path,
            ViewRoute {
                recovery: self.recovery.clone(),
                respond: Arc::new(respond),
                release: hold.then(|| self.initial_release.clone()),
            },
        )
    }

    /// Serve a Foundation action registry at `/action`.
    ///
    /// # Errors
    /// Returns an error if the route is invalid or the stub stopped.
    pub fn register_actions(&self, registry: ActionRegistry) -> Result<(), StubError> {
        self.ensure_open()?;
        let handler = ActionRegistryRouteHandler::new(registry);
        self.register_view(
            SimpleMethod::POST,
            "/action",
            move |ctx, request| {
                let handler = handler.clone();
                async move {
                    let response = handler.respond(&ctx, request).await?;
                    let Response::Frame(FrameBody::Stream(frame) | FrameBody::Encoded(frame)) =
                        response
                    else {
                        return Err(ViewError::Render("Expected an action frame".into()));
                    };
                    let mut bytes = Vec::new();
                    StreamFrameWriter::length_prefixed(&mut bytes)
                        .write_frame(&frame)
                        .map_err(ViewError::Write)?;
                    Ok::<_, ViewError>(SimpleResponse::new(
                        Status::OK,
                        SimpleHeaders::from([(
                            SimpleHeader::CONTENT_TYPE,
                            vec!["application/primal-frame".to_owned()],
                        )]),
                        Arc::from(bytes),
                    ))
                }
            },
            false,
        )
    }

    /// Register a static asset below the fixture asset path.
    ///
    /// # Errors
    /// Returns an error if the asset is invalid or the stub stopped.
    pub fn register_asset(
        &self,
        name: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> Result<(), StubError> {
        self.ensure_open()?;
        PreparedResponse::asset(name, content_type, body)
            .register(&self.router)
            .map_err(StubError::InvalidResponse)
    }

    /// Submit a prepared asset through the control route.
    ///
    /// # Errors
    /// Returns a request or fixture state error.
    pub async fn prepare_asset(
        &self,
        name: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> Result<Status, StubError> {
        self.prepare(PreparedResponse::asset(name, content_type, body))
            .await
    }

    /// Submit a reply using the private preparation route.
    ///
    /// The status is the reply from the control route. Check it in the test.
    ///
    /// # Errors
    /// Returns a request or fixture state error.
    pub async fn prepare(&self, prepared: PreparedResponse) -> Result<Status, StubError> {
        self.ensure_open()?;
        let request = PreparedRequestBuilder::post(&format!("{}{PREPARE_PATH}", self.endpoint))
            .map_err(StubError::Request)?
            .body_json(&prepared)
            .map_err(StubError::Request)?
            .build();
        let response = foundation_netio::default_http_client()
            .send_async(request)
            .await
            .map_err(StubError::Request)?;
        Ok(response.get_status())
    }

    /// Returns the base address that the application uses.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Takes a release function that can move to a client observation task.
    pub fn initial_release_callback(
        &self,
    ) -> impl FnOnce() -> Result<(), StubError> + Send + Sync + 'static {
        let gate = self.initial_gate.clone();
        move || gate.try_send(()).map_err(|_| StubError::GateUnavailable)
    }

    /// Release a response registered with its gate enabled.
    ///
    /// # Errors
    /// Returns an error if the gate already has a signal or the server stopped.
    pub fn release_initial_response(&self) -> Result<(), StubError> {
        self.initial_release_callback()()
    }

    /// Submit messages to the live channel and record their assigned position.
    ///
    /// # Errors
    /// Returns a writer or fixture state error.
    pub fn publish(&self, messages: Vec<MessageT>) -> Result<u64, StubError> {
        self.ensure_open()?;
        self.recovery.publish(messages)
    }

    /// Return updates submitted to the live channel.
    #[must_use]
    pub fn publications(&self) -> Vec<PublishedUpdate> {
        self.recovery.publications()
    }

    /// Control one client platform or every platform on this stub.
    #[must_use]
    pub fn recovery(&self, client: RecoveryClient) -> RecoveryControl {
        self.recovery.select(client)
    }

    /// Wait for the server to select a live subscription.
    ///
    /// # Errors
    /// Returns an error if no subscription opens before the time limit.
    pub async fn wait_for_subscription(&self, timeout: Duration) -> Result<(), StubError> {
        self.ensure_open()?;
        if !self.live {
            return Err(StubError::NoSubscription);
        }
        let ready = async {
            while self.recovery.status().active_feeds == 0 {
                self.subscribed.receive().await.ok_or(StubError::Closed)?;
            }
            Ok(())
        };
        foundation_context::timer::with_timeout(ready, timeout, &self.ctx)
            .await
            .map_err(|_| StubError::TimedOut)?
    }

    /// Returns a snapshot in arrival order, including control requests.
    ///
    /// # Panics
    /// Panics if a request history or response selection lock is poisoned.
    #[must_use]
    pub fn exchanges(&self) -> Vec<Exchange> {
        self.history
            .lock()
            .expect("lock the fixture history")
            .iter()
            .map(|entry| entry.lock().expect("lock the response selection").clone())
            .collect()
    }

    /// Removes exchanges that have a route selection. Pending requests stay in the history.
    ///
    /// # Panics
    /// Panics if a request history or response selection lock is poisoned.
    #[must_use]
    pub fn drain_selected(&self) -> Vec<Exchange> {
        self.history
            .lock()
            .expect("lock the fixture history")
            .extract_if(.., |entry| {
                !matches!(
                    entry.lock().expect("lock the response selection").selection,
                    Selection::Pending
                )
            })
            .map(|entry| entry.lock().expect("lock the response selection").clone())
            .collect()
    }

    /// Returns application request descriptors in arrival order.
    ///
    /// # Panics
    /// Panics if a request history or response selection lock is poisoned.
    #[must_use]
    pub fn requests(&self) -> Vec<RequestDescriptor> {
        self.exchanges()
            .into_iter()
            .filter(|entry| !entry.control)
            .map(|entry| entry.request)
            .collect()
    }

    /// Stop accepting requests and remove the history and routes.
    ///
    /// # Errors
    /// Returns an error if the server worker panicked.
    ///
    /// # Panics
    /// Panics if a route table, request history, or publication history lock is poisoned.
    pub async fn shutdown(&mut self) -> Result<(), StubError> {
        self.signal_shutdown();
        let result = if let Some(worker) = self.worker.take() {
            blocking::unblock(move || worker.join())
                .await
                .map_err(|_| StubError::WorkerPanicked)
        } else {
            Ok(())
        };
        self.history
            .lock()
            .expect("lock the fixture history")
            .clear();
        *self.router.write().expect("lock the fixture router") = Router::new();
        result
    }

    fn ensure_open(&self) -> Result<(), StubError> {
        if self.worker.is_some() {
            Ok(())
        } else {
            Err(StubError::Closed)
        }
    }

    fn signal_shutdown(&self) {
        let _ = self.initial_gate.close();
        self.recovery.close();
        self.shutdown.turn_on();
    }
}

impl Drop for ServerStub {
    fn drop(&mut self) {
        self.signal_shutdown();
        if let Some(worker) = self.worker.take() {
            if worker.join().is_err() {
                tracing::error!("The fixture server worker panicked during shutdown.");
            }
        }
    }
}
