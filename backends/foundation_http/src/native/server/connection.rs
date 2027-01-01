//! `ConnectionHandler` — valtron-driven keep-alive connection handler.
//!
//! Each accepted TCP connection becomes a valtron task that the executor
//! multiplexes. When no data is available (`WouldBlock`), the task yields
//! `TaskStatus::Delayed(duration)` with dynamic timeout calculation.
//!
//! WHY: Replaces `BackgroundJobRegistry::submit()` which blocked a thread
//! per connection. Now idle connections yield via `Delayed`, freeing the
//! thread for other work — enabling true HTTP/1.1 keep-alive multiplexing.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

#[cfg(unix)]
use std::os::unix::io::AsRawFd;

use foundation_context::Ctx;
use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::synca::WaitGroupGuard;
use foundation_core::valtron::{
    queue_waker, AnyReadiness, EventQueue, EventReadiness, EventReadinessPtr, QueueReadiness,
    ReadinessWaker, ResumeSignal, TaskIterator, TaskStatus, WakeToken,
};
#[cfg(unix)]
use foundation_iogate::FdReadiness as SocketReadiness;
use foundation_iogate::ShutdownSignal;
use foundation_netio::netcap::{ConnectionContext, RawStream};
use foundation_netio::shared::http::timeout::{TimeoutCalculator, TimeoutContext};
use foundation_netio::shared::http::{
    Extensions, HTTPStreams, Http11, HttpReaderError, Proto, RenderHttp, SendSafeBody,
    SimpleHeader, SimpleIncomingRequest, SimpleMethod, SimpleOutgoingResponse, Status,
};

use crate::native::reader::{request_status, RequestReadStop};
use crate::native::serve::Serve;
use crate::native::writer::{
    send_continue_100, send_method_not_allowed, send_not_found, send_text,
};
use crate::shared::middleware::{
    apply_response_head_hooks, encode_in_memory_body, notify_response_complete, set_header_ci,
    RequestAction, RequestMeta, ResponseHead, ResponseMiddlewareHook, ResponseSummary,
};
use crate::shared::serve::{ConnectionResult, ServeFuture, ServeOutcome};

// ---------------------------------------------------------------------------
// HandlerState

/// Outcome of running the async `HttpMiddleware::on_request` chain.
enum MiddlewarePhaseOutcome {
    Continue {
        req: SimpleIncomingRequest,
        req_ctx: Ctx,
    },
    ShortCircuit {
        req: SimpleIncomingRequest,
        req_ctx: Ctx,
        response: SimpleOutgoingResponse,
        short_circuit_index: usize,
    },
    Closed,
}

type MiddlewareFuture = Pin<Box<dyn Future<Output = MiddlewarePhaseOutcome> + Send + 'static>>;

/// State machine for the connection handler.
enum HandlerState {
    /// Waiting for the next request on an open connection.
    Idle,
    /// Retry 100-continue write after transient failure.
    CheckExpect {
        req: SimpleIncomingRequest,
        should_close: bool,
        continue_retries: usize,
    },
    /// After sending 100 Continue, waiting for client body data.
    WaitingForBody {
        req: SimpleIncomingRequest,
        should_close: bool,
        attempt: usize,
        /// Time at which the wait for the first body byte expires.
        deadline: Instant,
    },
    /// Send the `100 Continue` interim response, then wait for the body.
    ContinueWrite {
        future: ServeFuture,
        req: SimpleIncomingRequest,
        should_close: bool,
        continue_retries: usize,
    },
    /// Run middleware chain, route, and dispatch to handler.
    Processing {
        req: SimpleIncomingRequest,
        should_close: bool,
    },
    /// Polling async `HttpMiddleware::on_request` chain without blocking the worker.
    Middleware {
        future: MiddlewareFuture,
        should_close: bool,
        start: Instant,
    },
    /// A handler returned `ConnectionResult::Async`. The future is polled once per
    /// `next_status` and parked on the bridge until it resolves to a
    /// [`ServeOutcome`] or the server drains.
    Awaiting {
        future: ServeFuture,
        req_ctx: Ctx,
        should_close: bool,
        hook: Option<ResponseMiddlewareHook>,
        start: Instant,
    },
}

/// Ready once an instant has passed on the connection's clock.
struct DeadlinePassed(Instant, Ctx);

impl EventReadiness for DeadlinePassed {
    fn is_ready(&self, _dur: Option<Duration>) -> bool {
        self.1.clock().now() >= self.0
    }

    fn deadline(&self) -> Option<Instant> {
        Some(self.0)
    }

    /// Nothing signals it: the executor wakes at the deadline.
    fn register(&self, _waker: &ReadinessWaker) -> bool {
        true
    }
}

/// Ready once the server asks this connection to drain.
#[cfg(unix)]
struct ShutdownRequested(Arc<ShutdownSignal>);

#[cfg(unix)]
impl EventReadiness for ShutdownRequested {
    fn is_ready(&self, _dur: Option<Duration>) -> bool {
        self.0.probe()
    }

    /// `ShutdownSignal::turn_on` wakes the registered task.
    fn register(&self, waker: &ReadinessWaker) -> bool {
        self.0.register_readiness(waker)
    }
}

// ---------------------------------------------------------------------------
// ConnectionHandler

/// Owns one TCP connection for its lifetime, multiplexed by the valtron executor.
pub struct ConnectionHandler {
    app: std::sync::Arc<crate::shared::app::HttpApp<Arc<dyn Serve>>>,
    streams: HTTPStreams<RawStream>,
    conn: SharedByteBufferStream<RawStream>,
    client_ip: String,
    /// Connection-scoped context (peer, TLS, ALPN, …) built once at accept and
    /// shared by every request read on this connection (Decision 12 §13).
    connection: Arc<ConnectionContext>,
    /// Server shutdown signal, shared with every handler task. When set, the
    /// handler stops taking *new* keep-alive requests at its idle checkpoint but
    /// lets an in-flight request finish (cooperative, task-decided drain —
    /// Decision 12 §10).
    shutdown: Arc<ShutdownSignal>,
    /// Decrements the server's active-connection `WaitGroup` when this handler
    /// task completes (on drop), so the drain phase can wait for in-flight
    /// connections to finish (Decision 12 §10).
    _drain_guard: WaitGroupGuard,
    /// Cloned calculator for computing expect-continue delays.
    timeout_calculator: TimeoutCalculator,
    /// How long this idle keep-alive connection waits for its next request.
    idle_timeout: Duration,
    /// Whether an in-flight `Async` response may finish during the shutdown
    /// grace instead of being dropped at the drain checkpoint.
    drain_async_on_shutdown: bool,
    /// The drain grace window, measured from the first shutdown observation.
    shutdown_grace: Duration,
    /// The instant when this connection first saw the shutdown signal while an
    /// `Async` response was in flight. Set only in drain mode.
    drain_deadline: Option<Instant>,
    max_expect_attempts: usize,
    max_continue_retries: usize,
    escalation_threshold: u32,
    max_delay_cycles: u32,
    /// When set, every response carries `Alt-Svc: h3=":<port>"` (F53).
    alt_svc_h3_port: Option<u16>,
    /// The wake queue backing an `Awaiting` future's waker. One connection has at
    /// most one `Awaiting` at a time, so one unbounded queue is enough. It is
    /// drained before each poll (the `FutureTask` bridge pattern).
    wake_queue: EventQueue<WakeToken>,
    state: Option<HandlerState>,
    idle_poll_count: u32,
    idle_since: Option<Instant>,
    total_delay_cycles: u32,
    /// The engine context, seeded from the pool root `Ctx`.
    ctx: Ctx,
    /// The reactor registration this connection is parked on for its next
    /// request, refreshed at the start of every idle read.
    ///
    /// WHY refresh it before the read and not at the park: the reactor keys a
    /// latched event by the token registered with the fd. If the token is
    /// replaced at the park, an event for the next request that the drain
    /// thread has already queued under the previous token is latched against an
    /// entry that no longer exists, and the parked task never wakes — the
    /// connection stalls until its idle deadline (issue #1127). Registering
    /// before the read means the token the park waits on is the one every later
    /// event carries.
    #[cfg(unix)]
    idle_readiness: Option<Arc<SocketReadiness>>,
}

