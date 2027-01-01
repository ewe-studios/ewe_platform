//! Response writer — the one way a handler writes bytes to a non-blocking
//! connection.
//!
//! WHY: The connection socket is non-blocking. A write can take only part of a
//! buffer and then fail with `WouldBlock` when the send buffer is full. Code
//! that retries `write_all(&whole_buffer)` restarts at byte 0 and sends
//! duplicate bytes, or gives up and truncates the response. Code that sleeps
//! to retry holds a worker thread while a slow client drains the socket.
//!
//! WHAT: [`ResponseWriter`] writes a byte slice to the connection, tracks the
//! offset the socket took, and on `WouldBlock` parks the task on write
//! readiness. [`WriterConfig`] holds the limits. The `send_*` helpers write a
//! complete in-memory response and return a [`ConnectionResult::Async`].
//!
//! HOW: A kernel-fd transport parks on the shared reactor through
//! `FdReadiness`; the overlay parks on a one-shot wake callback its driver
//! fires; a transport that cannot report readiness parks on the valtron timer
//! for one `poll_fallback_interval` and the caller retries the write. The
//! reactor watch is registered on the first `WouldBlock` only (most small
//! responses never block) and is removed when the writer drops
//! (`FdReadiness` deregisters in its `Drop`). `send_timeout` has nginx
//! `send_timeout` meaning: the time between two successive writes. The timer
//! restarts after every write that takes at least one byte, so a long download
//! to a slow but live client is never cut, and a client that stops reading is
//! closed after `send_timeout`.

use std::future::{poll_fn, Future};
use std::io::{self, Write};
use std::pin::Pin;
#[cfg(unix)]
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::valtron::timer::{self, Sleep};
#[cfg(unix)]
use foundation_iogate::FdReadiness;
#[cfg(unix)]
use foundation_netio::native::connection::{ConnReadiness, ConnWaker};
use foundation_netio::native::readiness::IoInterest;
use foundation_netio::netcap::RawStream;
use foundation_netio::shared::http::{
    Http11, RenderHttp, SendSafeBody, SimpleHeader, SimpleOutgoingResponse,
};
use serde::Serialize;

use crate::shared::middleware::{
    apply_response_head_hooks, find_header_value, remove_header_ci, set_header_ci, ResponseHead,
    ResponseMiddlewareHook, StreamingBodyEncoder,
};
use crate::shared::serve::{status_from_code, ConnectionResult, ServeOutcome};

/// Limits for [`ResponseWriter`].
///
/// Each limit has a builder method and a documented default. Handlers that own
/// a config ([`StaticFileConfig`](crate::native::handlers::static_file::StaticFileConfig),
/// [`StaticAssetHandler`](crate::native::handlers::static_asset::StaticAssetHandler))
/// embed one; the `send_*` helpers use the default.
#[derive(Clone, Copy, Debug)]
pub struct WriterConfig {
    /// The longest the socket may take no byte of a pending write before the
    /// connection is closed. The timer restarts after every write that takes at
    /// least one byte. Default 60 s, nginx's `send_timeout`.
    pub send_timeout: Duration,
    /// How often the writer retries on a transport that cannot report write
    /// readiness (a completion socket, the openssl or native-tls backends). The
    /// wait is a timer wake, never a thread sleep. Default 10 ms, the same as
    /// the `ConnectRPC` server's fallback.
    pub poll_fallback_interval: Duration,
    /// Maximum bytes buffered while searching for the HTTP/1.1 response header
    /// terminator (`\r\n\r\n`). Default 64 KiB, matching common server header
    /// limits such as nginx `large_client_header_buffers` and Go `net/http`.
    pub max_head_buffer_bytes: usize,
}

impl Default for WriterConfig {
    fn default() -> Self {
        Self {
            send_timeout: Duration::from_secs(60),
            poll_fallback_interval: Duration::from_millis(10),
            max_head_buffer_bytes: 64 * 1024,
        }
    }
}

