//! HTTP/3 server — drives a QUIC endpoint and dispatches request streams to
//! [`H3Serve`](crate::native::serve::H3Serve) handlers (F35 / spec-53 F19).
//!
//! WHY: `foundation_netio` provides the QUIC substrate ([`QuicDriver`] — one
//! `quinn_proto::Endpoint` per UDP socket) and the HTTP/3 mapping
//! ([`H3Connection`]/[`H3Request`]), but nothing binds a listener and serves an
//! `H3Serve` app. This module is that glue, the H3 analogue of the TCP accept
//! loop + [`H2ConnectionHandler`](super::h2_connection).
//!
//! HOW: two valtron tasks share the endpoint's accept queue. The **driver task**
//! is the `QuicDriver` itself — a `TaskIterator` that does all UDP I/O, routes
//! datagrams to connections, and parks on socket readiness. The **accept task**
//! drains newly handshaked connections, finishes the H3 control-stream setup on
//! each, and for every inbound request stream spawns the handler's `serve_h3`
//! future. Request/response stream I/O rides the connection state the driver
//! keeps pumping, so handler futures run concurrently with the driver.

use std::collections::VecDeque;
use std::future::poll_fn;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Wake, Waker};
use std::time::Duration;

use bytes::Bytes;
use foundation_context::Ctx;
use foundation_core::valtron::{
    AnyReadiness, EventReadiness, FutureTask, ReadinessWaker, ResumeSignal, Stream, TaskIterator,
    TaskStatus,
};
#[cfg(unix)]
use foundation_iogate::FdReadiness as SocketReadiness;
use foundation_iogate::ShutdownSignal;
use foundation_netio::http3::connection::error_code;
use foundation_netio::http3::{H3Connection, H3Error, H3Request};
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::quic::{server_config_from_pem, QuicDriver, QuinnBidiStream, QuinnConnection};
use foundation_netio::shared::http::{
    Extensions, Proto, SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod, Status,
};

use crate::native::app::H3App;
use crate::shared::middleware::{
    apply_response_head_hooks, encode_in_memory_body, notify_response_complete, RequestAction,
    RequestMeta, ResponseHead, ResponseMiddlewareHook, ResponseSummary,
};

/// Bind a UDP socket at `bind_addr` and serve `app` over HTTP/3 (QUIC), using the
/// PEM cert+key for the TLS handshake. Returns the actual bound address. Spawns
/// the endpoint driver and the accept/dispatch task on the valtron pool; both
/// stop when `shutdown` fires.
///
/// # Errors
/// Returns an error if the TLS config is invalid, the socket cannot bind, or the
/// tasks cannot be spawned.
pub fn serve_h3(
    bind_addr: SocketAddr,
    cert_pem: &[u8],
    key_pem: &[u8],
    app: H3App,
    shutdown: Arc<ShutdownSignal>,
) -> io::Result<SocketAddr> {
    let cfg = server_config_from_pem(cert_pem, key_pem)?;
    let driver = QuicDriver::server(bind_addr, cfg)?;
    let local = driver.local_addr()?;

    // Watch the driver's UDP socket so an idle endpoint parks on the reactor
    // instead of polling at 1 ms. A socket that cannot be watched (non-unix, or
    // the reactor refused it) falls back to the driver's 1 ms poll.
    let driver = watch_driver_socket(driver);

    let accept_queue = driver.accept_queue();

    // The driver is the endpoint pump: run it as its own task.
    let accept_wakers = driver.accept_wakers();
    foundation_core::valtron::send(driver)
        .map_err(|e| io::Error::other(format!("spawn quic driver: {e}")))?;
    foundation_core::valtron::send(H3AcceptTask::new(
        accept_queue,
        accept_wakers,
        app,
        shutdown,
    ))
    .map_err(|e| io::Error::other(format!("spawn h3 accept task: {e}")))?;
    Ok(local)
}

/// Wrap the driver's UDP socket in fd readiness so it parks when idle. Returns
/// the driver unchanged when the socket cannot be watched, which falls back to
/// the driver's 1 ms poll.
fn watch_driver_socket(driver: QuicDriver) -> QuicDriver {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        let fd = driver.socket().as_raw_fd();
        match SocketReadiness::register(fd) {
            Ok(readiness) => driver.with_fd_readiness(Arc::new(readiness)),
            Err(e) => {
                tracing::debug!(error = %e, "h3 server: cannot watch the QUIC socket; polling instead");
                driver
            }
        }
    }
    #[cfg(not(unix))]
    {
        driver
    }
}

