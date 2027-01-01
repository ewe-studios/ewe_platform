//! Transport-injected HTTP client interceptors.
//!
//! [`ClientInterceptor`] hooks outgoing requests and incoming responses across
//! any [`HttpClient`] implementation (native, wasm fetch, or test stubs) without
//! hidden global state or network pools.

use std::sync::Arc;
use std::time::Duration;

use foundation_compact::SystemTime;
use foundation_context::sync::RwLock;
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_logging::{MetricsRegistry, TraceContext};

use crate::network_client::DynNetClient;
use crate::shared::client::cookie::{Cookie, CookieJar};
use crate::shared::client::http_client::{BoxedSseFutureStream, BoxedSseIterator, HttpClient};
use crate::shared::client::request::PreparedRequest;
use crate::shared::client::request_task::{
    HttpExchange, HttpExchangeClientTask, HttpExchangePending,
};
use crate::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse,
    Status,
};
use crate::websocket::shared::client::{MessageDelivery, WebSocketClient, WebSocketConnectConfig};
use crate::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use crate::websocket::shared::error::WebSocketError;

/// Request metadata retained after `PreparedRequest` is sent so
/// [`ClientInterceptor::on_response`] can inspect the method, URL, and headers.
#[derive(Clone, Debug)]
pub struct InterceptedRequestMeta {
    /// Request HTTP method.
    pub method: SimpleMethod,
    /// Request target URI.
    pub url: Uri,
    /// Request headers sent on this attempt.
    pub headers: SimpleHeaders,
}

impl InterceptedRequestMeta {
    /// Snapshot the cloneable metadata of `req`.
    #[must_use]
    pub fn from_request(req: &PreparedRequest) -> Self {
        Self {
            method: req.method.clone(),
            url: req.url.clone(),
            headers: req.headers.clone(),
        }
    }
}

/// Request/response hook applied around any [`HttpClient`].
#[async_trait::async_trait]
pub trait ClientInterceptor: Send + Sync + 'static {
    /// Inspect or modify `req` before it is sent.
    async fn on_request(
        &self,
        ctx: &Ctx,
        req: &mut PreparedRequest,
    ) -> Result<(), HttpClientError>;

    /// Inspect or modify `resp` after it arrives.
    async fn on_response(
        &self,
        ctx: &Ctx,
        req: &InterceptedRequestMeta,
        resp: &mut SimpleResponse<SendSafeBody>,
    ) -> Result<(), HttpClientError>;
}

/// Injects W3C `traceparent`, `tracestate`, and `baggage` headers from [`Ctx`]
/// and records request counts in [`MetricsRegistry`] when present.
#[derive(Clone, Copy, Debug, Default)]
pub struct TraceClientInterceptor;

impl TraceClientInterceptor {
    /// Create a new trace propagation interceptor.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl ClientInterceptor for TraceClientInterceptor {
    async fn on_request(
        &self,
        ctx: &Ctx,
        req: &mut PreparedRequest,
    ) -> Result<(), HttpClientError> {
        if let Some(parent) = TraceContext::from_ctx(ctx) {
            let child = parent
                .try_child_span(ctx)
                .map_err(|err| HttpClientError::FailedWith(Box::new(err)))?;
            req.headers.insert(
                SimpleHeader::custom("traceparent"),
                vec![child.format_traceparent()],
            );
            if let Some(ref ts) = child.tracestate {
                req.headers
                    .insert(SimpleHeader::custom("tracestate"), vec![ts.clone()]);
            }
            if let Some(ref bg) = child.baggage {
                req.headers
                    .insert(SimpleHeader::custom("baggage"), vec![bg.clone()]);
            }
        }
        Ok(())
    }

    async fn on_response(
        &self,
        ctx: &Ctx,
        req: &InterceptedRequestMeta,
        resp: &mut SimpleResponse<SendSafeBody>,
    ) -> Result<(), HttpClientError> {
        if let Some(registry) = MetricsRegistry::from_ctx(ctx) {
            let method = req.method.to_string();
            let status = resp.get_status().into_usize().to_string();
            registry.counter(
                "http_client_requests_total",
                &[("method", &method), ("status", &status)],
                1,
            );
        }
        Ok(())
    }
}

