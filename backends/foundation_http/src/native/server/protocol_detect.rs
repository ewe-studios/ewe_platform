//! `ProtocolDetectHandler` — decides HTTP/1.1 vs h2c before a handler is chosen (F47).
//!
//! WHY: The listener sets every accepted socket non-blocking, so at accept time
//! the client has usually sent nothing yet. Peeking in the accept loop would
//! either spin on `WouldBlock` or stall every other pending connection. Protocol
//! detection therefore has to be a task, not a step in the accept loop.
//!
//! WHAT: A valtron `TaskIterator` that peeks (never consumes) the first 24 bytes,
//! compares them against the h2c client preface, and then spawns either
//! `ConnectionHandler` or `H2ConnectionHandler` — handing along the same drain
//! guard so the shutdown drain still accounts for this connection.
//!
//! HOW: Each poll peeks. `detect_protocol` decides as soon as the bytes allow —
//! it does not wait for all 24, since a complete HTTP/1.1 request can be shorter
//! than the preface. Only genuinely ambiguous evidence (a viable preface prefix,
//! or a method token that has not reached its space) parks on a timer and
//! retries, up to [`DETECT_TIMEOUT`]. Once decided, the task spawns the real
//! handler and completes. A peer that is speaking neither HTTP/1.x nor h2c is
//! refused outright, never downgraded to an empty router.

use std::sync::Arc;
use std::time::{Duration, Instant};

use foundation_context::Ctx;
use foundation_core::io::ioutils::{PeekError, PeekableReadStream, SharedByteBufferStream};
use foundation_core::synca::WaitGroupGuard;
use foundation_core::valtron::{FutureTask, TaskIterator, TaskStatus};
use foundation_iogate::ShutdownSignal;
use foundation_netio::http2::conn::H2Conn;
use foundation_netio::http2::detect::{detect_protocol, DetectedProtocol, H2C_PREFACE_PEEK_LEN};
use foundation_netio::netcap::{ConnectionContext, RawStream};
use foundation_netio::shared::http::HTTPStreams;

use super::connection::ConnectionHandler;
use super::h2_connection::H2ConnectionHandler;
use super::KeepAliveConfig;
use crate::native::app::ServerApp;
use crate::native::writer::send_text;
use crate::shared::serve::{ConnectionResult, ServeOutcome};

const POLL_DELAY: Duration = Duration::from_millis(3);

/// How long to wait for the client's first 24 bytes before giving up. A peer
/// that connects and says nothing must not hold a slot forever.
const DETECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Peeks the connection preamble, then hands off to the protocol's handler.
pub struct ProtocolDetectHandler {
    stream: SharedByteBufferStream<RawStream>,
    app: ServerApp,
    client_ip: String,
    connection: Arc<ConnectionContext>,
    shutdown: Arc<ShutdownSignal>,
    /// Moved into whichever handler we spawn; `None` after hand-off.
    drain_guard: Option<WaitGroupGuard>,
    keep_alive: KeepAliveConfig,
    /// When set, every H1 response carries `Alt-Svc: h3=":<port>"` (F53).
    alt_svc_h3_port: Option<u16>,
    /// Whether an in-flight async response may finish during the drain grace.
    drain_async_on_shutdown: bool,
    /// The server's drain grace window for an in-flight async response.
    shutdown_grace: Duration,
    /// When this detector first polled, on the engine clock.
    started: Option<Instant>,
    /// The context the spawned handlers take. It holds the clock they read.
    ctx: Ctx,
}

impl ProtocolDetectHandler {
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "the detector carries the same per-connection state as its sibling handlers"
    )]
    pub fn new(
        stream: SharedByteBufferStream<RawStream>,
        app: ServerApp,
        client_ip: String,
        connection: Arc<ConnectionContext>,
        shutdown: Arc<ShutdownSignal>,
        drain_guard: WaitGroupGuard,
        keep_alive: KeepAliveConfig,
        alt_svc_h3_port: Option<u16>,
        drain_async_on_shutdown: bool,
        shutdown_grace: Duration,
        ctx: Ctx,
    ) -> Self {
        Self {
            stream,
            app,
            client_ip,
            connection,
            shutdown,
            drain_guard: Some(drain_guard),
            keep_alive,
            alt_svc_h3_port,
            drain_async_on_shutdown,
            shutdown_grace,
            started: None,
            ctx,
        }
    }
}

impl TaskIterator for ProtocolDetectHandler {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        if self.shutdown.probe() {
            return None;
        }

        // The detection deadline runs on the engine clock.
        let now = ctx.clock().now();
        let started = *self.started.get_or_insert(now);

        let mut buf = [0u8; H2C_PREFACE_PEEK_LEN];
        let raw_peek = self.stream.peek(&mut buf);
        let peeked = match raw_peek {
            // `peek` reports how much is buffered, which may exceed what it
            // copied into `buf` when the peer sent more than the preface in one
            // segment. Only the bytes actually written to `buf` are readable.
            Ok(n) => n.min(buf.len()),
            // Nothing readable yet — the client has not spoken.
            Err(PeekError::IOError(ref e)) if e.kind() == std::io::ErrorKind::WouldBlock => 0,
            // The client went away before saying anything.
            Err(PeekError::EndOfStream) => {
                tracing::trace!(client = %self.client_ip, "client closed before sending a request");
                return None;
            }
            Err(e) => {
                tracing::debug!(client = %self.client_ip, err = %e, "protocol peek failed");
                return None;
            }
        };

