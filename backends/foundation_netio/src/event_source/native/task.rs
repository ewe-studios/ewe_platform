//! SSE client [`TaskIterator`](foundation_core::valtron::TaskIterator) implementation.
//!
//! WHY: Clients need a non-blocking, state-machine-based SSE consumer that
//! integrates with the valtron executor system. Enables async-like event handling
//! without async/await.
//!
//! WHAT: Implements [`EventSourceTask`] which processes SSE connections through a series
//! of states (connecting, reading events). Uses `TaskIterator` trait to yield
//! `TaskStatus` variants for each SSE event.
//!
//! HOW: State machine where each `next()` call advances through states.
//! Uses `HttpConnectionPool` for connection management with pooling support.
//! Uses `HttpResponseReader` to parse HTTP response headers before SSE parsing,
//! ensuring HTTP headers are not incorrectly parsed as SSE events.
//!
//! PHASE 1 SCOPE: Basic SSE client with `TaskIterator` pattern.
//! PHASE 2 SCOPE: Automatic reconnection with exponential backoff.
//! PHASE 3 SCOPE: Idle timeout support.

use crate::event_source::{EventSourceError, ParseResult, SseParser};
use crate::http::HttpClientConnection;
use crate::http::HttpConnectionPool;
use crate::netcap::RawStream;
use crate::shared::client::DnsResolver;
use crate::shared::http::framing::{FrameKind, FrameLimits};
use crate::shared::http::timeout::TimeoutCalculator;
use crate::shared::http::{
    Http11, HttpReaderError, HttpSendResponseReader, IncomingResponseParts, RenderHttp,
    SendSafeBody, SimpleHeader, SimpleHttpBody, SimpleIncomingRequest, SimpleMethod, Status,
};
use foundation_context::Ctx;
use foundation_core::extensions::result_ext::SendableBoxedError;
use foundation_core::url::Uri;
use foundation_core::valtron::{TaskIterator, TaskStatus};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;
use tracing::{debug, error, info, instrument, trace, warn};

/// A deterministic SSE session failure.
///
/// WHY: a dropped connection is worth another attempt, but a non-success
/// status or a frame that grew past its configured cap gives the same answer
/// on every retry. The consumer must see the failure once, as a typed value,
/// instead of a silent end of stream.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventSourceFailure {
    /// The server answered with a status other than `200 OK`.
    HttpStatus(u16),
    /// One server-sent event grew past `FrameLimits::max_sse_event`.
    SseEventTooLarge { limit: usize },
    /// The response body grew past `ClientConfig::max_body_size`.
    BodyTooLarge { limit: usize },
}

impl std::fmt::Display for EventSourceFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HttpStatus(code) => write!(f, "SSE request failed with status {code}"),
            Self::SseEventTooLarge { limit } => {
                write!(f, "server-sent event exceeds the {limit}-byte limit")
            }
            Self::BodyTooLarge { limit } => {
                write!(f, "SSE body exceeds the {limit}-byte max_body_size")
            }
        }
    }
}

/// [`EventSourceProgress`] indicates the current state of SSE connection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventSourceProgress {
    Connecting,
    Reading,
    /// A deterministic failure ended the stream. The task returns `None` on the
    /// next poll.
    Failed(EventSourceFailure),
}

/// [`EventSourceCloseReason`] indicates why an SSE connection was closed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventSourceCloseReason {
    /// Server closed the connection normally (EOF).
    Eof,
    /// Parse error occurred.
    ParseError,
    /// Idle timeout exceeded.
    IdleTimeout,
    /// Connection error.
    ConnectionError,
    /// The server answered with a status other than `200 OK`. Not retried.
    HttpStatus(u16),
    /// A configured frame cap or body cap was exceeded. Not retried.
    FrameTooLarge,
    /// The consumer dropped its handle; the socket is shut down.
    Cancelled,
}