/// Automatically attaches matching cookies from a [`CookieJar`] on requests
/// and persists `Set-Cookie` headers from responses.
#[derive(Clone, Debug)]
pub struct CookieJarInterceptor {
    jar: Arc<RwLock<CookieJar>>,
}

impl CookieJarInterceptor {
    /// Create an interceptor owning a fresh [`CookieJar`] backed by `ctx`.
    #[must_use]
    pub fn new(ctx: Ctx) -> Self {
        Self {
            jar: Arc::new(RwLock::new(CookieJar::new(ctx))),
        }
    }

    /// Create an interceptor sharing an existing [`CookieJar`].
    #[must_use]
    pub fn from_jar(jar: Arc<RwLock<CookieJar>>) -> Self {
        Self { jar }
    }

    /// Return the shared [`CookieJar`] handle.
    #[must_use]
    pub fn jar(&self) -> Arc<RwLock<CookieJar>> {
        Arc::clone(&self.jar)
    }
}

#[async_trait::async_trait]
impl ClientInterceptor for CookieJarInterceptor {
    async fn on_request(
        &self,
        _ctx: &Ctx,
        req: &mut PreparedRequest,
    ) -> Result<(), HttpClientError> {
        let cookie_header = {
            let guard = self.jar.read().map_err(|_| HttpClientError::InvalidState)?;
            let matched = guard.get_for_url(&req.url);
            if matched.is_empty() {
                None
            } else {
                let mut pairs: Vec<String> = matched
                    .into_iter()
                    .map(|c| format!("{}={}", c.name, c.value))
                    .collect();
                pairs.sort();
                Some(pairs.join("; "))
            }
        };

        if let Some(value) = cookie_header {
            req.headers.insert(SimpleHeader::COOKIE, vec![value]);
        }
        Ok(())
    }

    async fn on_response(
        &self,
        _ctx: &Ctx,
        req: &InterceptedRequestMeta,
        resp: &mut SimpleResponse<SendSafeBody>,
    ) -> Result<(), HttpClientError> {
        let set_cookies: Vec<String> = resp
            .get_headers_ref()
            .iter()
            .filter(|(k, _)| k.to_string().eq_ignore_ascii_case("set-cookie"))
            .flat_map(|(_, vals)| vals.iter().cloned())
            .collect();

        if set_cookies.is_empty() {
            return Ok(());
        }

        let request_host = req
            .url
            .authority()
            .map_or_default(|a| a.host().to_string_for_display());

        let mut guard = self.jar.write().map_err(|_| HttpClientError::InvalidState)?;
        for raw in set_cookies {
            if let Ok(mut cookie) = Cookie::parse(&raw) {
                // Scope host-only cookies to the origin host so they never leak across origins.
                if cookie.domain.is_none() && !request_host.is_empty() {
                    cookie.domain = Some(request_host.clone());
                }
                if cookie.path.is_none() {
                    cookie.path = Some("/".to_string());
                }
                guard.add(cookie);
            }
        }
        Ok(())
    }
}

/// Retry policy configuration for [`RetryInterceptor`].
///
/// Defaults match standard HTTP client retry practices (at most 3 retries on
/// idempotent methods for 429/5xx statuses, honoring `Retry-After`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetryConfig {
    /// Maximum number of retry attempts after the initial request (default: 3).
    pub max_retries: usize,
    /// Initial backoff delay before the first retry (default: 100 ms).
    pub base_backoff: Duration,
    /// Upper bound on any computed backoff or `Retry-After` delay (default: 10 s).
    pub max_backoff: Duration,
    /// HTTP status codes eligible for retry (default: 429, 500, 502, 503, 504).
    pub retryable_statuses: Vec<usize>,
    /// Whether to honor the response `Retry-After` header (default: true).
    pub honor_retry_after: bool,
    /// Restrict retries to idempotent methods (`GET`, `HEAD`, `PUT`, `DELETE`, `OPTIONS`, `TRACE`).
    pub idempotent_only: bool,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_backoff: Duration::from_millis(100),
            max_backoff: Duration::from_secs(10),
            retryable_statuses: vec![429, 500, 502, 503, 504],
            honor_retry_after: true,
            idempotent_only: true,
        }
    }
}

