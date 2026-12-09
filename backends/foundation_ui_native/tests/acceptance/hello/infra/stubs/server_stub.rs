//! An isolated HTTP fixture with prepared responses and a live stream.

use std::{
    fmt::Display,
    future::Future,
    net::TcpListener,
    sync::{Arc, Mutex, RwLock},
    thread::JoinHandle,
    time::Duration,
};

use foundation_context::Ctx;
use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use foundation_http::{
    native::handlers::buffered::BufferedResponse,
    shared::{
        app::HttpApp,
        router::{MethodHandler, RouteOp, Router},
    },
    Connection, ConnectionResult, RouterHandle, Serve, ServeOutcome, ShutdownSignal, SimpleHeader,
    SimpleIncomingRequest, SimpleMethod, WeakRouterHandle,
};
use foundation_netio::{
    shared::http::{
        is_valid_header_value, RequestDescriptor, SimpleHeaders, SimpleResponse, SimpleUrl, Status,
    },
    PreparedRequestBuilder,
};
use foundation_ui_http::live_stream::StreamHandler;
use foundation_ui_wire::{writer::WriterConfig, MessageT, WireLimits};
use foundation_wasm_ui::server::{BacklogConfig, LiveChannel, LiveError};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};

const PREPARE_PATH: &str = "/__fixture/prepare";
pub(super) const APP_ASSET_PREFIX: &str = "/app/";

#[derive(Serialize, Deserialize)]
pub(super) struct PreparedResponse {
    pub(super) method: SimpleMethod,
    pub(super) path: SimpleUrl,
    pub(super) status: Status,
    pub(super) headers: SimpleHeaders,
    body: Vec<u8>,
}

