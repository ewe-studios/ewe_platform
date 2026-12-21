//! The control plane of one Durable Object (DO).
//!
//! [`DoControlPlane`] restores the sandbox once for each DO object, touches the
//! idle deadline on each request, routes the request through a
//! `foundation_connectrpc` router, and stops an idle sandbox when the one alarm
//! fires.

use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use foundation_compact::Instant;
use foundation_connectrpc::{
    in_memory_body, CallHooks, CancelSignal, ConnectError, ConnectRpcHandler, EnvelopeWriter,
    RequestBody, ResponseSink,
};
use foundation_context::Ctx;
use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use foundation_errstacks::ErrorTrace;
use foundation_netio::shared::http::{SendSafeBody, SimpleHeaders, SimpleOutgoingResponse, Status};
use futures::future::{select, Either};
use futures::StreamExt;

use super::storage::{WorkerBinding, WorkerDeploymentStore};
use crate::shared::cloudflare::container_service::ContainerControlService;
use crate::shared::cloudflare::driver::CloudflareContainerDriver;
use crate::shared::cloudflare::exec::{DirectCallsFactory, DirectExecFileCalls};
use crate::shared::cloudflare::transport::PortConnector;
use foundation_db::core::storage_provider::BlobStore;
use foundation_storage::DeploymentStore;

use crate::shared::cloudflare::{blob_error, CloudflareConfig, CloudflareHost, DoSlaveConnector};
use crate::shared::cloudflare::{CloudflareContainerControl, DoRecordStore};
use crate::shared::container::ContainerControl;
use crate::shared::control::record::created_unix_ms;
use crate::shared::control::stop::spawn_detached;
use crate::shared::control::wait_until;
use crate::shared::control::{
    ControlService, DropPolicy, ManagerConfig, RecordStore, SandboxIdPolicy, SandboxManager,
    SandboxProvider,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::{register_container_service, register_sandbox_service};
use crate::shared::{BoxByteStream, BoxFuture};

/// The storage key of the DO's sandbox identifier.
pub const SANDBOX_ID_KEY: &str = "sandbox_id";
/// The storage key of the idle deadline as Unix milliseconds.
pub const IDLE_DEADLINE_KEY: &str = "idle_deadline_ms";

/// One request to the Durable Object.
pub type HttpRequestParts = foundation_netio::shared::http::SimpleIncomingRequest;

/// One response from the Durable Object.
///
/// The body is a stream, so the response head leaves before the body ends. A
/// unary answer is one chunk. This type replaces the collected
/// `SimpleOutgoingResponse` that the router's `dispatch` gives.
pub struct HttpResponseParts {
    /// The HTTP status.
    pub status: u16,
    /// The response headers.
    pub headers: Vec<(String, String)>,
    /// The response body, one chunk at a time.
    pub body: BoxByteStream,
}

impl HttpResponseParts {
    /// A response with one body chunk.
    #[must_use]
    pub fn whole(status: u16, headers: Vec<(String, String)>, body: Vec<u8>) -> Self {
        Self {
            status,
            headers,
            body: Box::pin(futures::stream::once(async move { Ok(body) })),
        }
    }

    /// A response with no body.
    #[must_use]
    pub fn empty(status: u16) -> Self {
        Self::whole(status, Vec::new(), Vec::new())
    }
}

/// One event of a streamed response.
enum ResponseEvent {
    /// A complete response, unary or a stream that produced no frame.
    Whole(SimpleOutgoingResponse),
    /// The head of a streamed response.
    Head(SimpleOutgoingResponse),
    /// One response frame.
    Chunk(Bytes),
    /// The end of a streamed response.
    End,
}

/// The response sink that turns router writes into stream events.
struct StreamSink {
    sender: PipeSender<ResponseEvent>,
}

impl StreamSink {
    fn closed() -> io::Error {
        io::Error::new(io::ErrorKind::BrokenPipe, "the response sink is closed")
    }

    fn send(&self, event: ResponseEvent) -> BoxFuture<'_, io::Result<()>> {
        let sender = self.sender.clone();
        Box::pin(async move { sender.send(event).await.map_err(|_error| Self::closed()) })
    }
}

impl ResponseSink for StreamSink {
    fn whole(&mut self, response: SimpleOutgoingResponse) -> BoxFuture<'_, io::Result<()>> {
        self.send(ResponseEvent::Whole(response))
    }

    fn open(&mut self, mut head: SimpleOutgoingResponse) -> BoxFuture<'_, io::Result<()>> {
        head.body = None;
        self.send(ResponseEvent::Head(head))
    }

    fn chunk(&mut self, bytes: Bytes) -> BoxFuture<'_, io::Result<()>> {
        self.send(ResponseEvent::Chunk(bytes))
    }

    fn finish(&mut self) -> BoxFuture<'_, io::Result<()>> {
        self.send(ResponseEvent::End)
    }
}

/// Runs one request through the router and streams its response.
///
/// The head of the response returns before its stream ends. When
/// `stream_max_duration` is `Some`, a streaming response ends at that limit
/// with a Connect end-stream error.
pub(crate) async fn dispatch_streaming(
    ctx: Ctx,
    handler: &ConnectRpcHandler,
    mut request: HttpRequestParts,
    queue_len: usize,
    stream_max_duration: Option<Duration>,
    cancel: CancelSignal,
) -> HttpResponseParts {
    let body = in_memory_body(request.body.take());
    dispatch_with_body(
        ctx,
        handler,
        request,
        body,
        queue_len,
        stream_max_duration,
        cancel,
    )
    .await
}

pub(crate) async fn dispatch_with_body(
    ctx: Ctx,
    handler: &ConnectRpcHandler,
    request: HttpRequestParts,
    body: RequestBody<'static>,
    queue_len: usize,
    stream_max_duration: Option<Duration>,
    cancel: CancelSignal,
) -> HttpResponseParts {
    let deadline = stream_max_duration.map(|limit| ctx.clock().now() + limit);
    let deadline_ctx = ctx.clone();
    let (sender, receiver) = Pipe::<ResponseEvent>::with_depth(queue_len);
    let sink: Box<dyn ResponseSink> = Box::new(StreamSink { sender });
    let dispatch = handler.dispatch_to(ctx, request, body, sink, CallHooks::new(cancel));
    let mut state = DispatchState::Running(dispatch);
    match next_event(&mut state, &receiver).await {
        Some(ResponseEvent::Whole(response)) => {
            let (status, headers, body) = split_whole(response);
            HttpResponseParts::whole(status, headers, body)
        }
        Some(ResponseEvent::Head(head)) => {
            let body = body_stream(state, receiver);
            let body = match deadline {
                Some(deadline) => with_stream_deadline(body, deadline, deadline_ctx),
                None => body,
            };
            HttpResponseParts {
                status: status_u16(&head.status),
                headers: flatten_headers(head.headers),
                body,
            }
        }
        Some(ResponseEvent::Chunk(_) | ResponseEvent::End) | None => HttpResponseParts::empty(500),
    }
}