impl RetryConfig {
    /// Set maximum retry attempts.
    #[must_use]
    pub fn with_max_retries(mut self, max_retries: usize) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set base backoff duration.
    #[must_use]
    pub fn with_base_backoff(mut self, base_backoff: Duration) -> Self {
        self.base_backoff = base_backoff;
        self
    }

    /// Set maximum backoff cap.
    #[must_use]
    pub fn with_max_backoff(mut self, max_backoff: Duration) -> Self {
        self.max_backoff = max_backoff;
        self
    }

    /// Replace the list of retryable HTTP status codes.
    #[must_use]
    pub fn with_retryable_statuses(mut self, statuses: Vec<usize>) -> Self {
        self.retryable_statuses = statuses;
        self
    }

    /// Control whether `Retry-After` response headers override exponential backoff.
    #[must_use]
    pub fn with_honor_retry_after(mut self, honor: bool) -> Self {
        self.honor_retry_after = honor;
        self
    }

    /// Control whether retries are restricted to idempotent HTTP methods.
    #[must_use]
    pub fn with_idempotent_only(mut self, idempotent_only: bool) -> Self {
        self.idempotent_only = idempotent_only;
        self
    }
}

/// Configurable retry policy that honors `Retry-After` using [`Ctx`] clock and timer.
#[derive(Clone, Debug, Default)]
pub struct RetryInterceptor {
    /// Active retry configuration.
    pub config: RetryConfig,
}

impl RetryInterceptor {
    /// Create a retry interceptor from `config`.
    #[must_use]
    pub fn new(config: RetryConfig) -> Self {
        Self { config }
    }

    /// Return true when `method` is eligible for retry under this policy.
    #[must_use]
    pub fn is_method_retryable(&self, method: &SimpleMethod) -> bool {
        if !self.config.idempotent_only {
            return true;
        }
        matches!(
            method,
            SimpleMethod::GET
                | SimpleMethod::HEAD
                | SimpleMethod::PUT
                | SimpleMethod::DELETE
                | SimpleMethod::OPTIONS
                | SimpleMethod::TRACE
        )
    }

    /// Return true when `status` is listed in `retryable_statuses`.
    #[must_use]
    pub fn is_status_retryable(&self, status: &Status) -> bool {
        let code = status.clone().into_usize();
        self.config.retryable_statuses.contains(&code)
    }

    /// Compute the wait duration before retry `attempt` (0-indexed), honoring
    /// `Retry-After` when enabled and capping at `max_backoff`.
    #[must_use]
    pub fn retry_delay(
        &self,
        attempt: usize,
        resp: Option<&SimpleResponse<SendSafeBody>>,
        ctx: &Ctx,
    ) -> Duration {
        if self.config.honor_retry_after {
            if let Some(header_val) = resp.and_then(|r| r.header("retry-after")) {
                if let Some(clock) = ctx.try_clock() {
                    if let Some(delay) = parse_retry_after(header_val, clock.wall_now()) {
                        return delay.min(self.config.max_backoff);
                    }
                }
            }
        }

        let shift = u32::try_from(attempt).unwrap_or(16).min(16);
        let multiplier = 1u32.checked_shl(shift).unwrap_or(u32::MAX);
        self.config
            .base_backoff
            .saturating_mul(multiplier)
            .min(self.config.max_backoff)
    }
}

/// Parse an HTTP `Retry-After` header (either integer delay-seconds or RFC 2822 / IMF-fixdate).
fn parse_retry_after(value: &str, now: SystemTime) -> Option<Duration> {
    let trimmed = value.trim();
    if let Ok(seconds) = trimmed.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }

    if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(trimmed) {
        let target_secs = u64::try_from(dt.timestamp()).ok()?;
        let now_secs = now.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs();
        let diff = target_secs.saturating_sub(now_secs);
        return Some(Duration::from_secs(diff));
    }

    None
}

/// Snapshot of a replayable request body (`None`, `Bytes`, or `Text`).
enum ReplayableBody {
    None,
    Bytes(Vec<u8>),
    Text(String),
}

impl ReplayableBody {
    fn try_clone_from(body: &SendSafeBody) -> Option<Self> {
        match body {
            SendSafeBody::None => Some(Self::None),
            SendSafeBody::Bytes(b) => Some(Self::Bytes(b.clone())),
            SendSafeBody::Text(t) => Some(Self::Text(t.clone())),
            _ => None,
        }
    }