impl WriterConfig {
    /// The default limits. See the field docs for each default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set [`Self::send_timeout`].
    #[must_use]
    pub fn with_send_timeout(mut self, timeout: Duration) -> Self {
        self.send_timeout = timeout;
        self
    }

    /// Set [`Self::poll_fallback_interval`].
    #[must_use]
    pub fn with_poll_fallback_interval(mut self, interval: Duration) -> Self {
        self.poll_fallback_interval = interval;
        self
    }

    /// Set [`Self::max_head_buffer_bytes`].
    #[must_use]
    pub fn with_max_head_buffer_bytes(mut self, bytes: usize) -> Self {
        self.max_head_buffer_bytes = bytes;
        self
    }
}

/// Writes to one connection without truncating, repeating or sleeping. See the
/// module docs.
pub struct ResponseWriter {
    conn: SharedByteBufferStream<RawStream>,
    config: WriterConfig,
    /// The context whose clock measures the send timeout and the retry interval.
    ctx: Ctx,
    /// The timer for `send_timeout` from the last progress; cleared on every
    /// progress, so an idle writer is not timed out.
    idle_timer: Option<Sleep>,
    /// Built on the first `WouldBlock`.
    wait: Option<WaitSource>,
    /// Optional per-request middleware response-head and streaming body hook.
    mw_state: Option<ResponseMiddlewareState>,
}

enum ResponseMiddlewareState {
    /// Collecting the HTTP/1.1 response head until `\r\n\r\n`.
    BufferingHead {
        hook: ResponseMiddlewareHook,
        head_buf: Vec<u8>,
    },
    /// Streaming body bytes through an optional encoder.
    Streaming {
        hook: ResponseMiddlewareHook,
        encoder: Option<Box<dyn StreamingBodyEncoder + Send>>,
        chunked_wrap: bool,
        finished: bool,
    },
    /// Raw passthrough (used after `101 Switching Protocols` or non-HTTP writes).
    Passthrough,
}

/// Parse an HTTP/1.1 status line and header block into a [`ResponseHead`].
fn parse_http1_response_head(head_bytes: &[u8]) -> Option<ResponseHead> {
    let head_str = std::str::from_utf8(head_bytes).ok()?;
    let mut lines = head_str.split("\r\n");
    let status_line = lines.next()?;
    let code: u16 = status_line.split_whitespace().nth(1)?.parse().ok()?;
    let mut headers = foundation_netio::shared::http::SimpleHeaders::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers
                .entry(SimpleHeader::custom(name.trim()))
                .or_default()
                .push(value.trim().to_string());
        }
    }
    Some(ResponseHead {
        status: status_from_code(code),
        headers,
    })
}

/// Render a [`ResponseHead`] back into HTTP/1.1 wire bytes ending in `\r\n\r\n`.
fn render_http1_response_head(head: &ResponseHead) -> Vec<u8> {
    let code = head.status.clone().into_usize();
    let reason = head.status.to_string();
    let mut out = Vec::with_capacity(256);
    let _ = write!(out, "HTTP/1.1 {code} {reason}\r\n");
    for (name, values) in &head.headers {
        for value in values {
            let _ = write!(out, "{name}: {value}\r\n");
        }
    }
    out.extend_from_slice(b"\r\n");
    out
}

/// How to wait for write readiness on this connection.
struct WaitSource {
    #[cfg(unix)]
    readiness: Option<ConnReadiness>,
    #[cfg(unix)]
    fd_ready: Option<FdReadiness>,
    fallback: Option<Sleep>,
}

impl ResponseWriter {
    /// A writer for `conn` with the given limits. Its timers read the clock of `ctx`.
    #[must_use]
    pub fn new(conn: SharedByteBufferStream<RawStream>, config: WriterConfig, ctx: Ctx) -> Self {
        let mw_state = ctx
            .get::<ResponseMiddlewareHook>()
            .map(|hook| ResponseMiddlewareState::BufferingHead {
                hook: (*hook).clone(),
                head_buf: Vec::new(),
            });
        Self {
            conn,
            config,
            ctx,
            idle_timer: None,
            wait: None,
            mw_state,
        }
    }

