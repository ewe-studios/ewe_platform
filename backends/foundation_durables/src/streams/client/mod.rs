//! Unified Durable Streams client builder and WebAssembly (Wasm) transports.

use crate::streams::core::{
    ClientConfig, ClientTransport, DurableClient, DynamicHeaders, RetryPolicy,
};
use foundation_context::Ctx;
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
use core::time::Duration;

#[cfg(any(
    all(target_family = "wasm", feature = "wasm-client"),
    all(target_family = "wasm", feature = "worker")
))]
use foundation_core::durable::streams::client::{
    ClientFuture, ClientRequest, ClientResponse, SseOpen,
};

/// Default native HTTP connect timeout (10 seconds).
#[cfg(not(target_family = "wasm"))]
pub const DEFAULT_NATIVE_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Default native HTTP read timeout (60 seconds).
#[cfg(not(target_family = "wasm"))]
pub const DEFAULT_NATIVE_READ_TIMEOUT: Duration = Duration::from_secs(60);

/// Browser and Cloudflare Worker Fetch transport implementing [`ClientTransport`].
#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct WasmFetchStreamTransport;

#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
impl WasmFetchStreamTransport {
    /// Creates a new [`WasmFetchStreamTransport`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
impl ClientTransport for WasmFetchStreamTransport {
    fn send(&self, _request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        todo!("Story 11 Step 2")
    }

    fn open_sse(&self, _request: ClientRequest) -> ClientFuture<'_, SseOpen> {
        todo!("Story 11 Step 2")
    }
}

/// Cloudflare Durable Object (DO) stub transport implementing [`ClientTransport`].
#[cfg(all(target_family = "wasm", feature = "worker"))]
pub struct StubStreamTransport {
    stub: foundation_compact::SendWrapper<worker::Stub>,
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
impl StubStreamTransport {
    /// Wraps a `worker::Stub` as a [`ClientTransport`].
    #[must_use]
    pub fn new(stub: worker::Stub) -> Self {
        Self {
            stub: foundation_compact::SendWrapper::new(stub),
        }
    }
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
impl ClientTransport for StubStreamTransport {
    fn send(&self, _request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        let _ = &self.stub;
        todo!("Story 11 Step 2")
    }

    fn open_sse(&self, _request: ClientRequest) -> ClientFuture<'_, SseOpen> {
        let _ = &self.stub;
        todo!("Story 11 Step 2")
    }
}

/// Fluent builder for [`DurableClient`] across native, browser WebAssembly, and Cloudflare Workers.
pub struct StreamClientBuilder {
    streams_url: String,
    default_headers: Vec<(String, String)>,
    dynamic_headers: Option<Arc<dyn DynamicHeaders>>,
    retry_policy: RetryPolicy,
    ctx: Option<Ctx>,
    #[cfg(not(target_family = "wasm"))]
    connect_timeout: Duration,
    #[cfg(not(target_family = "wasm"))]
    read_timeout: Duration,
    transport: Option<Arc<dyn ClientTransport>>,
}

impl StreamClientBuilder {
    /// Creates a builder targeting `streams_url` (for example `"http://127.0.0.1:4437/v1/streams"`).
    #[must_use]
    pub fn new(streams_url: impl Into<String>) -> Self {
        Self {
            streams_url: streams_url.into(),
            default_headers: Vec::new(),
            dynamic_headers: None,
            retry_policy: RetryPolicy::default(),
            ctx: None,
            #[cfg(not(target_family = "wasm"))]
            connect_timeout: DEFAULT_NATIVE_CONNECT_TIMEOUT,
            #[cfg(not(target_family = "wasm"))]
            read_timeout: DEFAULT_NATIVE_READ_TIMEOUT,
            transport: None,
        }
    }

    /// Adds a default header sent on every request.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.push((name.into(), value.into()));
        self
    }

    /// Attaches dynamic per-attempt headers and query parameters.
    #[must_use]
    pub fn with_dynamic_headers(mut self, headers: Arc<dyn DynamicHeaders>) -> Self {
        self.dynamic_headers = Some(headers);
        self
    }

    /// Overrides the client [`RetryPolicy`].
    #[must_use]
    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = policy;
        self
    }

    /// Overrides the runtime [`Ctx`] (clock and entropy).
    #[must_use]
    pub fn with_ctx(mut self, ctx: Ctx) -> Self {
        self.ctx = Some(ctx);
        self
    }

    /// Overrides native HTTP connect and read timeouts.
    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub const fn with_timeouts(mut self, connect: Duration, read: Duration) -> Self {
        self.connect_timeout = connect;
        self.read_timeout = read;
        self
    }

    /// Injects an explicit [`ClientTransport`] instead of the platform default.
    #[must_use]
    pub fn with_transport(mut self, transport: Arc<dyn ClientTransport>) -> Self {
        self.transport = Some(transport);
        self
    }

    /// Creates a builder wired to a Cloudflare Durable Object stub via [`StubStreamTransport`].
    #[cfg(all(target_family = "wasm", feature = "worker"))]
    #[must_use]
    pub fn from_do_stub(stub: worker::Stub, streams_url: impl Into<String>) -> Self {
        Self::new(streams_url).with_transport(Arc::new(StubStreamTransport::new(stub)))
    }

    /// Builds the configured [`DurableClient`].
    #[must_use]
    pub fn build(self) -> DurableClient {
        let transport: Arc<dyn ClientTransport> = match self.transport {
            Some(transport) => transport,
            None => default_transport(
                #[cfg(not(target_family = "wasm"))]
                self.connect_timeout,
                #[cfg(not(target_family = "wasm"))]
                self.read_timeout,
            ),
        };
        let config = ClientConfig {
            base_url: self.streams_url,
            default_headers: self.default_headers,
        };
        let mut client = DurableClient::new(transport, config).with_retry_policy(self.retry_policy);
        if let Some(ctx) = self.ctx {
            client = client.with_ctx(ctx);
        }
        if let Some(dynamic) = self.dynamic_headers {
            client = client.with_dynamic_headers(dynamic);
        }
        client
    }
}

#[cfg(not(target_family = "wasm"))]
fn default_transport(connect: Duration, read: Duration) -> Arc<dyn ClientTransport> {
    Arc::new(foundation_netio::native::durable::NetioTransport::with_timeouts(connect, read))
}

#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
fn default_transport() -> Arc<dyn ClientTransport> {
    Arc::new(WasmFetchStreamTransport::new())
}

#[cfg(all(target_family = "wasm", not(feature = "wasm-client")))]
fn default_transport() -> Arc<dyn ClientTransport> {
    todo!("Story 11 Step 2: supply a transport with with_transport or enable wasm-client")
}
