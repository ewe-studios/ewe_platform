//! Native HTTP/1.1 `Transport` implementation (Decision 11 §Transport, Feature 44
//! walking skeleton; F45 Part D seam shrink; F51 Stage 3 de-leak).
//!
//! WHY: `Transport` byte-level client-seam contract. F51 de-leaked this module:
//! it no longer names `SimpleHttpClient`, `HttpExchangeTask`, or
//! `HttpConnectionPool` — the client owns its pool/resolver and exposes an
//! `open_exchange` task. This module is now platform-agnostic in its client
//! dependency (holds a `DynNetClient`).
//!
//! WHAT: `open()` calls `self.client.open_exchange(prepared)` to get a
//! `HttpExchangeClientTask`, then fans its `HttpExchange` output with valtron
//! splits — identical to before, just through the trait method.
//!
//! HOW: `PreparedRequestBuilder` → `self.client.open_exchange(prepared)` →
//! `.split_collect_until_map(head)` → `.split_collector_map(body)` →
//! `StopDrive(body_cont.map_ready(|_| ()))` → `valtron::send()`. A dropped
//! response body sets the stop signal, so the drive task ends and with it the
//! exchange and the connection.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use bytes::Bytes;
use foundation_core::valtron::{
    self, AnyReadiness, CollectionState, Ctx, EventReadinessPtr, Pipe, ResumeSignal,
    StreamIteratorExt, TaskIterator, TaskIteratorExt, TaskStatus,
};
use foundation_netio::shared::client::request_task::HttpExchange;
#[cfg(target_family = "wasm")]
use foundation_netio::shared::http::SendSafeBody;
use foundation_netio::shared::http::{
    pushable_request_body_with_readiness, HttpClientError, Proto, RequestDescriptor, SimpleHeader,
    SimpleHeaders, SimpleMethod, DEFAULT_PUSHABLE_DEPTH,
};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequest, PreparedRequestBuilder};

#[cfg(target_family = "wasm")]
use super::SendBodyFuture;
use super::{
    BodyStream, ByteSink, HeadStream, SendBody, Transport, TransportCapabilities, TransportError,
    TransportStream,
};

#[derive(Clone)]
pub struct H1Transport {
    client: DynNetClient,
}

impl H1Transport {
    /// Create an H1 transport backed by any `NetClient` (`DynNetClient`).
    ///
    /// The transport is platform-agnostic — it holds a `DynNetClient`
    /// (`Arc<dyn NetClient>`, which is `HttpClient + WebSocketConnector`) and
    /// never names a concrete client type. Callers that want the platform
    /// default can use `H1Transport::default()`.
    #[must_use]
    pub fn new(client: DynNetClient) -> Self {
        Self { client }
    }

    /// The URL, method and headers of an outgoing request.
    ///
    /// HTTP/1.1 requires a `Host` header (RFC 9112 §3.2), but the typed `Client`
    /// builds the request from a URI and leaves `Host` to the transport.
    /// Synthesise it from the request URI when absent — mirroring
    /// `ClientRequestBuilder::new` — so a caller behind a host-routing
    /// intermediary (e.g. the proxy) is not misrouted.
    fn request_parts(request: &RequestDescriptor) -> (String, SimpleMethod, SimpleHeaders) {
        let url_str = request_url_string(request);
        let method = request.method.clone();
        let mut headers = request.headers.clone();
        let uri = &request.request_uri;
        headers.entry(SimpleHeader::HOST).or_insert_with(|| {
            let host = uri.host_str().unwrap_or_default();
            vec![match uri.port() {
                Some(_) => format!("{host}:{}", uri.port_or_default()),
                None => host,
            }]
        });
        (url_str, method, headers)
    }