    /// Write raw bytes directly to the underlying socket without middleware transformation.
    async fn write_raw_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.progress();
        let mut offset = 0;
        while offset < buf.len() {
            match self.conn.write(&buf[offset..]) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(n) => {
                    offset += n;
                    self.progress();
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => self.writable().await?,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// Write all of `buf`. The offset advances by what the socket took, so a
    /// partial write never repeats bytes. `WouldBlock` parks on write readiness.
    ///
    /// When a per-request [`ResponseMiddlewareHook`] is active in `ctx`, the
    /// HTTP/1.1 response head is passed through `on_response_head` and any
    /// returned [`StreamingBodyEncoder`] transforms body chunks incrementally.
    ///
    /// # Errors
    /// The connection failed (`ConnectionReset`, `BrokenPipe`, ...), or the
    /// socket took no byte for `send_timeout` (`TimedOut`).
    pub async fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        if self.mw_state.is_none() || buf.is_empty() {
            return self.write_raw_all(buf).await;
        }

        let state = self.mw_state.take();
        match state {
            None | Some(ResponseMiddlewareState::Passthrough) => {
                self.mw_state = Some(ResponseMiddlewareState::Passthrough);
                self.write_raw_all(buf).await
            }
            Some(ResponseMiddlewareState::BufferingHead { hook, mut head_buf }) => {
                head_buf.extend_from_slice(buf);
                if let Some(pos) = head_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head_bytes = &head_buf[..pos];
                    let body_rest = head_buf[pos + 4..].to_vec();

                    let Some(mut head) = parse_http1_response_head(head_bytes) else {
                        self.mw_state = Some(ResponseMiddlewareState::Passthrough);
                        return self.write_raw_all(&head_buf).await;
                    };

                    let status_code = head.status.clone().into_usize();
                    let was_chunked = find_header_value(&head.headers, "transfer-encoding")
                        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"));

                    let encoder = if status_code < 200 {
                        // Let middleware observe 1xx/101 without wrapping the body.
                        let _ = apply_response_head_hooks(
                            &hook.chain,
                            &self.ctx,
                            &hook.req_meta,
                            &mut head,
                        );
                        None
                    } else {
                        apply_response_head_hooks(
                            &hook.chain,
                            &self.ctx,
                            &hook.req_meta,
                            &mut head,
                        )
                    };

                    let chunked_wrap = encoder.is_some() && !was_chunked;
                    if chunked_wrap {
                        remove_header_ci(&mut head.headers, "content-length");
                        set_header_ci(
                            &mut head.headers,
                            "Transfer-Encoding",
                            "chunked".to_string(),
                        );
                    }

                    let rendered_head = render_http1_response_head(&head);
                    self.write_raw_all(&rendered_head).await?;

                    if status_code == 101 {
                        hook.record_progress(Some(head.status), 0);
                        self.mw_state = Some(ResponseMiddlewareState::Passthrough);
                        if !body_rest.is_empty() {
                            self.write_raw_all(&body_rest).await?;
                        }
                        return Ok(());
                    }

                    if status_code < 200 {
                        // Interim 1xx (for example, 100 Continue): keep buffering for final head.
                        self.mw_state = Some(ResponseMiddlewareState::BufferingHead {
                            hook,
                            head_buf: body_rest,
                        });
                        return Ok(());
                    }

                    hook.record_progress(Some(head.status), 0);
                    self.mw_state = Some(ResponseMiddlewareState::Streaming {
                        hook,
                        encoder,
                        chunked_wrap,
                        finished: false,
                    });

                    if !body_rest.is_empty() {
                        return Box::pin(self.write_all(&body_rest)).await;
                    }
                    Ok(())
                } else if head_buf.len() > self.config.max_head_buffer_bytes {
                    self.mw_state = Some(ResponseMiddlewareState::Passthrough);
                    self.write_raw_all(&head_buf).await
                } else {
                    self.mw_state = Some(ResponseMiddlewareState::BufferingHead { hook, head_buf });
                    Ok(())
                }
            }
            Some(ResponseMiddlewareState::Streaming {
                hook,
                mut encoder,
                chunked_wrap,
                finished,
            }) => {
                if let Some(ref mut enc) = encoder {
                    let encoded = enc.encode(buf)?;
                    if !encoded.is_empty() {
                        if chunked_wrap {
                            let prefix = format!("{:x}\r\n", encoded.len());
                            self.write_raw_all(prefix.as_bytes()).await?;
                            self.write_raw_all(&encoded).await?;
                            self.write_raw_all(b"\r\n").await?;
                        } else {
                            self.write_raw_all(&encoded).await?;
                        }
                        hook.record_progress(None, encoded.len() as u64);
                    }
                } else {
                    self.write_raw_all(buf).await?;
                    hook.record_progress(None, buf.len() as u64);
                }
                self.mw_state = Some(ResponseMiddlewareState::Streaming {
                    hook,
                    encoder,
                    chunked_wrap,
                    finished,
                });
                Ok(())
            }
        }
    }

