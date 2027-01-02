//! `H2ConnectionHandler` — valtron-driven HTTP/2 multiplexed connection handler (F47).
//!
//! WHY: The HTTP/1.1 `ConnectionHandler` serves one exchange at a time, so it can
//! hand the socket straight to a handler. HTTP/2 multiplexes many concurrent
//! streams over one connection, so no handler may touch the socket: a handler
//! that blocked would stall every other stream on that connection. This task
//! owns `H2Conn` exclusively and is its only writer.
//!
//! WHAT: A valtron `TaskIterator` over one h2 connection. It demultiplexes
//! inbound frames into per-stream body pipes, spawns one `serve_h2` future per
//! stream on the valtron pool, and multiplexes the streams' response pipes back
//! onto the shared write buffer.
//!
//! HOW: Each poll performs the h2 handshake (once), reads at most one frame,
//! routes it, then drains every active stream's response pipe into `H2Conn`.
//! Nothing here blocks: request bodies stream through pipes rather than being
//! collected, and handler futures run elsewhere. When nothing is ready the task
//! parks (`Depends`) until the socket is readable or writable (watched through
//! the shared reactor, or the overlay's own read waker), a handler pushes a
//! response frame, a body pipe frees a slot, the idle deadline passes, or the
//! server shuts down. Only a transport that can be watched none of these ways
//! falls back to polling on a timer.

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::sync::Arc;
use std::task::{Wake, Waker};
use std::time::{Duration, Instant};

use bytes::Bytes;
use foundation_context::Ctx;
use foundation_core::synca::WaitGroupGuard;
use foundation_core::valtron::{
    AnyReadiness, BoolSignal, EventReadiness, EventReadinessPtr, FutureTask, Pipe, PipeReceiver,
    PipeSender, ReadinessWaker, TaskIterator, TaskStatus, TryRecvError,
};
#[cfg(unix)]
use foundation_iogate::FdReadiness as SocketReadiness;
use foundation_iogate::ShutdownSignal;
use foundation_netio::http2::conn::H2Conn;
use foundation_netio::http2::frame::{
    data_flags, headers_flags, ErrorCode, Head, HeadersFrame, Kind, ResetFrame,
};
use foundation_netio::http2::types::{header_from_hpack, H2Frame, H2IncomingFrame};
use foundation_netio::netcap::ConnectionContext;

use foundation_netio::shared::http::{
    Extensions, Proto, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, Status,
};

use crate::native::serve::H2Serve;
use crate::shared::app::HttpApp;
use crate::shared::middleware::{
    apply_response_head_hooks, encode_in_memory_body, notify_response_complete, RequestAction,
    RequestMeta, ResponseHead, ResponseSummary, StreamingBodyEncoder,
};
use crate::shared::router::RouteMiss;
use crate::shared::serve::status_from_code;

const POLL_DELAY: Duration = Duration::from_millis(10);
/// Aggressive poll delay during the H2 handshake — grpc-go may fire GOAWAY
/// within 10ms of completing its side; our SETTINGS + PING must arrive first.
const HANDSHAKE_POLL_DELAY: Duration = Duration::from_millis(1);
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// Extra connection-window credit sent right after the handshake, on top of
/// the RFC 9113 64 KiB default. Bulk uploads (e.g. `BuildKit` streaming a built
/// image tar back through a session) collapse to a crawl when the peer must
/// stop every 64 KiB and wait a round trip for credit — especially through a
/// tunneled/polled transport where that round trip is tens of milliseconds.
const CONNECTION_WINDOW_EXTRA: u32 = 4 * 1024 * 1024 - 65_535;

/// Batch consumed-byte credits and flush once this many are pending (half the
/// default stream window). Per-frame `WINDOW_UPDATE` pairs fragment the sender's
/// view of the window into ever-smaller DATA frames and drown the connection
/// in 13-byte control frames.
const CREDIT_FLUSH_THRESHOLD: u32 = 32 * 1024;

/// Depth of the per-stream body and response pipes, in frames. Bounded so a fast
/// peer cannot make us buffer an unbounded request body.
const STREAM_PIPE_DEPTH: usize = 32;