impl ConnectionHandler {
    /// Create a new connection handler.
    #[allow(
        clippy::too_many_arguments,
        reason = "the handler needs the connection, its app, its limits and its drain guard"
    )]
    pub fn new(
        app: std::sync::Arc<crate::shared::app::HttpApp<Arc<dyn Serve>>>,
        streams: HTTPStreams<RawStream>,
        conn: SharedByteBufferStream<RawStream>,
        client_ip: String,
        connection: Arc<ConnectionContext>,
        shutdown: Arc<ShutdownSignal>,
        drain_guard: WaitGroupGuard,
        config: &super::KeepAliveConfig,
        alt_svc_h3_port: Option<u16>,
        drain_async_on_shutdown: bool,
        shutdown_grace: Duration,
        ctx: Ctx,
    ) -> Self {
        let max_expect_attempts = config
            .timeout_calculator
            .config()
            .expect_continue
            .max_attempts;
        Self {
            app,
            streams,
            conn,
            client_ip,
            connection,
            shutdown,
            _drain_guard: drain_guard,
            timeout_calculator: config.timeout_calculator.clone(),
            idle_timeout: config.idle_timeout,
            drain_async_on_shutdown,
            shutdown_grace,
            drain_deadline: None,
            max_expect_attempts,
            max_continue_retries: 3,
            escalation_threshold: config.escalation_threshold,
            max_delay_cycles: config.max_delay_cycles,
            alt_svc_h3_port,
            wake_queue: EventQueue::unbounded(),
            state: Some(HandlerState::Idle),
            idle_poll_count: 0,
            idle_since: None,
            total_delay_cycles: 0,
            ctx,
            #[cfg(unix)]
            idle_readiness: None,
        }
    }

    /// Compute delay using the timeout calculator.
    fn compute_delay(&self) -> Duration {
        let ctx = TimeoutContext::default().streaming();
        self.timeout_calculator.calculate_sleep_duration(&ctx)
    }

    /// The idle timeout, the wait for the next request on an open connection.
    fn idle_timeout(&self) -> Duration {
        self.idle_timeout
    }

    /// Total time to wait for the first body byte after 100 Continue.
    fn body_wait_timeout(&self) -> Duration {
        self.timeout_calculator
            .config()
            .expect_continue
            .body_timeout
    }

    fn is_transient_error(e: &HttpReaderError) -> bool {
        // The reader's explicit non-blocking signal — "no data yet", retry (F11).
        if e.is_would_block() {
            return true;
        }
        if matches!(e, HttpReaderError::ReadFailed) {
            return true;
        }
        if matches!(e, HttpReaderError::LineReadFailed(_)) {
            let msg = e.to_string().to_lowercase();
            return msg.contains("wouldblock")
                || msg.contains("timed out")
                || msg.contains("interrupted");
        }
        false
    }

    /// Whether this HTTP/1.x handler is willing to speak `proto`.
    ///
    /// WHY: `Proto::from_str` is infallible — an unrecognised token in the
    /// request line (`GET / SPDY/3.1`) becomes `Proto::Custom(..)` rather than a
    /// parse error. `detect_protocol` decides only *which parser* gets the
    /// connection, and it accepts anything shaped like a request line; the
    /// version named inside that line is never its concern. Nothing below this
    /// point inspects the version either, so without this gate a peer can name
    /// *any* protocol and still be routed and served as though it said HTTP/1.1.
    ///
    /// HOW: Callers reject on `false` with `505` and close the connection —
    /// a version we did not agree to speak is a version whose message framing
    /// we cannot trust, so the connection cannot be reused (RFC 7231 §6.6.6).
    fn is_supported_proto(proto: &Proto) -> bool {
        matches!(proto, Proto::HTTP10 | Proto::HTTP11)
    }

    /// Whether `req`'s `Connection` header names `token`.
    fn connection_header_has(req: &SimpleIncomingRequest, token: &str) -> bool {
        req.headers
            .get(&SimpleHeader::CONNECTION)
            .is_some_and(|values| {
                values.iter().any(|value| {
                    value
                        .split(',')
                        .any(|part| part.trim().eq_ignore_ascii_case(token))
                })
            })
    }

    /// Whether the connection must close once this request has been answered.
    ///
    /// WHY: persistence is version-dependent, and the version is the one thing
    /// this handler used to ignore. Under HTTP/1.1 connections are persistent
    /// unless the client says `Connection: close`. Under HTTP/1.0 the default is
    /// the *opposite*: the connection closes unless the client opts in with
    /// `Connection: keep-alive`. Deciding on the header alone silently held HTTP
    /// /1.0 sockets open, so a 1.0 client that sent one request and expected the
    /// close waited for the idle timeout instead.
    ///
    /// `Connection: close` always wins, at either version.
    fn should_close_after(req: &SimpleIncomingRequest) -> bool {
        if Self::connection_header_has(req, "close") {
            return true;
        }
        match req.proto {
            Proto::HTTP10 => !Self::connection_header_has(req, "keep-alive"),
            _ => false,
        }
    }

    fn has_body(req: &SimpleIncomingRequest) -> bool {
        req.headers
            .get(&SimpleHeader::CONTENT_LENGTH)
            .is_some_and(|values| {
                values
                    .iter()
                    .any(|v| v.trim().parse::<u64>().is_ok_and(|n| n > 0))
            })
            || req
                .headers
                .get(&SimpleHeader::TRANSFER_ENCODING)
                .is_some_and(|values| {
                    values.iter().any(|v| {
                        v.to_lowercase()
                            .split(',')
                            .any(|part| part.trim() == "chunked")
                    })
                })
    }

    fn has_expect_continue(req: &SimpleIncomingRequest) -> bool {
        req.headers
            .get(&SimpleHeader::EXPECT)
            .is_some_and(|values| {
                values
                    .iter()
                    .any(|v| v.trim().eq_ignore_ascii_case("100-continue"))
            })
    }

    fn track_idle(&mut self) {
        if self.idle_since.is_none() {
            self.idle_since = Some(self.ctx.clock().now());
        }
    }

    fn idle_exceeded(&self) -> bool {
        match self.idle_since {
            Some(since) => {
                self.ctx.clock().now().saturating_duration_since(since) >= self.idle_timeout()
            }
            None => false,
        }
    }

    // ---- Idle state -------------------------------------------------------

    // One idle turn: the shutdown checkpoint, the keep-alive expiry and the read park.
    #[allow(clippy::too_many_lines)]
    fn handle_idle(&mut self) -> Option<TaskStatus<(), ()>> {
        // Drain checkpoint (Decision 12 §10): if the server is shutting down and
        // this connection is idle between requests, stop taking new keep-alive
        // requests and end the task. An in-flight request is never interrupted
        // here — the checkpoint only runs while idle, so the request being
        // processed in another state always completes first.
        if self.shutdown.probe() {
            tracing::trace!(
                client_ip = %self.client_ip,
                "Idle: server draining, closing keep-alive connection"
            );
            return None;
        }
        if self.idle_exceeded() {
            tracing::trace!(
                client_ip = %self.client_ip,
                "Idle timeout exceeded, closing connection"
            );
            return None;
        }
        // The delay-cycle close is for blocking transports that spin-retry on
        // `WouldBlock`. Non-blocking transports (the WireGuard overlay) never
        // accumulate delay cycles — they park on the read waker below — so the gate
        // must not apply to them, or the first request (which naturally arrives a
        // poll or two after accept) would close the connection before it lands.
        let supports_waker = self.conn.with_inner_ref(RawStream::supports_read_waker);
        if !supports_waker && self.total_delay_cycles >= self.max_delay_cycles {
            tracing::trace!(
                client_ip = %self.client_ip,
                max_delay_cycles = self.max_delay_cycles,
                "Max delay cycles exceeded, closing connection"
            );
            return None;
        }

        tracing::trace!(client_ip = %self.client_ip, "Idle: attempting to read next request");

        // Re-claim the socket on the shared reactor and re-arm its read edge
        // before the read attempt, never after: an edge that arrives while the
        // read runs must stay latched, so the park below wakes on it (see
        // `SocketReadiness::clear`). The claim must happen here, not at the
        // park, so the park waits on the token every later event carries; see
        // `Self::refresh_idle_readiness`.
        #[cfg(unix)]
        if let Some(readiness) = self.refresh_idle_readiness() {
            readiness.clear();
        }

        match request_status(&self.streams, &self.client_ip, &self.connection) {
            Ok(mut req) => {
                // The Durable Streams adapter answers 405 for any method it does
                // not match. Log the request line here so an intermittent 405 can
                // be traced back to the parsed method token.
                if !matches!(
                    &req.method,
                    SimpleMethod::GET
                        | SimpleMethod::HEAD
                        | SimpleMethod::PUT
                        | SimpleMethod::POST
                        | SimpleMethod::DELETE
                        | SimpleMethod::OPTIONS
                ) {
                    tracing::warn!(
                        client_ip = %self.client_ip,
                        method = %req.method,
                        request_line = %format!("{} {} {}", req.method, req.request_uri, req.proto),
                        "Idle: unknown request method on the connection"
                    );
                }

                // Version gate, before the body is read and before any
                // middleware or route lookup can observe the request.
                if !Self::is_supported_proto(&req.proto) {
                    tracing::warn!(
                        client_ip = %self.client_ip,
                        proto = %req.proto,
                        method = %req.method,
                        "Idle: unsupported HTTP version on HTTP/1.x connection, sending 505"
                    );
                    return self.close_with(send_text(
                        self.conn.clone(),
                        505,
                        "HTTP Version Not Supported",
                        &self.ctx,
                    ));
                }

                if Self::has_body(&req) {
                    let conn = self.conn.clone();
                    req.set_body_read_wake_source(move || {
                        conn.with_inner_ref(RawStream::open_read_wake_source)
                    });
                }
                let should_close = Self::should_close_after(&req);

                tracing::trace!(
                    client_ip = %self.client_ip,
                    method = %req.method,
                    path = %req.request_url.path(),
                    should_close = should_close,
                    "Idle: received request, transitioning to CheckExpect"
                );

                self.idle_poll_count = 0;
                self.idle_since = None;
                self.total_delay_cycles = 0;

                self.state = Some(HandlerState::CheckExpect {
                    req,
                    should_close,
                    continue_retries: 0,
                });
                Some(TaskStatus::Pending(()))
            }
            Err(RequestReadStop::Parse(e)) => {
                if Self::is_transient_error(&e) {
                    self.idle_poll_count += 1;
                    self.track_idle();
                    // Non-blocking transport: park until the next request
                    // lands, instead of spin-delaying.
                    if let Some(status) = self.park_idle() {
                        return Some(status);
                    }
                    tracing::trace!(
                        client_ip = %self.client_ip,
                        err = ?e,
                        idle_poll_count = self.idle_poll_count,
                        "Idle: transient read error, delaying"
                    );
                    Some(self.maybe_delay_idle())
                } else {
                    tracing::warn!(
                        client_ip = %self.client_ip,
                        err = ?e,
                        "Idle: non-transient read error, sending 400"
                    );
                    self.close_with(send_text(self.conn.clone(), 400, "Bad Request", &self.ctx))
                }
            }
            Err(RequestReadStop::BlankLine) => {
                // The next request may already be in the read buffer.
                self.track_idle();
                self.state = Some(HandlerState::Idle);
                Some(TaskStatus::Pending(()))
            }
            Err(RequestReadStop::Closed) => None,
        }
    }

    /// Park on the connection's read waker after a `WouldBlock` reading the next
    /// request, for non-blocking transports (the `WireGuard` overlay).
    ///
    /// Returns `Some(Depends(signal))` — re-entering `Idle` when unparked — if the
    /// transport supports readiness wakeups, or `None` for a blocking transport
    /// (whose caller falls back to the delay/timeout path). The `TunnelDriver`
    /// sets the `ResumeSignal` when the socket becomes readable.
    fn park_on_read_waker(&mut self) -> Option<TaskStatus<(), ()>> {
        let signal = ResumeSignal::new(false);
        let flag = signal.clone();
        let waker: foundation_netio::native::connection::ConnWaker =
            Arc::new(move || flag.set(true));
        let registered = self
            .conn
            .with_inner_ref(|raw: &RawStream| raw.register_read_waker(waker.clone()));
        if registered {
            tracing::trace!(
                client_ip = %self.client_ip,
                "Idle: request not ready; parking on connection read waker"
            );
            self.state = Some(HandlerState::Idle);
            Some(TaskStatus::Depends(Arc::new(signal)))
        } else {
            None
        }
    }

    /// Park until the next request arrives, the idle deadline passes, or the
    /// server shuts down.
    ///
    /// The overlay transport has its own read waker; a plain or TLS socket is
    /// watched on the shared reactor. Returns `None` only for a transport that
    /// can be watched neither way, so the caller falls back to the delay and
    /// timeout path.
    fn park_idle(&mut self) -> Option<TaskStatus<(), ()>> {
        if let Some(status) = self.park_on_read_waker() {
            return Some(status);
        }
        self.park_on_socket()
    }

    /// Register (or re-register) this connection's read readiness.
    ///
    /// WHY at the start of each idle read: the reactor keys a latched event by
    /// the token registered with the fd, and the fd is shared with the response
    /// writer, which registers and drops it too. A registration cached for the
    /// connection's life would stop receiving events after the writer's drop
    /// deregisters the fd. A fresh registration at the park instead leaves a
    /// window where an event for the next request is queued under a token that
    /// is replaced before the drain thread sees it (issue #1127). Claiming the
    /// fd before the read, and parking on that same registration, closes both
    /// holes.
    ///
    /// The new registration takes ownership of the fd number before the old one
    /// drops, so the old drop cannot deregister the live selector entry (the
    /// reactor only deregisters the token that owns the number).
    ///
    /// `None` when the transport has no fd the reactor can watch or the reactor
    /// refuses it; the caller then falls back to the delay and timeout path.
    #[cfg(unix)]
    fn refresh_idle_readiness(&mut self) -> Option<Arc<SocketReadiness>> {
        let fd = self.conn.with_inner_ref(|raw: &RawStream| raw.as_raw_fd());
        if fd < 0 {
            return None;
        }
        match SocketReadiness::register(fd) {
            Ok(readiness) => {
                let readiness = Arc::new(readiness);
                self.idle_readiness = Some(Arc::clone(&readiness));
                Some(readiness)
            }
            Err(e) => {
                tracing::debug!(
                    client_ip = %self.client_ip,
                    error = %e,
                    "Idle: cannot watch the socket on the reactor; polling instead"
                );
                None
            }
        }
    }

    /// Park on the socket's read readiness, the idle deadline and shutdown.
    /// `None` when the transport has no kernel file descriptor to watch, so the
    /// caller falls back to the delay and timeout path.
    ///
    /// The readiness is the one claimed at the start of this idle read; parking
    /// must not register a new token (see [`Self::refresh_idle_readiness`]).
    #[cfg(unix)]
    fn park_on_socket(&mut self) -> Option<TaskStatus<(), ()>> {
        let socket = self.idle_readiness.clone()?;
        let mut ready = AnyReadiness::either(
            socket as EventReadinessPtr,
            Arc::new(ShutdownRequested(Arc::clone(&self.shutdown))),
        );
        // End the connection at the idle deadline even when no bytes arrive.
        if let Some(deadline) = self.idle_since.map(|since| since + self.idle_timeout()) {
            ready = ready.with(Arc::new(DeadlinePassed(deadline, self.ctx.clone())));
        }
        tracing::trace!(
            client_ip = %self.client_ip,
            "Idle: request not ready; parking on socket readiness"
        );
        self.state = Some(HandlerState::Idle);
        Some(TaskStatus::Depends(Arc::new(ready)))
    }

    #[cfg(not(unix))]
    fn park_on_socket(&mut self) -> Option<TaskStatus<(), ()>> {
        None
    }

    fn maybe_delay_idle(&mut self) -> TaskStatus<(), ()> {
        if self.idle_poll_count < self.escalation_threshold {
            tracing::trace!(
                client_ip = %self.client_ip,
                idle_poll_count = self.idle_poll_count,
                "Idle: spinning without delay (below escalation threshold)"
            );
            self.state = Some(HandlerState::Idle);
            return TaskStatus::Pending(());
        }
        let delay = self.compute_delay();
        let new_cycle_count = self.idle_poll_count / self.escalation_threshold;
        if new_cycle_count > self.total_delay_cycles {
            self.total_delay_cycles = new_cycle_count;
        }
        tracing::trace!(
            client_ip = %self.client_ip,
            idle_poll_count = self.idle_poll_count,
            delay_cycles = self.total_delay_cycles,
            delay_ms = delay.as_millis(),
            "Idle: escalating delay due to prolonged inactivity"
        );
        self.state = Some(HandlerState::Idle);
        TaskStatus::Delayed(delay)
    }

    // ---- CheckExpect state ------------------------------------------------

    fn handle_check_expect(
        &mut self,
        req: SimpleIncomingRequest,
        should_close: bool,
        continue_retries: usize,
    ) -> Option<TaskStatus<(), ()>> {
        if Self::has_expect_continue(&req) {
            // Always send 100-continue then skip waiting for no body there.
            // If there's no body, skip WaitingForBody and go straight to Processing.
            if !Self::has_body(&req) {
                tracing::trace!(
                    client_ip = %self.client_ip,
                    method = %req.method,
                    path = %req.request_url.path(),
                    "Expect: 100-continue with no body, skipping to Processing"
                );
                self.state = Some(HandlerState::Processing { req, should_close });
                return Some(TaskStatus::Pending(()));
            }

            // Send 100 Continue through the async writer, then wait for body
            // data. The write may park on socket readiness; `ContinueWrite`
            // drives it without holding a worker.
            return match send_continue_100(self.conn.clone(), &self.ctx).split() {
                Ok(future) => {
                    self.state = Some(HandlerState::ContinueWrite {
                        future,
                        req,
                        should_close,
                        continue_retries,
                    });
                    Some(TaskStatus::Pending(()))
                }
                Err(outcome) => {
                    self.apply_continue_result(outcome, req, should_close, continue_retries)
                }
            };
        }
        // No expect header — go straight to processing.
        tracing::trace!(
            client_ip = %self.client_ip,
            method = %req.method,
            path = %req.request_url.path(),
            "No Expect: 100-continue, transitioning to Processing"
        );
        self.state = Some(HandlerState::Processing { req, should_close });
        Some(TaskStatus::Pending(()))
    }

    // ---- WaitingForBody state ---------------------------------------------

    #[allow(clippy::too_many_lines)]
    fn handle_waiting_for_body(
        &mut self,
        req: SimpleIncomingRequest,
        should_close: bool,
        attempt: usize,
        deadline: Instant,
    ) -> Option<TaskStatus<(), ()>> {
        let next_attempt = attempt.saturating_add(1);

        tracing::trace!(
            client_ip = %self.client_ip,
            attempt = attempt,
            "WaitingForBody: probing for body data"
        );

        // Arm the read waker before probing, so a body that arrives while we
        // look still wakes the parked task (the h2 handler arms first for the
        // same reason). A blocking transport returns `None` and polls instead.
        let armed = self.arm_body_waker();

        match self.conn.probe() {
            Ok(len) if len > 0 => {
                tracing::trace!(
                    client_ip = %self.client_ip,
                    attempt = attempt,
                    bytes_available = len,
                    "WaitingForBody: body data available, transitioning to Processing"
                );
                self.state = Some(HandlerState::Processing { req, should_close });
                Some(TaskStatus::Pending(()))
            }
            Ok(_) => self.waiting_for_body_retry(
                req,
                should_close,
                attempt,
                next_attempt,
                deadline,
                armed,
            ),
            Err(e) => {
                let kind = e.kind();
                if kind == std::io::ErrorKind::WouldBlock
                    || kind == std::io::ErrorKind::TimedOut
                    || kind == std::io::ErrorKind::Interrupted
                {
                    self.waiting_for_body_retry(
                        req,
                        should_close,
                        attempt,
                        next_attempt,
                        deadline,
                        armed,
                    )
                } else {
                    tracing::warn!(
                        client_ip = %self.client_ip,
                        attempt = attempt,
                        err = ?e,
                        "WaitingForBody: hard error on probe"
                    );
                    self.close_with(send_text(self.conn.clone(), 400, "Bad Request", &self.ctx))
                }
            }
        }
    }

    /// Arm the connection's read waker, so a body that arrives while the handler
    /// probes still wakes the parked task. Returns the signal to park on for a
    /// transport that can report readiness (the `WireGuard` overlay), or `None`
    /// for a blocking transport, whose caller falls back to fixed delays.
    fn arm_body_waker(&self) -> Option<ResumeSignal> {
        let signal = ResumeSignal::new(false);
        let flag = signal.clone();
        let waker: foundation_netio::native::connection::ConnWaker =
            Arc::new(move || flag.set(true));
        let registered = self
            .conn
            .with_inner_ref(|raw: &RawStream| raw.register_read_waker(waker.clone()));
        if registered {
            tracing::trace!(
                client_ip = %self.client_ip,
                "WaitingForBody: armed the connection read waker"
            );
            Some(signal)
        } else {
            None
        }
    }

    fn waiting_for_body_retry(
        &mut self,
        req: SimpleIncomingRequest,
        should_close: bool,
        attempt: usize,
        next_attempt: usize,
        deadline: Instant,
        armed: Option<ResumeSignal>,
    ) -> Option<TaskStatus<(), ()>> {
        tracing::trace!(
            client_ip = %self.client_ip,
            attempt = attempt,
            "WaitingForBody: no body data yet"
        );

        let now = self.ctx.clock().now();
        if now >= deadline {
            return self.send_408(attempt);
        }
        if let Some(signal) = armed {
            tracing::trace!(
                client_ip = %self.client_ip,
                attempt = attempt,
                remaining_ms = deadline.saturating_duration_since(now).as_millis(),
                "WaitingForBody: no body yet; parking on the connection read waker"
            );
            self.state = Some(HandlerState::WaitingForBody {
                req,
                should_close,
                attempt,
                deadline,
            });
            let readiness: EventReadinessPtr = Arc::new(AnyReadiness::either(
                Arc::new(signal),
                Arc::new(DeadlinePassed(deadline, self.ctx.clone())),
            ));
            return Some(TaskStatus::Depends(readiness));
        }

        // A socket without a read waker polls until the same elapsed deadline.
        let delay = self.timeout_calculator.config().expect_continue.base_delay;
        self.state = Some(HandlerState::WaitingForBody {
            req,
            should_close,
            attempt: next_attempt,
            deadline,
        });
        Some(TaskStatus::Delayed(
            delay.min(deadline.saturating_duration_since(now)),
        ))
    }

    /// Send 408 Request Timeout: the body never arrived after 100 Continue.
    fn send_408(&mut self, attempt: usize) -> Option<TaskStatus<(), ()>> {
        tracing::warn!(
            client_ip = %self.client_ip,
            attempt = attempt,
            max_attempts = self.max_expect_attempts,
            "WaitingForBody: body never arrived, sending 408"
        );
        self.close_with(send_text(
            self.conn.clone(),
            408,
            "Request Timeout — body not received after 100 Continue",
            &self.ctx,
        ))
    }

    // ---- Processing state -------------------------------------------------

    fn handle_processing(
        &mut self,
        req: SimpleIncomingRequest,
        should_close: bool,
    ) -> Option<TaskStatus<(), ()>> {
        let start = self.ctx.clock().now();
        let req_ctx = self.app.context().fork();

        if self.app.middleware_chain().is_empty() {
            return self.dispatch_request(req, req_ctx, should_close, start, None);
        }

        tracing::trace!(
            client_ip = %self.client_ip,
            method = %req.method,
            path = %req.request_url.path(),
            "Processing: entering async middleware chain"
        );

        let app = Arc::clone(&self.app);
        let conn = self.conn.clone();
        let client_ip = self.client_ip.clone();
        let alt_svc_h3_port = self.alt_svc_h3_port;

        let future: MiddlewareFuture = Box::pin(async move {
            let mut req = req;

            for (idx, mw) in app.middleware_chain().iter().enumerate() {
                match mw.on_request(&req_ctx, &mut req).await {
                    RequestAction::Continue => {}
                    RequestAction::ShortCircuit(resp) => {
                        tracing::trace!(
                            client_ip = %client_ip,
                            status = %resp.status,
                            "Processing: middleware short-circuited with response"
                        );
                        return MiddlewarePhaseOutcome::ShortCircuit {
                            req,
                            req_ctx,
                            response: resp,
                            short_circuit_index: idx,
                        };
                    }
                    RequestAction::Interim(mut resp) => {
                        tracing::trace!(
                            client_ip = %client_ip,
                            status = %resp.status,
                            "Processing: middleware returned interim response"
                        );
                        let carries_content =
                            !matches!(resp.body, None | Some(SendSafeBody::None));
                        if carries_content {
                            tracing::warn!(
                                client_ip = %client_ip,
                                status = %resp.status,
                                "Processing: interim response carried a body; dropping it (RFC 9110 §15.2)"
                            );
                            resp.body = Some(SendSafeBody::None);
                            resp.headers.remove(&SimpleHeader::CONTENT_LENGTH);
                            resp.headers.remove(&SimpleHeader::CONTENT_TYPE);
                        }
                        let client_status = resp.status.clone();
                        if let Some(port) = alt_svc_h3_port {
                            resp.headers.insert(
                                SimpleHeader::from("alt-svc".to_string()),
                                vec![format!("h3=\":{port}\"")],
                            );
                        }
                        if let Err(err) =
                            Http11::response(resp).http_render_to_writer(&mut conn.clone())
                        {
                            tracing::trace!(
                                client_ip = %client_ip,
                                status = %client_status,
                                err = ?err,
                                "Failed to write interim response, stopping"
                            );
                            return MiddlewarePhaseOutcome::Closed;
                        }
                    }
                }
            }

            MiddlewarePhaseOutcome::Continue { req, req_ctx }
        });

        self.state = Some(HandlerState::Middleware {
            future,
            should_close,
            start,
        });
        Some(TaskStatus::Pending(()))
    }

    fn handle_middleware(
        &mut self,
        mut future: MiddlewareFuture,
        should_close: bool,
        start: Instant,
    ) -> Option<TaskStatus<(), ()>> {
        while self.wake_queue.pop().is_ok() {}
        let waker = queue_waker(self.wake_queue.clone(), 0);
        let mut cx = Context::from_waker(&waker);
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(MiddlewarePhaseOutcome::Closed) => None,
            Poll::Ready(MiddlewarePhaseOutcome::ShortCircuit {
                req,
                req_ctx,
                mut response,
                short_circuit_index,
            }) => {
                let req_meta = RequestMeta::from_request(&req);
                let mut head = ResponseHead {
                    status: response.status.clone(),
                    headers: response.headers.clone(),
                };
                let encoder = apply_response_head_hooks(
                    &self.app.middleware_chain()[..short_circuit_index],
                    &req_ctx,
                    &req_meta,
                    &mut head,
                );
                response.status = head.status.clone();
                response.headers = head.headers;

                if let Some(enc) = encoder {
                    let raw_body = match response.body.take() {
                        Some(SendSafeBody::Text(s)) => s.into_bytes(),
                        Some(SendSafeBody::Bytes(b)) => b,
                        _ => Vec::new(),
                    };
                    match encode_in_memory_body(Some(enc), raw_body) {
                        Ok(encoded) => {
                            set_header_ci(
                                &mut response.headers,
                                "Content-Length",
                                encoded.len().to_string(),
                            );
                            response.body = Some(SendSafeBody::Bytes(encoded));
                        }
                        Err(err) => {
                            tracing::error!(
                                client_ip = %self.client_ip,
                                err = %err,
                                "ShortCircuit: failed to encode response body"
                            );
                            let elapsed_ms = self.elapsed_ms_since(start);
                            notify_response_complete(
                                self.app.middleware_chain(),
                                &req_ctx,
                                &ResponseSummary {
                                    status: head.status,
                                    bytes_written: 0,
                                    elapsed_ms,
                                    error: Some(err.to_string()),
                                },
                            );
                            return None;
                        }
                    }
                }

                let should_close = should_close || body_left_unread(&req);
                if should_close {
                    response
                        .headers
                        .insert(SimpleHeader::CONNECTION, vec!["close".to_string()]);
                }
                if let Some(port) = self.alt_svc_h3_port {
                    response.headers.insert(
                        SimpleHeader::from("alt-svc".to_string()),
                        vec![format!("h3=\":{port}\"")],
                    );
                }

                let bytes_written = match &response.body {
                    Some(SendSafeBody::Text(s)) => s.len() as u64,
                    Some(SendSafeBody::Bytes(b)) => b.len() as u64,
                    _ => 0,
                };
                let write_err = Http11::response(response)
                    .http_render_to_writer(&mut self.conn.clone())
                    .err()
                    .map(|e| format!("{e:?}"));

                let elapsed_ms = self.elapsed_ms_since(start);
                notify_response_complete(
                    self.app.middleware_chain(),
                    &req_ctx,
                    &ResponseSummary {
                        status: head.status,
                        bytes_written,
                        elapsed_ms,
                        error: write_err.clone(),
                    },
                );

                if write_err.is_some() || should_close {
                    return None;
                }
                self.state = Some(HandlerState::Idle);
                Some(TaskStatus::Pending(()))
            }
            Poll::Ready(MiddlewarePhaseOutcome::Continue { req, req_ctx }) => {
                let req_meta = RequestMeta::from_request(&req);
                let hook = ResponseMiddlewareHook::new(self.app.middleware_chain(), req_meta);
                req_ctx.store(hook.clone());
                self.dispatch_request(req, req_ctx, should_close, start, Some(hook))
            }
            Poll::Pending => {
                if self.shutdown.probe() {
                    return None;
                }
                self.state = Some(HandlerState::Middleware {
                    future,
                    should_close,
                    start,
                });
                if self.wake_queue.is_empty() {
                    Some(TaskStatus::Depends(Arc::new(AsyncReadiness {
                        future: self.wake_queue.readiness(),
                        shutdown: self.shutdown.clone(),
                    })))
                } else {
                    Some(TaskStatus::Ignore)
                }
            }
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "route dispatch, RouteParams injection, and response lifecycle tracking read best together"
    )]
    fn dispatch_request(
        &mut self,
        mut req: SimpleIncomingRequest,
        req_ctx: Ctx,
        should_close: bool,
        start: Instant,
        hook: Option<ResponseMiddlewareHook>,
    ) -> Option<TaskStatus<(), ()>> {
        let method = &req.method;
        let path = &req.request_url.url;

        tracing::trace!(
            client_ip = %self.client_ip,
            method = %method,
            path = %path,
            "Processing: dispatching to route handler"
        );

        let matched = match self.app.router.lookup_with_params(method, path) {
            Ok((handler, params)) => Some((handler, params)),
            Err(crate::shared::router::RouteMiss::MethodNotAllowed(allowed)) => {
                tracing::trace!(
                    client_ip = %self.client_ip,
                    method = %method,
                    path = %path,
                    "Processing: the path matched but the method did not, returning 405"
                );
                let close = should_close || body_left_unread(&req);
                let result = send_method_not_allowed(self.conn.clone(), &allowed, &req_ctx);
                return self.await_response_with_hook(result, req_ctx, close, hook, start);
            }
            Err(_) => None,
        };

        if let Some((handler, params)) = matched {
            req.extensions
                .get_or_insert_with(Extensions::default)
                .insert(params);

            let result = handler.serve(req_ctx.clone(), req, self.conn.clone());
            match result {
                ConnectionResult::Take => {
                    tracing::trace!(client_ip = %self.client_ip, "Processing: handler took connection (e.g. WebSocket upgrade)");
                    if let Some(h) = hook {
                        let elapsed_ms = self.elapsed_ms_since(start);
                        h.complete_once(&req_ctx, elapsed_ms, Status::SwitchingProtocols);
                    }
                    None
                }
                ConnectionResult::Close(err) => {
                    if let Some(e) = &err {
                        tracing::error!(client_ip = %self.client_ip, err = ?e, "Connection closed with error");
                    }
                    if let Some(h) = hook {
                        if let Some(e) = &err {
                            h.record_error(format!("{e:?}"));
                        }
                        let elapsed_ms = self.elapsed_ms_since(start);
                        h.complete_once(&req_ctx, elapsed_ms, Status::InternalServerError);
                    }
                    None
                }
                ConnectionResult::Keep => {
                    if let Some(h) = hook {
                        let elapsed_ms = self.elapsed_ms_since(start);
                        h.complete_once(&req_ctx, elapsed_ms, Status::OK);
                    }
                    if should_close {
                        return None;
                    }
                    tracing::trace!(client_ip = %self.client_ip, "Processing: handler kept connection, returning to Idle");
                    self.state = Some(HandlerState::Idle);
                    Some(TaskStatus::Pending(()))
                }
                ConnectionResult::Async(future) => {
                    tracing::trace!(client_ip = %self.client_ip, "Processing: handler returned Async; parking on its future");
                    self.state = Some(HandlerState::Awaiting {
                        future,
                        req_ctx,
                        should_close,
                        hook,
                        start,
                    });
                    Some(TaskStatus::Pending(()))
                }
            }
        } else {
            tracing::trace!(
                client_ip = %self.client_ip,
                method = %method,
                path = %path,
                "Processing: no route matched, returning 404"
            );
            let close = should_close || body_left_unread(&req);
            let result = send_not_found(self.conn.clone(), &req_ctx);
            self.await_response_with_hook(result, req_ctx, close, hook, start)
        }
    }

    fn elapsed_ms_since(&self, start: Instant) -> u64 {
        u64::try_from(
            self.ctx
                .clock()
                .now()
                .saturating_duration_since(start)
                .as_millis(),
        )
        .unwrap_or(u64::MAX)
    }

    // ---- Awaiting state ---------------------------------------------------

    /// Poll an `Async` handler future once, parking on the wake bridge if it is
    /// still pending. Returns `None` to close the connection (drain, hangup, or
    /// a handler error).
    fn handle_awaiting(
        &mut self,
        mut future: ServeFuture,
        req_ctx: Ctx,
        should_close: bool,
        hook: Option<ResponseMiddlewareHook>,
        start: Instant,
    ) -> Option<TaskStatus<(), ()>> {
        // Drain stale tokens before polling (the FutureTask bridge pattern).
        while self.wake_queue.pop().is_ok() {}

        let waker = queue_waker(self.wake_queue.clone(), 0);
        let mut cx = Context::from_waker(&waker);
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(result) => {
                self.apply_async_result(result, &req_ctx, should_close, hook, start)
            }
            Poll::Pending => {
                if self.shutdown.probe() {
                    if !self.drain_async_on_shutdown {
                        tracing::trace!(client_ip = %self.client_ip, "Awaiting: server draining, dropping the handler future");
                        return None;
                    }
                    let now = self.ctx.clock().now();
                    let deadline = *self.drain_deadline.get_or_insert(now + self.shutdown_grace);
                    if now >= deadline {
                        tracing::trace!(client_ip = %self.client_ip, "Awaiting: drain grace elapsed, dropping the handler future");
                        return None;
                    }
                    self.state = Some(HandlerState::Awaiting {
                        future,
                        req_ctx,
                        should_close,
                        hook,
                        start,
                    });
                    if self.wake_queue.is_empty() {
                        let progress: EventReadinessPtr = Arc::new(self.wake_queue.readiness());
                        let grace_end: EventReadinessPtr =
                            Arc::new(DeadlinePassed(deadline, self.ctx.clone()));
                        return Some(TaskStatus::Depends(Arc::new(AnyReadiness::either(
                            progress, grace_end,
                        ))));
                    }
                    return Some(TaskStatus::Ignore);
                }
                self.state = Some(HandlerState::Awaiting {
                    future,
                    req_ctx,
                    should_close,
                    hook,
                    start,
                });
                if self.wake_queue.is_empty() {
                    Some(TaskStatus::Depends(Arc::new(AsyncReadiness {
                        future: self.wake_queue.readiness(),
                        shutdown: self.shutdown.clone(),
                    })))
                } else {
                    Some(TaskStatus::Ignore)
                }
            }
        }
    }

    /// Apply the resolved [`ServeOutcome`] of an `Async` future.
    fn apply_async_result(
        &mut self,
        result: ServeOutcome,
        req_ctx: &Ctx,
        should_close: bool,
        hook: Option<ResponseMiddlewareHook>,
        start: Instant,
    ) -> Option<TaskStatus<(), ()>> {
        match result {
            ServeOutcome::Keep => {
                if let Some(h) = hook {
                    let elapsed_ms = self.elapsed_ms_since(start);
                    h.complete_once(req_ctx, elapsed_ms, Status::OK);
                }
                if should_close {
                    tracing::trace!(client_ip = %self.client_ip, "Awaiting: handler kept connection but Connection: close; closing");
                    return None;
                }
                tracing::trace!(client_ip = %self.client_ip, "Awaiting: handler kept connection, returning to Idle");
                self.state = Some(HandlerState::Idle);
                Some(TaskStatus::Pending(()))
            }
            ServeOutcome::Take => {
                if let Some(h) = hook {
                    let elapsed_ms = self.elapsed_ms_since(start);
                    h.complete_once(req_ctx, elapsed_ms, Status::SwitchingProtocols);
                }
                tracing::trace!(client_ip = %self.client_ip, "Awaiting: handler took connection");
                None
            }
            ServeOutcome::Close(err) => {
                if let Some(e) = &err {
                    tracing::error!(client_ip = %self.client_ip, err = ?e, "Connection closed with error");
                }
                if let Some(h) = hook {
                    if let Some(e) = &err {
                        h.record_error(format!("{e:?}"));
                    }
                    let elapsed_ms = self.elapsed_ms_since(start);
                    h.complete_once(req_ctx, elapsed_ms, Status::InternalServerError);
                }
                None
            }
        }
    }

    // ---- Async response helpers ------------------------------------------

    /// Write a final response through an async writer and close when it ends.
    fn close_with(&mut self, result: ConnectionResult) -> Option<TaskStatus<(), ()>> {
        let start = self.ctx.clock().now();
        self.await_response_with_hook(result, self.ctx.clone(), true, None, start)
    }

    /// Drive an async response with an optional middleware hook, then either
    /// close (`close`) or return to `Idle`.
    fn await_response_with_hook(
        &mut self,
        result: ConnectionResult,
        req_ctx: Ctx,
        close: bool,
        hook: Option<ResponseMiddlewareHook>,
        start: Instant,
    ) -> Option<TaskStatus<(), ()>> {
        match result {
            ConnectionResult::Async(future) => {
                self.state = Some(HandlerState::Awaiting {
                    future,
                    req_ctx,
                    should_close: close,
                    hook,
                    start,
                });
                Some(TaskStatus::Pending(()))
            }
            ConnectionResult::Close(err) => {
                if let Some(e) = err {
                    tracing::debug!(
                        client_ip = %self.client_ip,
                        err = ?e,
                        "response could not be built; closing"
                    );
                }
                if let Some(h) = hook {
                    let elapsed_ms = self.elapsed_ms_since(start);
                    h.complete_once(&req_ctx, elapsed_ms, Status::InternalServerError);
                }
                None
            }
            ConnectionResult::Keep | ConnectionResult::Take => {
                if let Some(h) = hook {
                    let elapsed_ms = self.elapsed_ms_since(start);
                    h.complete_once(&req_ctx, elapsed_ms, Status::OK);
                }
                if close {
                    None
                } else {
                    self.state = Some(HandlerState::Idle);
                    Some(TaskStatus::Pending(()))
                }
            }
        }
    }

    /// Poll the `100 Continue` write once. On success, wait for the body; on
    /// failure, retry up to `max_continue_retries`, then answer `502` and
    /// close.
    fn handle_continue_write(
        &mut self,
        mut future: ServeFuture,
        req: SimpleIncomingRequest,
        should_close: bool,
        continue_retries: usize,
    ) -> Option<TaskStatus<(), ()>> {
        if self.shutdown.probe() {
            tracing::trace!(
                client_ip = %self.client_ip,
                "ContinueWrite: server draining, dropping the interim write"
            );
            return None;
        }

        while self.wake_queue.pop().is_ok() {}
        let waker = queue_waker(self.wake_queue.clone(), 0);
        let mut cx = Context::from_waker(&waker);
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(result) => {
                self.apply_continue_result(result, req, should_close, continue_retries)
            }
            Poll::Pending => {
                self.state = Some(HandlerState::ContinueWrite {
                    future,
                    req,
                    should_close,
                    continue_retries,
                });
                if self.wake_queue.is_empty() {
                    Some(TaskStatus::Depends(Arc::new(AsyncReadiness {
                        future: self.wake_queue.readiness(),
                        shutdown: self.shutdown.clone(),
                    })))
                } else {
                    Some(TaskStatus::Ignore)
                }
            }
        }
    }

    /// Act on the [`ServeOutcome`] of the `100 Continue` write.
    fn apply_continue_result(
        &mut self,
        result: ServeOutcome,
        req: SimpleIncomingRequest,
        should_close: bool,
        continue_retries: usize,
    ) -> Option<TaskStatus<(), ()>> {
        match result {
            ServeOutcome::Keep => {
                tracing::trace!(
                    client_ip = %self.client_ip,
                    "Sent 100 Continue, entering WaitingForBody state"
                );
                self.state = Some(HandlerState::WaitingForBody {
                    req,
                    should_close,
                    attempt: 0,
                    deadline: self.ctx.clock().now() + self.body_wait_timeout(),
                });
                Some(TaskStatus::Pending(()))
            }
            ServeOutcome::Close(err) => {
                let next = continue_retries + 1;
                if next <= self.max_continue_retries {
                    tracing::trace!(
                        client_ip = %self.client_ip,
                        err = ?err,
                        retry = next,
                        max_retries = self.max_continue_retries,
                        "100 Continue write failed, retrying"
                    );
                    self.state = Some(HandlerState::CheckExpect {
                        req,
                        should_close,
                        continue_retries: next,
                    });
                    // Short delay before retry — use base delay from calculator.
                    let delay = self
                        .timeout_calculator
                        .calculate_expect_continue_delay(
                            &TimeoutContext::default(),
                            continue_retries,
                            self.max_expect_attempts.max(1),
                        )
                        .unwrap_or(Duration::from_millis(100));
                    Some(TaskStatus::Delayed(delay))
                } else {
                    tracing::warn!(
                        client_ip = %self.client_ip,
                        err = ?err,
                        retries = continue_retries,
                        max_retries = self.max_continue_retries,
                        "Failed to write 100 Continue after all retries"
                    );
                    self.close_with(send_text(
                        self.conn.clone(),
                        502,
                        "Bad Gateway — Expect: failed to write response",
                        &self.ctx,
                    ))
                }
            }
            ServeOutcome::Take => {
                tracing::error!(
                    client_ip = %self.client_ip,
                    "ContinueWrite: unexpected result; closing"
                );
                None
            }
        }
    }
}

