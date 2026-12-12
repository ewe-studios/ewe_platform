//! User-facing API for HTTP client request execution.
//!
//! WHY: Provides clean, ergonomic API that completely hides `TaskIterator` complexity.
//! Users interact with simple methods like `.introduction()`, `.body()`, and `.send()`
//! without needing to understand the underlying executor mechanics.
//!
//! WHAT: Implements `ClientRequest` which wraps HTTP request execution. Supports both
//! progressive reading (intro first, then body) and one-shot execution (send everything).
//! Manages internal state machine for request lifecycle.
//!
//! HOW: Wraps `HttpRequestTask` execution via `execute()`. Uses internal state enum
//! to track progress through request lifecycle. Platform-aware executor driving
//! (single-threaded on WASM/multi=off, multi-threaded with multi=on).

use crate::http::{
    HttpClientConnection, HttpConnectionPool, HttpRequestPending, RequestIntro, SendRequestTask,
};
use crate::shared::client::{ClientConfig, DnsResolver, PreparedRequest, ResponseIntro};
use crate::shared::http::{
    HttpClientError, IncomingResponseParts, SendSafeBody, SimpleHeader, SimpleHeaders,
    SimpleResponse, Status,
};
use foundation_context::Ctx;
use foundation_core::valtron::{
    self, DrivenStreamIterator, MapDone, SplitCollectorMapContinuation, SplitCollectorMapObserver,
    Stream, StreamIteratorExt, TaskIteratorExt,
};
use std::sync::Arc;

pub type DrivenBodyStream<R> = DrivenStreamIterator<
    SplitCollectorMapContinuation<SendRequestTask<R>, (ResponseIntro, SimpleHeaders)>,
>;

pub type MappedDrivenBodyStream<R> =
    MapDone<DrivenBodyStream<R>, Result<(HttpClientConnection, SendSafeBody), HttpClientError>>;

pub type RequestIntroStream =
    SplitCollectorMapObserver<(ResponseIntro, SimpleHeaders), HttpRequestPending>;

/// Internal state for progressive request reading.
///
/// WHY: `ClientRequest` supports both progressive reading (introduction, then body)
/// and one-shot reading (send). This requires tracking execution state between
/// method calls.
///
/// WHAT: State machine tracking request lifecycle. Stores iterator and partial
/// results (intro, headers, stream) for progressive consumption.
///
/// HOW: Transitions from `NotStarted` -> Executing -> Completed. Executing state
/// holds all intermediate data needed for progressive reading.
#[derive(PartialEq, Eq, PartialOrd, Clone)]
pub enum ClientRequestState {
    NotStarted,
    Executing,
    Failed,
}

impl core::fmt::Debug for ClientRequestState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed => write!(f, "Failed"),
            Self::Executing => write!(f, "Executing"),
            Self::NotStarted => write!(f, "NotStarted"),
        }
    }
}

pub struct FinalizedResponse<T, R: DnsResolver + 'static>(
    Option<SimpleResponse<T>>,
    Option<Arc<HttpConnectionPool<R>>>,
    Option<HttpClientConnection>,
    /// The context whose clock stamps the connection when it returns to the pool.
    Option<Ctx>,
);

/// The result of [`ClientRequest::send_detached`]: the response, the
/// connection and the pool. No guard returns the connection to the pool.
pub type DetachedResponse<R> = (
    SimpleResponse<SendSafeBody>,
    HttpClientConnection,
    Arc<HttpConnectionPool<R>>,
);

/// The parts returned by [`FinalizedResponse::into_parts`]: status, headers,
/// body, connection pool and connection.
pub type FinalizedResponseParts<T, R> = (
    Status,
    SimpleHeaders,
    T,
    Option<Arc<HttpConnectionPool<R>>>,
    Option<HttpClientConnection>,
);

impl<T, R: DnsResolver + 'static> core::fmt::Display for FinalizedResponse<T, R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.0 {
            Some(resp) => core::fmt::Display::fmt(resp, f),
            None => f.write_str("FinalizedResponse(taken)"),
        }
    }
}

impl<T, R: DnsResolver + 'static> core::fmt::Debug for FinalizedResponse<T, R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.0 {
            Some(resp) => core::fmt::Display::fmt(resp, f),
            None => f.write_str("FinalizedResponse(taken)"),
        }
    }
}