/// The connection's half of one live h2 stream.
struct ActiveStream {
    /// Inbound DATA/RST frames go here; the handler future reads them.
    body_tx: PipeSender<H2IncomingFrame>,
    /// The handler future's response frames arrive here; the poll loop drains them.
    resp_rx: PipeReceiver<H2Frame>,
    /// Set once a frame carrying `END_STREAM` has been serialized.
    response_done: bool,
    /// DATA the bounded `body_tx` pipe couldn't accept yet. Flow control keeps
    /// this small: these bytes are not credited back to the peer until they
    /// enter the pipe, so at most one connection window can pile up.
    pending_body: VecDeque<Bytes>,
    /// The peer sent `END_STREAM`; close `body_tx` once `pending_body` drains.
    body_ended: bool,
    /// Consumed bytes not yet credited back on this stream's window —
    /// flushed as one `WINDOW_UPDATE` at [`CREDIT_FLUSH_THRESHOLD`].
    uncredited: u32,
    /// Per-request forked context shared across `on_request`, handler, and response hooks.
    req_ctx: Ctx,
    /// Request metadata for response-phase middleware hooks.
    req_meta: RequestMeta,
    /// Request arrival timestamp from the injected clock.
    start: Instant,
    /// Optional streaming body encoder attached by `on_response_head`.
    encoder: Option<Box<dyn StreamingBodyEncoder + Send>>,
    /// Observed response status for `on_response_complete`.
    status: Option<Status>,
    /// Total response payload bytes written on this stream.
    bytes_written: u64,
    /// Error message if the stream terminated abnormally.
    error: Option<String>,
    /// Set to `true` when `on_request` short-circuited and already handled hooks.
    short_circuited: Arc<std::sync::atomic::AtomicBool>,
}

impl ActiveStream {
    /// The stream is over for its handler before the handler finished: the
    /// peer reset it, we reset it, or the connection is going away.
    ///
    /// The response pipe closes first, so a handler that sees its request body
    /// end can tell a cancelled stream (its response pipe is already closed)
    /// from a peer that set `END_STREAM`. Then `Reset(code)` is offered on the
    /// body pipe: it reaches the handler when the pipe has room and was not
    /// already ended by `END_STREAM`, and the closed response pipe covers every
    /// other case (see `PipeSender::closed`).
    fn cancel(&self, code: ErrorCode) {
        // Close is idempotent, so the "this call closed it" flag needs no action.
        let _resp_closed = self.resp_rx.close();
        if !self.body_tx.is_closed() {
            let _ = self.body_tx.try_send(H2IncomingFrame::Reset(code));
        }
        let _body_closed = self.body_tx.close();
    }
}

impl Drop for ActiveStream {
    /// Dropping a stream the handler has not finished (the connection task
    /// ending, or a reset) cancels it instead of leaving a closed body pipe
    /// that reads like a clean `END_STREAM`.
    fn drop(&mut self) {
        if !self.resp_rx.is_closed() {
            self.cancel(ErrorCode::Cancel);
        }
    }
}

/// HTTP/2 multiplexed connection handler — one valtron task per connection.
pub struct H2ConnectionHandler {
    conn: H2Conn,
    app: Arc<HttpApp<Arc<dyn H2Serve>>>,
    connection: Arc<ConnectionContext>,
    shutdown: Arc<ShutdownSignal>,
    _drain_guard: WaitGroupGuard,
    idle_since: Option<Instant>,
    handshaked: bool,
    streams: BTreeMap<u32, ActiveStream>,
    /// Consumed bytes not yet credited back on the connection window —
    /// flushed as one `WINDOW_UPDATE` at [`CREDIT_FLUSH_THRESHOLD`].
    uncredited_conn: u32,
    /// How the task parks when nothing is ready; see [`Parker`].
    parker: Parker,
    /// The transport took our read waker (the overlay has no fd to watch).
    overlay_waker: bool,
    /// The engine context, seeded from the pool root `Ctx`.
    ctx: Ctx,
}

/// What wakes a parked h2 connection task.
struct Parker {
    /// Set by `waker`: a handler pushed a response frame, a body pipe freed a
    /// slot, or the overlay transport became readable.
    woken: BoolSignal,
    waker: Waker,
    /// The socket on the shared reactor; `None` until first needed, or when it
    /// cannot be watched that way.
    fd: Option<Arc<SocketReadiness>>,
    /// Registration was tried (and `fd` holds its outcome).
    fd_tried: bool,
}

impl Parker {
    fn new() -> Self {
        let woken = BoolSignal::new(false);
        Self {
            waker: Waker::from(Arc::new(SignalWaker(woken.clone()))),
            woken,
            fd: None,
            fd_tried: false,
        }
    }
}

/// A `Waker` that sets a [`BoolSignal`] (which asks the executor to run).
struct SignalWaker(BoolSignal);

impl Wake for SignalWaker {
    fn wake(self: Arc<Self>) {
        self.0.set(true);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.set(true);
    }
}

/// No reactor off unix: the socket cannot be watched, so the task polls.
#[cfg(not(unix))]
struct SocketReadiness;

#[cfg(not(unix))]
impl SocketReadiness {
    fn register(_fd: i32) -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn clear(&self) {}
}

#[cfg(not(unix))]
impl EventReadiness for SocketReadiness {
    fn is_ready(&self, _dur: Option<Duration>) -> bool {
        false
    }
}

/// The connection's socket fd, or `-1` when it has none to watch.
#[cfg(unix)]
fn socket_fd(conn: &H2Conn) -> i32 {
    conn.raw_fd()
}

#[cfg(not(unix))]
fn socket_fd(_conn: &H2Conn) -> i32 {
    -1
}

/// Ready once a deadline has passed on the connection's clock.
struct DeadlinePassed(Instant, Ctx);