    /// Start the exchange pump for `prepared` and split its output.
    ///
    /// `send_body` is the caller-facing request-body sink: the streaming pipe
    /// for [`Transport::open`], or a closed sink when the body went out whole.
    fn start(
        &self,
        prepared: PreparedRequest,
        send_body: Arc<dyn SendBody>,
    ) -> Result<TransportStream, TransportError> {
        // F51: the client owns the pool, resolver, and config — the transport
        // just asks for the task; it never reaches into the client internals.
        let pump = self.client.open_exchange(prepared);

        // Peel the response head (or a *pre-head* failure) into an observer whose
        // item is `Result<(Status, SimpleHeaders), TransportError>`, closing after
        // the first; the continuation carries body chunks (F45 Part D). A `Failed`
        // rides the payload as `Err` — no silent drop (the original F23 objection).
        let (head_obs, head_cont) = pump.split_collect_until_map(
            |item: &HttpExchange| match item {
                HttpExchange::Head { status, headers } => (
                    CollectionState::Close(true),
                    Some(Ok((status.clone(), headers.clone()))),
                ),
                HttpExchange::Failed(err) => (
                    CollectionState::Close(true),
                    Some(Err(failed_to_transport_error(err))),
                ),
                HttpExchange::BodyChunk(_) => (CollectionState::Skip, None),
            },
            1,
        );

        // Body chunks (or a *mid-body* failure) into a second observer whose item
        // is `Result<Bytes, TransportError>`.
        let (body_obs, body_cont) = head_cont.split_collector_map(
            |item: &HttpExchange| match item {
                HttpExchange::BodyChunk(bytes) => (true, Some(Ok(bytes.clone()))),
                HttpExchange::Failed(err) => (true, Some(Err(failed_to_transport_error(err)))),
                HttpExchange::Head { .. } => (false, None),
            },
            DEFAULT_PUSHABLE_DEPTH,
        );

        // Drive task: the final continuation still yields the original `HttpExchange`
        // values, so terminate it with `map_ready(|_| ())` before spawning — body
        // chunks must not be buffered a second time into an undrained delivery queue
        // (F45 Resolution 8). This is the only task spawned; the two observers are
        // drained by the caller through the erased `HeadStream`/`BodyStream`.
        //
        // The body observer sets `stop` when the caller drops it (see
        // [`StopOnDrop`]), and the drive task ends on that signal (see
        // [`StopDrive`]). A dropped response body therefore drops the exchange,
        // which closes the connection, and the peer learns that the caller left.
        let stop = Arc::new(ResumeSignal::new(false));
        let drive = StopDrive {
            inner: body_cont.map_ready(|_| ()),
            stop: Arc::clone(&stop),
        };
        valtron::send(drive)
            .map_err(|e| TransportError::Connect(Arc::new(std::io::Error::other(e.to_string()))))?;

        // Bridge the split observers into the erased FutureStream handles. Any
        // `StreamIterator` (a split observer here) becomes a `Stream` via the
        // `StreamIteratorExt` adapters, so the split never leaks past
        // `TransportStream` (F45 Part D, design D1). The head split's
        // `CollectionState::Close(true)` closes the head observer once the head is
        // delivered, so `head` yields the one head then ends.
        let head: HeadStream = Box::pin(head_obs.into_next_stream());
        let recv_body: BodyStream = Box::pin(StopOnDrop {
            inner: Box::pin(body_obs.into_next_stream()),
            stop,
        });

        // HTTP/1.1 has no trailing headers — close immediately.
        let (trailer_tx, trailer_rx) = Pipe::<SimpleHeaders>::with_depth(1);
        let _ = trailer_tx.close();

        Ok(TransportStream {
            send_body,
            head,
            recv_body,
            trailers: trailer_rx,
        })
    }

    /// Open an exchange whose complete request body is `body`.
    ///
    /// WHY (issue #753): a browser `fetch` cannot stream a request body to an
    /// HTTP/1.1 origin. A `SendSafeBody::Bytes` body makes fetch perform a
    /// normal, fixed-length upload, which every host accepts.
    ///
    /// The returned stream's `send_body` is closed: the body is already on the
    /// request, so a later push would send a second body.
    #[cfg(target_family = "wasm")]
    fn open_fixed(
        &self,
        request: &RequestDescriptor,
        body: &Bytes,
    ) -> Result<TransportStream, TransportError> {
        let (url_str, method, headers) = Self::request_parts(request);
        let body = if body.is_empty() {
            SendSafeBody::None
        } else {
            SendSafeBody::Bytes(body.to_vec())
        };
        let prepared = PreparedRequestBuilder::new(method, &url_str)
            .map_err(|e| {
                http_to_transport_error(HttpClientError::Reason(format!("invalid URL: {e}")))
            })?
            .headers(headers)
            .body(body)
            .build();
        #[cfg(feature = "wasm-fetch")]
        {
            Ok(self.fetch_in_request(prepared))
        }
        #[cfg(not(feature = "wasm-fetch"))]
        {
            self.start(prepared, Arc::new(ClosedSendBody))
        }
    }