        // The first readable bytes mean the TLS handshake has completed. The
        // connection context was built before the handshake, so capture the
        // peer chain now and give the updated context to the protocol handler.
        if peeked > 0 && self.connection.tls.is_none() {
            if let Some(tls) = self.stream.with_inner_ref(RawStream::tls_info) {
                self.connection = Arc::new(ConnectionContext {
                    tls: Some(tls),
                    ..(*self.connection).clone()
                });
            }
        }

        match detect_protocol(&buf[..peeked]) {
            DetectedProtocol::NeedMore => {
                if now.saturating_duration_since(started) >= DETECT_TIMEOUT {
                    tracing::debug!(client = %self.client_ip, "protocol detection timed out");
                    return None;
                }
                Some(TaskStatus::Delayed(POLL_DELAY))
            }
            DetectedProtocol::H2 => {
                self.spawn_h2();
                None
            }
            DetectedProtocol::Http11 => {
                self.spawn_h1();
                None
            }
            // Not a protocol this server speaks. Drop the connection without
            // spawning a handler: handing these bytes to the HTTP/1.1 parser
            // would let a TLS handshake or an SSH banner drive it.
            DetectedProtocol::Unsupported => {
                tracing::debug!(
                    client = %self.client_ip,
                    "connection is not HTTP/1.x or h2c, refusing"
                );
                None
            }
        }
    }
}

impl ProtocolDetectHandler {
    /// Hand the connection to `H2ConnectionHandler`. The preface bytes are left
    /// in the stream: `server_handshake()` consumes them itself.
    fn spawn_h2(&mut self) {
        let Some(app) = self.app.get_h2().cloned() else {
            // This server speaks HTTP/1.1 only. Refusing is the honest answer;
            // an h2 peer cannot read an HTTP/1.1 error body, so just close.
            tracing::debug!(
                client = %self.client_ip,
                "h2c preface on an HTTP/1.1-only server; closing"
            );
            return;
        };

        let Some(guard) = self.drain_guard.take() else {
            return;
        };
        let conn = H2Conn::new_server(self.stream.clone());
        let handler = H2ConnectionHandler::new(
            conn,
            app,
            self.connection.clone(),
            self.shutdown.clone(),
            guard,
            self.ctx.clone(),
        );

        if let Err(e) = foundation_core::valtron::send(handler) {
            tracing::error!(client = %self.client_ip, err = ?e, "failed to submit h2 connection");
        }
    }

    /// Hand the connection to the HTTP/1.1 `ConnectionHandler`.
    fn spawn_h1(&mut self) {
        let Some(app) = self.app.get_h1().cloned() else {
            // This server speaks HTTP/2 only. Say so in the protocol the peer
            // is actually speaking, rather than 404-ing from an empty router.
            tracing::debug!(
                client = %self.client_ip,
                "HTTP/1.1 request on an HTTP/2-only server; refusing with 505"
            );
            let guard = self.drain_guard.take();
            self.finish_after_write(
                send_text(
                    self.stream.clone(),
                    505,
                    "HTTP Version Not Supported",
                    &self.ctx,
                ),
                guard,
            );
            return;
        };

        let Some(guard) = self.drain_guard.take() else {
            return;
        };
        let streams = HTTPStreams::new(self.stream.clone());
        let handler = ConnectionHandler::new(
            app,
            streams,
            self.stream.clone(),
            self.client_ip.clone(),
            self.connection.clone(),
            self.shutdown.clone(),
            guard,
            &self.keep_alive,
            self.alt_svc_h3_port,
            self.drain_async_on_shutdown,
            self.shutdown_grace,
            self.ctx.clone(),
        );

        match foundation_core::valtron::send(handler) {
            Ok(()) => tracing::trace!(client = %self.client_ip, "submitted h1 connection"),
            Err(e) => {
                tracing::error!(client = %self.client_ip, err = ?e, "failed to submit connection");
                self.finish_after_write(
                    send_text(self.stream.clone(), 503, "Service Unavailable", &self.ctx),
                    None,
                );
            }
        }
    }

    /// Write a refusal through the async writer and close when it ends.
    ///
    /// The write owns its own stream clone, so it outlives this detector task.
    /// A `guard`, when given, stays alive until the write finishes, so the
    /// server's drain still counts the connection.
    fn finish_after_write(&self, response: ConnectionResult, guard: Option<WaitGroupGuard>) {
        let write = match response {
            ConnectionResult::Async(write) => write,
            ConnectionResult::Close(err) => {
                if let Some(e) = err {
                    tracing::debug!(client = %self.client_ip, err = ?e, "refusal response could not be built");
                }
                return;
            }
            ConnectionResult::Keep | ConnectionResult::Take => return,
        };
        let client = self.client_ip.clone();
        let task = FutureTask::new(async move {
            let _guard = guard;
            // The connection is already closing, so the outcome is not returned
            // to a caller. It is logged with the peer, never dropped: a refusal
            // that never reached the peer is otherwise invisible.
            if let ServeOutcome::Close(err) = write.await {
                tracing::debug!(
                    client = %client,
                    err = ?err,
                    "refusal response write failed"
                );
            }
        });
        if let Err(e) = foundation_core::valtron::send(task) {
            tracing::error!(client = %self.client_ip, err = ?e, "failed to submit refusal write");
        }
    }
}