impl EventReadiness for DeadlinePassed {
    fn is_ready(&self, _dur: Option<Duration>) -> bool {
        self.1.clock().now() >= self.0
    }

    fn deadline(&self) -> Option<Instant> {
        Some(self.0)
    }

    fn register(&self, _waker: &ReadinessWaker) -> bool {
        true
    }
}

/// Ready once the server is shutting down.
struct ShutdownRequested(Arc<ShutdownSignal>);

impl EventReadiness for ShutdownRequested {
    fn is_ready(&self, _dur: Option<Duration>) -> bool {
        self.0.probe()
    }

    /// `ShutdownSignal::turn_on` wakes the registered task.
    fn register(&self, waker: &ReadinessWaker) -> bool {
        self.0.register_readiness(waker)
    }
}

impl H2ConnectionHandler {
    #[must_use]
    pub fn new(
        conn: H2Conn,
        app: Arc<HttpApp<Arc<dyn H2Serve>>>,
        connection: Arc<ConnectionContext>,
        shutdown: Arc<ShutdownSignal>,
        drain_guard: WaitGroupGuard,
        ctx: Ctx,
    ) -> Self {
        Self {
            conn,
            app,
            connection,
            shutdown,
            _drain_guard: drain_guard,
            idle_since: None,
            handshaked: false,
            streams: BTreeMap::new(),
            uncredited_conn: 0,
            parker: Parker::new(),
            overlay_waker: false,
            ctx,
        }
    }
}

impl TaskIterator for H2ConnectionHandler {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        if self.shutdown.probe() {
            tracing::debug!("h2 server: shutdown signaled, closing connection");
            return None;
        }

        // Arm every wake source before looking for work, so whatever becomes
        // ready while we look still wakes us.
        self.arm_wakers();

        // The socket is non-blocking, so the handshake — which reads the client
        // preface — may not complete on the first poll.
        if !self.handshaked {
            match self.conn.server_handshake() {
                Ok(()) => {
                    self.handshaked = true;
                    tracing::debug!("h2 server handshake complete");
                    // Send immediate PING to prevent grpc-go's transport from
                    // entering idle and firing GOAWAY 10ms after handshake.
                    // The PING creates bidirectional activity, keeping the transport
                    // alive until monitorHealth fires at 5s.
                    self.conn.send_ping(new_ping_opaque_h2srv());
                    // Grow the connection receive window beyond the 64 KiB
                    // default so bulk uploads aren't paced by credit round
                    // trips (see CONNECTION_WINDOW_EXTRA).
                    self.conn.send_window_update(0, CONNECTION_WINDOW_EXTRA);
                    if !self.flush() {
                        return None;
                    }
                    tracing::debug!(
                        "h2 server: handshake done, keepalive PING + window raise sent"
                    );
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    // Handshake in progress: wait for the rest of the preface.
                    // Parked on the socket we resume as soon as it arrives;
                    // without a watchable socket, poll at 1 ms — grpc-go's
                    // transport may fire GOAWAY within 10 ms of completing its
                    // side, and our SETTINGS + PING must arrive before that.
                    return Some(self.park_or(HANDSHAKE_POLL_DELAY, None));
                }
                Err(e) => {
                    tracing::debug!(err = %e, "h2 server handshake failed");
                    return None;
                }
            }
        }

        // Use read_stream_frame — it auto-handles connection-level frames
        // (PING→ACK, SETTINGS→ACK, WINDOW_UPDATE) so we only see stream frames.
        match self.conn.read_stream_frame() {
            Ok(Some((head, payload))) => {
                self.idle_since = None;
                match head.kind {
                    Kind::Headers => {
                        tracing::debug!(
                            stream = head.stream_id,
                            kind = "HEADERS",
                            "h2 frame received"
                        );
                        self.on_headers(head, &payload);
                    }
                    Kind::Data => {
                        tracing::debug!(
                            stream = head.stream_id,
                            kind = "DATA",
                            "h2 frame received"
                        );
                        self.on_data(head, &payload);
                    }
                    Kind::Reset => {
                        tracing::debug!(
                            stream = head.stream_id,
                            kind = "RST_STREAM",
                            "h2 frame received"
                        );
                        self.on_reset(head, &payload);
                    }
                    _ => {}
                }
            }
            Ok(None) => {
                // GOAWAY — peer is shutting down.
                tracing::debug!("h2 GOAWAY received, closing connection");
                return None;
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                self.drain_pending_bodies();
                if !self.pump_responses() {
                    return None;
                }
                // Log the first WouldBlock to confirm the server is alive and waiting.
                if self.idle_since.is_none() {
                    tracing::trace!("h2 server: idle — waiting for frames");
                }
                return self.park();
            }
            Err(e) => {
                tracing::debug!(err = %e, "h2 server: frame read error — closing connection");
                return None;
            }
        }