/// Classify a stream error as a deterministic failure that a retry cannot fix.
///
/// WHY: `EventSourceTask` surfaces a non-success status and an exceeded cap as
/// `EventSourceFailure`, but the connection reset that the reconnecting task
/// retries must stay a plain error. The distinction lives here, where the
/// reader error types are known.
fn terminal_failure(err: &(dyn std::error::Error + 'static)) -> Option<EventSourceFailure> {
    let reader = err.downcast_ref::<HttpReaderError>()?;
    match reader {
        HttpReaderError::FrameTooLarge(frame) if frame.kind == FrameKind::SseEvent => {
            Some(EventSourceFailure::SseEventTooLarge { limit: frame.limit })
        }
        HttpReaderError::BodyContentSizeIsGreaterThanLimit(limit) => {
            Some(EventSourceFailure::BodyTooLarge { limit: *limit })
        }
        HttpReaderError::LineReadFailed(inner) => inner
            .downcast_ref::<std::io::Error>()
            .and_then(std::io::Error::get_ref)
            .and_then(|source| source.downcast_ref::<HttpReaderError>())
            .and_then(|source| match source {
                HttpReaderError::BodyContentSizeIsGreaterThanLimit(limit) => {
                    Some(EventSourceFailure::BodyTooLarge { limit: *limit })
                }
                _ => None,
            }),
        _ => None,
    }
}

/// [`EventSourceConfig`] holds the configuration for an SSE connection.
pub struct EventSourceConfig {
    pub url: String,
    pub method: SimpleMethod,
    pub headers: Vec<(SimpleHeader, String)>,
    pub body: Option<SendSafeBody>,
    pub last_event_id: Option<String>,
    pub timeout_calculator: TimeoutCalculator,
    /// Caps on the frame and body sizes of the response. See
    /// [`crate::shared::client::ClientConfig`].
    pub frame_limits: FrameLimits,
    /// Whole-body byte cap; `None` means no cap.
    pub max_body_size: Option<u64>,
}

enum EventSourceState {
    Init(Box<EventSourceConfig>),
    Connecting {
        url: Uri,
        request: Box<SimpleIncomingRequest>,
    },
    /// Waiting for HTTP response headers to be parsed.
    /// This state ensures we properly parse HTTP response before SSE parsing.
    AwaitingHeaders {
        conn: HttpClientConnection,
        reader: HttpSendResponseReader<SimpleHttpBody, RawStream>,
    },
    #[allow(dead_code)] // Reading state is reserved for future use
    Reading {
        conn: HttpClientConnection,
        parser: SseParser<RawStream>,
        last_activity: Instant,
    },
    /// Reading from SSE stream iterator (when body was returned as `SseStream`).
    ReadingStream {
        conn: HttpClientConnection,
        iterator: Box<dyn Iterator<Item = Result<ParseResult, SendableBoxedError>> + Send>,
        last_activity: Instant,
    },
    Closed(EventSourceCloseReason),
}

/// Render an SSE request and write it to the socket.
///
/// WHY: extracted from the connecting state so the state machine reads as one
/// step per line. It also keeps the failure handling honest — render and flush
/// results used to be discarded, so a request that never reached the wire was
/// still treated as sent and the connection hung waiting for a reply to bytes
/// that were never written.
///
/// HOW: renders into a buffer first, which is what makes the bytes traceable.
/// A wire-level mismatch (a missing header, wrong framing) surfaces only as an
/// opaque vendor 4xx; without the bytes there is no way to tell our request
/// apart from a working `curl` one.
fn send_request<W: Write>(request: SimpleIncomingRequest, writer: &mut W) -> std::io::Result<()> {
    let mut rendered: Vec<u8> = Vec::new();
    Http11::Request(request)
        .http_render_to_writer(&mut rendered)
        .map_err(|err| std::io::Error::other(format!("failed to render SSE request: {err:?}")))?;

    if tracing::enabled!(tracing::Level::TRACE) {
        trace!(
            bytes = rendered.len(),
            request = %redact_credentials(&String::from_utf8_lossy(&rendered)),
            "SSE request wire bytes"
        );
    }

    writer.write_all(&rendered)?;
    writer.flush()
}

/// Blank out credential headers in a rendered request.
///
/// WHY: the trace above prints the FULL request. Without this, a bearer token or
/// session cookie is written verbatim into every sink that has trace enabled.
fn redact_credentials(rendered: &str) -> String {
    rendered
        .split("\r\n")
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("authorization:")
                || lower.starts_with("proxy-authorization:")
                || lower.starts_with("cookie:")
            {
                let name = line.split(':').next().unwrap_or("header");
                format!("{name}: <redacted>")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}

pub struct EventSourceTask<R>
where
    R: DnsResolver + Send + 'static,
{
    state: Option<EventSourceState>,
    pool: Arc<HttpConnectionPool<R>>,
    last_event_id: Option<String>, // Track last event ID for reconnection
    timeout_calculator: TimeoutCalculator, // Timeout calculator for dynamic timeouts
    frame_limits: FrameLimits,
    max_body_size: Option<u64>,
    /// Set when the consumer drops its handle (issue #1345).
    cancel: Option<Arc<AtomicBool>>,
    /// The live connection, recorded so the guard can shut it down.
    connection_slot: Option<Arc<Mutex<Option<HttpClientConnection>>>>,
}

impl<R> EventSourceTask<R>
where
    R: DnsResolver + Send + 'static,
{
    /// Connect to an SSE endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`EventSourceError`] if the URL is invalid.
    #[instrument(skip(resolver, url), err)]
    pub fn connect(resolver: R, url: impl Into<String>) -> Result<Self, EventSourceError> {
        let url_str = url.into();
        info!(url = %url_str, "Connecting to SSE endpoint");

        // Validate URL upfront - must be a valid URI with http/https scheme
        let uri = Uri::parse(&url_str).map_err(|e| {
            error!(url = %url_str, error = ?e, "Failed to parse URL");
            EventSourceError::InvalidUrl(format!("Failed to parse URL: {url_str} - {e:?}"))
        })?;

        // Check scheme is http or https using Scheme methods
        if !uri.scheme().is_http() && !uri.scheme().is_https() {
            return Err(EventSourceError::InvalidUrl(format!(
                "Unsupported scheme: {}. Only http:// and https:// are supported.",
                uri.scheme()
            )));
        }

        debug!(scheme = ?uri.scheme(), host = ?uri.host_str(), "URL validated");

        let pool = Arc::new(HttpConnectionPool::new(
            crate::http::ConnectionPool::default(),
            resolver,
        ));

        Ok(Self {
            state: Some(EventSourceState::Init(Box::new(EventSourceConfig {
                url: url_str,
                method: SimpleMethod::GET,
                headers: Vec::new(),
                body: None,
                last_event_id: None,
                timeout_calculator: TimeoutCalculator::default(),
                frame_limits: FrameLimits::default(),
                max_body_size: None,
            }))),
            pool,
            last_event_id: None,
            timeout_calculator: TimeoutCalculator::default(),
            frame_limits: FrameLimits::default(),
            max_body_size: None,
            cancel: None,
            connection_slot: None,
        })
    }

    /// Register the consumer's cancellation token and connection slot.
    ///
    /// The task stops on its next poll after the token is set. The slot lets
    /// the guard shut the socket down so a parked read ends at once.
    #[must_use]
    pub fn with_cancel(
        mut self,
        cancel: Arc<AtomicBool>,
        connection_slot: Arc<Mutex<Option<HttpClientConnection>>>,
    ) -> Self {
        self.cancel = Some(cancel);
        self.connection_slot = Some(connection_slot);
        self
    }

    /// Connect to an SSE endpoint using an existing connection pool.
    ///
    /// WHY: Allows reuse of existing pool for connection pooling across multiple SSE connections.
    ///
    /// # Errors
    ///
    /// Returns [`EventSourceError`] if the URL is invalid.
    #[instrument(skip(pool, url), err)]
    pub fn connect_with_pool(
        url: impl Into<String>,
        pool: Arc<HttpConnectionPool<R>>,
    ) -> Result<Self, EventSourceError> {
        let url_str = url.into();
        info!(url = %url_str, "Connecting to SSE endpoint with pool");

        // Validate URL upfront - must be a valid URI with http/https scheme
        let uri = Uri::parse(&url_str).map_err(|e| {
            error!(url = %url_str, error = ?e, "Failed to parse URL");
            EventSourceError::InvalidUrl(format!("Failed to parse URL: {url_str} - {e:?}"))
        })?;

        // Check scheme is http or https using Scheme methods
        if !uri.scheme().is_http() && !uri.scheme().is_https() {
            return Err(EventSourceError::InvalidUrl(format!(
                "Unsupported scheme: {}. Only http:// and https:// are supported.",
                uri.scheme()
            )));
        }

        debug!(scheme = ?uri.scheme(), host = ?uri.host_str(), "URL validated");

        Ok(Self {
            state: Some(EventSourceState::Init(Box::new(EventSourceConfig {
                url: url_str,
                method: SimpleMethod::GET,
                headers: Vec::new(),
                body: None,
                last_event_id: None,
                timeout_calculator: TimeoutCalculator::default(),
                frame_limits: FrameLimits::default(),
                max_body_size: None,
            }))),
            pool,
            last_event_id: None,
            timeout_calculator: TimeoutCalculator::default(),
            frame_limits: FrameLimits::default(),
            max_body_size: None,
            cancel: None,
            connection_slot: None,
        })
    }

    /// Add a custom header to the request.
    #[must_use]
    pub fn with_header(mut self, name: SimpleHeader, value: impl Into<String>) -> Self {
        debug!("Adding custom header");
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.headers.push((name, value.into()));
        }
        self
    }

    #[must_use]
    pub fn with_last_event_id(mut self, last_event_id: impl Into<String>) -> Self {
        let id_string = last_event_id.into();
        debug!(last_event_id = %id_string, "Setting Last-Event-ID");
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.last_event_id = Some(id_string.clone());
        }
        self.last_event_id = Some(id_string);
        self
    }

    /// Set the request body.
    ///
    /// WHY: Some SSE endpoints (e.g. `OpenAI` chat completions) require POST with a JSON body.
    /// WHAT: Returns Self with the body configured. The method switches from GET to POST.
    #[must_use]
    pub fn with_body(mut self, body: SendSafeBody) -> Self {
        debug!("Setting request body");
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.method = SimpleMethod::POST;
            config.body = Some(body);
        }
        self
    }

    /// Set the HTTP method for the request.
    ///
    /// WHY: The reconnecting task needs to preserve the method across reconnections.
    #[must_use]
    pub fn with_method(mut self, method: SimpleMethod) -> Self {
        debug!(?method, "Setting request method");
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.method = method;
        }
        self
    }

    /// Get the last event ID seen.
    ///
    /// WHY: Reconnecting task needs to track last event ID for reconnection resume.
    /// WHAT: Returns reference to current last event ID.
    #[must_use]
    pub fn last_event_id(&self) -> Option<&str> {
        self.last_event_id.as_deref()
    }

    /// Set the timeout calculator for dynamic timeout configuration.
    ///
    /// WHY: SSE connections need configurable timeouts for idle detection and reconnection.
    /// The `TimeoutCalculator` provides dynamic timeout calculation based on context.
    /// WHAT: Returns Self with `timeout_calculator` configured.
    ///
    /// # Parameters
    ///
    /// * `calculator` - `TimeoutCalculator` for dynamic timeout computation
    #[must_use]
    pub fn with_timeout_calculator(mut self, calculator: TimeoutCalculator) -> Self {
        debug!("Setting timeout calculator");
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.timeout_calculator = calculator.clone();
        }
        self.timeout_calculator = calculator;
        self
    }

    /// Get the configured timeout calculator.
    #[must_use]
    pub fn timeout_calculator(&self) -> &TimeoutCalculator {
        &self.timeout_calculator
    }

    /// Cap the frames and the response body of this connection.
    ///
    /// WHY: the SSE client is another HTTP consumer. It must honour the same
    /// `ClientConfig::frame_limits` and `ClientConfig::max_body_size` as the
    /// ordinary request path, so one server cannot grow its buffers without
    /// bound.
    #[must_use]
    pub fn with_frame_limits(mut self, limits: FrameLimits) -> Self {
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.frame_limits = limits;
        }
        self.frame_limits = limits;
        self
    }

    /// Cap the whole response body at `max_body_size` bytes; `None` removes the
    /// cap.
    #[must_use]
    pub fn with_max_body_size(mut self, max_body_size: Option<u64>) -> Self {
        if let Some(EventSourceState::Init(ref mut config)) = self.state {
            config.max_body_size = max_body_size;
        }
        self.max_body_size = max_body_size;
        self
    }

    /// Get the close reason if the task is closed.
    ///
    /// WHY: Reconnecting task needs to know if closure was legitimate EOF or error.
    /// WHAT: Returns close reason if task is in Closed state.
    #[must_use]
    pub fn close_reason(&self) -> Option<EventSourceCloseReason> {
        match &self.state {
            Some(EventSourceState::Closed(reason)) => Some(*reason),
            _ => None,
        }
    }
}

