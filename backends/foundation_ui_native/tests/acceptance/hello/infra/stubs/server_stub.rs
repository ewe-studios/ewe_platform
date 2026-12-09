//! An isolated HTTP fixture with prepared responses and a live stream.

use std::{
    net::TcpListener,
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::Duration,
};

use foundation_context::Ctx;
use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use foundation_http::{
    native::{handlers::buffered::BufferedResponse, writer::send_bytes},
    shared::{app::HttpApp, router::MethodHandler},
    Connection, ConnectionResult, RouterHandle, Serve, ServeOutcome, ShutdownSignal, SimpleHeader,
    SimpleIncomingRequest, SimpleMethod, WeakRouterHandle,
};
use foundation_netio::{
    shared::http::{
        is_valid_header_value, RequestDescriptor, SimpleHeaders, SimpleResponse, SimpleUrl, Status,
    },
    PreparedRequestBuilder,
};
use foundation_ui_http::{
    live_stream::StreamHandler, serve_view, Response as ViewResponse, ViewError,
};
use foundation_ui_wire::{writer::WriterConfig, WireLimits};
use foundation_wasm_ui::server::{BacklogConfig, LiveChannel, LiveTx};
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
        let handler = BufferedResponse::new(response)?;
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
        Ok(()) => send_bytes(conn, 204, "text/plain", "", &ctx),
        Err(error) => send_bytes(conn, 400, "text/plain", error, &ctx),
    };
    match response.split() {
        Ok(pending) => pending.await,
        Err(outcome) => outcome,
    }
}

struct RecordedRoute<H> {
    handler: H,
    requests: Arc<Mutex<Vec<RequestDescriptor>>>,
}

impl<H: Serve> Serve for RecordedRoute<H> {
    fn serve(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        self.requests
            .lock()
            .expect("lock the fixture requests")
            .push(request.descriptor());
        self.handler.serve(ctx, request, conn)
    }
}

struct ViewRoute<F> {
    response: F,
    release: Option<PipeReceiver<()>>,
}

impl<F> Serve for ViewRoute<F>
where
    F: Fn() -> ViewResponse + Clone + Send + Sync + 'static,
{
    fn serve(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let release = self.release.clone();
        let response = self.response.clone();
        serve_view(ctx, request, conn, move |_| async move {
            if let Some(release) = release {
                release
                    .receive()
                    .await
                    .ok_or_else(|| ViewError::BadRequest("The view gate closed.".into()))?;
            }
            Ok(response())
        })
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
    requests: Arc<Mutex<Vec<RequestDescriptor>>>,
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
        let app: HttpApp<Arc<dyn Serve>> = HttpApp::with_context(ctx.clone());
        let router = app.router();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (initial_gate, initial_release) = Pipe::with_depth(1);
        let (opened, subscribed) = Pipe::with_depth(1);
        let channel = live.map(|(stream, path)| {
            let channel =
                LiveChannel::new(stream, BacklogConfig::default(), WriterConfig::default());
            add_route(
                &router,
                SimpleMethod::GET,
                path,
                RecordedRoute {
                    handler: LiveRoute {
                        handler: StreamHandler::for_clients(&ctx).with_channel(channel.clone()),
                        channel: channel.clone(),
                        subscribed: opened,
                    },
                    requests: Arc::clone(&requests),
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
            requests,
            initial_gate,
            initial_release,
            subscribed,
            shutdown,
            worker: Some(worker),
            channel,
        }
    }

    pub(super) fn register_view<F>(&self, path: &str, hold: bool, response: F)
    where
        F: Fn() -> ViewResponse + Clone + Send + Sync + 'static,
    {
        add_route(
            &self.router,
            SimpleMethod::GET,
            path,
            RecordedRoute {
                handler: ViewRoute {
                    response,
                    release: hold.then(|| self.initial_release.clone()),
                },
                requests: Arc::clone(&self.requests),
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

    pub(super) fn publisher(&self) -> LiveTx {
        self.channel
            .as_ref()
            .expect("configure the live route")
            .sender()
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

    pub(super) fn requests(&self) -> Vec<RequestDescriptor> {
        self.requests
            .lock()
            .expect("lock the fixture requests")
            .clone()
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        let _ = self.initial_gate.close();
        if let Some(channel) = &self.channel {
            channel.close();
        }
        self.shutdown.turn_on();
        if let Some(worker) = self.worker.take() {
            worker.join().expect("stop the isolated server");
        }
    }
}