/// A live H3 connection being driven by the accept task.
struct ActiveConn {
    h3: H3Connection<QuinnConnection>,
    ctx: Arc<ConnectionContext>,
    /// Our control stream + SETTINGS have been sent.
    setup_done: bool,
    /// The peer's SETTINGS have been read.
    settings_done: bool,
}

/// Drains handshaked QUIC connections and dispatches their request streams.
///
/// It parks between turns: its waker is registered on the driver's accept list
/// and on every connection, so it runs again when a connection is handshaked
/// or one of them makes progress (SETTINGS, a new request stream, a close) —
/// or when `shutdown` fires. No timer.
pub struct H3AcceptTask {
    accept_queue: Arc<Mutex<VecDeque<QuinnConnection>>>,
    accept_wakers: Arc<Mutex<Vec<Waker>>>,
    app: H3App,
    conns: Vec<ActiveConn>,
    shutdown: Arc<ShutdownSignal>,
    /// Set by `waker`; the task parks on it.
    woken: ResumeSignal,
    /// One waker for the task's life, so `will_wake` dedupes its
    /// registrations.
    waker: Waker,
}

impl H3AcceptTask {
    pub fn new(
        accept_queue: Arc<Mutex<VecDeque<QuinnConnection>>>,
        accept_wakers: Arc<Mutex<Vec<Waker>>>,
        app: H3App,
        shutdown: Arc<ShutdownSignal>,
    ) -> Self {
        let woken = ResumeSignal::new(false);
        Self {
            accept_queue,
            accept_wakers,
            app,
            conns: Vec::new(),
            shutdown,
            waker: Waker::from(Arc::new(SignalWaker(woken.clone()))),
            woken,
        }
    }
}

/// A `Waker` that sets the accept task's signal (and asks the executor to run).
struct SignalWaker(ResumeSignal);

