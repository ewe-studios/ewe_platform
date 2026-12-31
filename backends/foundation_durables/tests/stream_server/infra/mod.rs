//! Shared test infrastructure for `foundation_durables::streams` acceptance specifications.

#![allow(dead_code)]

use base64::Engine as _;
use core::time::Duration;
use foundation_connectrpc::shared::durable::proto::v1 as pb;
use foundation_connectrpc::shared::durable::proto::v1::durable_stream_service::DurableStreamServiceClient;
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx, Transport};
use foundation_context::{Clock, Ctx};
use foundation_core::valtron::SimulatedClock;
use foundation_durables::streams::core::{
    DurableLimits, DurableService, DurableStream, MemoryVfs, StreamHttpAdapter, StreamHttpRequest,
    StreamHttpResponse, StreamServerConfig,
};
use foundation_netio::shared::client::SystemDnsResolver;
use foundation_netio::websocket::{
    MessageDelivery, WebSocketClient, WebSocketEvent, WebSocketMessage,
};
use foundation_netio::HttpClientBuilder;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

/// Creates an isolated temporary directory that removes itself on drop.
pub struct TestTempDir {
    path: PathBuf,
}

impl TestTempDir {
    /// Creates a new unique directory under the system temporary directory.
    ///
    /// # Panics
    ///
    /// Panics when directory creation fails.
    #[must_use]
    pub fn new(prefix: &str) -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("ewe_streams_{prefix}_{pid}_{id}"));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    /// Returns the directory path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestTempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Shared simulated clock and [`StreamHttpAdapter`] fixture.
pub struct AdapterHarness {
    /// Simulated clock injected into [`Ctx`].
    pub clock: Arc<SimulatedClock>,
    /// Context bundle carrying `clock`.
    pub ctx: Ctx,
    /// Authoritative stream service.
    pub service: Arc<DurableService<DurableStream>>,
    /// Transport-neutral HTTP adapter under test.
    pub adapter: StreamHttpAdapter,
}

impl AdapterHarness {
    /// Builds a new [`AdapterHarness`] over [`MemoryVfs`] with `config`.
    #[must_use]
    pub fn with_config(config: StreamServerConfig) -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::fixed(clock_dyn);
        let vfs = Arc::new(MemoryVfs::new());
        let store = DurableStream::with_ctx(vfs, &ctx);
        let service = Arc::new(DurableService::with_limits(store, config.limits));
        let adapter = StreamHttpAdapter::new(service.clone(), ctx.fork(), config);
        Self {
            clock,
            ctx,
            service,
            adapter,
        }
    }

    /// Builds a new [`AdapterHarness`] with default limits and `route_prefix`.
    #[must_use]
    pub fn with_route_prefix(route_prefix: &str) -> Self {
        Self::with_config(StreamServerConfig::default().with_route_prefix(route_prefix))
    }

    /// Builds a new [`AdapterHarness`] with a custom `max_body_bytes` cap.
    #[must_use]
    pub fn with_max_body_bytes(max_body_bytes: usize) -> Self {
        let limits = DurableLimits::default().with_max_body_bytes(max_body_bytes);
        Self::with_config(StreamServerConfig::default().with_limits(limits))
    }

    /// Dispatches one HTTP request through [`StreamHttpAdapter`].
    pub async fn request(
        &self,
        method: &str,
        path: &str,
        query: Option<&str>,
        headers: Vec<(&str, &str)>,
        body: Vec<u8>,
    ) -> StreamHttpResponse {
        let req = StreamHttpRequest {
            method: method.to_owned(),
            path: path.to_owned(),
            query: query.map(str::to_owned),
            headers: headers
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
            body,
        };
        self.adapter.handle_request(req).await
    }
}

/// Reads all bytes from `stream_name` via `ConnectRPC` at `base_url`.
///
/// # Panics
///
/// Panics when client construction or the RPC call fails.
pub async fn connectrpc_read_bytes(base_url: &str, stream_name: &str) -> Vec<u8> {
    let client_net = HttpClientBuilder::new().build();
    let transport: Arc<dyn Transport> = Arc::new(H1Transport::new(client_net));
    let client =
        DurableStreamServiceClient::new(transport, base_url, ClientOptions::new().with_connect())
            .expect("build ConnectRPC stream client");
    let ctx = RpcCtx::client(Ctx::host()).with_deadline(Duration::from_secs(30));
    let req = pb::ReadRequest {
        name: stream_name.to_owned(),
        offset: Some(String::from("-1")),
        ..Default::default()
    };
    let resp = client
        .read(ctx, Request::new(req))
        .await
        .expect("ConnectRPC Read succeeds");
    resp.msg
        .chunks
        .into_iter()
        .flat_map(|chunk| chunk.data)
        .collect()
}

/// Minimal WebSocket (WS) client helper for Durable Streams JSON frames.
pub struct StreamWsTestClient {
    client: WebSocketClient,
    delivery: MessageDelivery,
    next_id: u64,
}

impl StreamWsTestClient {
    /// Connects to the WebSocket path on `addr`.
    ///
    /// # Panics
    ///
    /// Panics when the WebSocket handshake fails.
    #[must_use]
    pub fn connect(addr: SocketAddr, ws_path: &str) -> Self {
        let url = format!("ws://127.0.0.1:{}{}", addr.port(), ws_path);
        let (client, delivery) = WebSocketClient::connect(
            SystemDnsResolver,
            url,
            Duration::from_secs(10),
            Duration::from_millis(10),
        )
        .expect("connect Durable Streams WebSocket");
        Self {
            client,
            delivery,
            next_id: 1,
        }
    }

    /// Appends `data` with `content_type` to `stream_name` and returns the JSON reply.
    ///
    /// # Panics
    ///
    /// Panics when sending or receiving the WebSocket frame fails.
    pub fn append(&mut self, stream_name: &str, content_type: &str, data: &[u8]) -> Value {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let encoded = base64::engine::general_purpose::STANDARD.encode(data);
        let payload = json!({
            "id": id,
            "op": "append",
            "stream": stream_name,
            "content_type": content_type,
            "data": encoded,
        });
        self.delivery
            .send(WebSocketMessage::Text(payload.to_string()))
            .expect("send WebSocket append frame");
        loop {
            for event in self.client.messages() {
                match event.expect("receive WebSocket event") {
                    WebSocketEvent::Skip => {}
                    WebSocketEvent::Message(WebSocketMessage::Text(text)) => {
                        let reply: Value =
                            serde_json::from_str(&text).expect("decode JSON WebSocket reply");
                        if reply["id"].as_u64() == Some(id) {
                            return reply;
                        }
                    }
                    WebSocketEvent::Message(other) => {
                        panic!("unexpected WebSocket frame: {other:?}");
                    }
                }
            }
        }
    }
}
