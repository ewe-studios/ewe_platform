//! Connection management for HTTP client.
//!
//! This module provides URL parsing and TCP/TLS connection establishment.

use crate::http::pool::ConnectionPool;
use crate::native::connection::Connector;
use crate::shared::client::SystemDnsResolver;
use foundation_context::Ctx;
use std::io::Read;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use crate::netcap::{Connection, RawStream};
use crate::shared::client::dns::{resolve_blocking, DnsResolver};
use crate::shared::http::HttpClientError;
use foundation_core::io::ioutils::SharedByteBufferStream;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use crate::netcap::ssl::SSLConnector;

pub use foundation_core::url::{Scheme, Uri};

/// HTTP client connection wrapping `netcap::RawStream`.
///
/// Provides automatic buffering, address tracking, and convenient Read/Write traits
/// over plain TCP or TLS connections.
#[derive(Debug, Clone)]
pub struct HttpClientConnection {
    pub stream: SharedByteBufferStream<RawStream>,
    host: String,
    port: u16,
}

impl DerefMut for HttpClientConnection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.stream
    }
}

impl HttpClientConnection {
    /// Drain any remaining data from a stream before returning it to the pool.
    ///
    /// This ensures the connection is in a clean state for reuse. After no-body
    /// responses (204, 205, HEAD), the HTTP reader may leave unread bytes or
    /// intermediate state in the underlying `SharedByteBufferStream`. Draining
    /// consumes any remaining buffered data and resets the stream position.
    ///
    /// # Arguments
    ///
    /// * `stream` - The stream to drain
    #[tracing::instrument(skip(self))]
    pub fn drain_stream(&mut self) {
        tracing::trace!("drain_stream: starting to drain connection");

        // Read any remaining buffered data into a small buffer
        // This ensures the HTTP response reader state machine is fully consumed
        let mut drain_buf = [0u8; 1024];
        let mut total_drained: usize = 0;
        let mut iterations: u32 = 0;

        loop {
            iterations += 1;
            tracing::trace!(
                "drain_stream: iteration {}, total_drained={}",
                iterations,
                total_drained
            );

            match self.stream.read(&mut drain_buf) {
                Ok(0) => {
                    tracing::trace!(
                        "drain_stream: EOF reached after {} iterations, {} bytes drained",
                        iterations,
                        total_drained
                    );
                    break; // EOF - stream fully drained
                }
                Ok(n) => {
                    total_drained += n;
                    tracing::trace!("drain_stream: read {} bytes (total: {})", n, total_drained);
                    // More data read, keep draining
                }
                Err(e) => {
                    tracing::trace!(
                        "drain_stream: read error after {} iterations: {:?}",
                        iterations,
                        e
                    );
                    break; // Read error - stop draining to avoid blocking
                }
            }
        }

        tracing::trace!(
            "drain_stream: completed - drained {} bytes in {} iterations",
            total_drained,
            iterations
        );
    }
}

impl Deref for HttpClientConnection {
    type Target = SharedByteBufferStream<RawStream>;

    fn deref(&self) -> &Self::Target {
        &self.stream
    }
}

impl HttpClientConnection {
    /// Establishes a connection to the given URL.
    ///
    /// # Type Parameters
    ///
    /// * `R` - DNS resolver type implementing `DnsResolver` trait
    ///
    /// # Arguments
    ///
    /// * `url` - Parsed URL to connect to
    /// * `resolver` - DNS resolver for hostname resolution
    /// * `timeout` - Optional connection timeout
    ///
    /// # Returns
    ///
    /// An established `HttpClientConnection` with automatic buffering.
    ///
    /// # Errors
    ///
    /// Returns errors for:
    /// - DNS resolution failures
    /// - TCP connection failures
    /// - TLS handshake failures
    /// - Connection timeout
    pub fn connect<R: DnsResolver>(
        url: &Uri,
        resolver: &R,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        Self::connect_with_tls_config(url, resolver, timeout, None, ctx)
    }