/// Ends one response body at the stream deadline.
///
/// The body yields every frame until the deadline. At the deadline it yields
/// one Connect end-stream error frame with the code `deadline_exceeded` and
/// then ends. Dropping the body before the deadline ends the stream at once.
///
/// A host with no timer in its context gets no limit: the stream stays open
/// and the log holds one warning. Such a host cannot measure a deadline.
fn with_stream_deadline(body: BoxByteStream, deadline: Instant, ctx: Ctx) -> BoxByteStream {
    let stream = futures::stream::unfold(
        (body, ctx, Some(deadline), false),
        move |(mut body, ctx, deadline, ended)| async move {
            if ended {
                return None;
            }
            let Some(deadline) = deadline else {
                // No timer: pass every frame on, with no limit.
                let item = body.next().await?;
                return Some((item, (body, ctx, None, false)));
            };
            let seen = select(
                body.next(),
                Box::pin(wait_for_deadline(deadline, ctx.clone())),
            )
            .await;
            match seen {
                Either::Left((Some(item), timer)) => {
                    // Drop the timer future before the state moves on.
                    drop(timer);
                    Some((item, (body, ctx, Some(deadline), false)))
                }
                Either::Left((None, timer)) => {
                    drop(timer);
                    None
                }
                Either::Right((waited, body_next)) => {
                    // Drop the waiting body read before the body moves on.
                    drop(body_next);
                    if !waited {
                        // The helper logged the missing timer. Keep the stream
                        // open with no limit.
                        let item = body.next().await?;
                        return Some((item, (body, ctx, None, false)));
                    }
                    // Drop the live stream at once, so the slave sees the end
                    // and kills the program. Then yield the error frame.
                    let done: BoxByteStream = Box::pin(futures::stream::empty());
                    Some((Ok(deadline_end_frame()), (done, ctx, None, true)))
                }
            }
        },
    );
    Box::pin(crate::shared::cloudflare::SendStream::new(stream))
}

/// Waits until `deadline` with its own copy of the context.
///
/// The stream guard keeps its `Ctx` in the stream state, so the wait future
/// owns a copy and holds no borrow of that state. The result is `false` when
/// the context has no timer, so the caller does not claim a deadline.
async fn wait_for_deadline(deadline: Instant, ctx: Ctx) -> bool {
    match wait_until(deadline, &ctx).await {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(error = %error, "the stream deadline has no timer");
            false
        }
    }
}

/// The Connect end-stream frame of a stream that passed its deadline.
fn deadline_end_frame() -> Vec<u8> {
    let error: ErrorTrace<ConnectError> =
        ConnectError::deadline_exceeded("the stream passed its stream_max_duration limit").into();
    match EnvelopeWriter::new(None, 0, 0).write_end_stream(Some(&error), &SimpleHeaders::new()) {
        Ok(frame) => frame,
        Err(error) => {
            tracing::warn!(error = %error, "the deadline error frame was not written");
            Vec::new()
        }
    }
}

/// The dispatch future of one response, or its end.
enum DispatchState {
    /// The router is still writing.
    Running(BoxFuture<'static, io::Result<()>>),
    /// The router finished. The remaining buffered events stay readable.
    Done,
}

/// The next response event, driving the router while the pipe is empty.
async fn next_event(
    state: &mut DispatchState,
    receiver: &PipeReceiver<ResponseEvent>,
) -> Option<ResponseEvent> {
    loop {
        match state {
            DispatchState::Done => return receiver.receive().await,
            DispatchState::Running(_) => {
                let DispatchState::Running(dispatch) =
                    std::mem::replace(state, DispatchState::Done)
                else {
                    return None;
                };
                let waiting = receiver.clone();
                match futures::future::select(dispatch, Box::pin(waiting.receive())).await {
                    futures::future::Either::Left((_result, _waiting)) => {
                        *state = DispatchState::Done;
                    }
                    futures::future::Either::Right((event, dispatch)) => {
                        *state = DispatchState::Running(dispatch);
                        return event;
                    }
                }
            }
        }
    }
}

/// The body stream of a streamed response.
fn body_stream(state: DispatchState, receiver: PipeReceiver<ResponseEvent>) -> BoxByteStream {
    let inner = futures::stream::unfold((state, receiver), |(mut state, receiver)| async move {
        loop {
            match next_event(&mut state, &receiver).await {
                Some(ResponseEvent::Chunk(bytes)) => {
                    return Some((Ok(bytes.to_vec()), (state, receiver)));
                }
                Some(ResponseEvent::Whole(response)) => {
                    let (_, _, body) = split_whole(response);
                    if !body.is_empty() {
                        return Some((Ok(body), (state, receiver)));
                    }
                }
                Some(ResponseEvent::End) | None => return None,
                Some(ResponseEvent::Head(_)) => {}
            }
        }
    });
    Box::pin(crate::shared::cloudflare::SendStream::new(inner))
}

/// The same body stream, with one index removal when the stream fails.
///
/// The removal runs once for the first error, and the error still reaches the
/// caller. A failure of the removal is logged and does not change the stream.
pub fn remove_index_on_stream_error(
    body: BoxByteStream,
    index: Arc<dyn crate::shared::cloudflare::SandboxIndex>,
    id: SandboxId,
) -> BoxByteStream {
    let stream = futures::stream::unfold((body, false), move |(mut body, removed)| {
        let index = Arc::clone(&index);
        let id = id.clone();
        async move {
            let item = body.next().await?;
            let failed = item.is_err();
            if failed && !removed {
                if let Err(error) = index.remove(&id).await {
                    tracing::warn!(error = %error, %id, "the stream error left the index entry");
                }
            }
            Some((item, (body, removed || failed)))
        }
    });
    Box::pin(stream)
}

/// Flushes the deferred record writes of the create task before each frame
/// leaves.
///
/// The create task defers its record writes instead of awaiting the store: a
/// Durable Object storage promise settles only on this host coroutine. This
/// adapter flushes them before the caller can see the frame, so a `created`
/// event never precedes its record. A failed flush removes the record and ends
/// the stream with the typed error frame.
fn flush_records(
    body: BoxByteStream,
    host: CloudflareHost,
    manager: Arc<SandboxManager>,
    id: SandboxId,
) -> BoxByteStream {
    let stream = futures::stream::unfold((body, false), move |(mut body, ended)| {
        let host = host.clone();
        let manager = Arc::clone(&manager);
        let id = id.clone();
        async move {
            if ended {
                return None;
            }
            let item = body.next().await?;
            if let Err(error) = host.record_writer.flush().await {
                manager.discard(&id).await;
                if let Err(error) = host.index.remove(&id).await {
                    tracing::warn!(error = %error, %id, "the failed flush left the index entry");
                }
                let connect = ErrorTrace::new(
                    error
                        .current_context()
                        .to_connect(host.config.max_error_message),
                );
                let frame = match EnvelopeWriter::new(None, 0, 0)
                    .write_end_stream(Some(&connect), &SimpleHeaders::new())
                {
                    Ok(frame) => frame,
                    Err(error) => {
                        tracing::warn!(error = %error, "the flush error frame was not written");
                        Vec::new()
                    }
                };
                return Some((Ok(frame), (body, true)));
            }
            Some((item, (body, false)))
        }
    });
    Box::pin(crate::shared::cloudflare::SendStream::new(stream))
}

/// Whether one response head opens a Connect stream instead of one message.
///
/// A Connect streaming response carries `application/connect+<codec>`. A unary
/// response carries `application/<codec>`.
fn is_streaming_reply(headers: &[(String, String)]) -> bool {
    headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("content-type")
            && value
                .to_ascii_lowercase()
                .starts_with("application/connect+")
    })
}