    fn to_send_safe_body(&self) -> SendSafeBody {
        match self {
            Self::None => SendSafeBody::None,
            Self::Bytes(b) => SendSafeBody::Bytes(b.clone()),
            Self::Text(t) => SendSafeBody::Text(t.clone()),
        }
    }
}

/// Wraps any `Arc<dyn HttpClient>` with [`ClientInterceptor`] hooks and optional
/// [`RetryInterceptor`] retries.
pub struct InterceptedHttpClient {
    inner: Arc<dyn HttpClient>,
    ctx: Ctx,
    interceptors: Vec<Arc<dyn ClientInterceptor>>,
    retry: Option<RetryInterceptor>,
}

impl InterceptedHttpClient {
    /// Create a new intercepted client wrapping `inner`.
    #[must_use]
    pub fn new(inner: Arc<dyn HttpClient>, ctx: Ctx) -> Self {
        Self {
            inner,
            ctx,
            interceptors: Vec::new(),
            retry: None,
        }
    }

    /// Add one [`ClientInterceptor`] to the execution chain.
    #[must_use]
    pub fn with_interceptor(mut self, interceptor: Arc<dyn ClientInterceptor>) -> Self {
        self.interceptors.push(interceptor);
        self
    }

    /// Add multiple [`ClientInterceptor`] instances in order.
    #[must_use]
    pub fn with_interceptors(mut self, interceptors: Vec<Arc<dyn ClientInterceptor>>) -> Self {
        self.interceptors.extend(interceptors);
        self
    }

    /// Configure a [`RetryInterceptor`] on this client.
    #[must_use]
    pub fn with_retry(mut self, retry: RetryInterceptor) -> Self {
        self.retry = Some(retry);
        self
    }

    async fn run_on_request(&self, req: &mut PreparedRequest) -> Result<(), HttpClientError> {
        for interceptor in &self.interceptors {
            interceptor.on_request(&self.ctx, req).await?;
        }
        Ok(())
    }

    async fn run_on_response(
        &self,
        meta: &InterceptedRequestMeta,
        resp: &mut SimpleResponse<SendSafeBody>,
    ) -> Result<(), HttpClientError> {
        for interceptor in self.interceptors.iter().rev() {
            interceptor.on_response(&self.ctx, meta, resp).await?;
        }
        Ok(())
    }

    async fn sleep_backoff(&self, delay: Duration) -> Result<(), HttpClientError> {
        if delay.is_zero() {
            return Ok(());
        }
        let clock = self.ctx.try_clock().ok_or_else(|| {
            HttpClientError::Reason("missing clock in Ctx for retry backoff".to_string())
        })?;
        let timer = self
            .ctx
            .try_timer()
            .map_err(|err| HttpClientError::FailedWith(Box::new(err)))?;
        let deadline = clock.now() + delay;
        timer.sleep_until(self.ctx.clone(), deadline).await;
        Ok(())
    }
}

struct FailedExchangeTask {
    error: Option<Arc<dyn std::error::Error + Send + Sync + 'static>>,
}

impl foundation_core::valtron::TaskIterator for FailedExchangeTask {
    type Ready = HttpExchange;
    type Pending = HttpExchangePending;

    fn next_status(
        &mut self,
        _ctx: Ctx,
    ) -> Option<foundation_core::valtron::TaskStatus<Self::Ready, Self::Pending>> {
        self.error
            .take()
            .map(|err| foundation_core::valtron::TaskStatus::Ready(HttpExchange::Failed(err)))
    }
}