    /// Finalize any active streaming body encoder and write its trailing bytes
    /// (plus the terminating HTTP/1.1 zero-length chunk when chunked framing
    /// was enabled by middleware).
    ///
    /// # Errors
    /// Returns an I/O error if finalizing the encoder or writing fails.
    pub async fn finish(&mut self) -> io::Result<()> {
        let state = self.mw_state.take();
        match state {
            Some(ResponseMiddlewareState::Streaming {
                hook,
                encoder: Some(enc),
                chunked_wrap,
                finished: false,
            }) => {
                let tail = enc.finish()?;
                if !tail.is_empty() {
                    if chunked_wrap {
                        let prefix = format!("{:x}\r\n", tail.len());
                        self.write_raw_all(prefix.as_bytes()).await?;
                        self.write_raw_all(&tail).await?;
                        self.write_raw_all(b"\r\n").await?;
                    } else {
                        self.write_raw_all(&tail).await?;
                    }
                    hook.record_progress(None, tail.len() as u64);
                }
                if chunked_wrap {
                    self.write_raw_all(b"0\r\n\r\n").await?;
                }
                self.mw_state = Some(ResponseMiddlewareState::Streaming {
                    hook,
                    encoder: None,
                    chunked_wrap,
                    finished: true,
                });
                Ok(())
            }
            other => {
                self.mw_state = other;
                Ok(())
            }
        }
    }

    /// Flush the stream's own buffer. `WouldBlock` parks on write readiness; the
    /// buffer keeps what is unwritten, so a retry resumes where it stopped.
    ///
    /// A non-blocking `flush` drains part of that buffer and then returns
    /// `WouldBlock`. That is progress: the idle timer restarts whenever the
    /// buffer shrinks, so a large flush to a slow but live client is not cut
    /// off while it is moving bytes.
    ///
    /// # Errors
    /// As [`Self::write_all`].
    pub async fn flush(&mut self) -> io::Result<()> {
        // A flush is an operation of its own; see `write_all`.
        self.progress();
        loop {
            let before = self.write_buffered_len();
            match self.conn.flush() {
                Ok(()) => return Ok(()),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if self.write_buffered_len() < before {
                        self.progress();
                    }
                    self.writable().await?;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }

    /// How many bytes the stream still buffers for writing.
    fn write_buffered_len(&self) -> usize {
        self.conn.with_inner_ref(RawStream::write_buffer_len)
    }

    /// The socket took at least one byte: restart the idle timer.
    fn progress(&mut self) {
        // Re-arming from "now" on the next `WouldBlock` restarts the deadline;
        // the timer itself runs on the valtron timer thread (GitHub issue #102).
        self.idle_timer = None;
    }

    async fn writable(&mut self) -> io::Result<()> {
        poll_fn(|cx| self.poll_writable(cx)).await
    }

    fn poll_writable(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let send_timeout = self.config.send_timeout;
        let timer = self
            .idle_timer
            .get_or_insert_with(|| timer::sleep_for(send_timeout, &self.ctx));
        // The timer fires at the deadline; no separate clock read is needed.
        if Pin::new(timer).poll(cx).is_ready() {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the client took no byte of the response within the send timeout",
            )));
        }
        let conn = &self.conn;
        let wait = self.wait.get_or_insert_with(|| WaitSource::new(conn));
        wait.poll(
            cx,
            self.config.poll_fallback_interval,
            &self.ctx,
            IoInterest::Writable,
        )
    }
}

