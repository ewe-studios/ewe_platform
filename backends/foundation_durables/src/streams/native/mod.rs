//! Native multi-protocol Durable Streams server host.
//!
//! Mounts `DurableHandler`, `DurableWsHandler`, and `ConnectRpcAdapter` over one shared
//! [`DurableService`].

pub use crate::promises::native::NativeProtocolMode;

use crate::streams::core::{
    DurableLimits, DurableService, DurableStream, DurableStreamVfs, MemoryVfs, SqlExecutor, SqlVfs,
    StreamBackendKind, StreamHostError, StreamServerConfig,
};
use foundation_context::Ctx;
use foundation_http::native::durable::DurableHttpConfig;
use foundation_http::native::durable_ws::DurableWsConfig;
use foundation_http::ShutdownSignal;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Listener and protocol configuration for [`NativeStreamServer`].
#[derive(Clone, Debug)]
pub struct NativeStreamServerConfig {
    /// Bind address for Transmission Control Protocol (TCP) listeners.
    pub bind_addr: SocketAddr,
    /// Optional bind address for the User Datagram Protocol (UDP) HTTP/3 listener.
    #[cfg(feature = "h3")]
    pub udp_bind_addr: Option<SocketAddr>,
    /// Privacy-Enhanced Mail (PEM) Transport Layer Security (TLS) certificate chain for HTTP/3.
    #[cfg(feature = "h3")]
    pub tls_cert_pem: Option<Vec<u8>>,
    /// PEM-encoded TLS private key for HTTP/3.
    #[cfg(feature = "h3")]
    pub tls_key_pem: Option<Vec<u8>>,
    /// Protocol listener mode (`Http1`, `Http2`, `Both`, or `Http3` / `Any` with `h3`).
    pub protocol: NativeProtocolMode,
    /// Shared stream server configuration.
    pub stream: StreamServerConfig,
    /// Native HTTP adapter discard limits.
    pub http: DurableHttpConfig,
    /// Native WebSocket (WS) adapter frame limits.
    pub ws: DurableWsConfig,
}

impl Default for NativeStreamServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            #[cfg(feature = "h3")]
            udp_bind_addr: None,
            #[cfg(feature = "h3")]
            tls_cert_pem: None,
            #[cfg(feature = "h3")]
            tls_key_pem: None,
            protocol: NativeProtocolMode::Http1,
            stream: StreamServerConfig::default(),
            http: DurableHttpConfig::default(),
            ws: DurableWsConfig::default(),
        }
    }
}

impl NativeStreamServerConfig {
    /// Validates listener and stream settings before binding sockets.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError::InvalidConfig`] when stream or HTTP/3 TLS settings are invalid.
    pub fn validate(&self) -> Result<(), StreamHostError> {
        self.stream.validate()?;
        #[cfg(feature = "h3")]
        if matches!(
            self.protocol,
            NativeProtocolMode::Http3 | NativeProtocolMode::Any
        ) && (self.tls_cert_pem.is_none() || self.tls_key_pem.is_none())
        {
            return Err(StreamHostError::InvalidConfig(String::from(
                "HTTP/3 requires tls_cert_pem and tls_key_pem",
            )));
        }
        Ok(())
    }
}

/// Entry point for starting a native Durable Streams server.
pub struct NativeStreamServer;

impl NativeStreamServer {
    /// Creates a [`NativeStreamServerBuilder`] bound to `127.0.0.1:0` with [`MemoryVfs`].
    #[must_use]
    pub fn builder() -> NativeStreamServerBuilder {
        NativeStreamServerBuilder::new()
    }

    /// Starts listeners backed by an existing `service` and `config`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when configuration validation, socket binding, or startup fails.
    #[allow(clippy::needless_pass_by_value)]
    pub fn start(
        _service: Arc<DurableService<DurableStream>>,
        _backend_kind: StreamBackendKind,
        _ctx: Ctx,
        config: NativeStreamServerConfig,
    ) -> Result<NativeStreamServerHandle, StreamHostError> {
        config.validate()?;
        todo!("Story 11 Step 2")
    }
}

/// Fluent builder for [`NativeStreamServer`].
pub struct NativeStreamServerBuilder {
    config: NativeStreamServerConfig,
    ctx: Option<Ctx>,
    vfs: Arc<dyn DurableStreamVfs>,
    backend_kind: StreamBackendKind,
}