/// Keeps a [`StreamGuard`] alive until the body ends.
///
/// The guard touches the sandbox while the stream runs, so the idle deadline
/// does not pass under an active stream. Dropping the body drops the guard.
fn with_stream_guard(body: BoxByteStream, guard: StreamGuard) -> BoxByteStream {
    let stream = futures::stream::unfold((body, guard), |(mut body, guard)| async move {
        let item = body.next().await?;
        // A host with no timer task keeps the sandbox alive from the chunks.
        guard.touched().await;
        Some((item, (body, guard)))
    });
    Box::pin(crate::shared::cloudflare::SendStream::new(stream))
}

/// The status, headers and body bytes of a whole response.
fn split_whole(response: SimpleOutgoingResponse) -> (u16, Vec<(String, String)>, Vec<u8>) {
    let status = status_u16(&response.status);
    let headers = flatten_headers(response.headers);
    let body = match response.body {
        Some(SendSafeBody::Bytes(bytes)) => bytes,
        Some(SendSafeBody::Text(text)) => text.into_bytes(),
        _ => Vec::new(),
    };
    (status, headers, body)
}

/// One status as a number.
fn status_u16(status: &Status) -> u16 {
    u16::try_from(status.clone().into_usize()).unwrap_or(0)
}

/// The headers of one response as a flat list.
fn flatten_headers(headers: SimpleHeaders) -> Vec<(String, String)> {
    let mut flat = Vec::new();
    for (name, values) in headers {
        for value in values {
            flat.push((name.to_string(), value));
        }
    }
    flat
}

/// Why the one alarm stopped a sandbox.
///
/// The control plane keeps the last reason so a test can read it. A restart of
/// the object forgets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    /// The idle deadline passed.
    Idle,
    /// The lifetime deadline passed. It wins when both deadlines passed.
    Expired,
}

/// The shared state of one DO control plane.
struct Inner {
    deployment: Option<Arc<WorkerDeploymentStore>>,
    ctx: Ctx,
    host: CloudflareHost,
    manager: Arc<SandboxManager>,
    handler: ConnectRpcHandler,
    id: SandboxId,
    /// Runs the slave `Info` and `Prepare` calls on this host coroutine.
    probe: Arc<crate::shared::control::HostSlaveProbe>,
    restored: futures::lock::Mutex<bool>,
    last_stop_reason: std::sync::Mutex<Option<StopReason>>,
    create_cancel: std::sync::Mutex<Option<CancelSignal>>,
    #[cfg(any(target_family = "wasm", feature = "testing"))]
    accepted_create: super::accepted_create::AcceptedCreateSlot,
    #[cfg(any(target_family = "wasm", feature = "testing"))]
    accepted_start: futures::lock::Mutex<()>,
    #[cfg(any(target_family = "wasm", feature = "testing"))]
    accepted_running: AtomicBool,
}

#[cfg(any(target_family = "wasm", feature = "testing"))]
struct AcceptedLaunchGuard(Arc<Inner>);

#[cfg(any(target_family = "wasm", feature = "testing"))]
impl Drop for AcceptedLaunchGuard {
    fn drop(&mut self) {
        self.0.accepted_running.store(false, Ordering::SeqCst);
    }
}

/// The control plane of one Durable Object.
pub struct DoControlPlane {
    inner: Arc<Inner>,
}

#[cfg(any(target_family = "wasm", feature = "testing"))]
pub(crate) struct AcceptedCreateCall {
    pub(crate) control: Arc<DoControlPlane>,
    pub(crate) owner: super::workload::WorkloadOwner,
    pub(crate) scope: super::accepted_create::CreateScope,
    pub(crate) request_digest: [u8; 32],
}

#[cfg(any(target_family = "wasm", feature = "testing"))]
impl AcceptedCreateCall {
    pub(crate) async fn start(
        &self,
        limits: SandboxLimits,
        mut spec: crate::shared::spec::SandboxSpec,
        observer: &foundation_connectrpc::RpcCtx,
    ) -> SandboxResult<()> {
        use super::accepted_create::CreateReservation;
        use crate::shared::rpc::messages::CreateEvent;
        use futures::future::{select, Either};

        let inner = &self.control.inner;
        let _start = inner.accepted_start.lock().await;
        let spawn = inner
            .host
            .host_spawn
            .as_ref()
            .ok_or(SandboxError::HostNotConfigured)?;
        if observer.is_canceled() {
            return Err(SandboxError::StreamLost.into());
        }
        let move_to_host = inner
            .accepted_create
            .reserve(&self.owner, self.scope.digest(), self.request_digest)
            .await?;
        if move_to_host == CreateReservation::Start {
            let operation = CancelSignal::default();
            if let Err(error) = self.control.arm_create_expiry(operation.clone()).await {
                inner.accepted_create.finish(&self.owner, false).await?;
                return Err(error);
            }
            if observer.is_canceled() {
                inner
                    .accepted_create
                    .abandon(&self.owner, self.scope.digest())
                    .await?;
                return Err(SandboxError::StreamLost.into());
            }
            let control = self.control.clone();
            let owner = self.owner.clone();
            spec.labels.insert(
                super::accepted_create::ACCEPTED_CREATE_LABEL.into(),
                String::new(),
            );
            inner.accepted_running.store(true, Ordering::SeqCst);
            let active = AcceptedLaunchGuard(Arc::clone(inner));
            let registered = spawn.try_spawn(Box::pin(async move {
                let _active = active;
                let inner = &control.inner;
                let launch = async {
                    let service = ControlService::new(control.sandboxes(), limits);
                    let mut events = service.prepare_create(spec, None).await
                        .map_err(|error| SandboxError::from_connect(error.current_context()))?;
                    while let Some(event) = events.next().await {
                        inner.host.record_writer.flush().await?;
                        if matches!(event.map_err(|error| SandboxError::from_connect(error.current_context()))?, CreateEvent::Created(_)) {
                            return Ok::<_, ErrorTrace<SandboxError>>(());
                        }
                    }
                    Err(SandboxError::StreamLost.into())
                };
                let result = match select(Box::pin(operation.cancelled()), Box::pin(launch)).await {
                    Either::Right((result, _)) => result,
                    Either::Left(((), launch)) => {
                        drop(launch);
                        Err(SandboxError::StreamLost.into())
                    }
                };
                let ready = result.is_ok();
                let persisted = match result {
                    Ok(()) => inner.accepted_create.finish(&owner, true).await,
                    Err(error) => inner.accepted_create.fail(&owner, error.current_context()).await,
                };
                match persisted {
                    Ok(true) if ready => {}
                    Ok(_) => {
                        if ready {
                            if let Err(error) = inner.manager.kill(inner.id.clone()).await {
                                if !matches!(error.current_context(), SandboxError::NotFound { .. }) {
                                    tracing::warn!(%error, "cannot stop a creation that completed after cancellation");
                                    return;
                                }
                            }
                        }
                        inner.manager.discard(&inner.id).await;
                        if let Err(error) = inner.host.record_writer.flush().await {
                            tracing::warn!(%error, "cannot save accepted creation cleanup");
                        }
                        if let Err(error) = inner.host.index.remove(&inner.id).await {
                            tracing::warn!(%error, "cannot remove a failed accepted creation from the index");
                        }
                        if let Err(error) = inner.accepted_create.complete_cancellation(&owner).await {
                            tracing::warn!(%error, "cannot save the accepted creation cleanup result");
                        }
                    }
                    Err(error) => tracing::warn!(%error, "cannot save the accepted creation result"),
                }
            }));
            if let Err(error) = registered {
                inner.accepted_create.finish(&self.owner, false).await?;
                return Err(error);
            }
        } else {
            self.control.recover_or_retry().await?;
        }
        Ok(())
    }