impl Wake for SignalWaker {
    fn wake(self: Arc<Self>) {
        self.0.set(true);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.set(true);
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

impl TaskIterator for H3AcceptTask {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        if self.shutdown.probe() {
            return None;
        }

        // Register before looking for work, so progress made while we look
        // still wakes us.
        self.woken.set(false);
        let waker = self.waker.clone();
        if let Ok(mut wakers) = self.accept_wakers.lock() {
            if !wakers.iter().any(|w| w.will_wake(&waker)) {
                wakers.push(waker.clone());
            }
        }

        // Adopt newly handshaked connections.
        let mut progressed = false;
        loop {
            let next = self
                .accept_queue
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .pop_front();
            match next {
                Some(conn) => {
                    let ctx = Arc::new(conn.connection_context());
                    self.conns.push(ActiveConn {
                        h3: H3Connection::new(conn),
                        ctx,
                        setup_done: false,
                        settings_done: false,
                    });
                    progressed = true;
                }
                None => break,
            }
        }

        // Drive each connection: send our SETTINGS, read the peer's, accept and
        // dispatch request streams. A connection whose setup or accept fails is
        // gone (closed, reset, or broken framing), as is one that cannot wake
        // us: drop it rather than keep polling a dead connection for ever.
        let app = &self.app;
        self.conns.retain_mut(|c| {
            if !c.h3.register_waker(&waker) {
                tracing::debug!("h3 connection cannot be waited on; dropping it");
                return false;
            }
            match drive_connection(c, app) {
                Ok(()) => true,
                Err(e) => {
                    tracing::debug!(error = %e, "h3 connection ended; dropping it");
                    false
                }
            }
        });

        if progressed {
            // New connections may already have streams waiting.
            return Some(TaskStatus::Pending(()));
        }
        Some(TaskStatus::Depends(Arc::new(AnyReadiness::either(
            Arc::new(self.woken.clone()),
            Arc::new(ShutdownRequested(Arc::clone(&self.shutdown))),
        ))))
    }
}

/// One accept-task turn for `c`: finish setup, then dispatch every request
/// stream that is ready. `Err` means the connection is gone.
fn drive_connection(c: &mut ActiveConn, app: &H3App) -> Result<(), H3Error> {
    if !c.setup_done {
        match c.h3.poll_setup() {
            Stream::Next(Ok(())) => c.setup_done = true,
            Stream::Next(Err(e)) => return Err(e),
            _ => {}
        }
    }
    if c.setup_done && !c.settings_done {
        match c.h3.poll_peer_settings() {
            Stream::Next(Ok(true)) => c.settings_done = true,
            Stream::Next(Err(e)) => return Err(e),
            _ => {}
        }
    }
    if !c.setup_done {
        return Ok(());
    }
    loop {
        match c.h3.poll_accept() {
            Stream::Next(Ok(mut request)) => {
                // The proxy registers a single catch-all H3 handler
                // (`route_any_h3`); it reads the request's own headers to
                // route, so any (method, path) resolves it.
                let Some((handler, params)) =
                    app.router.dispatch_with_params(&SimpleMethod::GET, "/")
                else {
                    tracing::debug!("no h3 handler registered; rejecting the request");
                    request.reset(error_code::H3_REQUEST_REJECTED);
                    continue;
                };
                let req_ctx = app.context().fork();
                req_ctx.store(params.clone());
                let fut = if app.middleware_chain().is_empty() {
                    handler.serve_h3(req_ctx, Arc::clone(&c.ctx), request)
                } else {
                    let app_clone = Arc::clone(app);
                    let conn_ctx = Arc::clone(&c.ctx);
                    Box::pin(async move {
                        let start = req_ctx.clock().now();
                        let mut req = match SimpleIncomingRequest::builder()
                            .with_parsed_url("/")
                            .with_method(SimpleMethod::GET)
                            .with_proto(Proto::HTTP30)
                            .build()
                        {
                            Ok(mut built) => {
                                built.connection = Arc::clone(&conn_ctx);
                                built
                                    .extensions
                                    .get_or_insert_with(Extensions::default)
                                    .insert(params);
                                built
                            }
                            Err(err) => {
                                tracing::error!(
                                    error = ?err,
                                    "h3: failed to build middleware request envelope"
                                );
                                request.reset(error_code::H3_INTERNAL_ERROR);
                                return Err(io::Error::other(format!(
                                    "h3 middleware request build failed: {err:?}"
                                )));
                            }
                        };

                        for (idx, mw) in app_clone.middleware_chain().iter().enumerate() {
                            match mw.on_request(&req_ctx, &mut req).await {
                                RequestAction::Continue => {}
                                RequestAction::Interim(mut resp) => {
                                    let carries_content =
                                        !matches!(resp.body, None | Some(SendSafeBody::None));
                                    if carries_content {
                                        tracing::warn!(
                                            status = %resp.status,
                                            "h3: interim response carried a body; dropping it (RFC 9110 §15.2)"
                                        );
                                        resp.headers.remove(&SimpleHeader::CONTENT_LENGTH);
                                        resp.headers.remove(&SimpleHeader::CONTENT_TYPE);
                                    }
                                    let interim_fields = build_h3_header_fields(&resp.status, &resp.headers);
                                    let encoded =
                                        H3Request::<QuinnBidiStream>::encode_headers(&interim_fields);
                                    if let Err(err) =
                                        send_h3_frame(&mut request, encoded, true).await
                                    {
                                        tracing::debug!(
                                            error = %err,
                                            "h3: failed to send interim response headers"
                                        );
                                        return Err(io::Error::other(err.to_string()));
                                    }
                                }
                                RequestAction::ShortCircuit(mut resp) => {
                                    let req_meta = RequestMeta::from_request(&req);
                                    let mut head = ResponseHead {
                                        status: resp.status.clone(),
                                        headers: resp.headers.clone(),
                                    };
                                    let encoder = apply_response_head_hooks(
                                        &app_clone.middleware_chain()[..idx],
                                        &req_ctx,
                                        &req_meta,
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
                                                error = %err,
                                                "h3: failed to encode short-circuit response body"
                                            );
                                            request.reset(error_code::H3_INTERNAL_ERROR);
                                            let elapsed_ms = elapsed_ms_since(&req_ctx, start);
                                            notify_response_complete(
                                                app_clone.middleware_chain(),
                                                &req_ctx,
                                                &ResponseSummary {
                                                    status: head.status,
                                                    bytes_written: 0,
                                                    elapsed_ms,
                                                    error: Some(err.to_string()),
                                                },
                                            );
                                            return Err(err);
                                        }
                                    };

                                    let fields = build_h3_header_fields(&resp.status, &resp.headers);
                                    let encoded_headers =
                                        H3Request::<QuinnBidiStream>::encode_headers(&fields);
                                    let mut send_err: Option<String> = None;
                                    let mut bytes_written = 0u64;

                                    if let Err(err) =
                                        send_h3_frame(&mut request, encoded_headers, true).await
                                    {
                                        send_err = Some(err.to_string());
                                    } else if !body_bytes.is_empty() {
                                        let len = body_bytes.len() as u64;
                                        let data_frame = H3Request::<QuinnBidiStream>::encode_data(
                                            Bytes::from(body_bytes),
                                        );
                                        if let Err(err) =
                                            send_h3_frame(&mut request, data_frame, false).await
                                        {
                                            send_err = Some(err.to_string());
                                        } else {
                                            bytes_written = len;
                                        }
                                    }

                                    if send_err.is_none() {
                                        if let Err(err) = finish_h3_stream(&mut request).await {
                                            send_err = Some(err.to_string());
                                        }
                                    }

                                    let elapsed_ms = elapsed_ms_since(&req_ctx, start);
                                    notify_response_complete(
                                        app_clone.middleware_chain(),
                                        &req_ctx,
                                        &ResponseSummary {
                                            status: head.status,
                                            bytes_written,
                                            elapsed_ms,
                                            error: send_err.clone(),
                                        },
                                    );
                                    return match send_err {
                                        Some(msg) => Err(io::Error::other(msg)),
                                        None => Ok(()),
                                    };
                                }
                            }
                        }

                        let req_meta = RequestMeta::from_request(&req);
                        let hook =
                            ResponseMiddlewareHook::new(app_clone.middleware_chain(), req_meta);
                        req_ctx.store(hook.clone());

                        let res = handler.serve_h3(req_ctx.clone(), conn_ctx, request).await;
                        let elapsed_ms = elapsed_ms_since(&req_ctx, start);
                        let fallback_status = match &res {
                            Ok(()) => Status::OK,
                            Err(e) => {
                                hook.record_error(e.to_string());
                                Status::InternalServerError
                            }
                        };
                        hook.complete_once(&req_ctx, elapsed_ms, fallback_status);
                        res
                    })
                };
                if let Err(e) = foundation_core::valtron::send(FutureTask::new(fut)) {
                    // The request moved into the future, which is dropped with
                    // the failed spawn; the peer sees its stream go away.
                    tracing::error!(error = ?e, "could not spawn the h3 request handler");
                }
            }
            Stream::Next(Err(e)) => return Err(e),
            // No more request streams ready this tick.
            _ => return Ok(()),
        }
    }
}