impl<T, R: DnsResolver + 'static> FinalizedResponse<T, R> {
    pub fn new(
        response: SimpleResponse<T>,
        conn: HttpClientConnection,
        pool: Arc<HttpConnectionPool<R>>,
        ctx: Ctx,
    ) -> Self {
        Self(Some(response), Some(pool), Some(conn), Some(ctx))
    }

    /// Check if the response status is successful (2xx).
    ///
    /// # Returns
    ///
    /// `true` if status code is in range 200-299, `false` otherwise.
    #[must_use]
    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn is_success(&self) -> bool {
        let status_code = self
            .0
            .as_ref()
            .expect("response already taken")
            .get_status()
            .into_usize();
        (200..=299).contains(&status_code)
    }
}

impl<T, R: DnsResolver + 'static> FinalizedResponse<T, R> {
    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn get_status(&self) -> Status {
        self.0
            .as_ref()
            .expect("response already taken")
            .get_status()
    }

    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn get_headers_ref(&self) -> &SimpleHeaders {
        self.0
            .as_ref()
            .expect("response already taken")
            .get_headers_ref()
    }

    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn get_headers_mut(&mut self) -> &mut SimpleHeaders {
        self.0
            .as_mut()
            .expect("response already taken")
            .get_headers_mut()
    }

    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn get_body_ref(&self) -> &T {
        self.0
            .as_ref()
            .expect("response already taken")
            .get_body_ref()
    }

    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn get_body_mut(&mut self) -> &mut T {
        self.0
            .as_mut()
            .expect("response already taken")
            .get_body_mut()
    }

    /// The context of the call that made this response.
    ///
    /// A caller that takes the parts with [`Self::into_parts`] passes this
    /// context to [`HttpConnectionPool::return_to_pool`]. The pool then stamps
    /// the connection with the clock of the call. `None` after `into_parts`.
    #[must_use]
    pub fn ctx(&self) -> Option<&Ctx> {
        self.3.as_ref()
    }

    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn into_parts(mut self) -> FinalizedResponseParts<T, R> {
        let response = self.0.take().expect("response already taken");
        let status = response.get_status();
        let headers = response.get_headers_ref().clone();
        let body = response.take_body();
        let pool = self.1.take();
        let conn = self.2.take();
        (status, headers, body, pool, conn)
    }
}

impl<T, R: DnsResolver + 'static> Drop for FinalizedResponse<T, R> {
    fn drop(&mut self) {
        let connection_close = self
            .0
            .as_ref()
            .and_then(|resp| resp.get_headers_ref().get(&SimpleHeader::CONNECTION))
            .is_some_and(|vals| vals.iter().any(|v| v.eq_ignore_ascii_case("close")));

        if let (Some(pool), Some(mut stream), Some(ctx)) =
            (self.1.take(), self.2.take(), self.3.take())
        {
            if connection_close {
                tracing::debug!("[pool] Connection: close header found, dropping connection");
                return;
            }
            tracing::debug!("[pool] draining stream and returning to pool");
            stream.drain_stream();
            pool.return_to_pool(stream, &ctx);
        }
        let _ = self.0.take();
    }
}

/// User-facing HTTP request execution handle.
///
/// WHY: Provides ergonomic API for executing HTTP requests with multiple consumption
/// patterns. Hides all `TaskIterator` and executor complexity from users.
///
/// WHAT: Wrapper around HTTP request execution that supports:
/// - Progressive reading: `.introduction()` then `.body()`
/// - One-shot execution: `.send()`
/// - Streaming: `.parts()` iterator
/// - Collection: `.collect()` all parts
///
/// HOW: Internally manages `HttpRequestTask` lifecycle via state machine.
/// Platform-aware executor driving (single vs multi).
/// Generic over DNS resolver for flexibility.
///
/// # Type Parameters
///
/// * `R` - DNS resolver type implementing `DnsResolver` trait
///
/// # Examples
///
/// ```no_run
/// use foundation_netio::http::NativeHttpClient;
///
/// let ctx = foundation_context::Ctx::try_host().unwrap();
/// let client = NativeHttpClient::from_system();
/// let response = client
///     .get("http://example.com")
///     .unwrap()
///     .build_client()
///     .unwrap()
///     .send(&ctx)
///     .unwrap();
/// assert_eq!(response.get_status().into_usize(), 200);
/// ```
pub struct ClientRequest<R: DnsResolver + 'static> {
    /// Client configuration (timeouts, redirects, etc.)
    config: ClientConfig,

    /// Connection pool for reuse
    pool: Arc<HttpConnectionPool<R>>,

    /// The prepared HTTP request to execute
    prepared_request: Option<PreparedRequest>,

    /// Internal state machine for progressive reading
    task_state: ClientRequestState,

    /// Whether the caller reads the response body on a non-blocking socket and
    /// parks on readiness (see [`Self::with_async_body_reader`]).
    async_body_reader: bool,
}