impl<R> TaskIterator for EventSourceTask<R>
where
    R: DnsResolver + Send + 'static,
{
    type Ready = ParseResult;
    type Pending = EventSourceProgress;

    // Long by design: one match over every event-source state.
    #[allow(clippy::too_many_lines)]
    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self
            .cancel
            .as_ref()
            .is_some_and(|token| token.load(Ordering::SeqCst))
        {
            self.state = Some(EventSourceState::Closed(EventSourceCloseReason::Cancelled));
            return None;
        }

        let state = self.state.take()?;

        match state {
            EventSourceState::Init(config) => {
                debug!(state = "Init", "Preparing HTTP request");

                let url = Uri::parse(&config.url).ok()?;

                // Build the full request using SimpleIncomingRequestBuilder
                let mut builder = SimpleIncomingRequest::builder()
                    .with_uri(url.clone())
                    .with_parsed_url(&config.url);

                if let Some(body) = config.body {
                    builder = builder.with_body(body);
                }

                builder = builder.with_method(config.method);

                // `Host` is mandatory on HTTP/1.1. RFC 7230 §5.4: a server MUST
                // answer a request that lacks it with 400. Omitting it made every
                // SSE request to a spec-compliant vendor fail as a bare
                // "BadRequest", which the reconnect logic then treated as a
                // transient connection error and retried identically to
                // exhaustion.
                if let Some(host) = url.host_str() {
                    let authority = match url.port() {
                        Some(port) => format!("{host}:{port}"),
                        None => host,
                    };
                    builder = builder.add_header_raw(SimpleHeader::HOST, authority);
                }

                // Add Accept and Cache-Control headers.
                //
                // Only default `Accept` when the caller has not supplied one:
                // `add_header_raw` appends, so an SSE client that sets its own
                // produced `accept: text/event-stream, text/event-stream`.
                let caller_set_accept = config
                    .headers
                    .iter()
                    .any(|(name, _)| *name == SimpleHeader::ACCEPT);
                if !caller_set_accept {
                    builder = builder.add_header_raw(SimpleHeader::ACCEPT, "text/event-stream");
                }
                builder = builder.add_header_raw(SimpleHeader::CACHE_CONTROL, "no-cache");

                // Add custom headers
                for (name, value) in &config.headers {
                    builder = builder.add_header_raw(name.clone(), value);
                }

                // Add Last-Event-ID if present
                if let Some(ref last_id) = config.last_event_id {
                    builder = builder.add_header_raw("Last-Event-ID".to_string(), last_id);
                }

                let request = builder.build().ok()?;

                // Store last_event_id from config for initial connection
                if let Some(id) = config.last_event_id {
                    self.last_event_id = Some(id);
                }

                // Store timeout_calculator from config for initial connection
                self.timeout_calculator = config.timeout_calculator;
                self.frame_limits = config.frame_limits;
                self.max_body_size = config.max_body_size;

                // Transition to Connecting state
                self.state = Some(EventSourceState::Connecting {
                    url,
                    request: Box::new(request),
                });
                Some(TaskStatus::Pending(EventSourceProgress::Connecting))
            }

            EventSourceState::Connecting { url, request } => {
                debug!(state = "Connecting", host = %url.host_str().unwrap_or_else(|| "unknown".to_string()), "Establishing connection via pool");

                // Use HttpConnectionPool to establish connection (handles DNS + TLS)
                let Ok(connection) = self.pool.create_http_connection(&url, None, &ctx) else {
                    error!("Failed to establish HTTP connection");
                    self.state = Some(EventSourceState::Closed(
                        EventSourceCloseReason::ConnectionError,
                    ));
                    return None;
                };

                debug!(
                    state = "Connecting",
                    "Connection established, sending request"
                );

                // Let the consumer's guard shut this socket down (issue #1345).
                if let Some(slot) = &self.connection_slot {
                    *slot
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) =
                        Some(connection.clone());
                }

                // Clone the stream for response reading (keeps connection handle for pool return)
                // clone_stream() returns SharedByteBufferStream<RawStream>
                let stream = connection.clone_stream();

                let mut stream_writer = stream.clone();
                if let Err(err) = send_request(*request, &mut stream_writer) {
                    error!(?err, "Failed to send SSE request");
                    self.state = Some(EventSourceState::Closed(
                        EventSourceCloseReason::ConnectionError,
                    ));
                    return None;
                }

                debug!(state = "Connecting", "Request sent, awaiting HTTP response");

                // Create HttpResponseReader to parse HTTP response headers FIRST
                // This ensures HTTP headers are not parsed as SSE events
                // stream is already SharedByteBufferStream<RawStream>, so we use new() directly
                let reader =
                    HttpSendResponseReader::from(crate::shared::http::HttpResponseReader::new(
                        stream,
                        SimpleHttpBody::default()
                            .with_frame_limits(self.frame_limits)
                            .with_max_body_size(self.max_body_size),
                    ));

                self.state = Some(EventSourceState::AwaitingHeaders {
                    conn: connection,
                    reader,
                });
                Some(TaskStatus::Pending(EventSourceProgress::Connecting))
            }

            EventSourceState::AwaitingHeaders { conn, mut reader } => {
                debug!(state = "AwaitingHeaders", "Reading HTTP response");

                // Read through the response to get past headers
                // This ensures HTTP headers are parsed and not treated as SSE events
                let mut status: Option<Status> = None;
                let mut headers_validated = false;

                loop {
                    match reader.next() {
                        Some(Ok(IncomingResponseParts::Intro(s, _, _))) => {
                            debug!(status = ?s, "Got HTTP status");

                            // Verify status code is 200 OK
                            if s != Status::OK {
                                error!(status = ?s, "Unexpected HTTP status code");
                                let code = u16::try_from(s.into_usize()).unwrap_or(0);
                                self.state = Some(EventSourceState::Closed(
                                    EventSourceCloseReason::HttpStatus(code),
                                ));
                                return Some(TaskStatus::Pending(EventSourceProgress::Failed(
                                    EventSourceFailure::HttpStatus(code),
                                )));
                            }
                            status = Some(s);
                        }
                        Some(Ok(IncomingResponseParts::Headers(h))) => {
                            debug!(headers = ?h, "Got HTTP headers");

                            // Verify Content-Type is text/event-stream
                            let content_type = h
                                .get(&SimpleHeader::CONTENT_TYPE)
                                .and_then(|v| v.first())
                                .map(std::string::String::as_str);

                            match content_type {
                                Some(ct) if ct.contains("text/event-stream") => {
                                    debug!(content_type = %ct, "Content-Type is valid for SSE");
                                    headers_validated = true;
                                }
                                Some(ct) => {
                                    error!(content_type = %ct, "Invalid Content-Type for SSE");
                                    self.state = Some(EventSourceState::Closed(
                                        EventSourceCloseReason::ConnectionError,
                                    ));
                                    return None;
                                }
                                None => {
                                    error!("Missing Content-Type header");
                                    self.state = Some(EventSourceState::Closed(
                                        EventSourceCloseReason::ConnectionError,
                                    ));
                                    return None;
                                }
                            }
                        }
                        Some(Ok(IncomingResponseParts::StreamedBody(SendSafeBody::SseStream(
                            opt_iter,
                        )))) => {
                            debug!("Got SSE stream body");
                            // Extract the iterator from SseStream
                            if let Some(iterator) = opt_iter {
                                // The iterator reads the same socket. Set it
                                // non-blocking so a missing event returns
                                // `WouldBlock` instead of blocking this poll.
                                if let Err(err) = conn.set_nonblocking(true) {
                                    tracing::debug!(
                                        error = %err,
                                        "cannot set SSE socket non-blocking"
                                    );
                                }
                                // Transition to ReadingStream state with the iterator
                                self.state = Some(EventSourceState::ReadingStream {
                                    conn,
                                    iterator,
                                    last_activity: ctx.clock().now(),
                                });
                                return Some(TaskStatus::Pending(EventSourceProgress::Reading));
                            }
                            error!("SseStream iterator is None");
                            self.state = Some(EventSourceState::Closed(
                                EventSourceCloseReason::ConnectionError,
                            ));
                            return None;
                        }
                        Some(Ok(IncomingResponseParts::SizedBody(_))) => {
                            error!("Expected streamed SSE body, got sized body");
                            self.state = Some(EventSourceState::Closed(
                                EventSourceCloseReason::ConnectionError,
                            ));
                            return None;
                        }
                        Some(Ok(IncomingResponseParts::NoBody)) => {
                            error!("Response has no body");
                            self.state = Some(EventSourceState::Closed(
                                EventSourceCloseReason::ConnectionError,
                            ));
                            return None;
                        }
                        Some(Err(e)) => {
                            error!(error = ?e, "Failed to read HTTP response");
                            if let Some(failure) = terminal_failure(&e) {
                                self.state = Some(EventSourceState::Closed(
                                    EventSourceCloseReason::FrameTooLarge,
                                ));
                                return Some(TaskStatus::Pending(EventSourceProgress::Failed(
                                    failure,
                                )));
                            }
                            self.state = Some(EventSourceState::Closed(
                                EventSourceCloseReason::ConnectionError,
                            ));
                            return None;
                        }
                        None => {
                            if !headers_validated {
                                error!("HTTP response ended before headers");
                                self.state = Some(EventSourceState::Closed(
                                    EventSourceCloseReason::ConnectionError,
                                ));
                                return None;
                            }
                            // End of response, but this shouldn't happen for SSE
                            break;
                        }
                        _ => {
                            // Skip unknown parts
                        }
                    }
                }

                // Ensure we got a valid status and headers
                if status.is_none() || !headers_validated {
                    error!("Incomplete HTTP response");
                    self.state = Some(EventSourceState::Closed(
                        EventSourceCloseReason::ConnectionError,
                    ));
                    return None;
                }

                // We should have transitioned to ReadingStream above
                // If we're here, something went wrong
                error!("Failed to transition to ReadingStream state");
                self.state = Some(EventSourceState::Closed(
                    EventSourceCloseReason::ConnectionError,
                ));
                None
            }

            EventSourceState::Reading {
                mut parser,
                last_activity,
                conn,
            } => {
                // Calculate idle timeout from calculator for streaming context
                // An open stream is silent between events: use the stream idle
                // timeout, not the size-based read timeout (100 ms when unsized).
                let idle_timeout = self.timeout_calculator.streaming_idle_timeout();

                let idle = ctx.clock().now().saturating_duration_since(last_activity);
                if idle > idle_timeout {
                    warn!(
                        elapsed_secs = ?idle.as_secs(),
                        timeout_secs = ?idle_timeout.as_secs(),
                        "Idle timeout exceeded"
                    );
                    // Idle timeout exceeded - close connection for reconnection
                    self.state = Some(EventSourceState::Closed(
                        EventSourceCloseReason::IdleTimeout,
                    ));
                    return None;
                }

                trace!(state = "Reading", "Polling for SSE events");

                match parser.next() {
                    Some(Ok(parse_result)) => {
                        // Track last event ID from ParseResult
                        if parse_result.last_known_id.is_some() {
                            self.last_event_id.clone_from(&parse_result.last_known_id);
                        }
                        // Reset activity timestamp on successful event
                        self.state = Some(EventSourceState::Reading {
                            conn,
                            parser,
                            last_activity: ctx.clock().now(),
                        });
                        Some(TaskStatus::Ready(parse_result))
                    }
                    Some(Err(e)) => {
                        error!(error = ?e, "SSE parse error");
                        // A frame or body cap that a retry cannot lift ends the
                        // stream with the typed failure. Any other error (a
                        // reset, for example) keeps the reconnect policy.
                        if let Some(failure) = terminal_failure(&e) {
                            self.state = Some(EventSourceState::Closed(
                                EventSourceCloseReason::FrameTooLarge,
                            ));
                            return Some(TaskStatus::Pending(EventSourceProgress::Failed(failure)));
                        }
                        // I/O or parse error - close the connection
                        self.state =
                            Some(EventSourceState::Closed(EventSourceCloseReason::ParseError));
                        None
                    }
                    None => {
                        debug!(state = "Reading", "Stream EOF");
                        // EOF - stream exhausted
                        self.state = Some(EventSourceState::Closed(EventSourceCloseReason::Eof));
                        None
                    }
                }
            }

            // EventSourceState::ReadingIter variant removed - we now use SseParser directly
            // which provides the same Iterator interface
            EventSourceState::ReadingStream {
                mut iterator,
                last_activity,
                conn,
            } => {
                // Calculate idle timeout from calculator for streaming context
                // An open stream is silent between events: use the stream idle
                // timeout, not the size-based read timeout (100 ms when unsized).
                let idle_timeout = self.timeout_calculator.streaming_idle_timeout();

                let idle = ctx.clock().now().saturating_duration_since(last_activity);
                if idle > idle_timeout {
                    warn!(
                        elapsed_secs = ?idle.as_secs(),
                        timeout_secs = ?idle_timeout.as_secs(),
                        "Idle timeout exceeded"
                    );
                    // Idle timeout exceeded - close connection for reconnection
                    self.state = Some(EventSourceState::Closed(
                        EventSourceCloseReason::IdleTimeout,
                    ));
                    return None;
                }

                trace!(state = "ReadingStream", "Polling for SSE events");

                match iterator.next() {
                    Some(Ok(parse_result)) => {
                        // Track last event ID from ParseResult
                        if parse_result.last_known_id.is_some() {
                            self.last_event_id.clone_from(&parse_result.last_known_id);
                        }
                        // Reset activity timestamp on successful event
                        self.state = Some(EventSourceState::ReadingStream {
                            conn,
                            iterator,
                            last_activity: ctx.clock().now(),
                        });
                        Some(TaskStatus::Ready(parse_result))
                    }
                    Some(Err(e)) if crate::shared::client::body_reader::is_would_block(&*e) => {
                        // No complete event is buffered. Park on the
                        // connection's readiness instead of blocking the poll.
                        let signal =
                            conn.park_readiness(crate::native::readiness::IoInterest::Readable);
                        self.state = Some(EventSourceState::ReadingStream {
                            conn,
                            iterator,
                            last_activity,
                        });
                        match signal {
                            Some(signal) => Some(TaskStatus::Depends(signal)),
                            None => Some(TaskStatus::Wait),
                        }
                    }
                    Some(Err(e)) => {
                        error!(error = ?e, "SSE parse error");
                        // A frame or body cap that a retry cannot lift ends the
                        // stream with the typed failure. Any other error (a
                        // reset, for example) keeps the reconnect policy.
                        if let Some(failure) = terminal_failure(&*e) {
                            self.state = Some(EventSourceState::Closed(
                                EventSourceCloseReason::FrameTooLarge,
                            ));
                            return Some(TaskStatus::Pending(EventSourceProgress::Failed(failure)));
                        }
                        // I/O or parse error - close the connection
                        self.state =
                            Some(EventSourceState::Closed(EventSourceCloseReason::ParseError));
                        None
                    }
                    None => {
                        debug!(state = "ReadingStream", "Stream EOF");
                        // EOF - stream exhausted
                        self.state = Some(EventSourceState::Closed(EventSourceCloseReason::Eof));
                        None
                    }
                }
            }

            EventSourceState::Closed(reason) => {
                trace!(state = "Closed", reason = ?reason, "Task complete");
                None
            }
        }
    }
}
