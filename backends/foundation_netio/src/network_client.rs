//! Platform-agnostic network client surface (F51 + F52).
//!
//! Provides the builder (`HttpClientBuilder`) that constructs a concrete platform
//! client, plus the combined client handle types (`NetClient` / `DynNetClient`)
//! that cover both HTTP and WebSocket — transports hold one `Arc<dyn NetClient>`
//! for all protocol needs.
//!
//! WHY: F51 Stage 2 — a single builder surface replaces the native-only
//! `SimpleHttpClient`. F52 adds the combined trait + type alias so transports
//! don't leak platform-specific types.
//!
//! WHAT: `HttpClientBuilder` accumulates `ClientConfig` and dispatches to
//! `NativeHttpClient` or `FetchHttpClient` at `build()` time. `NetClient` is
//! the supertrait of `HttpClient + WebSocketConnector` and `DynNetClient` is
//! its `Arc<dyn ...>` handle.
//!
//! HOW: The builder is platform-neutral; `build()` is cfg-gated internally.
//! `NetClient` is a blanket impl — every platform client automatically satisfies it.

use std::sync::Arc;
use std::time::Duration;

use crate::shared::client::http_client::HttpClient;
use crate::shared::client::interceptor::{
    ClientInterceptor, InterceptedNetClient, RetryInterceptor,
};
use crate::shared::client::ClientConfig;
// SystemDnsResolver is only used by the native `build()` branch.
#[cfg(all(feature = "multi", not(target_family = "wasm")))]
use crate::shared::client::{DnsResolver, StaticSocketAddr, SystemDnsResolver};
use crate::shared::http::timeout::TimeoutCalculator;
use crate::websocket::shared::connector::WebSocketConnector;

/// A client that handles **both** HTTP requests and WebSocket connections.
///
/// Every platform client (`NativeHttpClient`, `FetchHttpClient`) implements
/// both `HttpClient` and `WebSocketConnector`. This supertrait + type alias
/// lets transports hold one `Arc<dyn NetClient>` and use it for both protocols
/// — no platform-specific types leak.
pub trait NetClient: HttpClient + WebSocketConnector {}
impl<T: HttpClient + WebSocketConnector> NetClient for T {}

/// Shared handle to a platform client (HTTP + WebSocket). Clone is cheap (`Arc`).
pub type DynNetClient = Arc<dyn NetClient>;
use crate::shared::http::{HttpClientError, SimpleHeader, SimpleHeaders};

/// Platform-agnostic builder for `Arc<dyn HttpClient>`.
///
/// # Examples
///
/// ```rust
/// use foundation_netio::HttpClientBuilder;
/// use std::time::Duration;
///
/// let _client = HttpClientBuilder::new()
///     .max_redirects(3)
///     .connect_timeout(Duration::from_secs(10))
///     .build();
/// ```
pub struct HttpClientBuilder {
    config: ClientConfig,
    ctx: Option<foundation_context::Ctx>,
    interceptors: Vec<Arc<dyn ClientInterceptor>>,
    retry_interceptor: Option<RetryInterceptor>,
    // `netcap::ssl` is native-only, so this field must be gated on the target too:
    // workspace feature unification can legitimately turn an `ssl-*` feature on in a
    // wasm build, where the native TLS connector simply does not exist (wasm uses fetch).
    #[cfg(all(
        not(target_family = "wasm"),
        any(
            feature = "ssl-rustls",
            feature = "ssl-openssl",
            feature = "ssl-native-tls"
        )
    ))]
    tls_connector: Option<crate::netcap::ssl::SSLConnector>,
    #[cfg(not(target_family = "wasm"))]
    connector: Option<Arc<dyn crate::native::connection::Connector>>,
    #[cfg(not(target_family = "wasm"))]
    resolve_to: Option<std::net::SocketAddr>,
}