impl PreparedResponse {
    pub(super) fn asset(name: &str, content_type: &str, body: Vec<u8>) -> Self {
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
) {
    router
        .write()
        .expect("lock the fixture router")
        .add_route(method, path, Arc::new(handler));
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

pub(super) type TypedResponse = SimpleResponse<Arc<[u8]>>;

#[derive(Clone)]
pub(super) enum Selection {
    Pending,
    Response(Arc<TypedResponse>),
    Subscription,
}

#[derive(Clone)]
pub(super) struct Exchange {
    pub(super) request: RequestDescriptor,
    pub(super) control: bool,
    selection: Selection,
}

impl Exchange {
    pub(super) fn selection(&self) -> &Selection {
        &self.selection
    }
}

type SharedExchange = Arc<Mutex<Exchange>>;
type History = Arc<Mutex<Vec<SharedExchange>>>;

#[derive(Clone)]
pub(super) struct Publication {
    pub(super) sequence: u64,
    pub(super) messages: Vec<MessageT>,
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

struct ViewRoute<F> {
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
        let respond = Arc::clone(&self.respond);
        let release = self.release.clone();
        ConnectionResult::Async(Box::pin(async move {
            if let Some(release) = release {
                if release.receive().await.is_none() {
                    return ServeOutcome::Close(None);
                }
            }
            let response = match respond(ctx.clone(), request).await {
                Ok(response) => response,
                Err(error) => text_response(Status::InternalServerError, &error.to_string()),
            };
            let handler = SelectedRoute::new(response, None).expect("encode the fixture view");
            await_response(handler.send(ctx, conn)).await
        }))
    }
}

struct LiveRoute {
    handler: StreamHandler,
    channel: LiveChannel,
    subscribed: PipeSender<()>,
}

impl Serve for LiveRoute {
    fn serve(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        select(&ctx, Selection::Subscription);
        let connections = self.channel.conn_count();
        let response = self.handler.serve(ctx, request, conn);
        if self.channel.conn_count() > connections {
            self.subscribed
                .try_send(())
                .expect("signal the open subscription once");
        }
        response
    }
}

pub(super) struct Stub {
    endpoint: String,
    ctx: Ctx,
    router: RouterHandle<Arc<dyn Serve>>,
    history: History,
    publications: Mutex<Vec<Publication>>,
    initial_gate: PipeSender<()>,
    initial_release: PipeReceiver<()>,
    subscribed: PipeReceiver<()>,
    shutdown: Arc<ShutdownSignal>,
    worker: Option<JoinHandle<()>>,
    channel: Option<LiveChannel>,
}

impl Stub {
    pub(super) fn start(ctx: Ctx, live: Option<(u64, &str)>) -> Self {
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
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
        let channel = live.map(|(stream, path)| {
            let channel =
                LiveChannel::new(stream, BacklogConfig::default(), WriterConfig::default());
            add_route(
                &router,
                SimpleMethod::GET,
                path,
                LiveRoute {
                    handler: StreamHandler::for_clients(&ctx).with_channel(channel.clone()),
                    channel: channel.clone(),
                    subscribed: opened,
                },
            );
            channel
        });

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
            .expect("register the fixture preparation route");
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the fixture socket");
        let address = listener.local_addr().expect("read the fixture address");
        let server = app.server(&address.to_string());
        let shutdown = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&shutdown);
        let worker = std::thread::spawn(move || server.serve_with_listener(&listener, &signal));
        Self {
            endpoint: format!("http://{address}"),
            ctx,
            router,
            history,
            publications: Mutex::new(Vec::new()),
            initial_gate,
            initial_release,
            subscribed,
            shutdown,
            worker: Some(worker),
            channel,
        }
    }

    pub(super) fn register_response(
        &self,
        method: SimpleMethod,
        path: &str,
        response: SimpleResponse<Arc<[u8]>>,
        hold: bool,
    ) {
        let handler = SelectedRoute::new(response, hold.then(|| self.initial_release.clone()))
            .expect("encode the prepared response");
        add_route(&self.router, method, path, handler);
    }

    pub(super) fn register_view<F, Fut, E>(
        &self,
        method: SimpleMethod,
        path: &str,
        respond: F,
        hold: bool,
    ) where
        F: Fn(Ctx, SimpleIncomingRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<TypedResponse, E>> + Send + 'static,
        E: Display + Send + 'static,
    {
        add_route(
            &self.router,
            method,
            path,
            ViewRoute {
                respond: Arc::new(respond),
                release: hold.then(|| self.initial_release.clone()),
            },
        );
    }

    pub(super) fn register_asset(&self, name: &str, content_type: &str, body: Vec<u8>) {
        PreparedResponse::asset(name, content_type, body)
            .register(&self.router)
            .expect("register the fixture asset");
    }

    pub(super) async fn prepare_asset(&self, name: &str, content_type: &str, body: Vec<u8>) {
        let status = self
            .prepare(PreparedResponse::asset(name, content_type, body))
            .await;
        assert_eq!(status.into_usize(), 204);
    }

    pub(super) async fn prepare(&self, prepared: PreparedResponse) -> Status {
        let request = PreparedRequestBuilder::post(&format!("{}{PREPARE_PATH}", self.endpoint))
            .expect("build the fixture preparation request")
            .body_json(&prepared)
            .expect("serialize the prepared response")
            .build();
        let response = foundation_netio::default_http_client()
            .send_async(request)
            .await
            .expect("prepare a response over HTTP");
        response.get_status()
    }

    pub(super) fn endpoint(&self) -> &str {
        &self.endpoint
    }

    #[cfg(target_os = "macos")]
    pub(super) fn release_after_splash(&self) -> impl FnOnce() + Send + Sync + 'static {
        let gate = self.initial_gate.clone();
        move || {
            gate.try_send(())
                .expect("release the initial response after the splash")
        }
    }

    pub(super) fn release_initial_response(&self) {
        self.initial_gate
            .try_send(())
            .expect("release the held fixture response");
    }

    pub(super) fn publish(&self, messages: Vec<MessageT>) -> Result<u64, LiveError> {
        let mut publications = self
            .publications
            .lock()
            .expect("lock the published updates");
        let sequence = self
            .channel
            .as_ref()
            .expect("configure the live route")
            .sender()
            .push_messages(messages.clone())?;
        publications.push(Publication { sequence, messages });
        Ok(sequence)
    }

    pub(super) fn publications(&self) -> Vec<Publication> {
        self.publications
            .lock()
            .expect("lock the published updates")
            .clone()
    }

    pub(super) async fn wait_for_subscription(&self, timeout: Duration) {
        foundation_context::timer::with_timeout(self.subscribed.receive(), timeout, &self.ctx)
            .await
            .expect("wait for a real subscription")
            .expect("observe the open subscription");
        assert_eq!(
            self.channel
                .as_ref()
                .expect("configure the live route")
                .conn_count(),
            1,
            "publish to one open subscription"
        );
    }

    pub(super) fn exchanges(&self) -> Vec<Exchange> {
        self.history
            .lock()
            .expect("lock the fixture history")
            .iter()
            .map(|entry| entry.lock().expect("lock the response selection").clone())
            .collect()
    }

    pub(super) fn drain_selected(&self) -> Vec<Exchange> {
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

    pub(super) fn requests(&self) -> Vec<RequestDescriptor> {
        self.exchanges()
            .into_iter()
            .filter(|entry| !entry.control)
            .map(|entry| entry.request)
            .collect()
    }

    pub(super) async fn shutdown(&mut self) {
        self.signal_shutdown();
        if let Some(worker) = self.worker.take() {
            blocking::unblock(move || worker.join().expect("stop the isolated server")).await;
        }
        self.history
            .lock()
            .expect("lock the fixture history")
            .clear();
        self.publications
            .lock()
            .expect("lock the published updates")
            .clear();
        *self.router.write().expect("lock the fixture router") = Router::new();
    }

    fn signal_shutdown(&self) {
        let _ = self.initial_gate.close();
        if let Some(channel) = &self.channel {
            channel.close();
        }
        self.shutdown.turn_on();
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.signal_shutdown();
        if let Some(worker) = self.worker.take() {
            worker.join().expect("stop the isolated server");
        }
    }
}