fn elapsed_ms_since(ctx: &Ctx, start: std::time::Instant) -> u64 {
    u64::try_from(
        ctx.clock()
            .now()
            .saturating_duration_since(start)
            .as_millis(),
    )
    .unwrap_or(u64::MAX)
}

fn build_h3_header_fields(
    status: &Status,
    headers: &foundation_netio::shared::http::SimpleHeaders,
) -> Vec<(Bytes, Bytes)> {
    let status_code = u16::try_from(status.clone().into_usize()).unwrap_or(500);
    let mut fields = Vec::with_capacity(headers.len() + 1);
    fields.push((
        Bytes::from_static(b":status"),
        Bytes::from(status_code.to_string()),
    ));
    for (k, vals) in headers {
        let name = k.to_string().to_ascii_lowercase();
        for v in vals {
            fields.push((Bytes::from(name.clone()), Bytes::from(v.clone())));
        }
    }
    fields
}

async fn send_h3_frame(
    request: &mut H3Request<QuinnBidiStream>,
    mut pending: Bytes,
    headers: bool,
) -> Result<(), H3Error> {
    poll_fn(|cx| {
        let parked = request.register_waker(cx.waker());
        let step = if headers {
            request.poll_send_headers(&mut pending)
        } else {
            request.poll_send_data(&mut pending)
        };
        match step {
            Stream::Next(Ok(())) => Poll::Ready(Ok(())),
            Stream::Next(Err(e)) => Poll::Ready(Err(e)),
            _ => {
                if !parked {
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        }
    })
    .await
}

async fn finish_h3_stream(request: &mut H3Request<QuinnBidiStream>) -> Result<(), H3Error> {
    poll_fn(|cx| {
        let parked = request.register_waker(cx.waker());
        match request.poll_finish() {
            Stream::Next(Ok(())) => Poll::Ready(Ok(())),
            Stream::Next(Err(e)) => Poll::Ready(Err(e)),
            _ => {
                if !parked {
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        }
    })
    .await
}