        self.drain_pending_bodies();
        if !self.pump_responses() {
            return None;
        }
        Some(TaskStatus::Pending(()))
    }
}

impl H2ConnectionHandler {
    /// No frame was available. Park on a timer; give up only once the connection
    /// has sat idle with no live streams for longer than [`IDLE_TIMEOUT`].
    fn park(&mut self) -> Option<TaskStatus<(), ()>> {
        if !self.streams.is_empty() {
            self.idle_since = None;
            return Some(self.park_or(POLL_DELAY, None));
        }
        let now = self.ctx.clock().now();
        let since = *self.idle_since.get_or_insert(now);
        if now.saturating_duration_since(since) >= IDLE_TIMEOUT {
            return None;
        }
        Some(self.park_or(POLL_DELAY, Some(since + IDLE_TIMEOUT)))
    }

    /// Start a turn: forget earlier wakes and readiness, so only what happens
    /// from now on wakes the parked task, and arm the socket (on the reactor,
    /// or the overlay's read waker). The pipes are armed when parking.
    fn arm_wakers(&mut self) {
        self.parker.woken.set(false);
        if !self.parker.fd_tried {
            self.parker.fd_tried = true;
            let fd = socket_fd(&self.conn);
            if fd >= 0 {
                match SocketReadiness::register(fd) {
                    Ok(readiness) => self.parker.fd = Some(Arc::new(readiness)),
                    Err(e) => tracing::debug!(
                        error = %e,
                        "h2 server: cannot watch the socket on the reactor; polling instead"
                    ),
                }
            }
        }
        if let Some(fd) = &self.parker.fd {
            fd.clear();
        } else {
            let woken = self.parker.woken.clone();
            let overlay: foundation_netio::native::connection::ConnWaker =
                Arc::new(move || woken.set(true));
            self.overlay_waker = self.conn.register_read_waker(overlay);
        }
    }

    /// Park until something wakes the task (see [`Self::arm_wakers`]), the
    /// `deadline` passes, or the server shuts down. Falls back to polling every
    /// `fallback` when the socket cannot be watched at all.
    fn park_or(&self, fallback: Duration, deadline: Option<Instant>) -> TaskStatus<(), ()> {
        let socket: Option<EventReadinessPtr> = match &self.parker.fd {
            Some(fd) => {
                // Watch WRITABLE only while output is queued to flush. An idle
                // socket is always writable, so watching it constantly would
                // make the reactor report the fd ready forever and spin the
                // drain thread instead of parking.
                #[cfg(unix)]
                let _ = fd.set_writable(self.conn.has_pending_writes());
                Some(Arc::clone(fd) as EventReadinessPtr)
            }
            None if self.overlay_waker => None,
            None => return TaskStatus::Delayed(fallback),
        };
        let mut ready = AnyReadiness::either(
            Arc::new(self.parker.woken.clone()),
            Arc::new(ShutdownRequested(Arc::clone(&self.shutdown))),
        );
        // Streams opened, or bodies held back, during this turn were not armed
        // at its start: arm them now, and let their pipes' own readiness cover
        // a push or pop that lands before the waker is in place.
        for stream in self.streams.values() {
            stream.resp_rx.register_waker(&self.parker.waker);
            ready = ready.with(Arc::new(stream.resp_rx.readiness()));
            if !stream.pending_body.is_empty() {
                stream.body_tx.register_waker(&self.parker.waker);
                ready = ready.with(Arc::new(stream.body_tx.vacancy()));
            }
        }
        if let Some(socket) = socket {
            ready = ready.with(socket);
        }
        if let Some(deadline) = deadline {
            ready = ready.with(Arc::new(DeadlinePassed(deadline, self.ctx.clone())));
        }
        TaskStatus::Depends(Arc::new(ready))
    }