impl Default for NativeStreamServerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeStreamServerBuilder {
    /// Creates a builder bound to `127.0.0.1:0` with [`MemoryVfs`] and `NativeProtocolMode::Http1`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: NativeStreamServerConfig::default(),
            ctx: None,
            vfs: Arc::new(MemoryVfs::new()),
            backend_kind: StreamBackendKind::Memory,
        }
    }

    /// Sets the TCP bind address.
    #[must_use]
    pub const fn with_bind_addr(mut self, addr: SocketAddr) -> Self {
        self.config.bind_addr = addr;
        self
    }

    /// Sets the protocol listener mode.
    #[must_use]
    pub const fn with_protocol(mut self, protocol: NativeProtocolMode) -> Self {
        self.config.protocol = protocol;
        self
    }

    /// Sets the injected runtime [`Ctx`].
    #[must_use]
    pub fn with_ctx(mut self, ctx: Ctx) -> Self {
        self.ctx = Some(ctx);
        self
    }

    /// Replaces the shared [`StreamServerConfig`].
    #[must_use]
    pub fn with_stream_config(mut self, config: StreamServerConfig) -> Self {
        self.config.stream = config;
        self
    }

    /// Replaces [`DurableLimits`] inside the stream configuration.
    #[must_use]
    pub fn with_limits(mut self, limits: DurableLimits) -> Self {
        self.config.stream.limits = limits;
        self
    }

    /// Replaces the native [`DurableHttpConfig`].
    #[must_use]
    pub const fn with_http_config(mut self, config: DurableHttpConfig) -> Self {
        self.config.http = config;
        self
    }

    /// Replaces the native [`DurableWsConfig`].
    #[must_use]
    pub const fn with_ws_config(mut self, config: DurableWsConfig) -> Self {
        self.config.ws = config;
        self
    }

    /// Selects a fresh in-memory [`MemoryVfs`].
    #[must_use]
    pub fn with_memory_vfs(mut self) -> Self {
        self.vfs = Arc::new(MemoryVfs::new());
        self.backend_kind = StreamBackendKind::Memory;
        self
    }

    /// Selects a custom [`DurableStreamVfs`] implementation.
    #[must_use]
    pub fn with_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>, kind: StreamBackendKind) -> Self {
        self.vfs = vfs;
        self.backend_kind = kind;
        self
    }

    /// Selects a [`SqlVfs`] backed by any [`SqlExecutor`].
    #[must_use]
    pub fn with_sql_vfs<E: SqlExecutor + 'static>(mut self, vfs: SqlVfs<E>) -> Self {
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::Sql;
        self
    }

    /// Opens or creates a local [`foundation_nativeapis::native::vfs::durable_file::FileVfs`] at `root`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError::Storage`] when the directory cannot be created or opened.
    #[cfg(feature = "native-file-vfs")]
    pub fn with_file_vfs(
        mut self,
        root: impl AsRef<std::path::Path>,
    ) -> Result<Self, StreamHostError> {
        let vfs = foundation_nativeapis::native::vfs::durable_file::FileVfs::new(root)
            .map_err(|err| StreamHostError::Storage(err.to_string()))?;
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::File;
        Ok(self)
    }

    /// Selects an Amazon S3 [`foundation_nativeapis::native::vfs::s3::S3Vfs`].
    #[cfg(feature = "native-object-vfs")]
    #[must_use]
    pub fn with_s3_vfs(mut self, vfs: foundation_nativeapis::native::vfs::s3::S3Vfs) -> Self {
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::S3;
        self
    }

    /// Selects a Cloudflare R2 [`foundation_nativeapis::native::vfs::r2::R2Vfs`].
    #[cfg(feature = "native-object-vfs")]
    #[must_use]
    pub fn with_r2_vfs(mut self, vfs: foundation_nativeapis::native::vfs::r2::R2Vfs) -> Self {
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::R2;
        self
    }

    /// Starts the configured native server and returns its running handle.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when configuration validation, socket binding, or startup fails.
    pub fn start(self) -> Result<NativeStreamServerHandle, StreamHostError> {
        let ctx = self.ctx.unwrap_or_else(Ctx::host);
        let store = DurableStream::with_ctx(self.vfs, &ctx);
        let service = Arc::new(DurableService::with_limits(
            store,
            self.config.stream.limits,
        ));
        NativeStreamServer::start(service, self.backend_kind, ctx, self.config)
    }
}

/// Running handle returned by [`NativeStreamServerBuilder::start`] and [`NativeStreamServer::start`].
pub struct NativeStreamServerHandle {
    tcp_addr: SocketAddr,
    #[cfg(feature = "h3")]
    udp_addr: Option<SocketAddr>,
    route_prefix: String,
    backend_kind: StreamBackendKind,
    service: Arc<DurableService<DurableStream>>,
    shutdown: Arc<ShutdownSignal>,
    threads: Vec<JoinHandle<()>>,
}

impl NativeStreamServerHandle {
    /// Returns the bound TCP listener address.
    #[must_use]
    pub const fn tcp_addr(&self) -> SocketAddr {
        self.tcp_addr
    }

    /// Returns the bound UDP HTTP/3 listener address when HTTP/3 is active.
    #[cfg(feature = "h3")]
    #[must_use]
    pub const fn udp_addr(&self) -> Option<SocketAddr> {
        self.udp_addr
    }

    /// Returns the server root Uniform Resource Locator (URL) (`"http://<addr>"`) used by `ConnectRPC` clients.
    #[must_use]
    pub fn base_url(&self) -> String {
        format!("http://{}", self.tcp_addr)
    }

    /// Returns the stream route base URL (`"http://<addr><route_prefix>"`) used by [`crate::streams::client::StreamClientBuilder`].
    #[must_use]
    pub fn streams_url(&self) -> String {
        let prefix = self.route_prefix.trim_end_matches('/');
        format!("http://{}{}", self.tcp_addr, prefix)
    }

    /// Returns the active [`StreamBackendKind`].
    #[must_use]
    pub const fn backend_kind(&self) -> StreamBackendKind {
        self.backend_kind
    }

    /// Returns the shared [`DurableService`].
    #[must_use]
    pub const fn service(&self) -> &Arc<DurableService<DurableStream>> {
        &self.service
    }

    /// Signals all listeners to stop and joins background server threads.
    pub fn shutdown(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        self.shutdown.turn_on();
        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for NativeStreamServerHandle {
    fn drop(&mut self) {
        self.stop_inner();
    }
}