impl Default for HttpClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClientBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: ClientConfig::default(),
            ctx: None,
            interceptors: Vec::new(),
            retry_interceptor: None,
            #[cfg(all(
                not(target_family = "wasm"),
                any(
                    feature = "ssl-rustls",
                    feature = "ssl-openssl",
                    feature = "ssl-native-tls"
                )
            ))]
            tls_connector: None,
            #[cfg(not(target_family = "wasm"))]
            connector: None,
            #[cfg(not(target_family = "wasm"))]
            resolve_to: None,
        }
    }

    /// Attach a [`foundation_context::Ctx`] used by configured interceptors.
    #[must_use]
    pub fn with_ctx(mut self, ctx: foundation_context::Ctx) -> Self {
        self.ctx = Some(ctx);
        self
    }

    /// Register a [`ClientInterceptor`] executed on every request and response.
    #[must_use]
    pub fn with_interceptor(mut self, interceptor: Arc<dyn ClientInterceptor>) -> Self {
        self.interceptors.push(interceptor);
        self
    }

    /// Configure a [`RetryInterceptor`] applied around the underlying client.
    #[must_use]
    pub fn with_retry_interceptor(mut self, retry: RetryInterceptor) -> Self {
        self.retry_interceptor = Some(retry);
        self
    }

    /// Use a specific TLS connector for `https://` requests instead of the
    /// default (Mozilla-roots, no client auth). Required for mutual TLS —
    /// e.g. a Docker daemon over `tcp://…:2376` with `DOCKER_CERT_PATH` client
    /// certs (build the connector with
    /// [`SSLConnector::from_client_mutual_pem`](crate::netcap::ssl::SSLConnector)).
    #[cfg(all(
        not(target_family = "wasm"),
        any(
            feature = "ssl-rustls",
            feature = "ssl-openssl",
            feature = "ssl-native-tls"
        )
    ))]
    #[must_use]
    pub fn with_tls_connector(mut self, connector: crate::netcap::ssl::SSLConnector) -> Self {
        self.tls_connector = Some(connector);
        self
    }

    /// Route requests over a custom transport [`Connector`] instead of dialing
    /// DNS+TCP.
    ///
    /// WHY: Some transports are not `host:port` dials. The Docker SSH transport
    /// (`DOCKER_HOST=ssh://…`) logs in over SSH and runs `docker system dial-stdio`
    /// — the exec channel *is* the socket; the connector opens a fresh channel and
    /// hands back a `Connection::Overlay`. The `WireGuard` overlay uses the same
    /// seam (F11). The client then speaks ordinary HTTP/1.1 over the connection.
    ///
    /// Native-only: [`Connector`] yields a native `Connection`, which does not
    /// exist on wasm (the browser owns the network stack).
    ///
    /// [`Connector`]: crate::native::connection::Connector
    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub fn with_connector(
        mut self,
        connector: Arc<dyn crate::native::connection::Connector>,
    ) -> Self {
        self.connector = Some(connector);
        self
    }

    /// Resolve every host name to `addr` instead of asking DNS (like curl's
    /// `--resolve`). The request URL's host still goes into the `Host` header
    /// and the TLS server name.
    ///
    /// WHY: tests and local tools talk to a server on a known socket under the
    /// host name the server expects (for example `http://testserver/...`).
    ///
    /// Native-only: on wasm the browser resolves names.
    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub fn resolve_to(mut self, addr: std::net::SocketAddr) -> Self {
        self.resolve_to = Some(addr);
        self
    }

    // -- timeouts ---------------------------------------------------------

    #[must_use]
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        let mut c = *self.config.timeout_calculator.config();
        c.connect_timeout = timeout;
        self.config.timeout_calculator = TimeoutCalculator::with_config(c);
        self
    }

    #[must_use]
    pub fn read_timeout(mut self, timeout: Duration) -> Self {
        let mut c = *self.config.timeout_calculator.config();
        c.min_read_timeout = timeout;
        if c.max_read_timeout < timeout {
            c.max_read_timeout = timeout;
        }
        // Also set the header-wait timeout: Docker's blocking endpoints (stop,
        // wait, restart) may not send response headers until the operation
        // completes.
        //
        // This must NOT change the `Expect: 100-continue` wait. It did once, and a
        // client built with `read_timeout(120 s)` waited 120 s for a `100` before it
        // sent any POST body (spec 70 feature 43). Use `expect_continue_timeout`
        // for that wait.
        c.ttfb_timeout = std::cmp::min(timeout, Duration::from_secs(120));
        self.config.timeout_calculator = TimeoutCalculator::with_config(c);
        self
    }

    /// How long the native client waits for the first byte of the response
    /// after the request is sent (time to first byte).
    ///
    /// Default 5 seconds (`TimeoutConfig::default`).
    /// [`read_timeout`](Self::read_timeout) also sets it (to the read timeout,
    /// at most 120 seconds), so call this after `read_timeout` to keep a
    /// different value. On wasm the browser owns the timeouts, so this has no
    /// effect there.
    #[must_use]
    pub fn ttfb_timeout(mut self, timeout: Duration) -> Self {
        let mut c = *self.config.timeout_calculator.config();
        c.ttfb_timeout = timeout;
        self.config.timeout_calculator = TimeoutCalculator::with_config(c);
        self
    }

    #[must_use]
    pub fn write_timeout(mut self, timeout: Duration) -> Self {
        let mut c = *self.config.timeout_calculator.config();
        c.write_timeout_per_kb = timeout;
        self.config.timeout_calculator = TimeoutCalculator::with_config(c);
        self
    }

    // -- redirects --------------------------------------------------------

    #[must_use]
    pub fn max_redirects(mut self, max: u8) -> Self {
        self.config.max_redirects = max;
        self
    }

    /// Refuse a redirect from `https` to another scheme (default `false`).
    ///
    /// A caller that downloads code sets this, so a server cannot move the
    /// request to plain `http`.
    #[must_use]
    pub fn refuse_https_downgrade(mut self, refuse: bool) -> Self {
        self.config.redirect.refuse_https_downgrade = refuse;
        self
    }

    /// Control whether the client follows non-standard redirect responses
    /// (i.e. not 301/302/303/307/308).
    #[must_use]
    pub fn follow_other_redirects_response(mut self, follow: bool) -> Self {
        self.config.redirect.follow_other_redirects_response = follow;
        self
    }

    /// Keep the `Authorization` header when a redirect goes to another host
    /// (default `false`, as Go `net/http`, which drops it across hosts).
    /// Needed when an API redirects a signed download to its CDN (Hugging
    /// Face). Native only in effect: on wasm `fetch` owns redirects.
    #[must_use]
    pub fn preserve_auth_on_redirect(mut self, preserve: bool) -> Self {
        self.config.redirect.preserve_auth_on_redirect = preserve;
        self
    }

    /// Keep cookies when a redirect goes to another host (default `false`).
    /// Native only in effect: on wasm `fetch` owns redirects.
    #[must_use]
    pub fn preserve_cookies_on_redirect(mut self, preserve: bool) -> Self {
        self.config.redirect.preserve_cookies_on_redirect = preserve;
        self
    }

    // -- headers ----------------------------------------------------------

    /// Add a default header sent with every request. Request-level headers
    /// take precedence over builder defaults.
    #[must_use]
    pub fn default_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let key: String = key.into();
        self.config
            .headers_to_add
            .get_or_insert_with(Default::default)
            .entry(SimpleHeader::custom(&key))
            .or_default()
            .push(value.into());
        self
    }

    /// Set the full map of default headers added to every request.
    ///
    /// Replaces any headers set via `default_header()`. Request-level headers
    /// take precedence over these defaults.
    #[must_use]
    pub fn headers_to_add(mut self, headers: SimpleHeaders) -> Self {
        self.config.headers_to_add = Some(headers);
        self
    }

    /// Set the set of header names that are preserved across redirects.
    ///
    /// When following a redirect, only headers in this set are forwarded
    /// to the new target.
    #[must_use]
    pub fn headers_to_pass_on_redirect(mut self, headers: Vec<SimpleHeader>) -> Self {
        self.config.headers_to_pass_on_redirect = Some(headers);
        self
    }

    // -- auth -------------------------------------------------------------

    /// Set a `Basic` auth header. Encodes `username:password` as base64.
    #[must_use]
    pub fn basic_auth(self, username: &str, password: &str) -> Self {
        use base64::prelude::*;
        let credentials = format!("{username}:{password}");
        let encoded = BASE64_STANDARD.encode(credentials.as_bytes());
        self.default_header("Authorization", format!("Basic {encoded}"))
    }

    /// Set a `Bearer` token header.
    #[must_use]
    pub fn bearer_token(self, token: &str) -> Self {
        self.default_header("Authorization", format!("Bearer {token}"))
    }

    /// Set an arbitrary API key in a custom header.
    #[must_use]
    pub fn api_key(self, header_name: &str, key: &str) -> Self {
        self.default_header(header_name, key)
    }

    /// Set the `X-API-Key` header.
    #[must_use]
    pub fn x_api_key(self, key: &str) -> Self {
        self.default_header("X-API-Key", key)
    }

    /// Set an `Authorization` header with an arbitrary scheme and credentials.
    #[must_use]
    pub fn authorization(self, scheme: &str, credentials: &str) -> Self {
        self.default_header("Authorization", format!("{scheme} {credentials}"))
    }

    // -- body limits ------------------------------------------------------

    #[must_use]
    pub fn max_body_size(mut self, max_body_size: Option<u64>) -> Self {
        self.config.max_body_size = max_body_size;
        self
    }

    /// Caps on the frames a parser must buffer whole (response header block,
    /// chunk-size line, line, server-sent event). See
    /// [`crate::shared::http::framing::FrameLimits`].
    #[must_use]
    pub fn frame_limits(mut self, limits: crate::shared::http::framing::FrameLimits) -> Self {
        self.config.frame_limits = limits;
        self
    }

    #[must_use]
    pub fn full_body_threshold(mut self, threshold: u64) -> Self {
        self.config.full_body_threshold = threshold;
        self
    }

    // -- retries ----------------------------------------------------------

    #[must_use]
    pub fn max_retries(mut self, max_retries: usize) -> Self {
        self.config.max_retries = max_retries;
        self
    }

    // -- misc -------------------------------------------------------------

    #[must_use]
    pub fn batch_size(mut self, batch_size: usize) -> Self {
        self.config.batch_size = batch_size;
        self
    }

    #[must_use]
    pub fn expect_continue(mut self, enabled: bool) -> Self {
        self.config.expect_continue_enabled = enabled;
        self
    }

    /// How long the native client waits for the response head after it sends
    /// the request headers (`Expect: 100-continue`, or a slow server that
    /// answers only when its work is done). The native client also uses it as
    /// the read timeout of a blocking body read.
    ///
    /// Default 3 seconds (`ClientConfig::default`). Unlike
    /// [`read_timeout`](Self::read_timeout), this changes no other timeout.
    /// On wasm the browser owns the timeouts, so this has no effect there.
    #[must_use]
    pub fn expect_continue_timeout(mut self, timeout: Duration) -> Self {
        self.config = self.config.set_expect_continue_read_timeout(timeout);
        self
    }

    // -- proxy (native-only, no-op on wasm) -------------------------------

    /// Configure an HTTP proxy. On native this wires real proxy support; on
    /// wasm the browser owns the network stack and this is a documented no-op.
    ///
    /// # Errors
    ///
    /// Returns `HttpClientError` if the proxy URL is malformed.
    // On wasm the mutation below is cfg'd out, so `mut self` is not needed there.
    #[cfg_attr(target_family = "wasm", allow(unused_mut))]
    pub fn proxy(mut self, proxy_url: &str) -> Result<Self, HttpClientError> {
        #[cfg(not(target_family = "wasm"))]
        {
            use crate::shared::client::proxy::ProxyConfig;
            let proxy_config = ProxyConfig::parse(proxy_url)?;
            self.config.proxy = Some(proxy_config);
        }
        let _ = proxy_url;
        Ok(self)
    }

    /// Enable proxy auto-detection from environment variables.
    #[must_use]
    pub fn proxy_from_env(mut self) -> Self {
        self.config.proxy_from_env = true;
        self
    }

    // -- unix socket (native unix-only) -----------------------------------

    /// Route requests over a Unix domain socket instead of TCP.
    ///
    /// WHY: The Docker daemon and `BuildKitd` expose HTTP over a Unix socket
    /// (`/var/run/docker.sock`, `/run/buildkit/buildkitd.sock`) — no DNS, no
    /// TLS, authenticated by file permissions.
    ///
    /// WHAT: Records the socket path; connection routing dials it directly and
    /// skips DNS/proxy resolution. The request URL's host/path are still used
    /// for the HTTP request line and `Host` header.
    ///
    /// HOW: Sets `ClientConfig::unix_socket`, consumed by the native connection
    /// pool.
    #[cfg(unix)]
    #[must_use]
    pub fn unix_socket(mut self, path: impl Into<std::path::PathBuf>) -> Self {
        self.config.unix_socket = Some(path.into());
        self
    }

    /// Write `preamble` after each new Unix-domain socket connection, then read
    /// one line of at most `max_reply` bytes that must start with `expect`.
    ///
    /// WHY: Firecracker forwards a host connection to a guest port only after
    /// the host writes `CONNECT <port>\n` and reads `OK <number>\n`. The line is
    /// part of the connection, not of the HTTP request, so it belongs in the
    /// transport.
    ///
    /// WHAT: The bytes go out once per new connection, before the first HTTP
    /// byte. A Unix socket is never pooled by this client, so every connection
    /// gets the preamble. A reply that is not a line, that does not start with
    /// `expect`, or that ends before the line fails the connection with a
    /// connect error.
    ///
    /// HOW: The preamble rides in [`ClientConfig::unix_preamble`] and the UDS
    /// connect path applies it.
    #[cfg(unix)]
    #[must_use]
    pub fn unix_socket_preamble(
        mut self,
        preamble: Vec<u8>,
        expect: Vec<u8>,
        max_reply: usize,
    ) -> Self {
        self.config.unix_preamble = Some(crate::shared::client::UnixSocketPreamble {
            preamble,
            expect,
            max_reply,
        });
        self
    }

    /// Set the read timeout on a Unix-domain socket connection.
    ///
    /// Default 5 s. It is separate from [`Self::read_timeout`], which sets the
    /// HTTP read timeouts, because a Unix socket connection can wait in the
    /// connect and in the preamble read.
    #[cfg(unix)]
    #[must_use]
    pub fn unix_read_timeout(mut self, timeout: Duration) -> Self {
        self.config.unix_read_timeout = timeout;
        self
    }

    ///
    /// On native: creates a `NativeHttpClient` with a fresh pool and the
    /// configured resolver (defaults to `SystemDnsResolver`).
    ///
    /// On wasm: creates a `FetchHttpClient` with the accumulated config.
    /// Pool, TLS, and resolver settings are ignored (the browser owns them).
    ///
    /// The concrete clients implement both `HttpClient` and `WebSocketConnector`,
    /// so they satisfy `NetClient` via the blanket impl and coerce into
    /// `Arc<dyn NetClient>`. Callers that only need `HttpClient` still work —
    /// its methods are reachable through the `NetClient` supertrait.
    #[must_use]
    pub fn build(self) -> DynNetClient {
        #[cfg(all(feature = "multi", not(target_family = "wasm")))]
        {
            let ctx = self.ctx.clone();
            let interceptors = self.interceptors;
            let retry = self.retry_interceptor;
            let builder = Self {
                ctx: None,
                interceptors: Vec::new(),
                retry_interceptor: None,
                ..self
            };
            let base = match builder.resolve_to {
                Some(addr) => builder.finish_native(StaticSocketAddr::new(addr)),
                None => builder.finish_native(SystemDnsResolver),
            };
            if interceptors.is_empty() && retry.is_none() {
                base
            } else {
                let ctx = ctx.unwrap_or_else(foundation_context::Ctx::host);
                Arc::new(InterceptedNetClient::new(base, ctx, interceptors, retry))
            }
        }
        #[cfg(all(target_family = "wasm", feature = "wasm-fetch"))]
        {
            let base: DynNetClient = Arc::new(crate::wasm::client::FetchHttpClient::with_config(
                self.config,
            ));
            if self.interceptors.is_empty() && self.retry_interceptor.is_none() {
                base
            } else {
                let ctx = self.ctx.unwrap_or_else(foundation_context::Ctx::host);
                Arc::new(InterceptedNetClient::new(
                    base,
                    ctx,
                    self.interceptors,
                    self.retry_interceptor,
                ))
            }
        }
        #[cfg(not(any(
            all(feature = "multi", not(target_family = "wasm")),
            all(target_family = "wasm", feature = "wasm-fetch")
        )))]
        {
            let _ = self;
            unimplemented!("HttpClientBuilder::build: no HTTP client backend available")
        }
    }
}

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
impl HttpClientBuilder {
    /// The native client over `resolver`, with the builder's config, TLS
    /// connector and transport connector.
    fn finish_native<R>(self, resolver: R) -> DynNetClient
    where
        R: DnsResolver + Clone + Default + Send + Sync + 'static,
    {
        let mut client = crate::http::NativeHttpClient::new(resolver).config(self.config);
        #[cfg(any(
            feature = "ssl-rustls",
            feature = "ssl-openssl",
            feature = "ssl-native-tls"
        ))]
        if let Some(tls) = self.tls_connector {
            client = client.with_tls_connector(tls);
        }
        if let Some(connector) = self.connector {
            client = client.with_connector(connector);
        }
        Arc::new(client)
    }
}