    /// A new stream: decode headers, route it, and spawn its handler future.
    fn on_headers(&mut self, head: Head, payload: &[u8]) {
        let sid = head.stream_id;
        let Ok(hf) = HeadersFrame::parse(&head, payload) else {
            return self.reset_stream(sid, ErrorCode::FrameSizeError);
        };

        let Ok(decoded) = self.conn.decode_headers(&hf.header_block) else {
            return self.reset_stream(sid, ErrorCode::CompressionError);
        };

        let header = match header_from_hpack(&decoded, self.connection.clone()) {
            Ok(h) => h,
            Err(e) => {
                tracing::debug!(stream = sid, err = %e, "h2 request URI malformed");
                return self.reset_stream(sid, ErrorCode::ProtocolError);
            }
        };

        let (handler, params) = match self.app.router.lookup_with_params(&header.method, &header.url.url) {
            Ok(matched) => matched,
            Err(RouteMiss::MethodNotAllowed(allowed)) => {
                tracing::debug!(stream = sid, method = %header.method, path = %header.url.url, "h2: method not allowed → 405");
                self.conn.encode_frame(
                    sid,
                    &H2Frame::Headers {
                        status: 405,
                        headers: vec![(
                            Bytes::from_static(b"allow"),
                            Bytes::from(allowed.join(", ")),
                        )],
                        end_stream: true,
                    },
                );
                return;
            }
            Err(RouteMiss::NotFound) => {
                // No route is a complete 404 response, not a stream error.
                tracing::debug!(stream = sid, method = %header.method, path = %header.url.url, "h2: no route → 404");
                self.conn.encode_frame(
                    sid,
                    &H2Frame::Headers {
                        status: 404,
                        headers: Vec::new(),
                        end_stream: true,
                    },
                );
                return;
            }
        };
        tracing::debug!(stream = sid, method = %header.method, path = %header.url.url, "h2: request routed");

        let (body_tx, body_rx) = Pipe::<H2IncomingFrame>::with_depth(STREAM_PIPE_DEPTH);
        let (resp_tx, resp_rx) = Pipe::<H2Frame>::with_depth(STREAM_PIPE_DEPTH);

        // HEADERS carrying END_STREAM means the request has no body at all.
        if hf.flags & headers_flags::END_STREAM != 0 {
            let _closed = body_tx.close();
        }

        let start = self.ctx.clock().now();
        let req_meta = RequestMeta::from_parts(header.method.clone(), &header.url.url, &header.headers);
        let short_circuited = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let req_ctx = self.app.context().fork();
        req_ctx.store(params.clone());

        let fut = if self.app.middleware_chain().is_empty() {
            handler.serve_h2(req_ctx.clone(), header, body_rx, resp_tx)
        } else {
            let app = Arc::clone(&self.app);
            let sc_flag = Arc::clone(&short_circuited);
            let req_meta_clone = req_meta.clone();
            let clock_ctx = self.ctx.clone();
            let req_ctx_for_task = req_ctx.clone();
            Box::pin(async move {
                let mut req = SimpleIncomingRequest {
                    proto: Proto::HTTP20,
                    request_uri: header.uri.clone(),
                    request_url: header.url.clone(),
                    body: None,
                    body_readiness: None,
                    headers: header.headers.clone(),
                    method: header.method.clone(),
                    extensions: {
                        let mut ext = Extensions::default();
                        ext.insert(params);
                        Some(ext)
                    },
                    connection: Arc::clone(&header.connection),
                };

                for (idx, mw) in app.middleware_chain().iter().enumerate() {
                    match mw.on_request(&req_ctx_for_task, &mut req).await {
                        RequestAction::Continue => {}
                        RequestAction::Interim(mut resp) => {
                            let carries_content =
                                !matches!(resp.body, None | Some(SendSafeBody::None));
                            if carries_content {
                                tracing::warn!(
                                    stream = sid,
                                    status = %resp.status,
                                    "h2: interim response carried a body; dropping it (RFC 9110 §15.2)"
                                );
                                resp.headers.remove(&SimpleHeader::CONTENT_LENGTH);
                                resp.headers.remove(&SimpleHeader::CONTENT_TYPE);
                            }
                            let interim_status =
                                u16::try_from(resp.status.into_usize()).unwrap_or(100);
                            let interim_headers: Vec<(Bytes, Bytes)> = resp
                                .headers
                                .iter()
                                .flat_map(|(k, vals)| {
                                    let name = k.to_string().to_ascii_lowercase();
                                    vals.iter().map(move |v| {
                                        (Bytes::from(name.clone()), Bytes::from(v.clone()))
                                    })
                                })
                                .collect();
                            let _ = resp_tx
                                .send(H2Frame::Headers {
                                    status: interim_status,
                                    headers: interim_headers,
                                    end_stream: false,
                                })
                                .await;
                        }
                        RequestAction::ShortCircuit(mut resp) => {
                            sc_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                            let mut head = ResponseHead {
                                status: resp.status.clone(),
                                headers: resp.headers.clone(),
                            };
                            let encoder = apply_response_head_hooks(
                                &app.middleware_chain()[..idx],
                                &req_ctx_for_task,
                                &req_meta_clone,
                                &mut head,
                            );
                            resp.status = head.status.clone();
                            resp.headers = head.headers;

                            let raw_body = match resp.body {
                                Some(SendSafeBody::Text(s)) => s.into_bytes(),
                                Some(SendSafeBody::Bytes(b)) => b,
                                _ => Vec::new(),
                            };
                            let body_bytes = match encode_in_memory_body(encoder, raw_body) {
                                Ok(bytes) => bytes,
                                Err(err) => {
                                    tracing::error!(
                                        stream = sid,
                                        err = %err,
                                        "h2: failed to encode short-circuit response body"
                                    );
                                    let _ = resp_tx
                                        .send(H2Frame::Reset {
                                            error_code: ErrorCode::InternalError,
                                        })
                                        .await;
                                    let elapsed_ms = u64::try_from(
                                        clock_ctx
                                            .clock()
                                            .now()
                                            .saturating_duration_since(start)
                                            .as_millis(),
                                    )
                                    .unwrap_or(u64::MAX);
                                    notify_response_complete(
                                        app.middleware_chain(),
                                        &req_ctx_for_task,
                                        &ResponseSummary {
                                            status: head.status,
                                            bytes_written: 0,
                                            elapsed_ms,
                                            error: Some(err.to_string()),
                                        },
                                    );
                                    return Ok(());
                                }
                            };

                            let status =
                                u16::try_from(resp.status.clone().into_usize()).unwrap_or(500);
                            let h2_headers: Vec<(Bytes, Bytes)> = resp
                                .headers
                                .iter()
                                .flat_map(|(k, vals)| {
                                    let name = k.to_string().to_ascii_lowercase();
                                    vals.iter().map(move |v| {
                                        (Bytes::from(name.clone()), Bytes::from(v.clone()))
                                    })
                                })
                                .collect();
                            let has_body = !body_bytes.is_empty();
                            let _ = resp_tx
                                .send(H2Frame::Headers {
                                    status,
                                    headers: h2_headers,
                                    end_stream: !has_body,
                                })
                                .await;
                            let bytes_written = body_bytes.len() as u64;
                            if has_body {
                                let _ = resp_tx
                                    .send(H2Frame::Data {
                                        payload: Bytes::from(body_bytes),
                                        end_stream: true,
                                    })
                                    .await;
                            }
                            let elapsed_ms = u64::try_from(
                                clock_ctx
                                    .clock()
                                    .now()
                                    .saturating_duration_since(start)
                                    .as_millis(),
                            )
                            .unwrap_or(u64::MAX);
                            notify_response_complete(
                                app.middleware_chain(),
                                &req_ctx_for_task,
                                &ResponseSummary {
                                    status: head.status,
                                    bytes_written,
                                    elapsed_ms,
                                    error: None,
                                },
                            );
                            return Ok(());
                        }
                    }
                }

                let mut updated_header = header;
                updated_header.headers = req.headers;
                handler
                    .serve_h2(req_ctx_for_task, updated_header, body_rx, resp_tx)
                    .await
            })
        };
        if foundation_core::valtron::send(FutureTask::new(fut)).is_err() {
            tracing::error!(stream = sid, "failed to spawn h2 stream handler");
            return self.reset_stream(sid, ErrorCode::RefusedStream);
        }

        self.streams.insert(
            sid,
            ActiveStream {
                body_tx,
                resp_rx,
                response_done: false,
                pending_body: VecDeque::new(),
                body_ended: false,
                uncredited: 0,
                req_ctx,
                req_meta,
                start,
                encoder: None,
                status: None,
                bytes_written: 0,
                error: None,
                short_circuited,
            },
        );
    }