/// Whether `req` still has body bytes on the connection that nobody read.
///
/// A body the reader already holds in memory (`Bytes` / `Text`) is off the
/// wire; a streamed body is read lazily from the connection, so if the
/// response goes out without it the bytes are still there and the next
/// request would be parsed out of them (request smuggling). Go's `net/http`
/// and nginx discard a bounded amount; closing is the simple safe choice.
fn body_left_unread(req: &SimpleIncomingRequest) -> bool {
    !matches!(
        req.body,
        None | Some(SendSafeBody::None | SendSafeBody::Bytes(_) | SendSafeBody::Text(_))
    )
}

// ---------------------------------------------------------------------------
// TaskIterator implementation

/// Readiness for a parked `Awaiting` task: ready when the handler future's waker
/// has pushed a token, or when the server is draining. Mirrors
/// `CancellableFutureTask`'s `CancelOrReadiness` (the future ORs a cancel flag).
struct AsyncReadiness {
    future: QueueReadiness<WakeToken>,
    shutdown: Arc<ShutdownSignal>,
}

impl EventReadiness for AsyncReadiness {
    fn is_ready(&self, dur: Option<Duration>) -> bool {
        self.shutdown.probe() || self.future.is_ready(dur)
    }

    /// The wake queue is an `EventQueue` (its push wakes the registered task) and
    /// `ShutdownSignal::turn_on` wakes it too: no timer re-check when both take
    /// the waker.
    fn register(&self, waker: &ReadinessWaker) -> bool {
        let shutdown = self.shutdown.register_readiness(waker);
        let future = self.future.register(waker);
        shutdown && future
    }
}

impl TaskIterator for ConnectionHandler {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        let state = self.state.take()?;

        match state {
            HandlerState::Idle => self.handle_idle(),
            HandlerState::CheckExpect {
                req,
                should_close,
                continue_retries,
            } => self.handle_check_expect(req, should_close, continue_retries),
            HandlerState::ContinueWrite {
                future,
                req,
                should_close,
                continue_retries,
            } => self.handle_continue_write(future, req, should_close, continue_retries),
            HandlerState::WaitingForBody {
                req,
                should_close,
                attempt,
                deadline,
            } => self.handle_waiting_for_body(req, should_close, attempt, deadline),
            HandlerState::Processing { req, should_close } => {
                self.handle_processing(req, should_close)
            }
            HandlerState::Middleware {
                future,
                should_close,
                start,
            } => self.handle_middleware(future, should_close, start),
            HandlerState::Awaiting {
                future,
                req_ctx,
                should_close,
                hook,
                start,
            } => self.handle_awaiting(future, req_ctx, should_close, hook, start),
        }
    }
}