    pub(crate) async fn observe(
        &self,
        observer: foundation_connectrpc::RpcCtx,
    ) -> SandboxResult<crate::shared::rpc::messages::SandboxInfo> {
        use super::accepted_create::AcceptedCreatePhase;
        use futures::future::{select, Either};

        let inner = &self.control.inner;
        let manager = inner.manager.inner();
        let limits = &manager.config.limits;
        let interval = if limits.create_heartbeat_interval.is_zero() {
            inner.host.config.stream_max_duration
        } else {
            limits.create_heartbeat_interval
        };
        loop {
            match inner.accepted_create.phase(&self.owner).await? {
                Some(AcceptedCreatePhase::Ready) => {
                    return Ok(self.control.sandboxes().get(inner.id.clone()).await?.info())
                }
                Some(AcceptedCreatePhase::Cancelled) => return Err(SandboxError::StreamLost.into()),
                Some(AcceptedCreatePhase::Failed) => {
                    let kind = inner.accepted_create.failure_kind(&self.owner).await?;
                    return Err(SandboxError::Io {
                        op: "launch accepted sandbox".into(),
                        message: kind.unwrap_or_else(|| "creation failed before launch".into()),
                    }
                    .into());
                }
                None => {
                    return Err(SandboxError::NotFound {
                        what: "accepted creation".into(),
                    }
                    .into())
                }
                Some(AcceptedCreatePhase::Pending | AcceptedCreatePhase::Cancelling) => {}
            }
            match select(
                Box::pin(wait_until(inner.ctx.clock().now() + interval, &inner.ctx)),
                Box::pin(observer.cancelled()),
            )
            .await
            {
                Either::Left((result, _)) => result?,
                Either::Right(((), _)) => return Err(SandboxError::StreamLost.into()),
            }
        }
    }
}

#[cfg(target_family = "wasm")]
pub(crate) struct AcceptedKillCall {
    control: Arc<DoControlPlane>,
    owner: super::workload::WorkloadOwner,
}

#[cfg(target_family = "wasm")]
impl AcceptedKillCall {
    pub(crate) async fn terminate_pending(
        &self,
        id: &SandboxId,
        observer: &foundation_connectrpc::RpcCtx,
    ) -> SandboxResult<Option<crate::shared::control::ExitReport>> {
        use super::accepted_create::AcceptedCreatePhase;
        use crate::shared::control::ExitReport;

        let inner = &self.control.inner;
        if id != &inner.id {
            return Err(SandboxError::Unauthorized.into());
        }
        self.control.cancel_accepted_create(&self.owner).await?;
        loop {
            match inner.accepted_create.phase(&self.owner).await? {
                Some(AcceptedCreatePhase::Cancelled) => {
                    return Ok(Some(ExitReport {
                        substrate_exit_code: None,
                        killed: true,
                    }))
                }
                Some(AcceptedCreatePhase::Cancelling) => {}
                _ => return Ok(None),
            }
            let interval = inner
                .manager
                .inner()
                .config
                .limits
                .create_heartbeat_interval;
            let interval = if interval.is_zero() {
                inner.host.config.stream_max_duration
            } else {
                interval
            };
            match select(
                Box::pin(wait_until(inner.ctx.clock().now() + interval, &inner.ctx)),
                Box::pin(observer.cancelled()),
            )
            .await
            {
                Either::Left((result, _)) => result?,
                Either::Right(((), _)) => return Err(SandboxError::StreamLost.into()),
            }
        }
    }
}