    /// Let the response consumers drive Fetch in the current Worker request.
    #[cfg(all(target_family = "wasm", feature = "wasm-fetch"))]
    fn fetch_in_request(&self, request: PreparedRequest) -> TransportStream {
        use futures::{channel::oneshot, stream, FutureExt, TryStreamExt};

        let client = Arc::clone(&self.client);
        let (publish_body, receive_body) = oneshot::channel();
        let head = async move {
            let response = client
                .send_async(request)
                .await
                .map_err(http_to_transport_error)?;
            let (status, headers, body) = response.into_async_parts();
            drop(publish_body.send(body));
            Ok((status, headers))
        }
        .shared();
        let body_head = head.clone();
        let body = stream::once(async move {
            body_head.await?;
            let body = receive_body.await.map_err(|_| TransportError::Canceled)?;
            Ok(body
                .map_ok(Bytes::from)
                .map_err(|error| TransportError::Connect(Arc::from(error))))
        })
        .try_flatten();
        let (trailer_tx, trailers) = Pipe::with_depth(1);
        let _ = trailer_tx.close();
        TransportStream {
            send_body: Arc::new(ClosedSendBody),
            head: Box::pin(stream::once(head)),
            recv_body: Box::pin(body),
            trailers,
        }
    }
}

/// A request-body sink for an exchange whose body was sent at open time.
///
/// It is closed from the start, so a later push fails instead of sending a
/// second body (issue #753).
#[cfg(target_family = "wasm")]
struct ClosedSendBody;

#[cfg(target_family = "wasm")]
impl SendBody for ClosedSendBody {
    fn try_send(&self, _item: Bytes) -> Result<(), ()> {
        Err(())
    }

    fn send_async(&self, _item: Bytes) -> SendBodyFuture<'_> {
        Box::pin(async { Err(()) })
    }

    fn close(&self) {}

    fn is_closed(&self) -> bool {
        true
    }
}

impl Default for H1Transport {
    fn default() -> Self {
        // `HttpClientBuilder::build()` returns the platform's default
        // `DynNetClient` (native pool client or wasm fetch client). The
        // transport stays free of any native/wasm cfg gating (F51 de-leak).
        Self::new(HttpClientBuilder::new().build())
    }
}

impl Transport for H1Transport {
    fn capabilities(&self) -> TransportCapabilities {
        TransportCapabilities {
            request_streaming: true,
            full_duplex: false,
            h2_trailers: false,
            http_versions: &[Proto::HTTP11],
            multiplexed: false,
        }
    }

    fn open(&self, request: RequestDescriptor) -> Result<TransportStream, TransportError> {
        let (url_str, method, headers) = Self::request_parts(&request);

        let (pushable, body_stream, readiness) =
            pushable_request_body_with_readiness(DEFAULT_PUSHABLE_DEPTH);
        let send_body: ByteSink = pushable.into_sender();

        // `headers` replaces the builder's own headers; it already carries
        // `Host` (above). `body` sets the streamed body without adding headers.
        let prepared = PreparedRequestBuilder::new(method, &url_str)
            .map_err(|e| {
                http_to_transport_error(HttpClientError::Reason(format!("invalid URL: {e}")))
            })?
            .headers(headers)
            .body(body_stream)
            .with_body_readiness(readiness)
            .build();

        self.start(prepared, Arc::new(send_body))
    }

    /// A browser cannot stream a request body to an HTTP/1.1 origin (#753), so
    /// the wasm transport sends the complete body with a known length.
    fn uses_fixed_request_body(&self) -> bool {
        cfg!(target_family = "wasm")
    }