/// Parks an upgraded connection until its next read can make progress.
pub struct ReadWait(WaitSource);

impl ReadWait {
    #[must_use]
    pub fn new(conn: &SharedByteBufferStream<RawStream>) -> Self {
        Self(WaitSource::new(conn))
    }

    /// Waits for socket readiness. The fallback interval applies to transports without readiness.
    ///
    /// # Errors
    /// Returns a socket or reactor error.
    pub async fn readable(&mut self, interval: Duration, ctx: &Ctx) -> io::Result<()> {
        poll_fn(|cx| self.0.poll(cx, interval, ctx, IoInterest::Readable)).await
    }
}

impl WaitSource {
    fn new(conn: &SharedByteBufferStream<RawStream>) -> Self {
        #[cfg(unix)]
        let readiness = conn.with_inner_ref(RawStream::conn_readiness);
        #[cfg(unix)]
        let fd_ready = match &readiness {
            Some(ConnReadiness::Fd(fd, _)) => match FdReadiness::register(*fd) {
                Ok(r) => Some(r),
                Err(e) => {
                    tracing::debug!("response writer: cannot watch the socket on the reactor: {e}");
                    None
                }
            },
            _ => None,
        };
        // Without a reactor registration a kernel-fd transport falls back to
        // timer-paced retries, like a transport that reports no readiness.
        #[cfg(unix)]
        let readiness = match (&readiness, &fd_ready) {
            (Some(ConnReadiness::Fd(..)), None) => None,
            _ => readiness,
        };
        #[cfg(not(unix))]
        let _ = conn;
        Self {
            #[cfg(unix)]
            readiness,
            #[cfg(unix)]
            fd_ready,
            fallback: None,
        }
    }

    fn poll(
        &mut self,
        cx: &mut Context<'_>,
        fallback_interval: Duration,
        ctx: &Ctx,
        interest: IoInterest,
    ) -> Poll<io::Result<()>> {
        #[cfg(unix)]
        if let Some(readiness) = &self.readiness {
            // Register before the readiness probe, so an edge between the two
            // still wakes this task.
            match readiness {
                ConnReadiness::Fd(..) => {
                    let (Some(fd_ready), Some((_, corrected))) =
                        (&self.fd_ready, readiness.poll_fd(interest))
                    else {
                        return Poll::Ready(Err(io::Error::new(
                            io::ErrorKind::Unsupported,
                            "this transport cannot report socket readiness",
                        )));
                    };
                    fd_ready.clear();
                    if let Err(e) = fd_ready.set_writable(corrected == IoInterest::Writable) {
                        return Poll::Ready(Err(e));
                    }
                    if !fd_ready.register_waker(cx.waker()) {
                        // The reactor no longer holds this registration. Parking
                        // would then never wake, so report it instead of hanging.
                        return Poll::Ready(Err(io::Error::new(
                            io::ErrorKind::NotConnected,
                            "the reactor no longer watches this connection",
                        )));
                    }
                }
                ConnReadiness::Overlay(_) | ConnReadiness::TlsOverlay(..) => {
                    let waker = cx.waker().clone();
                    let wake: ConnWaker = Arc::new(move || waker.wake_by_ref());
                    readiness.register_waker(interest, wake);
                }
            }
            return match readiness.ready_now(interest) {
                Ok(true) => Poll::Ready(Ok(())),
                Ok(false) => Poll::Pending,
                Err(e) => Poll::Ready(Err(e)),
            };
        }

        #[cfg(not(unix))]
        let _ = interest;
        let fallback = self
            .fallback
            .get_or_insert_with(|| timer::sleep_for(fallback_interval, ctx));
        if Pin::new(fallback).poll(cx).is_ready() {
            self.fallback = None;
            Poll::Ready(Ok(()))
        } else {
            Poll::Pending
        }
    }
}