    /// Connect to a URL with a custom TLS connector.
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientError`] for DNS, TCP, TLS, or timeout failures.
    pub fn connect_with_tls_config<R: DnsResolver>(
        url: &Uri,
        resolver: &R,
        timeout: Option<Duration>,
        tls_connector: Option<&SSLConnector>,
        ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        // Get host as string (required for DNS resolution)
        let host = url
            .host_str()
            .ok_or_else(|| HttpClientError::InvalidUrl("Missing host".to_string()))?;

        // Get port (with default from scheme)
        let port = url.port_or_default();

        // Step 1: Resolve DNS
        let addrs = resolve_blocking(resolver, &host, port)?;

        if addrs.is_empty() {
            return Err(HttpClientError::ConnectionFailed(format!(
                "No addresses resolved for {host}"
            )));
        }

        // Step 2: Try connecting to each resolved address
        let mut last_error = None;

        for addr in addrs {
            let conn_result = if let Some(timeout_duration) = timeout {
                Connection::with_timeout(addr, timeout_duration, ctx)
            } else {
                Connection::without_timeout(addr, ctx)
            };

            match conn_result {
                Ok(connection) => {
                    // Step 3: Upgrade to TLS if HTTPS or WSS, or create plain RawStream
                    if url.scheme().is_https() || url.scheme().is_wss() {
                        return Self::upgrade_to_tls_with_config(
                            connection,
                            &host,
                            port,
                            timeout,
                            tls_connector,
                            ctx,
                        );
                    }
                    // Create plain RawStream from Connection (for http:// and ws://)
                    let stream = SharedByteBufferStream::rwrite(
                        RawStream::from_connection(connection)
                            .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?,
                    );
                    return Ok(Self { stream, host, port });
                }
                Err(e) => {
                    last_error = Some(e);
                }
            }
        }

        // All connection attempts failed
        if let Some(err) = last_error {
            if err.to_string().contains("timeout") || err.to_string().contains("timed out") {
                return Err(HttpClientError::ConnectionTimeout(format!(
                    "Connection to {host}:{port} timed out"
                )));
            }
            return Err(HttpClientError::ConnectionFailed(err.to_string()));
        }

        Err(HttpClientError::ConnectionFailed(format!(
            "Failed to connect to {host}:{port}"
        )))
    }

    #[cfg(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    ))]
    fn upgrade_to_tls(
        connection: Connection,
        host: &str,
        port: u16,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        Self::upgrade_to_tls_with_config(connection, host, port, timeout, None, ctx)
    }

    #[cfg(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    ))]
    fn upgrade_to_tls_with_config(
        connection: Connection,
        host: &str,
        port: u16,
        timeout: Option<Duration>,
        tls_connector: Option<&SSLConnector>,
        ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        let default_connector;
        let connector = if let Some(c) = tls_connector {
            c
        } else {
            default_connector = SSLConnector::new();
            &default_connector
        };
        // Finish the handshake here: this constructor is synchronous, and the
        // caller reads and writes the stream next.
        let (tls_stream, _addr) = connector
            .from_tcp_stream_complete(host.to_string(), connection, timeout, ctx)
            .map_err(|e: Box<dyn std::error::Error + Send + Sync>| {
                HttpClientError::TlsHandshakeFailed(e.to_string())
            })?;

        // Create RawStream from ClientSSLStream (which is the return type from from_tcp_stream)
        let stream = SharedByteBufferStream::rwrite(
            RawStream::from_client_tls(tls_stream)
                .map_err(|e| HttpClientError::TlsHandshakeFailed(e.to_string()))?,
        );

        Ok(Self {
            stream,
            host: host.into(),
            port,
        })
    }

    #[cfg(not(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    )))]
    #[allow(
        dead_code,
        reason = "the no-TLS twin of the TLS function; a caller that needs TLS gets NotSupported at run time"
    )]
    fn upgrade_to_tls(
        _connection: Connection,
        _host: &str,
        _port: u16,
        _timeout: Option<Duration>,
        _ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    #[cfg(not(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    )))]
    fn upgrade_to_tls_with_config(
        _connection: Connection,
        _host: &str,
        _port: u16,
        _timeout: Option<Duration>,
        _tls_connector: Option<&SSLConnector>,
        _ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    /// Returns a reference to the underlying stream.
    #[must_use]
    pub fn stream(&self) -> &SharedByteBufferStream<RawStream> {
        &self.stream
    }

    /// Returns a mutable reference to the underlying stream.
    pub fn stream_mut(&mut self) -> &mut SharedByteBufferStream<RawStream> {
        &mut self.stream
    }

    // Clone and return the underlying SharedByteBufferStream.
    // This method consumes the HttpClientConnection to avoid borrowing issues,
    // allowing callers to move the connection in and obtain a cloned handle
    // to the same underlying stream for independent use.
    #[must_use]
    pub fn clone_stream(&self) -> SharedByteBufferStream<RawStream> {
        self.stream.clone()
    }

    /// Wrap an already-connected stream for `host:port`.
    ///
    /// WHY: the non-blocking connect and TLS handshake path (feature 04) builds
    /// the `RawStream` itself and needs a public way to turn it into an
    /// `HttpClientConnection` without going through the blocking `connect`.
    #[must_use]
    pub fn from_stream(stream: SharedByteBufferStream<RawStream>, host: String, port: u16) -> Self {
        Self { stream, host, port }
    }

    /// Register a wake callback fired when this connection becomes readable.
    ///
    /// Returns `true` if the transport supports readiness wakeups (the `WireGuard`
    /// overlay), `false` for blocking transports. A reader task that hits
    /// `WouldBlock` uses the result to choose between parking
    /// (`TaskStatus::Depends`) and failing. Registers on the same underlying
    /// `RawStream` the reader reads from (clones share it via `Arc`).
    #[must_use]
    // Public API: `ConnWaker` is handed over by value by callers; changing to a
    // reference would break the crate's public API surface.
    #[allow(clippy::needless_pass_by_value)]
    pub fn register_read_waker(&self, waker: crate::native::connection::ConnWaker) -> bool {
        self.stream
            .with_inner_ref(|raw: &RawStream| raw.register_read_waker(waker.clone()))
    }

    /// Whether this connection can run non-blocking with readiness parking.
    #[must_use]
    pub fn supports_nonblocking_io(&self) -> bool {
        self.stream
            .with_inner_ref(RawStream::supports_nonblocking_io)
    }

    /// Switch the socket's blocking mode.
    ///
    /// # Errors
    /// The socket's error, or `Unsupported` for a transport that cannot be driven
    /// non-blocking.
    pub fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        self.stream
            .with_inner_ref(|raw: &RawStream| raw.set_nonblocking(nonblocking))
    }

    /// Shut the transport down.
    ///
    /// A parked reader wakes with EOF, so a task can stop without waiting for
    /// the next server event (issue #1345). A TLS transport returns `Ok(())`
    /// without a direct shutdown; its reader still stops on its next poll,
    /// which the server's next write makes ready.
    ///
    /// # Errors
    /// The socket's error.
    pub fn shutdown(&self, how: std::net::Shutdown) -> std::io::Result<()> {
        self.stream
            .with_inner_ref(|raw: &RawStream| raw.shutdown(how))
    }

    /// Whether the socket is in non-blocking mode right now.
    ///
    /// # Errors
    /// The socket's error.
    pub fn is_nonblocking(&self) -> std::io::Result<bool> {
        self.stream.with_inner_ref(RawStream::is_nonblocking)
    }

    /// The readiness signal to park on after a `WouldBlock`, or `None` if this
    /// `WouldBlock` is terminal.
    ///
    /// A blocking socket's `WouldBlock` means its read timeout already elapsed, so
    /// there is nothing to wait for. The same holds for a transport that cannot
    /// report readiness. A socket whose mode cannot be read is treated as
    /// blocking, and that error is logged.
    #[must_use]
    pub fn park_readiness(
        &self,
        interest: crate::native::readiness::IoInterest,
    ) -> Option<foundation_core::valtron::EventReadinessPtr> {
        match self.is_nonblocking() {
            Ok(true) => self.readiness(interest),
            Ok(false) => None,
            Err(err) => {
                tracing::error!(
                    ?err,
                    "cannot read socket mode; treating WouldBlock as terminal"
                );
                None
            }
        }
    }

    /// A readiness signal for a task parked on this connection after `WouldBlock`.
    /// Shares the same `RawStream` the reader and writer use (clones share it).
    #[must_use]
    pub fn readiness(
        &self,
        interest: crate::native::readiness::IoInterest,
    ) -> Option<foundation_core::valtron::EventReadinessPtr> {
        self.stream
            .with_inner_ref(|raw: &RawStream| raw.readiness(interest))
    }

    /// Build the [`ReadWakeSource`](crate::shared::client::body_reader::ReadWakeSource)
    /// that wakes a `std::task::Waker` when this connection becomes readable
    /// (Feature 29 / Feature 03). See [`RawStream::read_wake_source`].
    #[must_use]
    pub fn read_wake_source(&self) -> Option<crate::shared::client::body_reader::ReadWakeSource> {
        self.stream.with_inner_ref(RawStream::read_wake_source)
    }

    /// Takes ownership of the underlying stream, consuming the connection.
    ///
    /// WHY: Allows transferring stream ownership to other components (e.g., `HttpResponseReader`)
    /// without lifetime issues.
    ///
    /// WHAT: Consumes the connection and returns the owned `RawStream`.
    ///
    /// # Returns
    ///
    /// The owned `RawStream` that was wrapped by this connection.
    #[must_use]
    pub fn take_stream(self) -> SharedByteBufferStream<RawStream> {
        self.stream
    }

    /// Establishes an HTTP connection to the given host and port.
    ///
    /// WHY: Proxy connections need to connect to host:port directly without URL parsing.
    ///
    /// WHAT: Creates a plain TCP connection for HTTP (no TLS).
    ///
    /// HOW: DNS resolution → TCP connection → wrap in `SharedByteBufferStream`.
    ///
    /// # Arguments
    ///
    /// * `host` - Hostname or IP address
    /// * `port` - Port number
    /// * `resolver` - DNS resolver for hostname resolution
    /// * `timeout` - Optional connection timeout
    ///
    /// # Returns
    ///
    /// An established `HttpClientConnection` with plain TCP connection.
    ///
    /// # Errors
    ///
    /// Returns errors for:
    /// - DNS resolution failures
    /// - TCP connection failures
    /// - Connection timeout
    pub fn connect_http_host_port<R: DnsResolver>(
        host: impl Into<String>,
        port: u16,
        resolver: &R,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        let host = host.into();

        // Step 1: Resolve DNS
        let addrs = resolve_blocking(resolver, &host, port)?;

        if addrs.is_empty() {
            return Err(HttpClientError::ConnectionFailed(format!(
                "No addresses resolved for {host}"
            )));
        }

        // Step 2: Try connecting to each resolved address
        let mut last_error = None;

        for addr in addrs {
            let conn_result = if let Some(timeout_duration) = timeout {
                Connection::with_timeout(addr, timeout_duration, ctx)
            } else {
                Connection::without_timeout(addr, ctx)
            };

            match conn_result {
                Ok(connection) => {
                    // Create plain RawStream from Connection (no TLS)
                    let stream = SharedByteBufferStream::rwrite(
                        RawStream::from_connection(connection)
                            .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?,
                    );
                    return Ok(Self { stream, host, port });
                }
                Err(e) => {
                    last_error = Some(e);
                }
            }
        }

        // All connection attempts failed
        if let Some(err) = last_error {
            if err.to_string().contains("timeout") || err.to_string().contains("timed out") {
                return Err(HttpClientError::ConnectionTimeout(format!(
                    "Connection to {host}:{port} timed out"
                )));
            }
            return Err(HttpClientError::ConnectionFailed(err.to_string()));
        }

        Err(HttpClientError::ConnectionFailed(format!(
            "Failed to connect to {host}:{port}"
        )))
    }

    /// Establishes an HTTPS connection to the given host and port.
    ///
    /// WHY: Proxy connections need to connect to host:port directly without URL parsing.
    ///
    /// WHAT: Creates a TLS connection for HTTPS.
    ///
    /// HOW: DNS resolution → TCP connection → TLS handshake → wrap in `SharedByteBufferStream`.
    ///
    /// # Arguments
    ///
    /// * `host` - Hostname or IP address
    /// * `port` - Port number
    /// * `resolver` - DNS resolver for hostname resolution
    /// * `timeout` - Optional connection timeout
    ///
    /// # Returns
    ///
    /// An established `HttpClientConnection` with TLS connection.
    ///
    /// # Errors
    ///
    /// Returns errors for:
    /// - DNS resolution failures
    /// - TCP connection failures
    /// - TLS handshake failures
    /// - Connection timeout
    #[cfg(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    ))]
    pub fn connect_https_host_port<R: DnsResolver>(
        host: impl Into<String>,
        port: u16,
        resolver: &R,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        let host = host.into();

        // Step 1: Resolve DNS
        let addrs = resolve_blocking(resolver, &host, port)?;

        if addrs.is_empty() {
            return Err(HttpClientError::ConnectionFailed(format!(
                "No addresses resolved for {host}"
            )));
        }

        // Step 2: Try connecting to each resolved address
        let mut last_error = None;

        for addr in addrs {
            let conn_result = if let Some(timeout_duration) = timeout {
                Connection::with_timeout(addr, timeout_duration, ctx)
            } else {
                Connection::without_timeout(addr, ctx)
            };

            match conn_result {
                Ok(connection) => {
                    // Upgrade to TLS
                    return Self::upgrade_to_tls(connection, &host, port, timeout, ctx);
                }
                Err(e) => {
                    last_error = Some(e);
                }
            }
        }

        // All connection attempts failed
        if let Some(err) = last_error {
            if err.to_string().contains("timeout") || err.to_string().contains("timed out") {
                return Err(HttpClientError::ConnectionTimeout(format!(
                    "Connection to {host}:{port} timed out"
                )));
            }
            return Err(HttpClientError::ConnectionFailed(err.to_string()));
        }

        Err(HttpClientError::ConnectionFailed(format!(
            "Failed to connect to {host}:{port}"
        )))
    }

    /// Connect to an HTTPS server without an enabled TLS backend.
    ///
    /// # Errors
    /// Returns `HttpClientError::NotSupported` because TLS is disabled.
    #[cfg(not(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    )))]
    pub fn connect_https_host_port<R: DnsResolver>(
        _host: impl Into<String>,
        _port: u16,
        _resolver: &R,
        _timeout: Option<Duration>,
        _ctx: &Ctx,
    ) -> Result<Self, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }
}

/// A pool-aware HTTP connection factory.
///
/// Wraps the shared `ConnectionPool` and will attempt to reuse an existing
/// `RawStream` from the pool for the target host/port before creating a new
/// connection via `HttpClientConnection::connect`.
#[derive(Clone)]
pub struct HttpConnectionPool<R: DnsResolver> {
    pool: Arc<ConnectionPool>,
    resolver: Arc<R>,
    tls_connector: Option<Arc<SSLConnector>>,
    /// Optional transport connector — when set, bypasses DNS+TcpStream in
    /// `create_http_connection` for the fresh-connection path (F11 `WireGuard`
    /// overlay, F08 SSH `docker system dial-stdio`).
    pub connector: Option<Arc<dyn Connector>>,
}

impl<R: DnsResolver> std::fmt::Debug for HttpConnectionPool<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpConnectionPool")
            .field("pool", &self.pool)
            .field(
                "tls_connector",
                &self.tls_connector.as_ref().map(|_| "SSLConnector(...)"),
            )
            .finish_non_exhaustive()
    }
}

impl<R: DnsResolver + Default> Default for HttpConnectionPool<R> {
    fn default() -> Self {
        Self {
            pool: Arc::new(ConnectionPool::default()),
            resolver: Arc::new(R::default()),
            tls_connector: None,
            connector: None,
        }
    }
}

impl HttpConnectionPool<SystemDnsResolver> {
    #[allow(dead_code)]
    fn system() -> Self {
        Self {
            pool: Arc::new(ConnectionPool::default()),
            resolver: Arc::new(SystemDnsResolver::new()),
            tls_connector: None,
            connector: None,
        }
    }
}

impl<R: DnsResolver> HttpConnectionPool<R> {
    /// Create a new `HttpConnectionPool` from an existing `ConnectionPool`.
    #[must_use]
    pub fn new(pool: ConnectionPool, resolver: R) -> Self {
        Self {
            pool: Arc::new(pool),
            resolver: Arc::new(resolver),
            tls_connector: None,
            connector: None,
        }
    }

    /// Create a new `HttpConnectionPool` with a custom TLS connector.
    #[must_use]
    pub fn with_tls_connector(mut self, connector: SSLConnector) -> Self {
        self.tls_connector = Some(Arc::new(connector));
        self
    }

    /// Use a custom transport connector (`WireGuard` overlay, SSH `dial-stdio`).
    /// When set, `create_http_connection` uses this for fresh connections.
    #[must_use]
    pub fn with_connector(mut self, c: Arc<dyn Connector>) -> Self {
        self.connector = Some(c);
        self
    }

    /// Returns the TLS connector if one is configured.
    #[must_use]
    pub fn tls_connector(&self) -> Option<&Arc<SSLConnector>> {
        self.tls_connector.as_ref()
    }

    /// Resolve `host:port` with the pool's resolver, as a future (feature 36).
    ///
    /// WHY: the non-blocking connect path (feature 04) must resolve DNS before
    /// it can start `connect(2)` on each address. The future owns its data (an
    /// `Arc` of the resolver and an owned host string), so the request task can
    /// await it in its `Resolving` state without holding a valtron worker.
    ///
    /// # Errors
    /// The resolver's error, or `ConnectionFailed` if nothing resolved.
    pub fn resolve_host(
        &self,
        host: &str,
        port: u16,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<core::net::SocketAddr>, HttpClientError>> + Send>>
    where
        R: 'static,
    {
        let resolver = self.resolver.clone();
        let host = host.to_owned();
        Box::pin(async move {
            let addrs = resolver
                .as_ref()
                .resolve(&host, port)
                .await
                .map_err(HttpClientError::DnsError)?;
            if addrs.is_empty() {
                return Err(HttpClientError::ConnectionFailed(format!(
                    "No addresses resolved for {host}"
                )));
            }
            Ok(addrs)
        })
    }

    /// Check out a pooled connection for `host:port`, if one is idle.
    ///
    /// WHY: the non-blocking connect path must reuse pooled connections exactly
    /// as the blocking path does, without re-dialing. This wraps the private pool
    /// so the request task can reach it.
    #[must_use]
    pub fn checkout_connection(
        &self,
        host: &str,
        port: u16,
        ctx: &Ctx,
    ) -> Option<HttpClientConnection> {
        self.pool
            .checkout(host, port, ctx)
            .map(|stream| HttpClientConnection {
                stream,
                host: host.to_string(),
                port,
            })
    }

    /// Create a new `HttpConnectionPool` from an `Arc<ConnectionPool>`.
    #[must_use]
    pub fn from_arc(pool: Arc<ConnectionPool>, resolver: Arc<R>) -> Self {
        Self {
            pool,
            resolver,
            tls_connector: None,
            connector: None,
        }
    }

    /// Acquire a `HttpClientConnection` for the given URL.
    ///
    /// The method will:
    /// 1. Try to obtain a pooled `RawStream` for the URL's host/port.
    /// 2. If a pooled stream is available, wrap it into `HttpClientConnection`.
    /// 3. Otherwise, establish a new connection via `HttpClientConnection::connect`.
    ///
    /// Note: This function assumes the underlying `ConnectionPool` exposes at least
    /// some method to retrieve and return `RawStream` instances keyed by host/port.
    /// The exact pool API may differ; callers can adapt or extend this wrapper as needed.
    ///
    /// # Errors
    ///
    /// Returns an `Err(HttpClientError)` when:
    /// - the provided `url` is invalid (missing host),
    /// - DNS resolution fails,
    /// - establishing a new TCP/TLS connection fails or times out.
    pub fn create_http_connection(
        &self,
        url: &Uri,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<HttpClientConnection, HttpClientError> {
        // Extract host/port for pool lookup
        let host = url
            .host_str()
            .ok_or_else(|| HttpClientError::InvalidUrl("Missing host".to_string()))?;
        let port = url.port_or_default();

        // Try to obtain a pooled RawStream. Most pool implementations provide some
        // variant of `get`, `acquire`, or `take`. We optimistically call `checkout`.
        //
        // If your actual `ConnectionPool` API uses different method names, update
        // the calls here to match the real signatures.
        if let Some(stream) = self.pool.checkout(host.as_str(), port, ctx) {
            // Wrap the pooled RawStream into our HttpClientConnection and return.
            return Ok(HttpClientConnection { stream, host, port });
        }

        // No pooled connection available. Use the optional connector if set
        // (WireGuard overlay, Unix socket), otherwise DNS+TcpStream.
        tracing::debug!(
            host = %host, port,
            has_connector = self.connector.is_some(),
            "create_http_connection: fresh connection path"
        );
        if let Some(ref connector) = self.connector {
            tracing::debug!(host = %host, port, "create_http_connection: dialing via custom Connector");
            let conn = connector
                .connect(&host, port, timeout)
                .map_err(|e| HttpClientError::ConnectionFailed(format!("{host}:{port}: {e}")))?;
            if url.scheme().is_https() || url.scheme().is_wss() {
                return HttpClientConnection::upgrade_to_tls_with_config(
                    conn,
                    &host,
                    port,
                    timeout,
                    self.tls_connector.as_deref(),
                    ctx,
                );
            }
            let stream = SharedByteBufferStream::rwrite(
                RawStream::from_connection(conn)
                    .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?,
            );
            return Ok(HttpClientConnection { stream, host, port });
        }

        HttpClientConnection::connect_with_tls_config(
            url,
            &*self.resolver,
            timeout,
            self.tls_connector.as_deref(),
            ctx,
        )
    }

    /// Return a `RawStream` back into the pool for reuse.
    ///
    /// The pool stamps the connection with the clock of `ctx`.
    pub fn return_to_pool(&self, conn: HttpClientConnection, ctx: &Ctx) {
        // WHY: Some transports must never be pooled — Unix sockets (Docker,
        // BuildKitd) close after every response, and an SSH `docker system
        // dial-stdio` channel is a one-shot bridge. The next checkout would get
        // a dead connection. Poolability is carried by the transport itself via
        // SharedByteBufferStream::should_pool → RawStream::should_pool →
        // Connection::should_pool (→ OverlayReadWrite::should_pool).
        if !conn.stream.should_pool() {
            tracing::trace!("return_to_pool: dropping non-poolable connection");
            return;
        }
        tracing::trace!("Returning http client connection to the pool");
        // Destructure to move fields out without partially borrowing `conn`.
        let HttpClientConnection { host, port, stream } = conn;
        // Attempt to put the stream back; ignore failures to avoid panics.
        self.pool.checkin(host.as_str(), port, stream, ctx);
    }

    /// Clears all pooled connections. Useful for tests to force fresh connections.
    pub fn clear_pool(&self) {
        self.pool.clear();
    }

    /// Returns the number of pooled connections for `host:port`.
    #[must_use]
    pub fn connection_count(&self, host: &str, port: u16) -> usize {
        self.pool.connection_count(host, port)
    }

    /// Establishes HTTP CONNECT tunnel through HTTP proxy.
    ///
    /// WHY: HTTP proxies use CONNECT method to tunnel HTTPS connections.
    ///
    /// WHAT: Connects to proxy, sends CONNECT request, validates 200 OK response.
    ///
    /// HOW: Connect to proxy → send CONNECT request → parse HTTP response → return tunnel connection.
    ///
    /// # Arguments
    ///
    /// * `proxy` - Proxy configuration (must be `ProxyProtocol::Http`)
    /// * `target_host` - Target server hostname
    /// * `target_port` - Target server port
    /// * `timeout` - Optional connection timeout
    ///
    /// # Returns
    ///
    /// A plain TCP `Connection` representing the tunnel to the target.
    ///
    /// # Errors
    ///
    /// Returns errors for:
    /// - Proxy connection failures
    /// - CONNECT request send failures
    /// - Non-200 proxy responses
    /// - Invalid proxy responses
    // Long by design: performs the full CONNECT handshake and parses the proxy
    // response in one place.
    #[allow(clippy::too_many_lines)]
    pub fn connect_via_http_proxy(
        &self,
        proxy: &crate::shared::client::ProxyConfig,
        target_host: &str,
        target_port: u16,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<Connection, HttpClientError> {
        use crate::shared::client::ProxyProtocol;
        use crate::shared::http::{HttpResponseReader, IncomingResponseParts, SimpleHttpBody};
        use std::io::Write;

        // Verify proxy protocol
        if !matches!(proxy.protocol, ProxyProtocol::Http) {
            return Err(HttpClientError::InvalidProxyUrl(
                "Expected HTTP proxy protocol".to_string(),
            ));
        }

        // Step 1: DNS resolution for proxy
        let addrs = resolve_blocking(self.resolver.as_ref(), &proxy.host, proxy.port)?;
        if addrs.is_empty() {
            return Err(HttpClientError::ConnectionFailed(format!(
                "No addresses resolved for proxy {}",
                proxy.host
            )));
        }

        // Step 2: Connect to proxy server (plain TCP)
        let mut connection = None;
        let mut last_error = None;

        for addr in addrs {
            let conn_result = if let Some(timeout_duration) = timeout {
                Connection::with_timeout(addr, timeout_duration, ctx)
            } else {
                Connection::without_timeout(addr, ctx)
            };

            match conn_result {
                Ok(conn) => {
                    connection = Some(conn);
                    break;
                }
                Err(e) => last_error = Some(e),
            }
        }

        let connection = connection.ok_or_else(|| {
            HttpClientError::ProxyConnectionFailed(format!(
                "Failed to connect to proxy {}: {}",
                proxy.host,
                last_error.map_or_default(|e| e.to_string())
            ))
        })?;

        // Step 3: Wrap temporarily to send CONNECT and read response
        let raw_stream = RawStream::from_connection(connection.try_clone().map_err(|e| {
            HttpClientError::ProxyConnectionFailed(format!("Failed to clone connection: {e}"))
        })?)
        .map_err(|e| HttpClientError::ProxyConnectionFailed(e.to_string()))?;

        let mut proxy_stream = SharedByteBufferStream::rwrite(raw_stream);

        // Step 4: Send CONNECT request
        let connect_request = if let Some(ref auth) = proxy.auth {
            format!(
                "CONNECT {}:{} HTTP/1.1\r\n\
                 Host: {}:{}\r\n\
                 Proxy-Authorization: Basic {}\r\n\
                 \r\n",
                target_host,
                target_port,
                target_host,
                target_port,
                auth.to_basic_auth()
            )
        } else {
            format!(
                "CONNECT {target_host}:{target_port} HTTP/1.1\r\n\
                 Host: {target_host}:{target_port}\r\n\
                 \r\n"
            )
        };

        proxy_stream
            .write_all(connect_request.as_bytes())
            .map_err(|e| HttpClientError::ProxyConnectionFailed(e.to_string()))?;

        proxy_stream
            .flush()
            .map_err(|e| HttpClientError::ProxyConnectionFailed(e.to_string()))?;

        // Step 5: Parse proxy response
        let stream_clone = proxy_stream.clone();
        let mut reader = HttpResponseReader::new(stream_clone, SimpleHttpBody::default());

        // Read intro line (status)
        let intro_response = reader
            .next()
            .ok_or_else(|| HttpClientError::ProxyTunnelFailed {
                status: 0,
                message: "No response from proxy".to_string(),
            })?
            .map_err(|e| HttpClientError::ProxyTunnelFailed {
                status: 0,
                message: format!("Failed to parse proxy response: {e}"),
            })?;

        // Extract status code from Intro variant
        let status_code = match intro_response {
            IncomingResponseParts::Intro(status, _proto, _text) => {
                let code: usize = status.into();
                // HTTP status codes never exceed 599, so usize -> u16 is lossless.
                #[allow(clippy::cast_possible_truncation)]
                let code_u16 = code as u16;
                code_u16
            }
            _ => {
                return Err(HttpClientError::ProxyTunnelFailed {
                    status: 0,
                    message: "Expected Intro response part from proxy".to_string(),
                })
            }
        };

        // Step 6: Verify 200 OK status
        if status_code != 200 {
            return Err(HttpClientError::ProxyTunnelFailed {
                status: status_code,
                message: format!("Proxy returned status {status_code}"),
            });
        }

        // Step 7: Drain headers from reader
        while let Some(Ok(part)) = reader.next() {
            match part {
                IncomingResponseParts::Headers(_) => {}
                _ => break,
            }
        }

        // Step 8: Return the original Connection (tunnel is established)
        Ok(connection)
    }

    /// Establishes HTTP CONNECT tunnel through HTTPS proxy.
    ///
    /// WHY: HTTPS proxies require TLS connection to proxy before CONNECT tunnel.
    ///
    /// WHAT: Connects to proxy with TLS, sends CONNECT request, validates response.
    ///
    /// HOW: TLS connect to proxy → send CONNECT request → parse HTTP response → return tunnel stream.
    ///
    /// # Arguments
    ///
    /// * `proxy` - Proxy configuration (must be `ProxyProtocol::Https`)
    /// * `target_host` - Target server hostname
    /// * `target_port` - Target server port
    /// * `timeout` - Optional connection timeout
    ///
    /// # Returns
    ///
    /// An established `HttpClientConnection` representing the tunnel to the target.
    ///
    /// # Errors
    ///
    /// Returns errors for:
    /// - Proxy connection failures
    /// - TLS handshake failures
    /// - CONNECT request send failures
    /// - Non-200 proxy responses
    /// - Invalid proxy responses
    #[cfg(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    ))]
    pub fn connect_via_https_proxy(
        &self,
        proxy: &crate::shared::client::ProxyConfig,
        target_host: &str,
        target_port: u16,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<HttpClientConnection, HttpClientError> {
        use crate::shared::client::ProxyProtocol;
        use crate::shared::http::{HttpResponseReader, IncomingResponseParts, SimpleHttpBody};
        use std::io::Write;

        // Verify proxy protocol
        if !matches!(proxy.protocol, ProxyProtocol::Https) {
            return Err(HttpClientError::InvalidProxyUrl(
                "Expected HTTPS proxy protocol".to_string(),
            ));
        }

        // Step 1: Connect to proxy server with TLS
        let mut proxy_conn = HttpClientConnection::connect_https_host_port(
            &proxy.host,
            proxy.port,
            &*self.resolver,
            timeout,
            ctx,
        )?;

        // Step 2: Send CONNECT request
        let connect_request = if let Some(ref auth) = proxy.auth {
            format!(
                "CONNECT {}:{} HTTP/1.1\r\n\
                 Host: {}:{}\r\n\
                 Proxy-Authorization: Basic {}\r\n\
                 \r\n",
                target_host,
                target_port,
                target_host,
                target_port,
                auth.to_basic_auth()
            )
        } else {
            format!(
                "CONNECT {target_host}:{target_port} HTTP/1.1\r\n\
                 Host: {target_host}:{target_port}\r\n\
                 \r\n"
            )
        };

        proxy_conn
            .write_all(connect_request.as_bytes())
            .map_err(|e| HttpClientError::ProxyConnectionFailed(e.to_string()))?;

        proxy_conn
            .flush()
            .map_err(|e| HttpClientError::ProxyConnectionFailed(e.to_string()))?;

        // Step 3: Parse proxy response
        let stream = proxy_conn.clone_stream();
        let mut reader = HttpResponseReader::new(stream, SimpleHttpBody::default());

        // Read intro line (status)
        let intro_response = reader
            .next()
            .ok_or_else(|| HttpClientError::ProxyTunnelFailed {
                status: 0,
                message: "No response from proxy".to_string(),
            })?
            .map_err(|e| HttpClientError::ProxyTunnelFailed {
                status: 0,
                message: format!("Failed to parse proxy response: {e}"),
            })?;

        // Extract status code from Intro variant
        let status_code = match intro_response {
            IncomingResponseParts::Intro(status, _proto, _text) => {
                let code: usize = status.into();
                // HTTP status codes never exceed 599, so usize -> u16 is lossless.
                #[allow(clippy::cast_possible_truncation)]
                let code_u16 = code as u16;
                code_u16
            }
            _ => {
                return Err(HttpClientError::ProxyTunnelFailed {
                    status: 0,
                    message: "Expected Intro response part from proxy".to_string(),
                })
            }
        };

        // Step 4: Verify 200 OK status
        if status_code != 200 {
            return Err(HttpClientError::ProxyTunnelFailed {
                status: status_code,
                message: format!("Proxy returned status {status_code}"),
            });
        }

        // Step 5: Return the established tunnel connection
        // The stream is now tunneled to target_host:target_port through the proxy
        Ok(HttpClientConnection {
            stream: proxy_conn.stream,
            host: target_host.to_string(),
            port: target_port,
        })
    }

    /// Connect through an HTTPS proxy without an enabled TLS backend.
    ///
    /// # Errors
    /// Returns `HttpClientError::NotSupported` because TLS is disabled.
    #[cfg(not(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    )))]
    pub fn connect_via_https_proxy(
        &self,
        _proxy: &crate::shared::client::ProxyConfig,
        _target_host: &str,
        _target_port: u16,
        _timeout: Option<Duration>,
        _ctx: &Ctx,
    ) -> Result<HttpClientConnection, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    /// Establish an HTTP connection over a Unix domain socket.
    ///
    /// WHY: The Docker daemon and `BuildKitd` serve HTTP over a Unix socket
    /// (`/var/run/docker.sock`) — no DNS, no proxy, no TLS. When
    /// `ClientConfig::unix_socket` is set, the request task routes here instead
    /// of the TCP/proxy path.
    ///
    /// WHAT: Dials `socket_path`, applies `read_timeout` to the socket, and
    /// wraps the stream as an `HttpClientConnection`, carrying the URL's host
    /// (for the `Host` header). Port is reported as `0` since Unix sockets have
    /// none.
    ///
    /// HOW: [`Connection::connect_unix`] → [`RawStream::from_connection`] →
    /// [`SharedByteBufferStream`].
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientError::ConnectionFailed`] if the socket cannot be
    /// dialed or wrapped.
    #[cfg(unix)]
    pub fn create_connection_unix(
        &self,
        url: &Uri,
        socket_path: &std::path::Path,
        read_timeout: Duration,
        ctx: &Ctx,
    ) -> Result<HttpClientConnection, HttpClientError> {
        self.create_connection_unix_with_preamble(url, socket_path, read_timeout, None, ctx)
    }

    /// Establish an HTTP connection over a Unix domain socket and apply a
    /// preamble first.
    ///
    /// WHY: Firecracker forwards a host connection to a guest port only after
    /// the host writes `CONNECT <port>\n` and reads `OK <number>\n`. The line
    /// belongs to the connection, so it must go out before the first HTTP byte.
    ///
    /// WHAT: Dials `socket_path`, applies `read_timeout` to the socket, writes
    /// the preamble and reads its reply when one is configured, then wraps the
    /// stream as an `HttpClientConnection`.
    ///
    /// HOW: [`Connection::connect_unix`] → [`Connection::apply_unix_preamble`]
    /// → [`RawStream::from_connection`] → [`SharedByteBufferStream`].
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientError::ConnectionFailed`] if the socket cannot be
    /// dialed, a preamble reply fails, or the stream cannot be wrapped.
    #[cfg(unix)]
    pub fn create_connection_unix_with_preamble(
        &self,
        url: &Uri,
        socket_path: &std::path::Path,
        read_timeout: Duration,
        preamble: Option<&crate::shared::client::UnixSocketPreamble>,
        ctx: &Ctx,
    ) -> Result<HttpClientConnection, HttpClientError> {
        let host = url.host_str().unwrap_or_else(|| "localhost".to_string());
        let mut connection = Connection::connect_unix(socket_path, read_timeout, ctx)
            .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?;
        if let Some(preamble) = preamble {
            connection
                .apply_unix_preamble(&preamble.preamble, &preamble.expect, preamble.max_reply)
                .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?;
        }
        let stream = SharedByteBufferStream::rwrite(
            RawStream::from_connection(connection)
                .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?,
        );
        Ok(HttpClientConnection {
            stream,
            host,
            port: 0,
        })
    }

    /// Creates an HTTP connection, optionally through a proxy.
    ///
    /// WHY: Provides unified connection creation that handles direct connections,
    /// proxy tunnels, and `NO_PROXY` bypass logic.
    ///
    /// WHAT: Determines effective connection strategy based on proxy config and
    /// `NO_PROXY` settings, then establishes the appropriate connection type.
    ///
    /// HOW:
    /// 1. Check `NO_PROXY` bypass list
    /// 2. If bypassed, create direct connection
    /// 3. Otherwise, establish proxy tunnel based on protocol
    /// 4. For HTTPS targets through proxy, upgrade tunnel to TLS
    ///
    /// # Arguments
    ///
    /// * `url` - Target URL to connect to
    /// * `proxy` - Optional proxy configuration
    /// * `timeout` - Optional connection timeout
    ///
    /// # Returns
    ///
    /// An established `HttpClientConnection` ready for HTTP requests.
    ///
    /// # Errors
    ///
    /// Returns errors for:
    /// - Invalid URL (missing host)
    /// - DNS resolution failures
    /// - Connection failures
    /// - Proxy tunnel establishment failures
    /// - TLS handshake failures
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use foundation_netio::http::{ConnectionPool, HttpConnectionPool, Uri};
    /// use foundation_netio::shared::client::{ProxyConfig, SystemDnsResolver};
    /// use std::time::Duration;
    ///
    /// let pool = HttpConnectionPool::new(
    ///     ConnectionPool::new(8, Duration::from_secs(30)),
    ///     SystemDnsResolver,
    /// );
    /// let url = Uri::parse("http://example.com").unwrap();
    ///
    /// // Direct connection (no proxy).
    /// let _conn = pool.create_connection_with_proxy(&url, None, None, &foundation_context::Ctx::host());
    ///
    /// // Through an HTTP proxy.
    /// let proxy = ProxyConfig::parse("http://proxy.example.com:8080").unwrap();
    /// let _conn = pool.create_connection_with_proxy(&url, Some(&proxy), None, &foundation_context::Ctx::host());
    /// ```
    pub fn create_connection_with_proxy(
        &self,
        url: &Uri,
        proxy: Option<&crate::shared::client::ProxyConfig>,
        timeout: Option<Duration>,
        ctx: &Ctx,
    ) -> Result<HttpClientConnection, HttpClientError> {
        use crate::http::{ProxyConfig, ProxyProtocol};

        // Extract target host and port
        let target_host = url
            .host_str()
            .ok_or_else(|| HttpClientError::InvalidUrl("Missing host".to_string()))?;
        let target_port = url.port_or_default();

        // Check if proxy should be bypassed
        if let Some(proxy_config) = proxy {
            if ProxyConfig::should_bypass(&target_host) {
                // Bypass proxy, create direct connection
                return self.create_http_connection(url, timeout, ctx);
            }

            // Establish proxy tunnel based on protocol
            match proxy_config.protocol {
                ProxyProtocol::Http => {
                    // HTTP proxy returns plain Connection
                    let tunnel_connection = self.connect_via_http_proxy(
                        proxy_config,
                        &target_host,
                        target_port,
                        timeout,
                        ctx,
                    )?;

                    // If target is HTTPS, upgrade the tunnel Connection to TLS
                    if url.scheme().is_https() {
                        return HttpClientConnection::upgrade_to_tls_with_config(
                            tunnel_connection,
                            &target_host,
                            target_port,
                            timeout,
                            self.tls_connector.as_deref(),
                            ctx,
                        );
                    }

                    // HTTP target - wrap plain Connection in HttpClientConnection
                    let stream = SharedByteBufferStream::rwrite(
                        RawStream::from_connection(tunnel_connection)
                            .map_err(|e| HttpClientError::ConnectionFailed(e.to_string()))?,
                    );
                    Ok(HttpClientConnection {
                        stream,
                        host: target_host,
                        port: target_port,
                    })
                }
                ProxyProtocol::Https => {
                    // HTTPS proxy returns HttpClientConnection (TLS to proxy)
                    let tunnel_conn = self.connect_via_https_proxy(
                        proxy_config,
                        &target_host,
                        target_port,
                        timeout,
                        ctx,
                    )?;

                    // HTTPS targets through HTTPS proxy would require double-TLS (not yet supported)
                    if url.scheme().is_https() {
                        return Err(HttpClientError::NotSupported);
                    }

                    // HTTP target through HTTPS proxy - return as-is
                    Ok(tunnel_conn)
                }
                #[cfg(feature = "socks5")]
                ProxyProtocol::Socks5 => Err(HttpClientError::Socks5Error(
                    "SOCKS5 proxy not yet implemented".to_string(),
                )),
            }
        } else {
            // No proxy, create direct connection
            self.create_http_connection(url, timeout, ctx)
        }
    }
}
