//! Shared test infrastructure for `foundation_durables::streams` acceptance specifications.

#![allow(dead_code)]

use base64::Engine as _;
use core::pin::Pin;
use core::time::Duration;
use foundation_connectrpc::shared::durable::proto::v1 as pb;
use foundation_connectrpc::shared::durable::proto::v1::durable_stream_service::DurableStreamServiceClient;
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx, Transport};
use foundation_context::{Clock, Ctx, MonotonicClock};
use foundation_core::valtron::{self, SimulatedClock, StreamIteratorExt};
use foundation_durables::streams::core::{
    DurableLimits, DurableService, DurableStream, MemoryVfs, StreamHttpAdapter, StreamHttpRequest,
    StreamHttpResponse, StreamServerConfig,
};
use foundation_netio::shared::client::SystemDnsResolver;
use foundation_netio::websocket::{
    MessageDelivery, Reconnect, WebSocketClient, WebSocketError, WebSocketMessage,
};
use foundation_netio::HttpClientBuilder;
use futures_util::StreamExt;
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
    let client_net = HttpClientBuilder::new()
        .read_timeout(Duration::from_secs(30))
        .build();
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

type BoxedWsMsgStream =
    Pin<Box<dyn futures_util::Stream<Item = Result<WebSocketMessage, WebSocketError>> + Send>>;

/// Minimal WebSocket (WS) client helper for Durable Streams JSON frames.
pub struct StreamWsTestClient {
    stream: BoxedWsMsgStream,
    delivery: MessageDelivery,
    next_id: u64,
}

impl StreamWsTestClient {
    /// Connects to the WebSocket path on `addr`.
    ///
    /// # Panics
    ///
    /// Panics when the WebSocket handshake or task scheduling fails.
    #[must_use]
    pub fn connect(addr: SocketAddr, ws_path: &str) -> Self {
        let url = format!("ws://127.0.0.1:{}{}", addr.port(), ws_path);
        let (task, delivery) = WebSocketClient::connect_parts(
            SystemDnsResolver,
            url,
            Reconnect::No,
            Duration::from_secs(10),
            Duration::from_millis(10),
        )
        .expect("build Durable Streams WebSocket task");
        // Bridge the Valtron stream with `into_next_stream()` so `.await` parks
        // asynchronously instead of blocking a Valtron worker thread.
        let driven = valtron::execute(task, None).expect("schedule Durable Streams WebSocket task");
        let stream: BoxedWsMsgStream = Box::pin(driven.into_next_stream());
        Self {
            stream,
            delivery,
            next_id: 1,
        }
    }

    /// Appends `data` with `content_type` to `stream_name` and returns the JSON reply.
    ///
    /// # Panics
    ///
    /// Panics when sending or receiving the WebSocket frame fails or times out.
    pub async fn append(&mut self, stream_name: &str, content_type: &str, data: &[u8]) -> Value {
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

        let wall_ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
        let timeout = valtron::sleep_async(Duration::from_secs(15), &wall_ctx);
        futures_util::pin_mut!(timeout);

        loop {
            let next_msg = self.stream.next();
            futures_util::pin_mut!(next_msg);
            match futures_util::future::select(next_msg, timeout.as_mut()).await {
                futures_util::future::Either::Left((Some(Ok(WebSocketMessage::ConnectionEstablished)), _)) => {}
                futures_util::future::Either::Left((Some(Ok(WebSocketMessage::Text(text))), _)) => {
                    let reply: Value =
                        serde_json::from_str(&text).expect("decode JSON WebSocket reply");
                    if reply["id"].as_u64() == Some(id) {
                        return reply;
                    }
                }
                futures_util::future::Either::Left((Some(Ok(other)), _)) => {
                    panic!("unexpected WebSocket frame: {other:?}");
                }
                futures_util::future::Either::Left((Some(Err(err)), _)) => {
                    panic!("receive WebSocket event failed: {err:?}");
                }
                futures_util::future::Either::Left((None, _)) => {
                    panic!("WebSocket stream closed before reply for id {id}");
                }
                futures_util::future::Either::Right(((), _)) => {
                    panic!("timed out waiting for WebSocket reply for id {id}");
                }
            }
        }
    }

    /// Sends a close frame and drops the WebSocket client so the server drains promptly.
    pub fn close(self) {
        let _ = self.delivery.send(WebSocketMessage::Close(1000, String::new()));
        drop(self);
    }
}
