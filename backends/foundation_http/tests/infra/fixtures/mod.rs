//! Protocol drivers and fixtures for `foundation_http` acceptance scenarios.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::valtron::initialize_pool;
use foundation_http::native::serve::{Serve, ServeFactory};
use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
use foundation_http::native::writer::{send_json, send_text};
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::context::Ctx;
use foundation_http::shared::middleware::{
    BoxFuture, HttpMiddleware, RequestAction, ResponseSummary,
};
use foundation_http::shared::router::RouteParams;
use foundation_http::shared::serve::ConnectionResult;
use foundation_http::{RawStream, ShutdownSignal, SimpleIncomingRequest, SimpleMethod};

use super::helpers::send_raw_http1;
use super::utils::{HttpExchangeObservation, HttpMiddlewareProtocol};

/// Shared completion-hook observer attached to test fixtures.
#[derive(Clone, Default)]
pub struct CompletionProbe {
    count: Arc<AtomicUsize>,
    last_status: Arc<Mutex<Option<u16>>>,
    last_bytes: Arc<Mutex<Option<u64>>>,
}

impl CompletionProbe {
    /// Return the total number of completed responses recorded.
    #[must_use]
    pub fn count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }

    /// Return the last observed HTTP status code.
    #[must_use]
    pub fn last_status(&self) -> Option<u16> {
        *self.last_status.lock().expect("probe status lock")
    }

    /// Return the last observed bytes written count.
    #[must_use]
    pub fn last_bytes(&self) -> Option<u64> {
        *self.last_bytes.lock().expect("probe bytes lock")
    }
}

impl HttpMiddleware for CompletionProbe {
    fn on_response_complete(&self, _ctx: &Ctx, summary: &ResponseSummary) {
        self.count.fetch_add(1, Ordering::SeqCst);
        let code = u16::try_from(summary.status.clone().into_usize()).unwrap_or(0);
        *self.last_status.lock().expect("probe status lock") = Some(code);
        *self.last_bytes.lock().expect("probe bytes lock") = Some(summary.bytes_written);
    }
}

/// Async middleware that awaits one yield, inserts a request header, and continues.
pub struct AsyncHeaderMiddleware {
    pub header_name: String,
    pub header_value: String,
}

impl HttpMiddleware for AsyncHeaderMiddleware {
    fn on_request<'a>(
        &'a self,
        _ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        Box::pin(async move {
            // Exercise a genuine async suspension point before mutating the request.
            let value = async { self.header_value.clone() }.await;
            req.headers
                .entry(foundation_http::SimpleHeader::custom(&self.header_name))
                .or_default()
                .push(value);
            RequestAction::Continue
        })
    }
}

/// Handler that echoes extracted `RouteParams` and a selected request header as JSON.
pub struct RouteParamsEchoHandler;

impl ServeFactory for RouteParamsEchoHandler {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

impl Serve for RouteParamsEchoHandler {
    fn serve(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        let params = req
            .extensions
            .as_ref()
            .and_then(|ext| ext.get::<RouteParams>())
            .cloned()
            .unwrap_or_default();

        let user_id = params.parse::<u64>("user_id").ok();
        let post_id = params.get("post_id").map(str::to_string);
        let injected = req
            .headers
            .iter()
            .find(|(k, _)| format!("{k}").eq_ignore_ascii_case("x-async-mw"))
            .and_then(|(_, v)| v.first().cloned());

        let payload = serde_json::json!({
            "user_id": user_id,
            "post_id": post_id,
            "injected": injected,
        });
        send_json(conn, 200, &payload, &ctx)
    }
}

/// Handler that returns a large repetitive plain-text payload suitable for compression.
pub struct LargeTextHandler;

impl ServeFactory for LargeTextHandler {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

impl Serve for LargeTextHandler {
    fn serve(
        &self,
        ctx: Ctx,
        _req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        let body = "foundation_http streaming compression payload! ".repeat(64);
        send_text(conn, 200, &body, &ctx)
    }
}

/// Handler that accepts state-changing POST requests and answers 200 OK.
pub struct MutateHandler;

impl ServeFactory for MutateHandler {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

impl Serve for MutateHandler {
    fn serve(
        &self,
        ctx: Ctx,
        _req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        send_text(conn, 200, "mutated", &ctx)
    }
}

/// Live HTTP/1.1 loopback server fixture implementing `HttpMiddlewareProtocol`.
pub struct H1ServerFixture {
    addr: SocketAddr,
    shutdown: Arc<ShutdownSignal>,
    probe: CompletionProbe,
    _pool_guard: Box<dyn std::any::Any + Send>,
}

impl H1ServerFixture {
    /// Start a live HTTP/1.1 server with routes and caller-configured middleware.
    ///
    /// # Panics
    /// Panics if binding the loopback TCP listener fails.
    #[must_use]
    pub fn start(configure: impl FnOnce(&mut HttpApp<Arc<dyn Serve>>)) -> Self {
        let pool_guard = initialize_pool(42, Some(8));
        let mut app = HttpApp::new_serve();
        let probe = CompletionProbe::default();
        app.middleware(probe.clone());
        configure(&mut app);

        app.route::<RouteParamsEchoHandler>(SimpleMethod::GET, "/users/:user_id/posts/:post_id");
        app.route::<LargeTextHandler>(SimpleMethod::GET, "/large");
        app.route::<MutateHandler>(SimpleMethod::POST, "/mutate");
        app.route::<MutateHandler>(SimpleMethod::GET, "/rpc/query");

        let shutdown = Arc::new(ShutdownSignal::new());
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let config = ServerConfig::defaults()
            .with_keep_alive(KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(3)));
        let bind_addr = format!("127.0.0.1:{}", addr.port());
        let server = HttpServer::with_config(app, &bind_addr, config);

        let shutdown_thread = Arc::clone(&shutdown);
        std::thread::spawn(move || {
            server.serve_with_listener(&listener, &shutdown_thread);
        });

        Self {
            addr,
            shutdown,
            probe,
            _pool_guard: Box::new(pool_guard),
        }
    }

    /// Return the bound loopback socket address of this test server.
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

impl Drop for H1ServerFixture {
    fn drop(&mut self) {
        self.shutdown.turn_on();
    }
}

impl HttpMiddlewareProtocol for H1ServerFixture {
    fn send_request(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> HttpExchangeObservation {
        let raw = send_raw_http1(self.addr, method, path, headers, body);
        HttpExchangeObservation {
            status: raw.status,
            headers: raw.headers,
            body: raw.body,
        }
    }

    fn completed_response_count(&self) -> usize {
        self.probe.count()
    }

    fn last_completed_status(&self) -> Option<u16> {
        self.probe.last_status()
    }

    fn last_completed_bytes(&self) -> Option<u64> {
        self.probe.last_bytes()
    }
}