    /// Inbound body bytes: forward them to the stream's handler future.
    ///
    /// Flow control (RFC 9113 §5.2): every byte handed to the handler pipe is
    /// credited back to the peer via `WINDOW_UPDATE` (connection + stream) —
    /// windows are cumulative over the connection's lifetime, so without
    /// credits any request body beyond the 64 KiB initial window stalls
    /// forever (bit `BuildKit`'s tar export first). Bytes the bounded pipe
    /// cannot take yet go to `pending_body` un-credited — the peer's spent
    /// window caps that backlog — and are credited when
    /// [`drain_pending_bodies`](Self::drain_pending_bodies) delivers them.
    fn on_data(&mut self, head: Head, payload: &[u8]) {
        let sid = head.stream_id;
        let end_stream = head.flag & data_flags::END_STREAM != 0;

        let Some(stream) = self.streams.get_mut(&sid) else {
            return;
        };

        if !payload.is_empty() {
            let data = Bytes::copy_from_slice(payload);
            if stream.pending_body.is_empty()
                && stream
                    .body_tx
                    .try_send(H2IncomingFrame::Data(data.clone()))
                    .is_ok()
            {
                stream.uncredited += payload_len_u32(payload.len());
                if stream.uncredited >= CREDIT_FLUSH_THRESHOLD {
                    let credit = std::mem::take(&mut stream.uncredited);
                    self.conn.send_window_update(sid, credit);
                }
                self.uncredited_conn += payload_len_u32(payload.len());
                if self.uncredited_conn >= CREDIT_FLUSH_THRESHOLD {
                    let credit = std::mem::take(&mut self.uncredited_conn);
                    self.conn.send_window_update(0, credit);
                }
            } else {
                // Pipe full (or already draining a backlog — keep order).
                stream.pending_body.push_back(data);
            }
        }

        if end_stream {
            if stream.pending_body.is_empty() {
                let _closed = stream.body_tx.close();
            } else {
                stream.body_ended = true;
            }
        }
    }