#[async_trait::async_trait]
impl HttpClient for InterceptedHttpClient {
    async fn send_async(
        &self,
        req: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        let can_retry = self
            .retry
            .as_ref()
            .is_some_and(|r| r.config.max_retries > 0 && r.is_method_retryable(&req.method));

        let replay_template = if can_retry {
            ReplayableBody::try_clone_from(&req.body).map(|body| {
                (
                    req.method.clone(),
                    req.url.clone(),
                    req.headers.clone(),
                    body,
                )
            })
        } else {
            None
        };

        let max_attempts = match (&self.retry, &replay_template) {
            (Some(retry), Some(_)) => retry.config.max_retries.saturating_add(1),
            _ => 1,
        };

        let mut current_req = Some(req);

        for attempt in 0..max_attempts {
            let mut attempt_req = if let Some(first) = current_req.take() {
                first
            } else {
                let (method, url, headers, body) = replay_template
                    .as_ref()
                    .expect("replay template exists when max_attempts > 1");
                PreparedRequest {
                    method: method.clone(),
                    url: url.clone(),
                    headers: headers.clone(),
                    body: body.to_send_safe_body(),
                    extensions: crate::shared::http::Extensions::new(),
                    body_readiness: None,
                }
            };

            self.run_on_request(&mut attempt_req).await?;
            let meta = InterceptedRequestMeta::from_request(&attempt_req);
            let outcome = self.inner.send_async(attempt_req).await;

            match outcome {
                Ok(mut resp) => {
                    self.run_on_response(&meta, &mut resp).await?;
                    let should_retry = attempt + 1 < max_attempts
                        && self
                            .retry
                            .as_ref()
                            .is_some_and(|r| r.is_status_retryable(&resp.get_status()));
                    if should_retry {
                        if let Some(ref retry) = self.retry {
                            let delay = retry.retry_delay(attempt, Some(&resp), &self.ctx);
                            self.sleep_backoff(delay).await?;
                        }
                        continue;
                    }
                    return Ok(resp);
                }
                Err(err) => {
                    let is_transient = matches!(
                        err,
                        HttpClientError::ConnectionError
                            | HttpClientError::ReadError
                            | HttpClientError::WriteFailed
                            | HttpClientError::Timeout
                    );
                    if attempt + 1 < max_attempts && is_transient {
                        if let Some(ref retry) = self.retry {
                            let delay = retry.retry_delay(attempt, None, &self.ctx);
                            self.sleep_backoff(delay).await?;
                        }
                        continue;
                    }
                    return Err(err);
                }
            }
        }

        Err(HttpClientError::FailedExecution)
    }

    async fn send_sse_async(
        &self,
        mut req: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        self.run_on_request(&mut req).await?;
        self.inner.send_sse_async(req).await
    }

    fn send(&self, req: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        futures_lite::future::block_on(self.send_async(req))
    }

    fn send_sse(&self, mut req: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        futures_lite::future::block_on(self.run_on_request(&mut req))?;
        self.inner.send_sse(req)
    }

    fn open_exchange(&self, mut req: PreparedRequest) -> HttpExchangeClientTask {
        if let Err(err) = futures_lite::future::block_on(self.run_on_request(&mut req)) {
            return Box::new(FailedExchangeTask {
                error: Some(Arc::new(err)),
            });
        }
        self.inner.open_exchange(req)
    }
}

/// Combined HTTP + WebSocket wrapper used by [`crate::HttpClientBuilder`] when
/// interceptors or retry policies are configured.
pub struct InterceptedNetClient {
    http: InterceptedHttpClient,
    ws: DynNetClient,
}

impl InterceptedNetClient {
    /// Wrap `inner` with `interceptors` and optional `retry`.
    #[must_use]
    pub fn new(
        inner: DynNetClient,
        ctx: Ctx,
        interceptors: Vec<Arc<dyn ClientInterceptor>>,
        retry: Option<RetryInterceptor>,
    ) -> Self {
        let http_inner: Arc<dyn HttpClient> = inner.clone();
        let mut http = InterceptedHttpClient::new(http_inner, ctx).with_interceptors(interceptors);
        if let Some(retry) = retry {
            http = http.with_retry(retry);
        }
        Self { http, ws: inner }
    }
}

#[async_trait::async_trait]
impl HttpClient for InterceptedNetClient {
    async fn send_async(
        &self,
        req: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        self.http.send_async(req).await
    }

    async fn send_sse_async(
        &self,
        req: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        self.http.send_sse_async(req).await
    }

    fn send(&self, req: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        self.http.send(req)
    }

    fn send_sse(&self, req: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        self.http.send_sse(req)
    }

    fn open_exchange(&self, req: PreparedRequest) -> HttpExchangeClientTask {
        self.http.open_exchange(req)
    }
}

impl WebSocketConnector for InterceptedNetClient {
    fn open_websocket(
        &self,
        url: &str,
        config: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        self.ws.open_websocket(url, config)
    }

    fn open_websocket_task(
        &self,
        url: &str,
        config: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        self.ws.open_websocket_task(url, config)
    }
}