// ---------------------------------------------------------------------------
// Whole in-memory responses

/// Render the head of a response with `Content-Length: len` and no body.
///
/// # Errors
/// The response could not be built or rendered.
pub fn render_head(
    status: u16,
    headers: &[(SimpleHeader, String)],
    len: usize,
) -> Result<Vec<u8>, String> {
    let mut builder = SimpleOutgoingResponse::builder().with_status(status_from_code(status));
    for (name, value) in headers {
        builder = builder.add_header(name.clone(), value.clone());
    }
    let response = builder
        .add_header(SimpleHeader::CONTENT_LENGTH, len.to_string())
        .with_body(SendSafeBody::None)
        .build()
        .map_err(|e| e.to_string())?;
    let mut head = Vec::new();
    for chunk in Http11::response(response)
        .http_render()
        .map_err(|e| e.to_string())?
    {
        head.extend_from_slice(&chunk.map_err(|e| e.to_string())?);
    }
    Ok(head)
}

/// Render a complete response (head and any in-memory body) to wire bytes.
///
/// WHY: callers that build a response with custom headers — an upgrade head, an
/// interim `100 Continue`, an ACME answer — must still write it through
/// [`ResponseWriter`]. This turns the built response into the bytes that writer
/// takes, without adding or removing a header.
///
/// # Errors
/// The response could not be rendered.
pub fn render_message(response: SimpleOutgoingResponse) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for chunk in Http11::response(response)
        .http_render()
        .map_err(|e| e.to_string())?
    {
        out.extend_from_slice(&chunk.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

/// Write `head` then `body` (already in memory, not copied) and report what the
/// connection does next: `Keep` on success, `Close` on any failure.
pub async fn write_response<B: AsRef<[u8]>>(
    mut writer: ResponseWriter,
    head: Vec<u8>,
    body: B,
) -> ServeOutcome {
    let result = async {
        writer.write_all(&head).await?;
        writer.write_all(body.as_ref()).await?;
        writer.finish().await?;
        writer.flush().await
    }
    .await;
    match result {
        Ok(()) => ServeOutcome::Keep,
        Err(e) => {
            log_write_failure(&e);
            ServeOutcome::Close(None)
        }
    }
}

/// Log why a response write ended, at the level that fits the cause.
pub(crate) fn log_write_failure(e: &io::Error) {
    match e.kind() {
        io::ErrorKind::ConnectionReset
        | io::ErrorKind::BrokenPipe
        | io::ErrorKind::ConnectionAborted => {
            tracing::debug!("response write: peer closed: {e}");
        }
        io::ErrorKind::TimedOut => tracing::debug!("response write: send timeout: {e}"),
        _ => tracing::error!("response write failed: {e}"),
    }
}

/// Send a complete in-memory response. The returned result is
/// `ConnectionResult::Async`; the connection keeps going when the write ends.
///
/// The `Connection: close` header matches [`respond`](crate::shared::serve::respond).
#[must_use]
pub fn send_bytes<B: AsRef<[u8]> + Send + Sync + 'static>(
    conn: SharedByteBufferStream<RawStream>,
    status: u16,
    content_type: &str,
    body: B,
    ctx: &Ctx,
) -> ConnectionResult {
    let headers = [
        (SimpleHeader::CONTENT_TYPE, content_type.to_string()),
        (SimpleHeader::CONNECTION, "close".to_string()),
    ];
    match render_head(status, &headers, body.as_ref().len()) {
        Ok(head) => {
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx.clone());
            ConnectionResult::Async(Box::pin(write_response(writer, head, body)))
        }
        Err(e) => {
            tracing::error!("response build failed: {e}");
            ConnectionResult::Close(None)
        }
    }
}