    /// Deliver buffered request DATA into handler pipes as room frees up,
    /// crediting the peer's windows (batched, like [`Self::on_data`]) for
    /// every frame that goes through.
    fn drain_pending_bodies(&mut self) {
        let conn = &mut self.conn;
        let uncredited_conn = &mut self.uncredited_conn;
        for (sid, stream) in &mut self.streams {
            while let Some(front) = stream.pending_body.front() {
                let n = payload_len_u32(front.len());
                let frame = H2IncomingFrame::Data(front.clone());
                if stream.body_tx.try_send(frame).is_err() {
                    break;
                }
                stream.pending_body.pop_front();
                stream.uncredited += n;
                *uncredited_conn += n;
            }
            if stream.uncredited >= CREDIT_FLUSH_THRESHOLD {
                let credit = std::mem::take(&mut stream.uncredited);
                conn.send_window_update(*sid, credit);
            }
            if stream.body_ended && stream.pending_body.is_empty() {
                let _closed = stream.body_tx.close();
            }
        }
        if *uncredited_conn >= CREDIT_FLUSH_THRESHOLD {
            let credit = std::mem::take(uncredited_conn);
            conn.send_window_update(0, credit);
        }
    }

    /// The peer cancelled: tell the handler future, then stop tracking the stream.
    fn on_reset(&mut self, head: Head, payload: &[u8]) {
        let sid = head.stream_id;
        let code = ResetFrame::parse(&head, payload).map_or(ErrorCode::Cancel, |rf| rf.error_code);

        if let Some(stream) = self.streams.remove(&sid) {
            stream.cancel(code);
        }
    }

    /// Serialize a stream error and drop the stream.
    fn reset_stream(&mut self, sid: u32, code: ErrorCode) {
        self.conn
            .encode_frame(sid, &H2Frame::Reset { error_code: code });
        if let Some(stream) = self.streams.remove(&sid) {
            stream.cancel(code);
        }
    }