    #[cfg(target_family = "wasm")]
    fn open_with_body(
        &self,
        request: RequestDescriptor,
        body: Bytes,
    ) -> Result<TransportStream, TransportError> {
        self.open_fixed(&request, &body)
    }

    #[cfg(not(target_family = "wasm"))]
    fn open_with_body(
        &self,
        request: RequestDescriptor,
        body: Bytes,
    ) -> Result<TransportStream, TransportError> {
        // Native HTTP/1.1 streams a request body well, so keep the streamed
        // exchange: open it, push the whole body, then half-close.
        let stream = self.open(request)?;
        if !body.is_empty() {
            stream.send_body.try_send(body).map_err(|()| {
                TransportError::Io(Arc::new(std::io::Error::other(
                    "the transport request body pipe is full",
                )))
            })?;
        }
        stream.send_body.close();
        Ok(stream)
    }
}

/// Preserve a transport deadline and keep the original cause for other failures.
fn failed_to_transport_error(
    err: &Arc<dyn std::error::Error + Send + Sync + 'static>,
) -> TransportError {
    if err
        .downcast_ref::<HttpClientError>()
        .is_some_and(is_timeout)
    {
        return TransportError::Timeout;
    }
    TransportError::Connect(Arc::clone(err))
}

fn is_timeout(error: &HttpClientError) -> bool {
    matches!(
        error,
        HttpClientError::Timeout | HttpClientError::ConnectionTimeout(_)
    )
}

fn request_url_string(req: &RequestDescriptor) -> String {
    let query = req.request_uri.query().map_or_default(|q| format!("?{q}"));
    // Keep the caller's scheme: rebuilding every URL as `http://` sent
    // plaintext HTTP to TLS servers (an `https://` base URL never used TLS).
    let scheme = if req.request_uri.scheme().is_https() {
        "https"
    } else {
        "http"
    };
    format!(
        "{scheme}://{}:{}{}{}",
        req.request_uri
            .host_str()
            .unwrap_or_else(|| "localhost".to_string()),
        req.request_uri.port_or_default(),
        req.request_uri.path(),
        query,
    )
}

fn http_to_transport_error(e: HttpClientError) -> TransportError {
    if is_timeout(&e) {
        return TransportError::Timeout;
    }
    TransportError::Connect(Arc::new(e))
}

/// The response body handed to the caller, which stops the exchange on drop.
///
/// WHY: when the caller drops the response body, nobody will read the rest of
/// the response. Without this signal the drive task keeps the exchange alive,
/// the connection stays open, and the peer never learns that the caller left —
/// a streaming server can wait forever for a consumer that has gone.
///
/// WHAT: sets the shared stop signal when it drops.
///
/// HOW: the signal is the one [`StopDrive`] checks.
struct StopOnDrop {
    inner: BodyStream,
    stop: Arc<ResumeSignal>,
}

impl futures::Stream for StopOnDrop {
    type Item = Result<Bytes, TransportError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().inner.as_mut().poll_next(cx)
    }
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.stop.set(true);
    }
}

/// The exchange drive task, which ends when the response body is dropped.
///
/// WHY: the drive task owns the HTTP exchange, and with it the connection. It
/// must end when the caller drops the response body, so the exchange drops, the
/// connection closes, and the peer sees the hangup.
///
/// WHAT: stops at once when the shared signal is set, and adds that signal to
/// every wait of the inner task so a parked drive task wakes when the body
/// drops.
///
/// HOW: checks the signal before each step, and wraps each `Depends` in an
/// [`AnyReadiness`] of the inner signal and the stop signal.
struct StopDrive<I> {
    inner: I,
    stop: Arc<ResumeSignal>,
}

impl<I> TaskIterator for StopDrive<I>
where
    I: TaskIterator,
{
    type Ready = I::Ready;
    type Pending = I::Pending;

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.stop.get() {
            return None;
        }
        match self.inner.next_status(ctx) {
            Some(TaskStatus::Depends(signal)) => {
                let stop = Arc::clone(&self.stop);
                let stop: EventReadinessPtr = stop;
                let combined: EventReadinessPtr = Arc::new(AnyReadiness::either(signal, stop));
                Some(TaskStatus::Depends(combined))
            }
            other => other,
        }
    }
}