impl DoControlPlane {
    /// Builds the control plane of one DO.
    ///
    /// `id` is `Some` on a request and `None` on an alarm. The identifier is
    /// stored under [`SANDBOX_ID_KEY`] the first time it is known.
    ///
    /// # Errors
    /// The error of the DO storage.
    #[allow(
        clippy::too_many_lines,
        reason = "the open sequence is one ordered transaction; splitting it hides the order"
    )]
    pub async fn open(
        ctx: Ctx,
        host: CloudflareHost,
        id: Option<SandboxId>,
        limits: SandboxLimits,
    ) -> SandboxResult<Option<Self>> {
        Self::open_bound(ctx, host, id, limits, None).await
    }

    /// Open the sandbox and its files under the verified Worker binding.
    ///
    /// # Errors
    /// Fail before recovery if either view of the object cannot open.
    pub async fn open_personal(
        ctx: Ctx,
        host: CloudflareHost,
        id: Option<SandboxId>,
        limits: SandboxLimits,
        binding: &WorkerBinding,
        deployment: Arc<WorkerDeploymentStore>,
    ) -> SandboxResult<Option<Self>> {
        deployment.verify_host(&host, binding)?;
        if let Some(requested) = &id {
            let saved = host
                .storage
                .get_blob(SANDBOX_ID_KEY)
                .await
                .map_err(|error| blob_error(&error))?;
            if saved.is_some_and(|bytes| bytes != requested.as_str().as_bytes()) {
                return Err(SandboxError::Unauthorized.into());
            }
        }
        Self::open_bound(ctx, host, id, limits, Some(deployment)).await
    }

    /// Borrow the pair that the personal control plane uses for recovery.
    #[must_use]
    pub fn deployment(&self) -> Option<&WorkerDeploymentStore> {
        self.inner.deployment.as_deref()
    }

    async fn open_bound(
        ctx: Ctx,
        host: CloudflareHost,
        id: Option<SandboxId>,
        limits: SandboxLimits,
        deployment: Option<Arc<WorkerDeploymentStore>>,
    ) -> SandboxResult<Option<Self>> {
        let Some(id) = resolve_sandbox_id(&*host.storage, id).await? else {
            if let Err(error) = host.alarm.clear().await {
                tracing::warn!(error = %error, "the idle alarm was not cleared");
            }
            return Ok(None);
        };
        let mut limits = limits;
        limits.boot_timeout = host.config.boot_timeout;
        // A cold container takes seconds to answer its
        // first call, so one call uses the container call deadline (issue #1125).
        limits.rpc_timeout = host.config.call_timeout;

        let connector = Arc::new(PortConnector {
            container: Arc::clone(&host.container),
            config: Arc::clone(&host.config),
            do_slave: host
                .service
                .as_ref()
                .map(|service| Arc::new(DoSlaveConnector::new(Arc::clone(service)))),
        });

        let drivers: Vec<Arc<dyn crate::shared::driver::SandboxDriver>> =
            vec![Arc::new(CloudflareContainerDriver::new(
                host.clone(),
                Arc::clone(&connector) as Arc<dyn crate::shared::host::SlaveConnector>,
            ))];
        let store = Arc::new(match &deployment {
            Some(pair) => pair.repository().clone(),
            None => DoRecordStore::new(
                Arc::clone(&host.storage),
                Arc::clone(&host.index),
                Arc::clone(&host.alarm),
            ),
        });
        if store
            .list()
            .await?
            .iter()
            .any(|record| record.driver == DriverId::CloudflareDo)
        {
            return Err(SandboxError::DriverUnavailable {
                driver: DriverId::CloudflareDo,
                reason: "the stored sandbox uses a retired driver".to_string(),
            }
            .into());
        }
        let manager_config = ManagerConfig::new()
            .with_limits(limits.clone())
            .with_max_sandboxes(1)
            .with_id_policy(SandboxIdPolicy::Fixed(id.clone()))
            .with_on_drop(DropPolicy::Detach);
        let manager = Arc::new(SandboxManager::new(
            ctx.clone(),
            drivers,
            Arc::clone(&connector) as Arc<dyn crate::shared::host::SlaveConnector>,
            store,
            manager_config,
        ));
        // The create task defers its record writes; this Durable Object flushes them
        // on its own async task, where a storage promise settles.
        manager.set_record_writer(Arc::clone(&host.record_writer));
        // The exit watch, the timer and the failure clean-up are container
        // promises. On this host they run on the Worker event loop, so the
        // create task, the watcher and the clean-up wait on plain cells
        // (#1308, #1309, #1310, #1293).
        if let Some(spawn) = &host.host_spawn {
            manager.set_host_spawn(Arc::clone(spawn));
        }
        // The create task asks this host for each slave `Info` and `Prepare`
        // call. The create stream of this Durable Object drives the probe, and
        // the probe awaits the typed client. The wasm inline parking delivers
        // the container fetch promise wake to that task (#1327), so no direct
        // caller is needed. The restore makes the same `Info` call.
        let caller: Arc<dyn crate::shared::control::SlaveCaller> =
            Arc::new(crate::shared::control::ClientSlaveCaller);
        let probe = Arc::new(crate::shared::control::HostSlaveProbe::new(
            caller,
            ctx.clone(),
        ));
        manager.set_slave_probe(Arc::clone(&probe) as Arc<dyn crate::shared::control::SlaveProbe>);

        let handler = sandbox_router(&ctx, &host, &id, &limits, &connector, &manager);

        #[cfg(any(target_family = "wasm", feature = "testing"))]
        let accepted_create = super::accepted_create::AcceptedCreateSlot::new(host.storage.clone());
        Ok(Some(Self {
            inner: Arc::new(Inner {
                deployment,
                ctx,
                host,
                manager,
                handler,
                id,
                probe,
                restored: futures::lock::Mutex::new(false),
                last_stop_reason: std::sync::Mutex::new(None),
                create_cancel: std::sync::Mutex::new(None),
                #[cfg(any(target_family = "wasm", feature = "testing"))]
                accepted_create,
                #[cfg(any(target_family = "wasm", feature = "testing"))]
                accepted_start: futures::lock::Mutex::new(()),
                #[cfg(any(target_family = "wasm", feature = "testing"))]
                accepted_running: AtomicBool::new(false),
            }),
        }))
    }

    /// The sandbox identifier of this DO.
    #[must_use]
    pub fn id(&self) -> &SandboxId {
        &self.inner.id
    }

    /// This DO's sandbox manager.
    #[must_use]
    pub fn sandboxes(&self) -> Arc<dyn SandboxProvider> {
        self.inner.manager.clone()
    }

    /// The probe that runs the slave `Info` and `Prepare` calls on this host
    /// coroutine.
    #[must_use]
    pub fn slave_probe(&self) -> Arc<crate::shared::control::HostSlaveProbe> {
        Arc::clone(&self.inner.probe)
    }

    /// The configuration of this DO.
    #[must_use]
    pub fn config(&self) -> &CloudflareConfig {
        &self.inner.host.config
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn prepare_workload_container(
        &self,
        limits: SandboxLimits,
        cancel: CancelSignal,
        receipt_expiry: u64,
    ) -> SandboxResult<crate::shared::control::SandboxHandle> {
        use crate::shared::rpc::messages::CreateEvent;
        use crate::shared::spec::{RootFs, SandboxSpec};

        self.restore().await;
        self.arm_workload_create_expiry(cancel, receipt_expiry)
            .await?;
        let sandbox = self.sandboxes();
        let service = ControlService::new(Arc::clone(&sandbox), limits);
        let mut spec = SandboxSpec::new(RootFs::ContainerImage(self.config().image_name.clone()));
        spec.labels.insert(
            super::workload::WORKLOAD_CANDIDATE_LABEL.into(),
            String::new(),
        );
        let mut steps = service
            .prepare_create(spec, None)
            .await
            .map_err(|error| SandboxError::from_connect(error.current_context()))?;
        while let Some(event) = steps.next().await {
            self.inner.host.record_writer.flush().await?;
            if let CreateEvent::Created(_) =
                event.map_err(|error| SandboxError::from_connect(error.current_context()))?
            {
                return sandbox.get(self.inner.id.clone()).await;
            }
        }
        Err(SandboxError::StreamLost.into())
    }

    /// Fetch the selected private service as a verified workload owner.
    /// Read the owner and port from this object's storage. Never accept a caller port.
    ///
    /// # Errors
    /// Reject absent or foreign identities before any container request.
    /// Report missing services, invalid ports and provider errors.
    pub async fn fetch_private_service(
        &self,
        caller: Option<&super::workload::WorkloadOwner>,
        request: crate::shared::container::PortRequest,
    ) -> SandboxResult<crate::shared::container::PortResponse> {
        let caller = caller.ok_or(SandboxError::Unauthorized)?;
        let host = &self.inner.host;
        let slot = super::workload::WorkloadSlot::new(
            Arc::clone(&host.storage),
            Arc::clone(&host.alarm),
            super::workload::CloudflareWorkloadLimits::default(),
        );
        if slot.bound_owner().await?.as_ref() != Some(caller) {
            return Err(SandboxError::Unauthorized.into());
        }
        let port = slot
            .read_service_port()
            .await?
            .ok_or_else(|| SandboxError::NotFound {
                what: "workload service".into(),
            })?;
        if port == 0 || port == host.config.slave_port {
            return Err(SandboxError::Unauthorized.into());
        }
        self.fetch_workload_port(port, request).await
    }

    pub(crate) async fn fetch_workload_port(
        &self,
        port: u16,
        request: crate::shared::container::PortRequest,
    ) -> SandboxResult<crate::shared::container::PortResponse> {
        self.restore().await;
        self.reap().await;
        self.touch().await;
        let response = self
            .inner
            .host
            .container
            .fetch(port, request)
            .await
            .map_err(|error| super::port_fetch_error(&error))?;
        Ok(crate::shared::container::PortResponse {
            status: response.status,
            headers: response.headers,
            body: with_stream_guard(response.body, self.stream_guard()),
        })
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn discard_workload_container(&self) {
        self.inner.manager.discard(&self.inner.id).await;
        if let Err(error) = self.inner.host.record_writer.flush().await {
            tracing::warn!(%error, "cannot save workload container cleanup");
        }
        if let Err(error) = self.inner.host.index.remove(&self.inner.id).await {
            tracing::warn!(%error, "cannot remove the discarded workload from the index");
        }
    }

    /// Loads the record and finds the substrate again. It runs one time for each
    /// object. [`handle`](Self::handle) calls it before the first dispatch; a
    /// host may call it first to separate the restore from the dispatch.
    pub async fn restore(&self) {
        if let Err(error) = self.restore_records().await {
            tracing::warn!(error = %error, id = %self.inner.id, "restore failed");
        }
    }

    async fn restore_records(&self) -> SandboxResult<()> {
        let mut restored = self.inner.restored.lock().await;
        if !*restored {
            self.inner.manager.restore().await?;
            *restored = true;
        }
        Ok(())
    }

    // The caller holds accepted_start while it checks the slot and restores the guest.
    #[cfg(any(target_family = "wasm", feature = "testing"))]
    async fn recover_or_retry(&self) -> SandboxResult<()> {
        let result = self.reconcile_accepted_create().await;
        if result.is_err() {
            self.retry_alarm(created_unix_ms(&self.inner.ctx)).await;
        }
        result
    }

    #[cfg(any(target_family = "wasm", feature = "testing"))]
    async fn reconcile_accepted_create(&self) -> SandboxResult<()> {
        use super::accepted_create::{AcceptedCreatePhase, ACCEPTED_CREATE_LABEL};
        use super::store::PENDING_CREATE_KEY;
        use crate::shared::container::ContainerStatus;
        use crate::shared::control::SandboxState;

        let inner = &self.inner;
        if inner.accepted_running.load(Ordering::SeqCst) {
            return Ok(());
        }
        let Some(phase) = inner.accepted_create.interrupted_phase().await? else {
            return Ok(());
        };
        self.restore_records().await?;
        let sandboxes = inner.manager.list().await?;
        if let Some(sandbox) = sandboxes.first() {
            let owns_sandbox = sandbox.labels.contains_key(ACCEPTED_CREATE_LABEL);
            if !owns_sandbox {
                return inner.accepted_create.complete_recovery(false).await;
            }
            if phase == AcceptedCreatePhase::Pending && sandbox.state == SandboxState::Ready {
                inner.host.index.put(sandbox.clone()).await?;
                return inner.accepted_create.complete_recovery(true).await;
            }
            inner.manager.kill(inner.id.clone()).await?;
        }
        let host = &inner.host;
        if host.container.status() != Some(ContainerStatus::Stopped) {
            host.container.destroy().await?;
        }
        inner.manager.discard(&inner.id).await;
        host.record_writer.flush().await?;
        host.index.remove(&inner.id).await?;
        host.storage
            .delete_blob(PENDING_CREATE_KEY)
            .await
            .map_err(|error| blob_error(&error))?;
        inner.accepted_create.complete_recovery(false).await?;
        host.alarm.clear().await
    }

    /// Moves the idle deadline to `now + idle_timeout` and sets the alarm.
    async fn touch(&self) {
        touch_inner(&self.inner).await;
    }

    /// Reaps a ready sandbox whose container stopped on its own.
    ///
    /// A wait on the container exit would live for the whole sandbox, and the
    /// Worker replaces its wasm module when an instance fails. This object
    /// therefore checks the container state on each request and each alarm
    /// instead of watching the exit.
    async fn reap(&self) {
        crate::shared::control::reap_exited(&self.inner.manager.inner()).await;
    }

    /// Sets the idle alarm before a request can start an unrecorded container.
    /// # Errors
    /// Returns an error if the pending record or its alarm cannot be written.
    pub async fn arm_create_expiry(&self, cancel: CancelSignal) -> SandboxResult<()> {
        self.arm_create_alarm(cancel, None).await
    }

    /// Arm the shared alarm without delaying disposal of the workload receipt.
    ///
    /// # Errors
    /// Reports a failure to write the pending container deadline or alarm.
    #[cfg(any(target_family = "wasm", feature = "testing"))]
    pub async fn arm_workload_create_expiry(
        &self,
        cancel: CancelSignal,
        receipt_expiry: u64,
    ) -> SandboxResult<()> {
        self.arm_create_alarm(cancel, Some(receipt_expiry)).await
    }

    async fn arm_create_alarm(
        &self,
        cancel: CancelSignal,
        receipt_expiry: Option<u64>,
    ) -> SandboxResult<()> {
        use super::store::PENDING_CREATE_KEY;

        let host = &self.inner.host;
        let now = created_unix_ms(&self.inner.ctx);
        let deadline = now.saturating_add(millis(host.config.idle_timeout));
        host.storage
            .put_blob(PENDING_CREATE_KEY, &deadline.to_le_bytes())
            .await
            .map_err(|error| blob_error(&error))?;
        host.alarm
            .set(deadline.min(receipt_expiry.unwrap_or(deadline)))
            .await?;
        *self
            .inner
            .create_cancel
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cancel);
        Ok(())
    }

    async fn expire_pending_create(&self, now: u64) -> SandboxResult<()> {
        use super::store::{PENDING_CREATE_KEY, SANDBOX_KEY};
        use crate::shared::container::ContainerStatus;

        let host = &self.inner.host;
        let Some(marker) = host
            .storage
            .get_blob(PENDING_CREATE_KEY)
            .await
            .map_err(|error| blob_error(&error))?
        else {
            return host.alarm.clear().await;
        };
        let bytes = <[u8; 8]>::try_from(marker.as_slice()).map_err(|_| SandboxError::Io {
            op: "read pending Create".to_string(),
            message: "the stored expiration has the wrong size".to_string(),
        })?;
        let deadline = read_deadline(&*host.storage)
            .await
            .unwrap_or_else(|| u64::from_le_bytes(bytes));
        if now < deadline {
            return host.alarm.set(deadline).await;
        }
        if host
            .storage
            .get_blob(SANDBOX_KEY)
            .await
            .map_err(|error| blob_error(&error))?
            .is_none()
        {
            if let Some(cancel) = self
                .inner
                .create_cancel
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take()
            {
                cancel.cancel();
            }
            if host.container.status() != Some(ContainerStatus::Stopped) {
                host.container.destroy().await?;
            }
        }
        host.storage
            .delete_blob(PENDING_CREATE_KEY)
            .await
            .map_err(|error| blob_error(&error))?;
        host.alarm.clear().await
    }

    /// Handles one HTTP request to this DO.
    ///
    /// The head of the response returns before its stream ends. A streaming
    /// call keeps the sender alive on the pool, so a long `Exec` does not hold
    /// the whole answer in memory. A streaming call also holds a
    /// [`StreamGuard`], which touches the sandbox until the stream ends, so the
    /// idle alarm does not stop a sandbox that a stream still uses.
    pub async fn handle(&self, request: HttpRequestParts) -> HttpResponseParts {
        self.handle_with_cancel(request, CancelSignal::default())
            .await
    }

    pub(crate) async fn handle_with_cancel(
        &self,
        request: HttpRequestParts,
        cancel: CancelSignal,
    ) -> HttpResponseParts {
        self.handle_with_context(self.inner.ctx.clone(), request, cancel)
            .await
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn handle_exec_caller(
        &self,
        mut request: HttpRequestParts,
        caller: crate::shared::control::BackgroundExecCaller,
    ) -> HttpResponseParts {
        request
            .extensions
            .get_or_insert_with(Default::default)
            .insert(caller);
        self.handle(request).await
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn handle_accepted_create(
        &self,
        request: HttpRequestParts,
        cancel: CancelSignal,
        operation: AcceptedCreateCall,
    ) -> HttpResponseParts {
        let ctx = self.inner.ctx.fork();
        ctx.insert(Arc::new(operation));
        self.handle_with_context(ctx, request, cancel).await
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn handle_accepted_kill(
        self: &Arc<Self>,
        request: HttpRequestParts,
        owner: super::workload::WorkloadOwner,
    ) -> HttpResponseParts {
        let ctx = self.inner.ctx.fork();
        ctx.insert(Arc::new(AcceptedKillCall {
            control: self.clone(),
            owner,
        }));
        self.handle_with_context(ctx, request, CancelSignal::default())
            .await
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn has_accepted_create(&self) -> SandboxResult<bool> {
        self.inner.accepted_create.exists().await
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn check_create_owner(
        &self,
        owner: &super::workload::WorkloadOwner,
    ) -> SandboxResult<Option<super::accepted_create::AcceptedCreatePhase>> {
        self.inner.accepted_create.phase(owner).await
    }

    #[cfg(any(target_family = "wasm", feature = "testing"))]
    pub(crate) async fn cancel_accepted_create(
        &self,
        owner: &super::workload::WorkloadOwner,
    ) -> SandboxResult<bool> {
        let _start = self.inner.accepted_start.lock().await;
        let canceled = self.inner.accepted_create.cancel(owner).await?;
        if canceled {
            if let Some(signal) = self
                .inner
                .create_cancel
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .as_ref()
            {
                signal.cancel();
            }
        }
        self.recover_or_retry().await?;
        Ok(canceled)
    }

    async fn handle_with_context(
        &self,
        ctx: Ctx,
        request: HttpRequestParts,
        cancel: CancelSignal,
    ) -> HttpResponseParts {
        self.restore().await;
        self.reap().await;
        self.touch().await;
        #[cfg(target_family = "wasm")]
        let observe_only = ctx.get::<AcceptedCreateCall>().is_some();
        let parts = dispatch_streaming(
            ctx,
            &self.inner.handler,
            request,
            self.inner.host.config.stream_queue_len,
            Some(self.inner.host.config.stream_max_duration),
            cancel,
        )
        .await;
        // The create writes its record during the call, so its lifetime deadline
        // is known only after the response started. Arm the one alarm again.
        self.rearm().await;
        #[cfg(target_family = "wasm")]
        if observe_only {
            return parts;
        }
        // A stream error after the head means that the sandbox is gone, so the
        // entry of this Durable Object leaves the index (invariant I6).
        let body = remove_index_on_stream_error(
            parts.body,
            Arc::clone(&self.inner.host.index),
            self.inner.id.clone(),
        );
        let body = if is_streaming_reply(&parts.headers) {
            // Flush the record writes that the create task deferred, on this
            // host coroutine, before the frame reaches the caller.
            let body = flush_records(
                body,
                self.inner.host.clone(),
                Arc::clone(&self.inner.manager),
                self.inner.id.clone(),
            );
            with_stream_guard(body, self.stream_guard())
        } else {
            body
        };
        HttpResponseParts {
            status: parts.status,
            headers: parts.headers,
            body,
        }
    }

    /// The one DO alarm.
    ///
    /// The alarm stops the sandbox when either deadline passed. It removes the
    /// record and the idle alarm with the stop. Otherwise it moves the alarm to
    /// the earlier future deadline.
    pub async fn on_alarm(&self) {
        #[cfg(any(target_family = "wasm", feature = "testing"))]
        {
            let _start = self.inner.accepted_start.lock().await;
            if let Err(error) = self.recover_or_retry().await {
                tracing::warn!(%error, "cannot reconcile an interrupted creation");
                return;
            }
        }
        self.restore().await;
        self.reap().await;
        let now = created_unix_ms(&self.inner.ctx);
        let sandboxes = match self.inner.manager.list().await {
            Ok(sandboxes) => sandboxes,
            Err(error) => {
                tracing::warn!(%error, "cannot list sandboxes for the idle alarm");
                self.retry_alarm(now).await;
                return;
            }
        };
        let Some(info) = sandboxes.first() else {
            if let Err(error) = self.expire_pending_create(now).await {
                tracing::warn!(%error, "cannot expire the pending Create");
                self.retry_alarm(now).await;
            }
            return;
        };
        let idle = read_deadline(&*self.inner.host.storage).await;
        let expires = info.expires_at_unix_ms;
        let reason = if expires.is_some_and(|expires| now >= expires) {
            Some(StopReason::Expired)
        } else if idle.is_some_and(|idle| now >= idle) {
            Some(StopReason::Idle)
        } else {
            None
        };
        if let Some(reason) = reason {
            self.record_stop_reason(reason);
            tracing::debug!(?reason, id = %self.inner.id, "the alarm stops the sandbox");
            if let Err(error) = self.inner.manager.stop(self.inner.id.clone()).await {
                tracing::warn!(error = %error, id = %self.inner.id, "the alarm stop failed");
            }
            return;
        }
        let next_idle = if let Some(idle) = idle {
            idle
        } else {
            let next = now.saturating_add(millis(self.inner.host.config.idle_timeout));
            if let Err(error) = self
                .inner
                .host
                .storage
                .put_blob(IDLE_DEADLINE_KEY, next.to_string().as_bytes())
                .await
            {
                tracing::warn!(error = %error, "the idle deadline was not stored");
            }
            next
        };
        arm(&self.inner, Some(next_idle), expires).await;
    }

    async fn retry_alarm(&self, now: u64) {
        let alarm = &self.inner.host.alarm;
        let retry = now.saturating_add(millis(self.inner.host.config.call_timeout));
        if let Err(error) = alarm.set(retry).await {
            tracing::warn!(%error, "cannot retry the idle alarm");
        }
    }

    /// The reason of the last stop that the alarm made.
    ///
    /// The value is `None` before the first alarm stop. A restart of the object
    /// forgets it.
    #[must_use]
    pub fn last_stop_reason(&self) -> Option<StopReason> {
        *self
            .inner
            .last_stop_reason
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Keeps the reason of the stop that the alarm just made.
    fn record_stop_reason(&self, reason: StopReason) {
        *self
            .inner
            .last_stop_reason
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(reason);
    }

    /// Sets the one alarm to the earlier of the two stored deadlines.
    async fn rearm(&self) {
        let idle = read_deadline(&*self.inner.host.storage).await;
        let expires = expires_at(&self.inner).await;
        arm(&self.inner, idle, expires).await;
    }

    /// A guard that keeps the sandbox alive while a response streams.
    ///
    /// A native host runs a timer task that touches the sandbox every
    /// `idle_timeout / 2`. A host that installs a spawner has no such task: the
    /// body calls [`StreamGuard::touched`] for each chunk instead, so no host
    /// future lives for the whole stream.
    #[must_use]
    pub fn stream_guard(&self) -> StreamGuard {
        let alive = Arc::new(AtomicBool::new(true));
        let touches = Arc::new(AtomicUsize::new(0));
        let period = self.inner.host.config.idle_timeout / 2;
        let chunked = self.inner.host.host_spawn.is_some();
        let guard = StreamGuard {
            inner: chunked.then(|| Arc::clone(&self.inner)),
            period_ms: millis(period),
            last_touch_unix_ms: std::sync::Mutex::new(0),
            alive: Arc::clone(&alive),
            touches: Arc::clone(&touches),
        };
        if chunked {
            return guard;
        }
        let inner = Arc::clone(&self.inner);
        let touch = async move {
            loop {
                if !alive.load(Ordering::SeqCst) {
                    return;
                }
                touch_inner(&inner).await;
                touches.fetch_add(1, Ordering::SeqCst);
                let deadline = inner.ctx.clock().now() + period;
                if wait_until(deadline, &inner.ctx).await.is_err() {
                    return;
                }
            }
        };
        spawn_detached(touch);
        guard
    }
}

/// A guard that keeps a streaming sandbox alive.
pub struct StreamGuard {
    /// The control plane, when the body drives the touches itself.
    inner: Option<Arc<Inner>>,
    /// The least wait between two chunk touches.
    period_ms: u64,
    /// When the guard last touched the sandbox, in Unix milliseconds.
    last_touch_unix_ms: std::sync::Mutex<u64>,
    alive: Arc<AtomicBool>,
    touches: Arc<AtomicUsize>,
}

impl StreamGuard {
    /// How many touches the guard already made.
    #[must_use]
    pub fn touches(&self) -> usize {
        self.touches.load(Ordering::SeqCst)
    }

    /// Touches the sandbox for one body chunk, at most once per period.
    ///
    /// A guard of a host that runs its own timer task does nothing here.
    pub async fn touched(&self) {
        let Some(inner) = &self.inner else {
            return;
        };
        let now = created_unix_ms(&inner.ctx);
        {
            let mut last = self
                .last_touch_unix_ms
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if now.saturating_sub(*last) < self.period_ms {
                return;
            }
            *last = now;
        }
        touch_inner(inner).await;
        self.touches.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for StreamGuard {
    fn drop(&mut self) {
        self.alive.store(false, Ordering::SeqCst);
    }
}

fn sandbox_router(
    ctx: &Ctx,
    host: &CloudflareHost,
    id: &SandboxId,
    limits: &SandboxLimits,
    connector: &Arc<PortConnector>,
    manager: &Arc<SandboxManager>,
) -> ConnectRpcHandler {
    let provider: Arc<dyn SandboxProvider> = Arc::clone(manager) as Arc<dyn SandboxProvider>;
    let sandbox_service = Arc::new(ControlService::new(Arc::clone(&provider), limits.clone()));
    let control: Arc<dyn ContainerControl> = Arc::new(
        CloudflareContainerControl::new(
            host.clone(),
            Arc::clone(connector) as Arc<dyn crate::shared::host::SlaveConnector>,
        )
        .with_limits(limits.clone()),
    );
    // The exec and file calls await the container fetch in this Durable
    // Object's own handler. The typed client would drive that fetch
    // through the isolate-wide valtron pool, and the local runtime then
    // refuses the port as cross-Durable-Object input/output (issue #1515).
    // The direct caller awaits `ContainerApi::fetch` here, so the fetch
    // stays in the Durable Object that owns it.
    let endpoint = crate::shared::driver::SlaveEndpoint::CloudflarePort {
        port: host.config.slave_port,
    };
    let calls: Arc<dyn crate::shared::handles::ExecFileCalls> = Arc::new(DirectExecFileCalls::new(
        Arc::clone(&host.container),
        host.service.clone(),
        endpoint.clone(),
        host.config.max_error_message,
    ));
    // The create task builds the ready record's calls through this factory,
    // so a handle kept by the control plane also uses the direct caller.
    manager.set_calls_factory(Arc::new(DirectCallsFactory::new(
        Arc::clone(&host.container),
        host.service.clone(),
        endpoint,
        host.config.max_error_message,
    )));
    let container_service = Arc::new(
        ContainerControlService::new(ctx.clone(), control, limits.clone(), calls)
            .with_host_spawn(host.host_spawn.clone())
            .with_guest_route(id.clone(), provider, Arc::clone(&host.config)),
    );
    let mut router = foundation_connectrpc::Router::new();
    register_sandbox_service(&mut router, sandbox_service);
    register_container_service(&mut router, container_service);
    router.into_handler()
}

/// Store the requested sandbox identifier or read the saved identifier.
async fn resolve_sandbox_id(
    storage: &dyn BlobStore,
    requested: Option<SandboxId>,
) -> SandboxResult<Option<SandboxId>> {
    let Some(id) = requested else {
        return stored_sandbox_id(storage).await;
    };
    storage
        .put_blob(SANDBOX_ID_KEY, id.to_string().as_bytes())
        .await
        .map_err(|error| blob_error(&error))?;
    Ok(Some(id))
}

/// The stored sandbox identifier.
async fn stored_sandbox_id(storage: &dyn BlobStore) -> SandboxResult<Option<SandboxId>> {
    let Some(bytes) = storage
        .get_blob(SANDBOX_ID_KEY)
        .await
        .map_err(|error| blob_error(&error))?
    else {
        return Ok(None);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    Ok(text.parse().ok())
}

/// The stored idle deadline.
async fn read_deadline(storage: &dyn BlobStore) -> Option<u64> {
    let value = match storage.get_blob(IDLE_DEADLINE_KEY).await {
        Ok(value) => value?,
        Err(error) => {
            tracing::warn!(error = %error, "the idle deadline was not read");
            return None;
        }
    };
    String::from_utf8(value).ok()?.parse().ok()
}

/// The lifetime deadline of the one sandbox, when the record is known.
async fn expires_at(inner: &Inner) -> Option<u64> {
    inner
        .manager
        .list()
        .await
        .ok()
        .and_then(|sandboxes| sandboxes.first().and_then(|info| info.expires_at_unix_ms))
}

/// Sets the one alarm to the earlier deadline, or clears it.
async fn arm(inner: &Inner, idle: Option<u64>, expires: Option<u64>) {
    match earlier_deadline(idle, expires) {
        Some(at) => {
            if let Err(error) = inner.host.alarm.set(at).await {
                tracing::warn!(error = %error, "the alarm was not set");
            }
        }
        None => {
            if let Err(error) = inner.host.alarm.clear().await {
                tracing::warn!(error = %error, "the alarm was not cleared");
            }
        }
    }
}

/// The earlier of the idle deadline and the lifetime deadline.
///
/// The DO has one alarm, so a sandbox with both deadlines uses this value
/// (invariant I1).
fn earlier_deadline(idle: Option<u64>, expires: Option<u64>) -> Option<u64> {
    match (idle, expires) {
        (Some(idle), Some(expires)) => Some(idle.min(expires)),
        (Some(deadline), None) | (None, Some(deadline)) => Some(deadline),
        (None, None) => None,
    }
}

/// Moves the idle deadline and sets the alarm to the earlier deadline.
///
/// A touch never moves the lifetime deadline (invariant I4).
async fn touch_inner(inner: &Inner) {
    let now = created_unix_ms(&inner.ctx);
    let timeout = millis(inner.host.config.idle_timeout);
    let next = now.saturating_add(timeout);
    let current = read_deadline(&*inner.host.storage).await;
    let idle = current.map_or(next, |current| current.max(next));
    if let Err(error) = inner
        .host
        .storage
        .put_blob(IDLE_DEADLINE_KEY, idle.to_string().as_bytes())
        .await
    {
        tracing::warn!(error = %error, "the idle deadline was not stored");
    }
    arm(inner, Some(idle), expires_at(inner).await).await;
}

/// A duration in whole milliseconds, saturating at `u64`.
fn millis(duration: std::time::Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}