    /// Drain every live stream's response pipe onto the shared write buffer, then
    /// reap finished streams. This is the only place `H2Conn` is written, so
    /// frames from different streams never interleave mid-frame.
    fn pump_responses(&mut self) -> bool {
        let mut finished: Vec<u32> = Vec::new();

        for (&sid, stream) in &mut self.streams {
            loop {
                match stream.resp_rx.try_recv() {
                    Ok(frame) => {
                        let has_mw = !self.app.middleware_chain().is_empty()
                            && !stream
                                .short_circuited
                                .load(std::sync::atomic::Ordering::SeqCst);
                        let frame = if has_mw {
                            match frame {
                                H2Frame::Headers {
                                    status,
                                    headers,
                                    end_stream,
                                } => {
                                    let mut simple_headers = SimpleHeaders::new();
                                    for (k, v) in headers {
                                        let name = String::from_utf8_lossy(&k).to_string();
                                        let val = String::from_utf8_lossy(&v).to_string();
                                        simple_headers
                                            .entry(SimpleHeader::custom(name))
                                            .or_default()
                                            .push(val);
                                    }
                                    let mut head = ResponseHead {
                                        status: status_from_code(status),
                                        headers: simple_headers,
                                    };
                                    let encoder = if status < 200 {
                                        let _ = apply_response_head_hooks(
                                            self.app.middleware_chain(),
                                            &stream.req_ctx,
                                            &stream.req_meta,
                                            &mut head,
                                        );
                                        None
                                    } else {
                                        apply_response_head_hooks(
                                            self.app.middleware_chain(),
                                            &stream.req_ctx,
                                            &stream.req_meta,
                                            &mut head,
                                        )
                                    };
                                    if !end_stream && status >= 200 {
                                        stream.encoder = encoder;
                                    }
                                    if status >= 200 {
                                        stream.status = Some(head.status.clone());
                                    }
                                    let out_status =
                                        u16::try_from(head.status.into_usize()).unwrap_or(status);
                                    let out_headers: Vec<(Bytes, Bytes)> = head
                                        .headers
                                        .iter()
                                        .flat_map(|(k, vals)| {
                                            let name = k.to_string().to_ascii_lowercase();
                                            vals.iter().map(move |v| {
                                                (
                                                    Bytes::from(name.clone()),
                                                    Bytes::from(v.clone()),
                                                )
                                            })
                                        })
                                        .collect();
                                    H2Frame::Headers {
                                        status: out_status,
                                        headers: out_headers,
                                        end_stream,
                                    }
                                }
                                H2Frame::Data { payload, end_stream } => {
                                    if let Some(mut enc) = stream.encoder.take() {
                                        match enc.encode(&payload) {
                                            Ok(mut encoded) => {
                                                if end_stream {
                                                    match enc.finish() {
                                                        Ok(tail) => {
                                                            encoded.extend_from_slice(&tail);
                                                        }
                                                        Err(err) => {
                                                            tracing::error!(
                                                                stream = sid,
                                                                err = %err,
                                                                "h2: failed to finalize streaming body encoder"
                                                            );
                                                            stream.error = Some(err.to_string());
                                                            stream.response_done = true;
                                                            self.conn.encode_frame(
                                                                sid,
                                                                &H2Frame::Reset {
                                                                    error_code:
                                                                        ErrorCode::InternalError,
                                                                },
                                                            );
                                                            continue;
                                                        }
                                                    }
                                                } else {
                                                    stream.encoder = Some(enc);
                                                }
                                                stream.bytes_written = stream
                                                    .bytes_written
                                                    .saturating_add(encoded.len() as u64);
                                                H2Frame::Data {
                                                    payload: Bytes::from(encoded),
                                                    end_stream,
                                                }
                                            }
                                            Err(err) => {
                                                tracing::error!(
                                                    stream = sid,
                                                    err = %err,
                                                    "h2: failed to encode streaming body chunk"
                                                );
                                                stream.error = Some(err.to_string());
                                                H2Frame::Reset {
                                                    error_code: ErrorCode::InternalError,
                                                }
                                            }
                                        }
                                    } else {
                                        stream.bytes_written = stream
                                            .bytes_written
                                            .saturating_add(payload.len() as u64);
                                        H2Frame::Data { payload, end_stream }
                                    }
                                }
                                H2Frame::Trailers { headers } => {
                                    if let Some(enc) = stream.encoder.take() {
                                        match enc.finish() {
                                            Ok(tail) => {
                                                if !tail.is_empty() {
                                                    stream.bytes_written = stream
                                                        .bytes_written
                                                        .saturating_add(tail.len() as u64);
                                                    self.conn.encode_frame(
                                                        sid,
                                                        &H2Frame::Data {
                                                            payload: Bytes::from(tail),
                                                            end_stream: false,
                                                        },
                                                    );
                                                }
                                                H2Frame::Trailers { headers }
                                            }
                                            Err(err) => {
                                                tracing::error!(
                                                    stream = sid,
                                                    err = %err,
                                                    "h2: failed to finalize streaming body encoder before trailers"
                                                );
                                                stream.error = Some(err.to_string());
                                                H2Frame::Reset {
                                                    error_code: ErrorCode::InternalError,
                                                }
                                            }
                                        }
                                    } else {
                                        H2Frame::Trailers { headers }
                                    }
                                }
                                other => other,
                            }
                        } else {
                            frame
                        };

                        if frame_ends_stream(&frame) {
                            stream.response_done = true;
                        }
                        self.conn.encode_frame(sid, &frame);
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Closed) => {
                        // The handler dropped its sender. If it never signalled
                        // END_STREAM the response is truncated, so reset rather
                        // than leave the peer waiting forever.
                        if !stream.response_done {
                            stream.error = Some("handler dropped response pipe before END_STREAM".into());
                            self.conn.encode_frame(
                                sid,
                                &H2Frame::Reset {
                                    error_code: ErrorCode::InternalError,
                                },
                            );
                        }
                        finished.push(sid);
                        break;
                    }
                }
            }
        }

        for sid in finished {
            if let Some(mut stream) = self.streams.remove(&sid) {
                let _closed = stream.body_tx.close();
                if !self.app.middleware_chain().is_empty()
                    && !stream
                        .short_circuited
                        .load(std::sync::atomic::Ordering::SeqCst)
                {
                    let elapsed_ms = u64::try_from(
                        self.ctx
                            .clock()
                            .now()
                            .saturating_duration_since(stream.start)
                            .as_millis(),
                    )
                    .unwrap_or(u64::MAX);
                    notify_response_complete(
                        self.app.middleware_chain(),
                        &stream.req_ctx,
                        &ResponseSummary {
                            status: stream.status.take().unwrap_or(Status::OK),
                            bytes_written: stream.bytes_written,
                            elapsed_ms,
                            error: stream.error.take(),
                        },
                    );
                }
            }
        }

        self.flush()
    }

    /// Write out queued frames. A `WouldBlock` keeps the rest queued for the
    /// next turn (the socket's writability wakes us); any other failure means
    /// the connection is gone. Returns `false` then.
    fn flush(&mut self) -> bool {
        match self.conn.flush() {
            Ok(()) => true,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => true,
            Err(e) => {
                tracing::debug!(err = %e, "h2 server: write failed — closing connection");
                false
            }
        }
    }
}

/// Generate 8 opaque bytes for a keepalive PING.
fn new_ping_opaque_h2srv() -> [u8; 8] {
    // Opaque 8-byte PING nonce — any value works, so a counter is enough and
    // needs no clock read.
    static NEXT_NONCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    NEXT_NONCE
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .to_be_bytes()
}

/// A payload length as `u32`. HTTP/2 DATA payloads are bounded by the frame
/// header's 24-bit length field (≤ 16 MiB), so the value always fits; the
/// saturating conversion just keeps it total and clippy-clean.
fn payload_len_u32(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// Whether serializing this frame completes the response direction.
fn frame_ends_stream(frame: &H2Frame) -> bool {
    match frame {
        H2Frame::Headers { end_stream, .. } | H2Frame::Data { end_stream, .. } => *end_stream,
        H2Frame::Trailers { .. } | H2Frame::Reset { .. } => true,
    }
}