/// Send a plain text response. See [`send_bytes`].
#[must_use]
pub fn send_text(
    conn: SharedByteBufferStream<RawStream>,
    status: u16,
    body: &str,
    ctx: &Ctx,
) -> ConnectionResult {
    send_bytes(conn, status, "text/plain", body.as_bytes().to_vec(), ctx)
}

/// Send an HTML response. See [`send_bytes`].
#[must_use]
pub fn send_html(
    conn: SharedByteBufferStream<RawStream>,
    status: u16,
    body: &str,
    ctx: &Ctx,
) -> ConnectionResult {
    send_bytes(conn, status, "text/html", body.as_bytes().to_vec(), ctx)
}

/// Send a JSON response. See [`send_bytes`].
#[must_use]
pub fn send_json<T: Serialize>(
    conn: SharedByteBufferStream<RawStream>,
    status: u16,
    body: &T,
    ctx: &Ctx,
) -> ConnectionResult {
    match serde_json::to_vec(body) {
        Ok(bytes) => send_bytes(conn, status, "application/json", bytes, ctx),
        Err(e) => {
            tracing::error!("response JSON encode failed: {e}");
            ConnectionResult::Close(None)
        }
    }
}

/// Send a 404 Not Found response. See [`send_bytes`].
#[must_use]
pub fn send_not_found(conn: SharedByteBufferStream<RawStream>, ctx: &Ctx) -> ConnectionResult {
    send_text(conn, 404, "Not Found", ctx)
}

/// Send a 405 Method Not Allowed response that names the allowed methods.
///
/// WHY: RFC 9110 section 15.5.6 requires an `Allow` header on a 405, and a
/// client uses it to retry with a supported method.
/// HOW: the same head and body shape as [`send_text`], with the `Allow` header.
#[must_use]
pub fn send_method_not_allowed(
    conn: SharedByteBufferStream<RawStream>,
    allowed: &[String],
    ctx: &Ctx,
) -> ConnectionResult {
    let body = b"Method Not Allowed".to_vec();
    let headers = [
        (SimpleHeader::CONTENT_TYPE, "text/plain".to_string()),
        (SimpleHeader::CONNECTION, "close".to_string()),
        (SimpleHeader::ALLOW, allowed.join(", ")),
    ];
    match render_head(405, &headers, body.len()) {
        Ok(head) => {
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx.clone());
            ConnectionResult::Async(Box::pin(write_response(writer, head, body)))
        }
        Err(e) => {
            tracing::error!("response build failed: {e}");
            ConnectionResult::Close(None)
        }
    }
}

/// Send a 500 Internal Server Error response. See [`send_bytes`].
#[must_use]
pub fn send_server_error(
    conn: SharedByteBufferStream<RawStream>,
    reason: Option<&str>,
    ctx: &Ctx,
) -> ConnectionResult {
    send_text(conn, 500, reason.unwrap_or("Internal Server Error"), ctx)
}

/// Send a `100 Continue` interim response. See [`send_bytes`].
///
/// A `100 Continue` is a header-less interim response: the `Http11` renderer
/// allows an informational (1xx) status without headers. The response is
/// flushed so the client can send its body at once.
#[must_use]
pub fn send_continue_100(conn: SharedByteBufferStream<RawStream>, ctx: &Ctx) -> ConnectionResult {
    let response = match SimpleOutgoingResponse::builder()
        .with_status(status_from_code(100))
        .with_body(SendSafeBody::None)
        .build()
    {
        Ok(response) => response,
        Err(e) => {
            tracing::error!("100 Continue build failed: {e}");
            return ConnectionResult::Close(None);
        }
    };
    match render_message(response) {
        Ok(head) => {
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx.clone());
            ConnectionResult::Async(Box::pin(write_response(writer, head, [])))
        }
        Err(e) => {
            tracing::error!("100 Continue render failed: {e}");
            ConnectionResult::Close(None)
        }
    }
}