impl<R: DnsResolver + 'static> ClientRequest<R> {
    /// Creates a new client request (internal constructor).
    ///
    /// WHY: `NativeHttpClient` needs to construct `ClientRequest` instances from
    /// `PreparedRequest`. This constructor is internal to the client module.
    ///
    /// WHAT: Initializes request in `NotStarted` state with all necessary data.
    ///
    /// HOW: Stores all parameters for later execution. Doesn't start execution
    /// until user calls a consumption method.
    ///
    /// # Arguments
    ///
    /// * `prepared` - The prepared HTTP request with method, URL, headers, body
    /// * `resolver` - DNS resolver for hostname resolution
    /// * `config` - Client configuration (timeouts, redirects, pooling)
    /// * `pool` - Optional connection pool for reuse
    ///
    /// # Returns
    ///
    /// A new `ClientRequest` ready to execute.
    #[must_use]
    pub fn new(
        prepared: PreparedRequest,
        config: ClientConfig,
        pool: Arc<HttpConnectionPool<R>>,
    ) -> Self {
        Self {
            config,
            pool,
            prepared_request: Some(prepared),
            task_state: ClientRequestState::NotStarted,
            async_body_reader: false,
        }
    }

    /// Mark the response body for an asynchronous reader that parks on socket
    /// readiness.
    ///
    /// WHY: the body readers stop after a `max_retries` run of `WouldBlock`
    /// reads. That budget is sized for a blocking read, where each retry waited
    /// out a read timeout. An asynchronous reader parks on readiness instead,
    /// and a readable edge does not always carry application data: a TLS record
    /// can arrive over several TCP segments, and a TLS control record carries
    /// none. Counting those wakes against the blocking budget ended a healthy
    /// body early (issue #861).
    ///
    /// WHAT: when the connection reports readiness, the response body gets no
    /// consecutive-retry budget, so only the framing ends it: the promised
    /// `Content-Length` or the terminating chunk. On a transport without
    /// readiness the blocking budget stands, so a stalled blocking read still
    /// ends in a typed timeout.
    #[must_use]
    pub fn with_async_body_reader(mut self) -> Self {
        self.async_body_reader = true;
        self
    }

    pub(crate) fn without_redirects(mut self) -> Self {
        self.config.max_redirects = 0;
        self
    }

    pub fn get_pool(&self) -> Arc<HttpConnectionPool<R>> {
        self.pool.clone()
    }

    /// Executes complete request and returns full response.
    ///
    /// WHY: Most use cases want the full response in one shot. This is the most
    /// ergonomic API for typical HTTP requests.
    ///
    /// WHAT: Executes HTTP request, drives executor to completion, collects all
    /// parts (intro, headers, body), constructs `SimpleResponse`, returns stream
    /// to pool if enabled.
    ///
    /// HOW: Creates and spawns `HttpRequestTask`, drives executor (platform-aware),
    /// collects all `IncomingResponseParts`, assembles `SimpleResponse`, handles
    /// connection pooling if configured.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The caller context. Its clock stamps the connection when the
    ///   response returns it to the pool.
    ///
    /// # Returns
    ///
    /// `SimpleResponse<SimpleBody>` with status, headers, and body.
    ///
    /// # Errors
    ///
    /// Returns `HttpClientError` if:
    /// - Request already executed
    /// - DNS resolution fails
    /// - Connection fails
    /// - Request/response parsing fails
    ///
    /// # Panics
    ///
    /// Panics if the response intro or body is unexpectedly missing after successful execution.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use foundation_netio::http::NativeHttpClient;
    /// use foundation_netio::shared::http::Status;
    ///
    /// let ctx = foundation_context::Ctx::try_host().unwrap();
    /// let client = NativeHttpClient::from_system();
    /// let response = client
    ///     .get("http://example.com")
    ///     .unwrap()
    ///     .build_client()
    ///     .unwrap()
    ///     .send(&ctx)
    ///     .unwrap();
    /// assert_eq!(response.get_status(), Status::OK);
    /// ```
    #[tracing::instrument(skip(self, ctx))]
    pub fn send(self, ctx: &Ctx) -> Result<FinalizedResponse<SendSafeBody, R>, HttpClientError> {
        let (response, conn, pool) = self.send_detached()?;
        Ok(FinalizedResponse::new(response, conn, pool, ctx.clone()))
    }

    /// Executes the request and returns the response, the connection and the pool.
    ///
    /// Unlike [`Self::send`], no guard returns the connection to the pool when
    /// the response drops. The caller owns the connection. The caller that
    /// returns it to the pool passes its own `Ctx` to
    /// [`HttpConnectionPool::return_to_pool`].
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    ///
    /// # Panics
    ///
    /// Panics if the response intro or body is missing after success.
    #[tracing::instrument(skip(self))]
    pub fn send_detached(mut self) -> Result<DetachedResponse<R>, HttpClientError> {
        let (intro_stream, body_stream) = self.start()?;

        // IMPORTANT: We need to drive the body_stream first has
        // it determines if the observer ever gets the value
        // in the first place.
        //
        // Due to the need to support synchronouse execution, we need to
        // proces the body_stream first to ensure the intro observer
        // also receives the intro headers and we can complete
        // the request and easily also capture any errors that
        // might occur later.
        let mut response_body: Option<(HttpClientConnection, SendSafeBody)> = None;

        tracing::trace!("Read body stream for response body");
        for body_element in body_stream {
            if let Stream::Next(value) = body_element {
                let res = value?;
                response_body = Some(res);
                break;
            }
        }

        // If no intro data, check body stream for errors (e.g., TooManyRedirects)
        let mut intro_data: Option<(ResponseIntro, SimpleHeaders)> = None;

        for intro_element in intro_stream {
            if let Stream::Next(value) = intro_element {
                intro_data = Some(value);
                break;
            }
        }

        if intro_data.is_none() {
            // for body_element in body_stream {
            //     if let Stream::Next(Err(err)) = body_element {
            //         return Err(err);
            //     }
            // }
            return Err(HttpClientError::InvalidRequestState);
        }

        // Build complete response
        let (intro, headers) = intro_data.expect("should have intro");
        let (conn, body) = response_body.expect("should have body");
        let response = SimpleResponse::new(intro.status, headers, body);

        Ok((response, conn, self.pool.clone()))
    }

    /// Internal helper to start request execution.
    ///
    /// WHY: Multiple methods need to start execution if not already started.
    /// Centralizes the logic.
    ///
    /// WHAT: Creates `HttpRequestTask`, spawns via `execute_task()`, transitions
    /// state to Executing.
    ///
    /// HOW: Takes `PreparedRequest`, creates task with resolver and config,
    /// spawns using platform-appropriate executor, stores iterator in state.
    ///
    /// # Errors
    ///
    /// Returns `HttpClientError` if:
    /// - No connection pool is available
    /// - Request is not in the correct state to start
    /// - No prepared request to send
    /// - Middleware processing fails
    /// - Task spawning fails
    #[tracing::instrument(skip(self))]
    pub fn start(
        &mut self,
    ) -> Result<(RequestIntroStream, MappedDrivenBodyStream<R>), HttpClientError> {
        if self.task_state != ClientRequestState::NotStarted {
            return Err(HttpClientError::InvalidReadState);
        }

        if self.task_state == ClientRequestState::Failed {
            return Err(HttpClientError::FailedExecution);
        }

        // Take the prepared request to avoid cloning
        let Some(request) = self.prepared_request.take() else {
            return Err(HttpClientError::NoRequestToSend);
        };

        // Transition to Executing state
        self.task_state = ClientRequestState::Executing;

        // Create HttpRequestTask with pool and control
        let mut task = SendRequestTask::new(
            request,
            self.config.max_redirects,
            self.pool.clone(),
            self.config.clone(),
        );
        if self.async_body_reader {
            task = task.with_async_body_reader();
        }
        let (observer, task) = task.split_collect_one_map(|ready| match ready {
            RequestIntro::Success {
                stream: _,
                conn: _,
                intro,
                headers,
            } => {
                tracing::debug!("RequestIntro::Success received response: intro={:?}", intro);
                let response_intro: ResponseIntro = intro.clone().into();
                (true, Some((response_intro, headers.clone())))
            }
            RequestIntro::Failed(err) => {
                tracing::debug!("RequestIntro::Failed during execution: {err:?}");
                (false, None)
            }
        });

        // Spawn task via execute_task
        let body_stream = valtron::execute(task, None)
            .map_err(|e| HttpClientError::FailedWith(format!("Failed to spawn task: {e}").into()))
            .map(|iter| {
                iter.map_done(|done| match done {
                    RequestIntro::Success {
                        stream,
                        conn,
                        intro,
                        headers: _,
                    } => {
                        tracing::debug!("Body stream received RequestIntro::Success={:?}", intro);
                        for next_element in stream {
                            match next_element {
                                Ok(IncomingResponseParts::SKIP) => {
                                    tracing::debug!("IncomingResponseParts::Skip seen");
                                }
                                Ok(
                                    IncomingResponseParts::Intro(_, _, _)
                                    | IncomingResponseParts::Headers(_),
                                ) => {
                                    tracing::debug!(
                                        "IncomingResponseParts::Intro or Headers invalid state"
                                    );
                                    return Err(HttpClientError::InvalidReadState);
                                }
                                Ok(IncomingResponseParts::NoBody) => {
                                    tracing::debug!("IncomingResponseParts::NoBody seen");
                                    return Ok((conn, SendSafeBody::None));
                                }
                                Ok(
                                    IncomingResponseParts::SizedBody(inner)
                                    | IncomingResponseParts::StreamedBody(inner),
                                ) => {
                                    tracing::debug!(
                                        "IncomingResponseParts::Sized/Streamed body seen"
                                    );
                                    return Ok((conn, inner));
                                }
                                Err(err) => return Err(HttpClientError::ReaderError(err)),
                            }
                        }
                        Err(HttpClientError::InvalidState)
                    }
                    RequestIntro::Failed(err) => {
                        tracing::error!("Body stream received RequestIntro::Failed: {:?}", err);
                        Err(err)
                    }
                })
            })?;

        Ok((observer, body_stream))
    }

    /// Asynchronous version of `send()`. Drives both intro and body streams
    /// to completion using valtron's `into_ready_future()`, allowing the
    /// caller to `.await` without blocking the current thread.
    ///
    /// The response socket is handed back in **blocking** mode, because the
    /// synchronous body readers budget a blocking read with a read timeout. A
    /// caller that streams the response body asynchronously must call
    /// `set_nonblocking(true)` on the returned connection and attach
    /// `read_wake_source()`; otherwise the first body read blocks the valtron
    /// worker that polls it (spec 70 feature 121).
    ///
    /// The `ctx` argument is the caller context. Its clock stamps the
    /// connection when the response returns it to the pool.
    #[tracing::instrument(skip(self, ctx))]
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    pub async fn send_async(
        self,
        ctx: &Ctx,
    ) -> Result<FinalizedResponse<SendSafeBody, R>, HttpClientError> {
        let (response, conn, pool) = self.send_detached_async().await?;
        Ok(FinalizedResponse::new(response, conn, pool, ctx.clone()))
    }

    /// Asynchronous version of [`Self::send_detached`].
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    #[tracing::instrument(skip(self))]
    pub async fn send_detached_async(mut self) -> Result<DetachedResponse<R>, HttpClientError> {
        let (intro_stream, body_stream) = self.start()?;

        // Drive body first — required by split_collect_one_map ordering:
        // the body must be consumed before the observer receives intro.
        let body_result = body_stream
            .into_ready_future()
            .await
            .ok_or(HttpClientError::InvalidRequestState)?;
        let (conn, body) = body_result.0?;

        // Drive intro stream — SplitCollectorMapObserver yields (ResponseIntro, SimpleHeaders) directly
        let intro_result = intro_stream
            .into_ready_future()
            .await
            .ok_or(HttpClientError::InvalidRequestState)?;
        let (intro, headers) = intro_result.0;

        let response = SimpleResponse::new(intro.status, headers, body);

        Ok((response, conn, self.pool.clone()))
    }
}
