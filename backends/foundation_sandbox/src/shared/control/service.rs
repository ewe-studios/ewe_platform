//! `SandboxService` on a control plane, and its client.

use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::shared::transport::Transport;
use foundation_connectrpc::{
    ClientOptions, ConnectError, ConnectResult, Request, Response, RpcCtx, ServerStream,
};
use foundation_context::Ctx;
use foundation_core::valtron::{
    task, SendWakeCallback, Stream, StreamSpread, TaskStatus, WakeCallback, WakeResult,
    WakeableStream,
};
use foundation_errstacks::ErrorTrace;
use futures::future::{select, Either};
use futures::{Stream as FuturesStream, StreamExt};

#[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
use super::history::ImageBuildAction;
#[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
use super::history::{HistoryCall, RemoteAction, RemoteOutcome, RemoteTarget};
#[cfg(not(target_family = "wasm"))]
use super::native_history::NativeOperation as TrackedOperation;
#[cfg(all(target_family = "wasm", feature = "cloudflare"))]
use crate::cloudflare::WorkerOperation as TrackedOperation;
#[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
use crate::shared::task_history::TaskEvidence;

use crate::shared::control::handle::ScopedCalls;
use crate::shared::control::probe::SlaveProbe;
use crate::shared::control::send_box;
use crate::shared::control::{ExitReport, RemoteSandboxOps, SandboxHandle, SandboxInfo};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::rpc::messages::ContainerFetchEvent;
use crate::shared::rpc::messages::{
    CreateEvent, CreateRequest, Empty, ExecEventMsg, ExecInputRequest, ExecInputResponse,
    ExecRequest, ExecSignalRequest, FileChunk, FileReadRequest, FileWriteAbortRequest,
    FileWriteBeginRequest, FileWriteBeginResponse, FileWriteChunkRequest, FileWriteChunkResponse,
    FileWriteCommitRequest, FileWriteCommitResponse, ListResponse, ProbeResponse, SandboxRef,
    Scoped, UnpackAbortRequest, UnpackBeginRequest, UnpackBeginResponse, UnpackChunkRequest,
    UnpackChunkResponse, UnpackCommitRequest, UnpackCommitResponse,
};
use crate::shared::rpc::{SandboxService, SandboxServiceClient};
use crate::shared::{BoxFuture, Secret};

/// The address that the remote client uses in the request line.
const CONTROL_AUTHORITY: &str = "http://control.local";

/// Checks the `Authorization` header against the served token.
///
/// `header` is the raw `Authorization` header. A missing header, a scheme that
/// is not Bearer, and a wrong token are all [`SandboxError::Unauthorized`].
///
/// # Errors
/// [`SandboxError::Unauthorized`] when the header does not carry the token.
pub fn authorize(header: Option<&str>, token: &Secret) -> SandboxResult<()> {
    match Secret::from_bearer(header) {
        Some(provided) if provided.ct_eq(token) => Ok(()),
        _ => Err(SandboxError::Unauthorized.into()),
    }
}

/// `SandboxService` on any control plane.
#[derive(Clone)]
pub struct ControlService {
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    workloads: Option<(Arc<crate::native::workload_receive::NativeWorkloads>, Ctx)>,
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    pending_workloads: Arc<crate::native::workload_receive::PendingWorkloads>,
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    workload_caller: Option<crate::native::workload_receive::WorkloadCaller>,
    #[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
    image_builds: Arc<crate::native::images::build::admission::AcceptedImageBuilds>,
    control: Arc<dyn crate::shared::control::SandboxProvider>,
    pub(super) limits: crate::shared::limits::SandboxLimits,
    pub(super) host_identity: Option<crate::host_client::HostIdentity>,
    guest_arch: Option<crate::shared::spec::GuestArch>,
    #[cfg(not(target_family = "wasm"))]
    log: Option<(
        crate::native::diagnostics::ServerLog,
        Arc<dyn foundation_context::Clock>,
    )>,
}

impl ControlService {
    /// A service over one provider and its limits.
    #[must_use]
    pub fn new(
        control: Arc<dyn crate::shared::control::SandboxProvider>,
        limits: crate::shared::limits::SandboxLimits,
    ) -> Self {
        Self {
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            workloads: None,
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            pending_workloads: Arc::default(),
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            workload_caller: None,
            #[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
            image_builds: Arc::default(),
            control,
            limits,
            host_identity: None,
            guest_arch: None,
            #[cfg(not(target_family = "wasm"))]
            log: None,
        }
    }

    /// Set the fingerprint that this server reports during a probe.
    #[must_use]
    pub fn with_host_identity(
        mut self,
        identity: Option<crate::host_client::HostIdentity>,
    ) -> Self {
        self.host_identity = identity;
        self
    }

    /// Set the guest architecture that this server reports.
    #[must_use]
    pub fn with_guest_arch(mut self, arch: crate::shared::spec::GuestArch) -> Self {
        self.guest_arch = Some(arch);
        self
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn with_log(mut self, ctx: &Ctx) -> Self {
        self.log = ctx
            .get::<crate::native::diagnostics::ServerLog>()
            .map(|log| ((*log).clone(), ctx.clock()));
        self
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    pub(crate) fn with_workloads(mut self, ctx: &Ctx) -> Self {
        use crate::native::storage::NativeDeploymentStore;
        use crate::native::workload_receive::{NativeWorkloads, WorkloadCaller};
        use crate::shared::host::SandboxHost;

        self.workload_caller = ctx.get::<WorkloadCaller>().map(|caller| (*caller).clone());
        let storage = NativeDeploymentStore::from_ctx(ctx).and_then(|pair| {
            if let Some(workloads) = ctx.get::<NativeWorkloads>() {
                if workloads.cache_root() != pair.cache_files().root() {
                    return Err(SandboxError::Unauthorized.into());
                }
                return Ok(workloads);
            }
            let host = SandboxHost::from_ctx(ctx)?;
            Ok(Arc::new(NativeWorkloads::new(
                pair.cache_files().clone(),
                host.config.artifact_limits.clone(),
            )))
        });
        match storage {
            Ok(storage) => {
                storage.attach_reservations(ctx);
                self.workloads = Some((storage, ctx.clone()));
            }
            Err(error) => tracing::debug!(%error, "workload storage is unavailable"),
        }
        self
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn fetch_workload_service(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<crate::shared::container::PortRequest>>,
    ) -> BoxFuture<'_, ConnectResult<WorkloadFetchResponse>> {
        send_box(async move {
            let (storage, host_context) = self
                .workloads
                .as_ref()
                .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
            let cancel = ctx.cancel_signal().clone();
            let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
            if HistoryCall::from_rpc(&ctx)
                .map_err(|error| self.connect_error(&error))?
                .is_some()
                && request.msg.inner.method != "GET"
            {
                return Err(self.connect_error(&SandboxError::Unauthorized.into()));
            }
            let history = self
                .begin_operation(
                    &ctx,
                    RemoteTarget {
                        action: RemoteAction::Fetch,
                        workload: sandbox
                            .info()
                            .name()
                            .map_err(|error| self.connect_error(&error))?,
                        resource: Some(sandbox.id().clone()),
                    },
                )
                .await
                .map_err(|error| self.connect_error(&error))?;
            let reply = storage
                .fetch(
                    host_context,
                    &cancel,
                    sandbox.id(),
                    request.msg.inner,
                    &self.limits,
                )
                .await;
            if let Some(history) = history {
                let outcome = match &reply {
                    Ok(reply) => RemoteOutcome::Verified(Some(TaskEvidence::HttpStatus {
                        code: reply.status,
                    })),
                    Err(_) => RemoteOutcome::Unconfirmed,
                };
                history
                    .record(outcome)
                    .await
                    .map_err(|error| self.connect_error(&error))?;
            }
            let reply = reply.map_err(|error| self.connect_error(&error))?;
            let head = futures::stream::iter([Ok(ContainerFetchEvent::Head {
                status: reply.status,
                headers: reply.headers,
            })]);
            let maximum = self.limits.max_error_message;
            let body = reply.body.map(move |chunk| {
                chunk
                    .map(|data| ContainerFetchEvent::Chunk { data })
                    .map_err(|error| ErrorTrace::new(error.current_context().to_connect(maximum)))
            });
            let response: WorkloadFetchResponse = Box::pin(head.chain(body));
            Ok(response)
        })
    }

    #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
    async fn begin_operation(
        &self,
        ctx: &RpcCtx,
        target: RemoteTarget,
    ) -> SandboxResult<Option<TrackedOperation>> {
        #[cfg(not(target_family = "wasm"))]
        return self.begin_native_operation(ctx, target).await;
        #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
        {
            let Some(call) = HistoryCall::from_rpc(ctx)? else {
                return Ok(None);
            };
            let context = ctx
                .request
                .extensions
                .get::<crate::cloudflare::WorkerActionContext>()
                .ok_or(SandboxError::Unauthorized)?;
            foundation_compact::SendWrapper::new(context.begin(call, target))
                .await
                .map(Some)
        }
    }

    #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
    async fn begin_scoped_operation(
        &self,
        ctx: &RpcCtx,
        action: RemoteAction,
        sandbox: &SandboxHandle,
    ) -> ConnectResult<Option<TrackedOperation>> {
        if HistoryCall::from_rpc(ctx)
            .map_err(|error| self.connect_error(&error))?
            .is_none()
        {
            return Ok(None);
        }
        self.begin_operation(
            ctx,
            RemoteTarget {
                action,
                workload: sandbox
                    .info()
                    .name()
                    .map_err(|error| self.connect_error(&error))?,
                resource: Some(sandbox.id().clone()),
            },
        )
        .await
        .map_err(|error| self.connect_error(&error))
    }

    async fn terminate_sandbox(
        &self,
        ctx: RpcCtx,
        request: SandboxRef,
        kill: bool,
    ) -> ConnectResult<Response<ExitReport>> {
        #[cfg(all(target_family = "wasm", not(feature = "cloudflare")))]
        let _ = &ctx;
        let id: crate::shared::ids::SandboxId = request.sandbox_id.parse().map_err(|_| {
            self.connect_error(
                &SandboxError::NotFound {
                    what: "sandbox".into(),
                }
                .into(),
            )
        })?;
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let history = if HistoryCall::from_rpc(&ctx)
            .map_err(|error| self.connect_error(&error))?
            .is_some()
        {
            let workload = match self.control.get(id.clone()).await {
                Ok(sandbox) => sandbox
                    .info()
                    .name()
                    .map_err(|error| self.connect_error(&error))?,
                #[cfg(all(feature = "cloudflare", target_family = "wasm"))]
                Err(_)
                    if kill
                        && ctx
                            .ctx
                            .get::<crate::shared::cloudflare::control::AcceptedKillCall>()
                            .is_some() =>
                {
                    None
                }
                Err(error) => return Err(self.connect_error(&error)),
            };
            self.begin_operation(
                &ctx,
                RemoteTarget {
                    action: if kill {
                        RemoteAction::Kill
                    } else {
                        RemoteAction::Stop
                    },
                    workload,
                    resource: Some(id.clone()),
                },
            )
            .await
            .map_err(|error| self.connect_error(&error))?
        } else {
            None
        };
        #[cfg(all(feature = "cloudflare", target_family = "wasm"))]
        if kill {
            if let Some(call) = ctx
                .ctx
                .get::<crate::shared::cloudflare::control::AcceptedKillCall>()
            {
                if let Some(report) = call
                    .terminate_pending(&id, &ctx)
                    .await
                    .map_err(|error| self.connect_error(&error))?
                {
                    if let Some(history) = history {
                        record_operation(&history, stopped(&id, &report))
                            .await
                            .map_err(|error| self.connect_error(&error))?;
                    }
                    return Ok(Response::new(report));
                }
            }
        }
        let result = if kill {
            self.control.kill(id.clone()).await
        } else {
            self.control.stop(id.clone()).await
        };
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        if let Some(history) = history {
            let outcome = match &result {
                Ok(report) => stopped(&id, report),
                Err(_) => RemoteOutcome::Unconfirmed,
            };
            record_operation(&history, outcome)
                .await
                .map_err(|error| self.connect_error(&error))?;
        }
        let report = result.map_err(|error| self.connect_error(&error))?;
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        if let Some((workloads, _)) = &self.workloads {
            workloads.forget(&id);
        }
        Ok(Response::new(report))
    }

    fn connect_error(&self, error: &ErrorTrace<SandboxError>) -> ErrorTrace<ConnectError> {
        ErrorTrace::new(
            error
                .current_context()
                .to_connect(self.limits.max_error_message),
        )
    }

    fn exec_caller(
        ctx: &RpcCtx,
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        workload_caller: Option<&crate::native::workload_receive::WorkloadCaller>,
    ) -> Option<super::BackgroundExecCaller> {
        if let Some(caller) = super::BackgroundExecCaller::from_rpc(ctx) {
            return Some(caller);
        }
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        {
            use crate::native::workload_receive::WorkloadCaller;
            let caller = WorkloadCaller::from_call(ctx, workload_caller).ok()?;
            serde_json::to_string(&caller)
                .ok()
                .map(super::BackgroundExecCaller::verified)
        }
        #[cfg(not(all(not(target_family = "wasm"), feature = "workload-delivery")))]
        None
    }

    async fn ready_sandbox(&self, sandbox_id: &str) -> ConnectResult<SandboxHandle> {
        let id = sandbox_id.parse().map_err(|_| {
            ErrorTrace::<ConnectError>::new(
                SandboxError::NotFound {
                    what: "sandbox".to_string(),
                }
                .to_connect(self.limits.max_error_message),
            )
        })?;
        let handle = self
            .control
            .get(id)
            .await
            .map_err(|error| self.connect_error(&error))?;
        if handle.info().state != crate::shared::control::SandboxState::Ready {
            return Err(ErrorTrace::new(
                SandboxError::SandboxStopped.to_connect(self.limits.max_error_message),
            ));
        }
        Ok(handle)
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
fn ensure_activation_request(ctx: &RpcCtx) -> ConnectResult<()> {
    if ctx.remaining_timeout().is_some_and(|time| time.is_zero()) {
        return Err(ConnectError::deadline_exceeded(
            "workload activation request deadline elapsed",
        )
        .into());
    }
    if ctx.is_canceled() {
        return Err(ConnectError::canceled("workload activation request cancelled").into());
    }
    Ok(())
}

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
type ActivationReply = Pin<
    Box<
        dyn FuturesStream<
                Item = ConnectResult<crate::shared::guest_deploy::WorkloadActivationEvent>,
            > + Send,
    >,
>;

/// One event of the create response stream.
type CreateStep = ConnectResult<CreateEvent>;

/// Turns the create progress stream into a stream of response events.
///
/// The parking adapter treats a raw `Stream::Pending` as a control state on a
/// driving stream, so it does not yield it. This adapter maps a progress point
/// and the one result to the same `Next` item, so every progress event reaches
/// the caller. It forwards `Wait` and the engine wake, so the adapter parks on
/// the wake. It holds the already-`Send` [`CreateStream`], so the response
/// stream is `Send` on the single-threaded wasm build too.
struct CreateSteps {
    inner: crate::shared::handles::CreateStream,
    max_error_message: usize,
}

impl CreateSteps {
    /// Maps one result to its response event.
    fn result_event(&self, result: SandboxResult<SandboxHandle>) -> CreateStep {
        match result {
            Ok(handle) => Ok(CreateEvent::Created(handle.info())),
            Err(error) => Err(ErrorTrace::new(
                error.current_context().to_connect(self.max_error_message),
            )),
        }
    }
}

#[cfg(not(target_family = "wasm"))]
#[derive(Clone)]
struct CreateLog {
    sink: crate::native::diagnostics::ServerLog,
    clock: Arc<dyn foundation_context::Clock>,
    start: foundation_compact::Instant,
    name: Option<crate::shared::ids::SlaveName>,
}

#[cfg(not(target_family = "wasm"))]
impl CreateLog {
    async fn event(
        &self,
        level: tracing::Level,
        stage: &'static str,
        detail: impl std::fmt::Display + Send,
    ) {
        let elapsed = self.clock.now().duration_since(self.start).as_millis();
        let name = self
            .name
            .as_ref()
            .map_or("-", crate::shared::ids::SlaveName::as_str);
        self.sink
            .event(
                level,
                stage,
                format!("name={name} elapsed_ms={elapsed} {detail}"),
            )
            .await;
    }

    async fn record_step(&self, step: &CreateStep) {
        match step {
            Ok(CreateEvent::Created(info)) => {
                self.event(
                    tracing::Level::DEBUG,
                    "create",
                    format!("guest {} ready on {}", info.id, info.driver),
                )
                .await;
            }
            Ok(CreateEvent::Progress(progress)) => {
                self.event(
                    tracing::Level::TRACE,
                    "create_driver",
                    format!("{progress:?}"),
                )
                .await;
            }
            Err(error) => {
                self.event(
                    tracing::Level::ERROR,
                    "create_driver",
                    format!("{:?}", error.current_context().code()),
                )
                .await;
            }
        }
    }
}

impl Iterator for CreateSteps {
    type Item = Stream<CreateStep, CreateStep>;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.inner.next()?;
        Some(match item {
            Stream::Pending(progress) => Stream::Next(Ok(CreateEvent::Progress(progress))),
            Stream::Next(result) => Stream::Next(self.result_event(result)),
            Stream::Wait => Stream::Wait,
            Stream::Ignore => Stream::Ignore,
            Stream::Init => Stream::Init,
            Stream::Delayed(delay) => Stream::Delayed(delay),
            Stream::Spread(items) => Stream::Spread(
                items
                    .into_iter()
                    .map(|item| match item {
                        StreamSpread::Done(result) => StreamSpread::Done(self.result_event(result)),
                        StreamSpread::Pending(progress) => {
                            StreamSpread::Pending(Ok(CreateEvent::Progress(progress)))
                        }
                    })
                    .collect(),
            ),
        })
    }
}

impl WakeableStream for CreateSteps {
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        self.inner.wake(cb)
    }

    fn wake_send(&mut self, cb: SendWakeCallback) -> WakeResult {
        self.inner.wake_send(cb)
    }

    fn announce(&mut self) {
        self.inner.announce();
    }

    fn drives_its_producer(&self) -> bool {
        self.inner.drives_its_producer()
    }

    fn can_make_progress(&self) -> bool {
        self.inner.can_make_progress()
    }
}

/// Reads the next create item, and runs the slave calls that the create task
/// asks for on this host coroutine.
///
/// The create task never awaits a slave promise. It asks the probe for each
/// call and waits on an in-process cell. This loop takes each request, runs it
/// here, and stores the answer. A request that the task made inside the last
/// stream poll leaves the probe ready, so the select never misses it.
async fn next_with_probe(
    parked: &mut foundation_core::valtron::StreamParkingFutureStream<CreateSteps>,
    probe: &dyn SlaveProbe,
) -> Option<Stream<CreateStep, CreateStep>> {
    loop {
        if let Some(request) = probe.take() {
            probe.complete(probe.run(request).await);
            continue;
        }
        let asked = probe.requested();
        match select(Box::pin(futures::StreamExt::next(parked)), asked).await {
            Either::Left((item, _asked)) => return item,
            Either::Right(((), _next)) => {}
        }
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
type WorkloadFetchResponse =
    Pin<Box<dyn FuturesStream<Item = ConnectResult<ContainerFetchEvent>> + Send + 'static>>;

type CreateResponse = Pin<Box<dyn FuturesStream<Item = ConnectResult<CreateEvent>> + Send>>;

fn with_create_heartbeats(
    ctx: RpcCtx,
    limits: &crate::shared::limits::SandboxLimits,
    stream: CreateResponse,
) -> CreateResponse {
    use crate::shared::driver::{CreatePhase, CreateProgress};
    let interval = limits.create_heartbeat_interval;
    let accepted = futures::stream::iter([Ok(CreateEvent::Progress(CreateProgress::Accepted))]);
    if interval.is_zero() {
        return Box::pin(accepted.chain(stream));
    }
    let Ok(timer) = ctx.ctx.try_timer() else {
        let error = SandboxError::HostNotConfigured.to_connect(limits.max_error_message);
        return Box::pin(accepted.chain(futures::stream::iter([Err(error.into())])));
    };
    let started = ctx.clock().now();
    let body = futures::stream::unfold(
        (ctx, timer, stream, CreatePhase::Accepted, started),
        move |(ctx, timer, mut stream, mut phase, mut since)| async move {
            let clock = ctx.clock();
            let heartbeat = timer.sleep_until(ctx.ctx.clone(), clock.now() + interval);
            let wait = select(heartbeat, Box::pin(ctx.cancelled()));
            let event = match select(Box::pin(stream.next()), wait).await {
                Either::Left((event, _)) => event?,
                Either::Right((Either::Left(_), _)) => {
                    let elapsed_ms = u64::try_from(clock.now().duration_since(since).as_millis())
                        .unwrap_or(u64::MAX);
                    Ok(CreateEvent::Progress(CreateProgress::Heartbeat {
                        phase,
                        elapsed_ms,
                    }))
                }
                Either::Right((Either::Right(_), _)) => return None,
            };
            if let Ok(CreateEvent::Progress(progress)) = &event {
                if let Some((next, _)) = progress.advancement() {
                    if next > phase {
                        phase = next;
                        since = clock.now();
                    }
                }
            }
            Some((event, (ctx, timer, stream, phase, since)))
        },
    );
    Box::pin(accepted.chain(body))
}

#[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
fn stopped(id: &crate::shared::ids::SandboxId, report: &ExitReport) -> RemoteOutcome {
    RemoteOutcome::Verified(Some(TaskEvidence::Stopped {
        id: id.clone(),
        code: report.substrate_exit_code,
        killed: report.killed,
    }))
}

#[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
async fn record_operation(
    operation: &TrackedOperation,
    outcome: RemoteOutcome,
) -> SandboxResult<()> {
    #[cfg(not(target_family = "wasm"))]
    return operation.record(outcome).await;
    #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
    foundation_compact::SendWrapper::new(operation.record(outcome)).await
}

#[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
fn observe_create(
    stream: impl FuturesStream<Item = ConnectResult<CreateEvent>> + Send,
    history: Option<TrackedOperation>,
    maximum: usize,
) -> impl FuturesStream<Item = ConnectResult<CreateEvent>> + Send {
    observe_operation(stream, history, maximum, |event| match event {
        CreateEvent::Created(info) => Some(match info.id.parse() {
            Ok(id) => RemoteOutcome::Verified(Some(TaskEvidence::Selected { id, address: None })),
            Err(_) => RemoteOutcome::Unconfirmed,
        }),
        CreateEvent::Progress(_) => None,
    })
}

#[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
fn observe_operation<T: Send>(
    stream: impl FuturesStream<Item = ConnectResult<T>> + Send,
    history: Option<TrackedOperation>,
    maximum: usize,
    observe: impl Fn(&T) -> Option<RemoteOutcome> + Clone + Send,
) -> impl FuturesStream<Item = ConnectResult<T>> + Send {
    futures::stream::unfold((Box::pin(stream), history), move |(mut stream, history)| {
        let observe = observe.clone();
        async move {
            let event = stream.next().await?;
            let outcome = match &event {
                Ok(event) => observe(event),
                Err(_) => Some(RemoteOutcome::Unconfirmed),
            };
            if let (Some(history), Some(outcome)) = (history.as_ref(), outcome) {
                if let Err(error) = record_operation(history, outcome).await {
                    return Some((
                        Err(error.current_context().to_connect(maximum).into()),
                        (stream, None),
                    ));
                }
                return Some((event, (stream, None)));
            }
            Some((event, (stream, history)))
        }
    })
}

impl ControlService {
    pub(crate) async fn prepare_create(
        &self,
        spec: crate::shared::spec::SandboxSpec,
        progress: Option<futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>>,
    ) -> ConnectResult<CreateResponse> {
        #[cfg(not(target_family = "wasm"))]
        let log = self.log.as_ref().map(|(sink, clock)| CreateLog {
            sink: sink.clone(),
            clock: Arc::clone(clock),
            start: clock.now(),
            name: spec.sandbox_name().ok().flatten(),
        });
        #[cfg(not(target_family = "wasm"))]
        if let Some(log) = &log {
            log.event(tracing::Level::DEBUG, "create", "accepted").await;
            let boot_ms = spec.limits.create_deadline().as_millis();
            let idle_ms = spec.limits.create_idle_timeout.as_millis();
            log.event(
                tracing::Level::TRACE,
                "create",
                format!("boot_budget_ms={boot_ms} idle_budget_ms={idle_ms}"),
            )
            .await;
        }
        // The response owns the preparation future. On a Durable Object that
        // future drives container and storage I/O on the request coroutine.
        let created = match progress {
            Some(progress) => {
                self.control
                    .create_on_host_with_progress(spec, progress)
                    .await
            }
            None => self.control.create_on_host(spec).await,
        };
        let created = match created {
            Ok(created) => created,
            Err(error) => {
                #[cfg(not(target_family = "wasm"))]
                if let Some(log) = &log {
                    log.event(
                        tracing::Level::ERROR,
                        "create_prepare",
                        error.current_context().variant_name(),
                    )
                    .await;
                }
                return Err(self.connect_error(&error));
            }
        };
        let steps = CreateSteps {
            inner: created.stream,
            max_error_message: self.limits.max_error_message,
        };
        let parked = foundation_core::valtron::StreamParkingFutureStream::new(steps);
        let probe = created.probe;
        let stream = futures::stream::unfold((parked, probe), move |(mut parked, probe)| {
            #[cfg(not(target_family = "wasm"))]
            let log = log.clone();
            async move {
                loop {
                    // The create task must not await a slave promise. It asks the
                    // probe for each `Info` and `Prepare` call; this host coroutine
                    // runs the call and hands the answer back. After an answer, the
                    // loop drives the create stream again, so the task reads it.
                    let item = match &probe {
                        Some(probe) => next_with_probe(&mut parked, probe.as_ref()).await,
                        None => futures::StreamExt::next(&mut parked).await,
                    };
                    match item {
                        Some(Stream::Next(event)) => {
                            #[cfg(not(target_family = "wasm"))]
                            if let Some(log) = &log {
                                log.record_step(&event).await;
                            }
                            return Some((event, (parked, probe)));
                        }
                        Some(_) => {}
                        None => return None,
                    }
                }
            }
        });
        Ok(Box::pin(stream))
    }
}

#[allow(
    clippy::unused_async_trait_impl,
    reason = "the service trait declares async methods; the bodies only await the control plane"
)]
impl SandboxService for ControlService {
    async fn probe(
        &self,
        _ctx: RpcCtx,
        _request: Request<Empty>,
    ) -> ConnectResult<Response<ProbeResponse>> {
        let reports = self
            .control
            .probe()
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(ProbeResponse {
            reports,
            host_identity: self.host_identity.clone(),
            personal_host: None,
            guest_arch: self.guest_arch,
            workload_capabilities:
                crate::shared::workload_capabilities::native_host_capabilities(),
        }))
    }

    async fn create(
        &self,
        ctx: RpcCtx,
        request: Request<CreateRequest>,
    ) -> ConnectResult<Pin<Box<dyn FuturesStream<Item = ConnectResult<CreateEvent>> + Send>>> {
        use futures::TryStreamExt;
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let history = self
            .begin_operation(
                &ctx,
                RemoteTarget {
                    action: RemoteAction::Create,
                    workload: request
                        .msg
                        .spec
                        .sandbox_name()
                        .map_err(|error| self.connect_error(&error))?,
                    resource: None,
                },
            )
            .await
            .map_err(|error| self.connect_error(&error))?;
        #[cfg(all(
            feature = "cloudflare",
            any(target_family = "wasm", feature = "testing")
        ))]
        if let Some(operation) = ctx
            .ctx
            .get::<crate::shared::cloudflare::control::AcceptedCreateCall>()
        {
            let started = operation
                .start(self.limits.clone(), request.msg.spec, &ctx)
                .await;
            #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
            if started.is_err() {
                if let Some(history) = &history {
                    record_operation(history, RemoteOutcome::Unconfirmed)
                        .await
                        .map_err(|error| self.connect_error(&error))?;
                }
            }
            started.map_err(|error| self.connect_error(&error))?;
            let observer = ctx.clone();
            let max_error = self.limits.max_error_message;
            let response = futures::stream::once(async move {
                operation
                    .observe(observer)
                    .await
                    .map(CreateEvent::Created)
                    .map_err(|error| error.current_context().to_connect(max_error).into())
            });
            #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
            let response = observe_create(response, history, self.limits.max_error_message);
            return Ok(with_create_heartbeats(
                ctx,
                &self.limits,
                Box::pin(response),
            ));
        }
        let service = self.clone();
        let (progress, events) = futures::channel::mpsc::channel(0);
        let prepare = futures::stream::once(async move {
            service
                .prepare_create(request.msg.spec, Some(progress))
                .await
        });
        let events = events.map(|progress| {
            let event = Ok(CreateEvent::Progress(progress));
            Ok(Box::pin(futures::stream::iter([event])) as CreateResponse)
        });
        let stream = futures::stream::select(events, prepare).try_flatten();
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let stream = observe_create(stream, history, self.limits.max_error_message);

        Ok(with_create_heartbeats(ctx, &self.limits, Box::pin(stream)))
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    async fn workload_preflight(
        &self,
        _ctx: RpcCtx,
        request: Request<crate::shared::guest_deploy::WorkloadRequirements>,
    ) -> ConnectResult<Response<crate::shared::guest_deploy::WorkloadPreflight>> {
        let (storage, host_ctx) = self
            .workloads
            .as_ref()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let arch = self
            .guest_arch
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        storage
            .preflight(host_ctx, self.control.as_ref(), arch, &request.msg)
            .await
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    async fn workload_upload(
        &self,
        _ctx: RpcCtx,
        requests: impl FuturesStream<Item = ConnectResult<crate::shared::guest_deploy::WorkloadUpload>>
            + Send,
    ) -> ConnectResult<Response<crate::shared::guest_deploy::WorkloadResult>> {
        use crate::shared::guest_deploy::WorkloadUpload;

        let (storage, host_ctx) = self
            .workloads
            .as_ref()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let arch = self
            .guest_arch
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let mut requests = Box::pin(requests);
        let Some(WorkloadUpload::Begin(begin)) = requests.next().await.transpose()? else {
            return Err(self.connect_error(
                &SandboxError::InvalidSpec {
                    field: "workload".to_string(),
                    reason: "send exactly one workload header before the archive".to_string(),
                }
                .into(),
            ));
        };
        storage
            .deploy(
                host_ctx,
                self.control.as_ref(),
                arch,
                begin,
                requests,
                &self.limits,
            )
            .await
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    async fn workload_stage(
        &self,
        ctx: RpcCtx,
        requests: impl FuturesStream<Item = ConnectResult<crate::shared::guest_deploy::WorkloadUpload>>
            + Send,
    ) -> ConnectResult<Response<crate::shared::guest_deploy::WorkloadReceipt>> {
        use super::history::{timestamp_ms, HistoryCall};
        use crate::native::workload_receive::WorkloadCaller;
        use crate::shared::guest_deploy::WorkloadUpload;
        use crate::shared::task_history::{TaskEvidence, TaskOperation, TaskState, TaskStep};

        let owner = WorkloadCaller::from_call(&ctx, self.workload_caller.as_ref())
            .map_err(|error| self.connect_error(&error))?;
        let (storage, host_ctx) = self
            .workloads
            .as_ref()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let arch = self
            .guest_arch
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let mut requests = Box::pin(requests);
        let Some(WorkloadUpload::Begin(begin)) = requests.next().await.transpose()? else {
            return Err(self.connect_error(
                &SandboxError::InvalidSpec {
                    field: "workload".to_string(),
                    reason: "send exactly one workload header before the archive".to_string(),
                }
                .into(),
            ));
        };
        let id = crate::native::workload_receive::PendingWorkloads::new_receipt_id(host_ctx)
            .map_err(|error| self.connect_error(&error))?;
        let call = HistoryCall::from_rpc(&ctx).map_err(|error| self.connect_error(&error))?;
        let history = if let Some(call) = call {
            let history = self
                .native_history(&ctx)
                .map_err(|error| self.connect_error(&error))?;
            history
                .update(&call.id, None, |record| {
                    record.confirm_call(
                        &call,
                        &[TaskOperation::Deploy, TaskOperation::Replace],
                        &begin.requirements.name,
                    )?;
                    record.reserve_receipt(
                        timestamp_ms(host_ctx),
                        TaskEvidence::NativeReceipt {
                            receipt: id.clone(),
                        },
                        call.metadata(),
                    )
                })
                .await
                .map_err(|error| self.connect_error(&error))?;
            Some((history, call))
        } else {
            None
        };
        let stage = storage
            .verify_upload(
                host_ctx,
                self.control.as_ref(),
                arch,
                &begin,
                requests,
                &self.limits,
            )
            .await
            .map_err(|error| self.connect_error(&error))?;
        let receipt = self
            .pending_workloads
            .issue(host_ctx, id, owner, begin, stage, &self.limits)
            .await
            .map_err(|error| self.connect_error(&error))?;
        if let Some((history, call)) = history {
            history
                .update(&call.id, None, |record| {
                    record.record(
                        timestamp_ms(host_ctx),
                        TaskStep::Stage,
                        TaskState::Waiting,
                        Some(TaskEvidence::NativeReceipt {
                            receipt: receipt.id.clone(),
                        }),
                        None,
                    )
                })
                .await
                .map_err(|error| self.connect_error(&error))?;
        }
        Ok(Response::new(receipt))
    }

    #[cfg(not(target_family = "wasm"))]
    async fn task_history_sync(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::task_history::TaskHistorySyncRequest>,
    ) -> ConnectResult<Response<crate::shared::task_history::TaskHistorySyncResponse>> {
        let history = self
            .native_history(&ctx)
            .map_err(|error| self.connect_error(&error))?;
        let result = history.sync(request.into_message()).await;
        result
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(not(target_family = "wasm"))]
    async fn task_history_list(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::task_history::TaskHistoryQuery>,
    ) -> ConnectResult<Response<crate::shared::task_history::TaskHistoryPage>> {
        let history = self
            .native_history(&ctx)
            .map_err(|error| self.connect_error(&error))?;
        let result = history.list(request.into_message()).await;
        result
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(not(target_family = "wasm"))]
    async fn task_history_recover(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::task_history::TaskHistoryRecoverRequest>,
    ) -> ConnectResult<Response<crate::shared::task_history::TaskHistorySnapshot>> {
        let history = self
            .native_history(&ctx)
            .map_err(|error| self.connect_error(&error))?;
        let result = {
            let input = request.into_message();
            let now = super::history::timestamp_ms(&ctx.ctx);
            history
                .update(&input.id, None, |row| row.recover(&input, now).cloned())
                .await
        };
        result
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(not(target_family = "wasm"))]
    async fn task_history_release(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::task_history::TaskHistoryReleaseRequest>,
    ) -> ConnectResult<Response<crate::shared::task_history::TaskHistorySnapshot>> {
        let history = self
            .native_history(&ctx)
            .map_err(|error| self.connect_error(&error))?;
        let result = {
            let input = request.into_message();
            let now = super::history::timestamp_ms(&ctx.ctx);
            history
                .update(&input.id, None, |row| row.release(&input, now).cloned())
                .await
        };
        result
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
    async fn image_build(
        &self,
        ctx: RpcCtx,
        requests: impl FuturesStream<Item = ConnectResult<crate::shared::rpc::image_build::ImageBuildUpload>>
            + Send,
    ) -> ConnectResult<Response<crate::shared::rpc::image_build::ImageBuildOperation>> {
        use crate::native::workload_receive::WorkloadCaller;
        use crate::shared::guest_deploy::WorkloadUpload;
        use crate::shared::rpc::image_build::ImageBuildUpload;
        let owner = WorkloadCaller::from_call(&ctx, self.workload_caller.as_ref())
            .map_err(|error| self.connect_error(&error))?;
        let (_, host) = self
            .workloads
            .as_ref()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let mut requests = Box::pin(requests);
        let Some(ImageBuildUpload::Begin(begin)) = requests.next().await.transpose()? else {
            return Err(ConnectError::new(
                foundation_connectrpc::Code::InvalidArgument,
                "send an image build header first",
            )
            .into());
        };
        let input = crate::native::images::build::admission::input_fingerprint(&begin.context)
            .map_err(|error| self.connect_error(&error))?;
        let history = self
            .begin_image_build_history(&ctx, &begin.operation, ImageBuildAction::Submit(&input))
            .await
            .map_err(|error| self.connect_error(&error))?;
        let body = requests.map(|frame| match frame? {
            ImageBuildUpload::Chunk(bytes) => Ok(WorkloadUpload::Chunk(bytes)),
            ImageBuildUpload::Begin(_) => Err(ConnectError::new(
                foundation_connectrpc::Code::InvalidArgument,
                "send exactly one image build header",
            )
            .into()),
        });
        let result = self
            .image_builds
            .accept(
                host.clone(),
                Arc::clone(&self.control),
                owner,
                begin,
                Box::pin(body),
                &self.limits,
            )
            .await;
        if let Some(history) = history {
            let event = result
                .as_ref()
                .ok()
                .map(|_| crate::shared::rpc::image_build::ImageBuildEvent::Running);
            history
                .observe(event.as_ref())
                .await
                .map_err(|error| self.connect_error(&error))?;
        }
        result
            .map(Response::new)
            .map_err(|error| self.connect_error(&error))
    }

    #[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
    async fn image_build_result(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::rpc::image_build::ImageBuildOperation>,
    ) -> ConnectResult<
        Pin<
            Box<
                dyn FuturesStream<
                        Item = ConnectResult<crate::shared::rpc::image_build::ImageBuildEvent>,
                    > + Send,
            >,
        >,
    > {
        use crate::native::workload_receive::WorkloadCaller;
        let owner = WorkloadCaller::from_call(&ctx, self.workload_caller.as_ref())
            .map_err(|error| self.connect_error(&error))?;
        let (_, host) = self
            .workloads
            .as_ref()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let history = self
            .begin_image_build_history(&ctx, &request.msg, ImageBuildAction::Read)
            .await
            .map_err(|error| self.connect_error(&error))?;
        let result = self
            .image_builds
            .status(
                host,
                &owner,
                &request.msg,
                history.as_ref().and_then(|history| history.input()),
                false,
            )
            .await;
        if result.is_err() {
            if let Some(history) = history.as_ref() {
                history
                    .observe(None)
                    .await
                    .map_err(|error| self.connect_error(&error))?;
            }
        }
        let (status, completion) = result.map_err(|error| self.connect_error(&error))?;
        let terminal = futures::stream::iter(completion).then(|done| async move {
            done.await.map_err(|_| {
                ConnectError::new(
                    foundation_connectrpc::Code::Unavailable,
                    "the image build task stopped",
                )
                .into()
            })
        });
        let history = history.map(Arc::new);
        let maximum = self.limits.max_error_message;
        let events = futures::stream::once(async move { Ok(status) })
            .chain(terminal)
            .then(move |item| {
                let history = history.clone();
                async move {
                    if let Some(history) = history {
                        history
                            .observe(item.as_ref().ok())
                            .await
                            .map_err(|error| error.current_context().to_connect(maximum))?;
                    }
                    item
                }
            });
        Ok(Box::pin(events))
    }

    #[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
    async fn image_build_cancel(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::rpc::image_build::ImageBuildOperation>,
    ) -> ConnectResult<Response<crate::shared::rpc::image_build::ImageBuildEvent>> {
        use crate::native::workload_receive::WorkloadCaller;
        let owner = WorkloadCaller::from_call(&ctx, self.workload_caller.as_ref())
            .map_err(|error| self.connect_error(&error))?;
        let (_, host) = self
            .workloads
            .as_ref()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let history = self
            .begin_image_build_history(&ctx, &request.msg, ImageBuildAction::Cancel)
            .await
            .map_err(|error| self.connect_error(&error))?;
        let result = self
            .image_builds
            .status(
                host,
                &owner,
                &request.msg,
                history.as_ref().and_then(|history| history.input()),
                true,
            )
            .await;
        if result.is_err() {
            if let Some(history) = history.as_ref() {
                history
                    .observe(None)
                    .await
                    .map_err(|error| self.connect_error(&error))?;
            }
        }
        let (status, completion) = result.map_err(|error| self.connect_error(&error))?;
        let result = match completion {
            Some(done) => done.await.map_err(|_| {
                ConnectError::new(
                    foundation_connectrpc::Code::Unavailable,
                    "the image build task stopped",
                )
            }),
            None => Ok(status),
        };
        if let Some(history) = history {
            history
                .observe(result.as_ref().ok())
                .await
                .map_err(|error| self.connect_error(&error))?;
        }
        result.map(Response::new).map_err(Into::into)
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    #[allow(
        clippy::too_many_lines,
        reason = "keep receipt ownership, activation and durable terminal status in one flow"
    )]
    async fn workload_activate(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::guest_deploy::WorkloadReceipt>,
    ) -> ConnectResult<ActivationReply> {
        use crate::native::workload_receive::{
            save_receipt_status, ActivationBudget, WorkloadCaller,
        };
        use crate::shared::guest_deploy::{WorkloadActivationEvent, WorkloadStatus};
        use futures::channel::mpsc;

        let owner = WorkloadCaller::from_call(&ctx, self.workload_caller.as_ref())
            .map_err(|error| self.connect_error(&error))?;
        let (storage, host_ctx) = self
            .workloads
            .clone()
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        let arch = self
            .guest_arch
            .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
        ensure_activation_request(&ctx)?;

        let receipt = request.msg;
        let history = self
            .activation_history(&ctx, &receipt)
            .await
            .map_err(|error| self.connect_error(&error))?;
        let (begin, stage, claim) = self
            .pending_workloads
            .claim(&host_ctx, &owner, &receipt)
            .map_err(|error| self.connect_error(&error))?;
        if let Some(history) = &history {
            history
                .begin(&begin.requirements.name)
                .await
                .map_err(|error| self.connect_error(&error))?;
        }
        save_receipt_status(
            &host_ctx,
            &receipt,
            owner.clone(),
            WorkloadStatus::Activating,
        )
        .await
        .map_err(|error| self.connect_error(&error))?;
        let status_ctx = host_ctx.clone();
        let control = Arc::clone(&self.control);
        let limits = self.limits.clone();
        let service = self.clone();
        let deadline = limits
            .create_timeout()
            .map(|duration| host_ctx.clock().now() + duration);
        let budget = ActivationBudget::new(deadline).with_receipt(receipt.clone());
        let execution_budget = budget.clone();
        let (send, progress) = mpsc::channel(0);
        let activation_limits = limits.clone();
        let activate = async move {
            storage
                .activate_verified(
                    &host_ctx,
                    control.as_ref(),
                    arch,
                    begin,
                    stage,
                    &activation_limits,
                    Some(send),
                    execution_budget,
                )
                .await
                .map(WorkloadActivationEvent::Ready)
                .map_err(|error| service.connect_error(&error))
        };
        let events = crate::native::workload_receive::activation_events(
            status_ctx.clone(),
            &limits,
            budget,
            progress,
            activate,
        );
        let status_service = self.clone();
        let events = events.then(move |event| {
            let _hold_claim = &claim;
            let ctx = status_ctx.clone();
            let receipt = receipt.clone();
            let owner = owner.clone();
            let service = status_service.clone();
            let history = history.clone();
            async move {
                let status = match &event {
                    Ok(WorkloadActivationEvent::Ready(result)) => {
                        WorkloadStatus::Ready(result.clone())
                    }
                    Err(_) => WorkloadStatus::Failed,
                    Ok(WorkloadActivationEvent::Progress(_)) => return event,
                };
                save_receipt_status(&ctx, &receipt, owner, status.clone())
                    .await
                    .map_err(|error| service.connect_error(&error))?;
                if let Some(history) = history {
                    history
                        .finish(&status)
                        .await
                        .map_err(|error| service.connect_error(&error))?;
                }
                event
            }
        });
        let observation = crate::native::workload_receive::observe_activation(events)
            .map_err(|error| self.connect_error(&error))?;
        Ok(Box::pin(observation))
    }

    async fn workload_status(
        &self,
        ctx: RpcCtx,
        request: Request<crate::shared::guest_deploy::WorkloadReceipt>,
    ) -> ConnectResult<Response<crate::shared::guest_deploy::WorkloadStatus>> {
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        {
            use super::history::{timestamp_ms, HistoryCall};
            use crate::native::workload_receive::WorkloadCaller;
            use crate::shared::guest_deploy::WorkloadStatus;

            let owner = WorkloadCaller::from_call(&ctx, self.workload_caller.as_ref())
                .map_err(|error| self.connect_error(&error))?;
            let (workloads, host_ctx) = self
                .workloads
                .as_ref()
                .ok_or_else(|| self.connect_error(&SandboxError::HostNotConfigured.into()))?;
            let status = self
                .pending_workloads
                .status(host_ctx, &owner, &request.msg, workloads)
                .await
                .map_err(|error| self.connect_error(&error))?;
            if let WorkloadStatus::Ready(result) = status {
                let id = result.id.to_string();
                let active = self
                    .control
                    .list()
                    .await
                    .map_err(|error| self.connect_error(&error))?
                    .iter()
                    .any(|sandbox| sandbox.id == id && sandbox.state == super::SandboxState::Ready);
                return Ok(Response::new(if active {
                    let call =
                        HistoryCall::from_rpc(&ctx).map_err(|error| self.connect_error(&error))?;
                    if let Some(call) = call {
                        self.native_history(&ctx)
                            .map_err(|error| self.connect_error(&error))?
                            .update(&call.id, None, |record| {
                                record.confirm_selection(
                                    &call,
                                    &request.msg.id,
                                    timestamp_ms(host_ctx),
                                    result.id.clone(),
                                    None,
                                )
                            })
                            .await
                            .map_err(|error| self.connect_error(&error))?;
                    }
                    WorkloadStatus::Ready(result)
                } else {
                    WorkloadStatus::Inactive(result)
                }));
            }
            Ok(Response::new(status))
        }
        #[cfg(not(all(not(target_family = "wasm"), feature = "workload-delivery")))]
        {
            let _ = (ctx, request);
            Err(ConnectError::new(
                foundation_connectrpc::Code::Unimplemented,
                "workload receipt status is unavailable",
            )
            .into())
        }
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn workload_fetch(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<crate::shared::container::PortRequest>>,
    ) -> impl std::future::Future<Output = ConnectResult<WorkloadFetchResponse>> + Send {
        self.fetch_workload_service(ctx, request)
    }

    async fn get(
        &self,
        _ctx: RpcCtx,
        request: Request<SandboxRef>,
    ) -> ConnectResult<Response<SandboxInfo>> {
        let handle = self.ready_sandbox(&request.msg.sandbox_id).await?;
        Ok(Response::new(handle.info()))
    }

    async fn list(
        &self,
        ctx: RpcCtx,
        _request: Request<Empty>,
    ) -> ConnectResult<Response<ListResponse>> {
        #[cfg(target_family = "wasm")]
        let _ = &ctx;
        #[cfg(not(target_family = "wasm"))]
        let history = self
            .begin_operation(
                &ctx,
                RemoteTarget {
                    action: RemoteAction::List,
                    workload: None,
                    resource: None,
                },
            )
            .await
            .map_err(|error| self.connect_error(&error))?;
        let result = self.control.list().await;
        #[cfg(not(target_family = "wasm"))]
        if let Some(history) = history {
            let outcome = match &result {
                Ok(entries) => RemoteOutcome::Verified(Some(TaskEvidence::Listed {
                    count: entries.len() as u64,
                })),
                Err(_) => RemoteOutcome::Unconfirmed,
            };
            history
                .record(outcome)
                .await
                .map_err(|error| self.connect_error(&error))?;
        }
        let sandboxes = result.map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(ListResponse { sandboxes }))
    }

    async fn stop(
        &self,
        ctx: RpcCtx,
        request: Request<SandboxRef>,
    ) -> ConnectResult<Response<ExitReport>> {
        self.terminate_sandbox(ctx, request.into_message(), false)
            .await
    }

    async fn kill(
        &self,
        ctx: RpcCtx,
        request: Request<SandboxRef>,
    ) -> ConnectResult<Response<ExitReport>> {
        self.terminate_sandbox(ctx, request.into_message(), true)
            .await
    }

    async fn exec(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<ExecRequest>>,
    ) -> ConnectResult<Pin<Box<dyn FuturesStream<Item = ConnectResult<ExecEventMsg>> + Send>>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let history = self
            .begin_scoped_operation(&ctx, RemoteAction::Exec, &sandbox)
            .await?;
        let calls = sandbox.calls();
        let stream = if request.msg.inner.background {
            let owner = Self::exec_caller(
                &ctx,
                #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
                self.workload_caller.as_ref(),
            )
            .ok_or_else(|| self.connect_error(&SandboxError::Unauthorized.into()))?;
            calls.exec_owned(request.msg.inner, owner).await
        } else {
            calls.exec(request.msg.inner).await
        }
        .map_err(|error| self.connect_error(&error))?;
        let limits = self.limits.clone();
        let mapped = stream.map(move |item| {
            item.map_err(|error| {
                ErrorTrace::new(error.current_context().to_connect(limits.max_error_message))
            })
        });
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let mapped =
            observe_operation(
                mapped,
                history,
                limits.max_error_message,
                |event| match event.event {
                    crate::shared::rpc::messages::ExecEventKind::Exit { code, signal } => {
                        Some(RemoteOutcome::Verified(Some(TaskEvidence::ExecExit {
                            code,
                            signal,
                            timed_out: false,
                        })))
                    }
                    _ => None,
                },
            );
        Ok(Box::pin(mapped))
    }

    async fn exec_result(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<crate::shared::rpc::messages::ExecResultRequest>>,
    ) -> ConnectResult<
        Pin<
            Box<
                dyn FuturesStream<
                        Item = ConnectResult<crate::shared::rpc::messages::ExecResultEvent>,
                    > + Send,
            >,
        >,
    > {
        let owner = Self::exec_caller(
            &ctx,
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            self.workload_caller.as_ref(),
        )
        .ok_or_else(|| self.connect_error(&SandboxError::Unauthorized.into()))?;
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let history = self
            .begin_scoped_operation(&ctx, RemoteAction::ExecResult, &sandbox)
            .await?;
        let stream = sandbox
            .calls()
            .exec_result_owned(request.msg.inner, owner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        let limits = self.limits.clone();
        let mapped = stream.map(move |item| {
            item.map_err(|error| {
                ErrorTrace::new(error.current_context().to_connect(limits.max_error_message))
            })
        });
        #[cfg(any(not(target_family = "wasm"), feature = "cloudflare"))]
        let mapped = observe_operation(mapped, history, limits.max_error_message, |event| {
            use crate::shared::rpc::messages::ExecResultEvent;
            match event {
                ExecResultEvent::Finished {
                    code,
                    signal,
                    timed_out,
                    ..
                } => Some(RemoteOutcome::Verified(Some(TaskEvidence::ExecExit {
                    code: *code,
                    signal: *signal,
                    timed_out: *timed_out,
                }))),
                ExecResultEvent::Running | ExecResultEvent::Expired => {
                    Some(RemoteOutcome::Verified(None))
                }
                _ => None,
            }
        });
        Ok(Box::pin(mapped))
    }

    async fn exec_input(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<ExecInputRequest>>,
    ) -> ConnectResult<Response<ExecInputResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let calls = sandbox.calls();
        let answer = match Self::exec_caller(
            &ctx,
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            self.workload_caller.as_ref(),
        ) {
            Some(owner) => calls.exec_input_owned(request.msg.inner, owner).await,
            None => calls.exec_input(request.msg.inner).await,
        }
        .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn exec_signal(
        &self,
        ctx: RpcCtx,
        request: Request<Scoped<ExecSignalRequest>>,
    ) -> ConnectResult<Response<Empty>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let calls = sandbox.calls();
        match Self::exec_caller(
            &ctx,
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            self.workload_caller.as_ref(),
        ) {
            Some(owner) => calls.exec_signal_owned(request.msg.inner, owner).await,
            None => calls.exec_signal(request.msg.inner).await,
        }
        .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(Empty {}))
    }

    async fn file_write_begin(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<FileWriteBeginRequest>>,
    ) -> ConnectResult<Response<FileWriteBeginResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let answer = sandbox
            .calls()
            .file_write_begin(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn file_write_chunk(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<FileWriteChunkRequest>>,
    ) -> ConnectResult<Response<FileWriteChunkResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let answer = sandbox
            .calls()
            .file_write_chunk(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn file_write_commit(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<FileWriteCommitRequest>>,
    ) -> ConnectResult<Response<FileWriteCommitResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let answer = sandbox
            .calls()
            .file_write_commit(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn file_write_abort(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<FileWriteAbortRequest>>,
    ) -> ConnectResult<Response<Empty>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        sandbox
            .calls()
            .file_write_abort(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(Empty {}))
    }

    async fn file_read(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<FileReadRequest>>,
    ) -> ConnectResult<Pin<Box<dyn FuturesStream<Item = ConnectResult<FileChunk>> + Send>>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let stream = sandbox
            .calls()
            .file_read(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        let limits = self.limits.clone();
        let mapped = stream.map(move |item| {
            item.map_err(|error| {
                ErrorTrace::new(error.current_context().to_connect(limits.max_error_message))
            })
        });
        Ok(Box::pin(mapped))
    }

    async fn unpack_begin(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<UnpackBeginRequest>>,
    ) -> ConnectResult<Response<UnpackBeginResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let answer = sandbox
            .calls()
            .unpack_begin(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn unpack_chunk(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<UnpackChunkRequest>>,
    ) -> ConnectResult<Response<UnpackChunkResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let answer = sandbox
            .calls()
            .unpack_chunk(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn unpack_commit(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<UnpackCommitRequest>>,
    ) -> ConnectResult<Response<UnpackCommitResponse>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        let answer = sandbox
            .calls()
            .unpack_commit(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(answer))
    }

    async fn unpack_abort(
        &self,
        _ctx: RpcCtx,
        request: Request<Scoped<UnpackAbortRequest>>,
    ) -> ConnectResult<Response<Empty>> {
        let sandbox = self.ready_sandbox(&request.msg.sandbox_id).await?;
        sandbox
            .calls()
            .unpack_abort(request.msg.inner)
            .await
            .map_err(|error| self.connect_error(&error))?;
        Ok(Response::new(Empty {}))
    }
}

/// `SandboxProvider` on a transport to a `SandboxService`.
pub struct SandboxRpcClient {
    ctx: Ctx,
    transport: Arc<dyn Transport>,
    client: Arc<SandboxServiceClient>,
    limits: crate::shared::limits::SandboxLimits,
    authority: String,
    #[cfg(all(
        unix,
        feature = "deploy-cloudflare-cli",
        feature = "images",
        feature = "workload-delivery"
    ))]
    token: Option<Secret>,
    /// Runs the exec input and timeout futures on the host coroutine when this
    /// client hands out a remote handle (#1404).
    host_spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
}

impl SandboxRpcClient {
    /// A client over a transport to a control plane.
    ///
    /// # Panics
    /// When the JSON client cannot be built. The options are fixed and valid,
    /// so this is a programming error and not a run-time failure.
    #[must_use]
    pub fn new(
        ctx: Ctx,
        transport: Arc<dyn Transport>,
        limits: crate::shared::limits::SandboxLimits,
    ) -> Self {
        Self::with_authority(ctx, transport, limits, CONTROL_AUTHORITY)
    }

    /// A client over a transport, with the authority that the request line
    /// carries.
    ///
    /// A Unix domain socket and a resolved TCP address ignore the authority; a
    /// base `http://` or `https://` address needs it (`SandboxRpcClient::
    /// connect` on an [`ConnectAddr::Url`](crate::native::connect::ConnectAddr)).
    ///
    /// # Panics
    /// When the JSON client cannot be built. The options are fixed and valid,
    /// so this is a programming error and not a run-time failure.
    #[must_use]
    pub fn with_authority(
        ctx: Ctx,
        transport: Arc<dyn Transport>,
        limits: crate::shared::limits::SandboxLimits,
        authority: &str,
    ) -> Self {
        let client = SandboxServiceClient::new(
            Arc::clone(&transport),
            authority,
            Self::client_options(&ctx),
        )
        .expect("the JSON SandboxService client builds");
        Self {
            ctx,
            transport,
            client: Arc::new(client),
            limits,
            authority: authority.to_string(),
            #[cfg(all(
                unix,
                feature = "deploy-cloudflare-cli",
                feature = "images",
                feature = "workload-delivery"
            ))]
            token: None,
            host_spawn: None,
        }
    }

    /// Give a verified operation the same transport and authorization.
    #[cfg(all(
        unix,
        feature = "deploy-cloudflare-cli",
        feature = "images",
        feature = "workload-delivery"
    ))]
    pub(crate) fn with_task_context(&self, ctx: Ctx) -> Self {
        let client = Self::with_authority(
            ctx,
            self.transport.clone(),
            self.limits.clone(),
            &self.authority,
        )
        .with_host_spawn(self.host_spawn.clone());
        match self.token.as_ref() {
            Some(token) => client.with_token(token.clone()),
            None => client,
        }
    }

    /// The same client, with the host spawner for the handles it returns.
    #[must_use]
    pub fn with_host_spawn(
        mut self,
        spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    ) -> Self {
        self.host_spawn = spawn;
        self
    }

    /// The same client, with the token on every request.
    ///
    /// # Panics
    /// When the JSON client cannot be built. The options are fixed and valid,
    /// so this is a programming error and not a run-time failure.
    #[must_use]
    #[allow(
        clippy::needless_pass_by_value,
        reason = "the API takes ownership of the secret"
    )]
    pub fn with_token(self, token: Secret) -> Self {
        let header = foundation_auth::server_credential::bearer_header(&token);
        let client = SandboxServiceClient::new(
            Arc::clone(&self.transport),
            &self.authority,
            Self::client_options(&self.ctx).with_header("AUTHORIZATION".to_string(), header),
        )
        .expect("the JSON SandboxService client builds");
        Self {
            ctx: self.ctx,
            transport: self.transport,
            client: Arc::new(client),
            limits: self.limits,
            authority: self.authority,
            #[cfg(all(
                unix,
                feature = "deploy-cloudflare-cli",
                feature = "images",
                feature = "workload-delivery"
            ))]
            token: Some(token),
            host_spawn: self.host_spawn,
        }
    }

    /// Read the status of a receipt issued to this authenticated client.
    ///
    /// # Errors
    /// Returns an error for an unknown receipt, a foreign owner, or an unavailable host.
    pub async fn workload_status(
        &self,
        receipt: crate::shared::guest_deploy::WorkloadReceipt,
    ) -> SandboxResult<crate::shared::guest_deploy::WorkloadStatus> {
        self.client
            .workload_status(self.rpc_ctx(self.limits.rpc_timeout), Request::new(receipt))
            .await
            .map(|response| response.msg)
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    fn client_options(ctx: &Ctx) -> ClientOptions {
        use crate::shared::task_history::{TaskClaim, TaskId, TASK_CLAIM_HEADER, TASK_ID_HEADER};

        let options = ClientOptions::new().with_codec("json");
        let options = match ctx.get::<TaskId>() {
            Some(task) => options.with_header(TASK_ID_HEADER.to_string(), task.to_string()),
            None => options,
        };
        match ctx.get::<TaskClaim>() {
            Some(claim) => options.with_header(TASK_CLAIM_HEADER.to_string(), claim.0.to_string()),
            None => options,
        }
    }

    fn rpc_ctx(&self, timeout: Duration) -> RpcCtx {
        RpcCtx::client(self.ctx.clone()).with_deadline(timeout)
    }

    /// Read the authenticated control plane identity and available drivers.
    ///
    /// # Errors
    /// Returns the transport or control plane error.
    pub async fn probe_info(&self) -> SandboxResult<ProbeResponse> {
        let rpc_ctx = self.rpc_ctx(self.limits.rpc_timeout);
        self.client
            .probe(rpc_ctx, Request::new(Empty {}))
            .await
            .map(|response| response.msg)
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    /// Submit the complete image context for service-owned execution.
    /// # Errors
    /// Returns the upload, authentication or admission error.
    pub async fn submit_image_build(
        &self,
        upload: impl FuturesStream<Item = crate::shared::rpc::image_build::ImageBuildUpload>
            + Send
            + 'static,
        timeout_seconds: Option<u64>,
    ) -> SandboxResult<crate::shared::rpc::image_build::ImageBuildOperation> {
        let ctx = RpcCtx::client(self.ctx.clone());
        let ctx = if let Some(seconds) = timeout_seconds {
            ctx.with_deadline(Duration::new(seconds, 0))
        } else {
            ctx
        };
        Box::pin(self.client.image_build(ctx, upload))
            .await
            .map(|reply| reply.msg)
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    /// Read the current state and final result of an accepted build.
    /// # Errors
    /// Returns the transport or service error.
    pub async fn read_image_build(
        &self,
        operation: crate::shared::rpc::image_build::ImageBuildOperation,
        timeout: Option<Duration>,
    ) -> SandboxResult<ServerStream<crate::shared::rpc::image_build::ImageBuildEvent>> {
        let ctx = RpcCtx::client(self.ctx.clone());
        let ctx = if let Some(timeout) = timeout {
            ctx.with_deadline(timeout)
        } else {
            ctx
        };
        self.client
            .image_build_result(ctx, Request::new(operation))
            .await
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    /// Stop an accepted build owned by the authenticated caller.
    /// # Errors
    /// Returns the transport or service error.
    pub async fn cancel_image_build(
        &self,
        operation: crate::shared::rpc::image_build::ImageBuildOperation,
    ) -> SandboxResult<crate::shared::rpc::image_build::ImageBuildEvent> {
        self.client
            .image_build_cancel(
                self.rpc_ctx(self.limits.rpc_timeout),
                Request::new(operation),
            )
            .await
            .map(|reply| reply.msg)
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    fn remote_create(&self, spec: crate::shared::spec::SandboxSpec) -> CreateStreamState {
        CreateStreamState {
            ctx: self.ctx.clone(),
            client: Arc::clone(&self.client),
            limits: self.limits.clone(),
            spec,
            host_spawn: self.host_spawn.clone(),
            state: Some(RemoteCreateState::Open),
            cancel: foundation_connectrpc::CancelSignal::new(),
        }
    }
}

/// One step of the remote create stream.
enum RemoteCreateState {
    /// The task opens the `Create` stream.
    Open,
    /// The task reads the stream of the server.
    Stream {
        stream: Box<ServerStream<CreateEvent>>,
        watch: super::create_watch::CreateWatch,
    },
    /// The task is done.
    Done,
}

/// One run of the remote create story.
pub struct CreateStreamState {
    ctx: Ctx,
    client: Arc<SandboxServiceClient>,
    limits: crate::shared::limits::SandboxLimits,
    spec: crate::shared::spec::SandboxSpec,
    /// Runs the exec input and timeout futures of a returned handle on the
    /// host coroutine (#1404).
    host_spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    state: Option<RemoteCreateState>,
    cancel: foundation_connectrpc::CancelSignal,
}

#[task]
async fn remote_create(
    ctx: Ctx,
    state: CreateStreamState,
) -> Option<(
    CreateStreamState,
    TaskStatus<SandboxResult<SandboxHandle>, crate::shared::driver::CreateProgress>,
)> {
    let mut task = state;
    drop(ctx);
    let ctx = task.ctx.clone();
    let step = task.state.take()?;
    match step {
        RemoteCreateState::Open => {
            let request = CreateRequest {
                spec: task.spec.clone(),
            };
            let mut rpc_ctx = RpcCtx::client(ctx).with_cancellation(task.cancel.clone());
            if let Some(timeout) = task.limits.create_timeout() {
                rpc_ctx = rpc_ctx.with_deadline(timeout);
            }
            match task.client.create(rpc_ctx, Request::new(request)).await {
                Ok(stream) => {
                    let watch = super::create_watch::CreateWatch::new(task.ctx.clock().now());
                    Some((
                        task.next(RemoteCreateState::Stream {
                            stream: Box::new(stream),
                            watch,
                        }),
                        TaskStatus::Ignore,
                    ))
                }
                Err(error) => Some((
                    task.next(RemoteCreateState::Done),
                    TaskStatus::Ready(Err(
                        SandboxError::from_connect(error.current_context()).into()
                    )),
                )),
            }
        }
        RemoteCreateState::Stream {
            mut stream,
            mut watch,
        } => {
            let name = task.spec.sandbox_name().ok().flatten();
            let name = name.as_ref().map_or("<unnamed>", |name| name.as_str());
            match watch
                .receive(&task.ctx, &task.limits, name, &mut stream)
                .await
            {
                Ok(Some(CreateEvent::Progress(progress))) => Some((
                    task.next(RemoteCreateState::Stream { stream, watch }),
                    TaskStatus::Pending(progress),
                )),
                Ok(Some(CreateEvent::Created(info))) => {
                    let result = SandboxRpcClient::handle_with(
                        task.ctx.clone(),
                        Arc::clone(&task.client),
                        task.limits.clone(),
                        info,
                        task.host_spawn.clone(),
                    );
                    Some((
                        task.next(RemoteCreateState::Done),
                        TaskStatus::Ready(result),
                    ))
                }
                Ok(None) => Some((
                    task.next(RemoteCreateState::Done),
                    TaskStatus::Ready(Err(SandboxError::StreamLost.into())),
                )),
                Err(error) => Some((
                    task.next(RemoteCreateState::Done),
                    TaskStatus::Ready(Err(error)),
                )),
            }
        }
        RemoteCreateState::Done => None,
    }
}

impl CreateStreamState {
    fn next(mut self, state: RemoteCreateState) -> Self {
        self.state = Some(state);
        self
    }
}

impl SandboxRpcClient {
    fn handle_with(
        ctx: Ctx,
        client: Arc<SandboxServiceClient>,
        limits: crate::shared::limits::SandboxLimits,
        info: SandboxInfo,
        host_spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    ) -> SandboxResult<SandboxHandle> {
        let id = info.id.parse().map_err(|_| SandboxError::NotFound {
            what: "sandbox".to_string(),
        })?;
        let calls = Arc::new(ScopedCalls::with_client(
            ctx.clone(),
            client,
            info.id.clone(),
            limits.clone(),
        ));
        let ops: Arc<dyn crate::shared::control::SandboxOps> =
            Arc::new(RemoteSandboxOps::new(info, calls, ctx, limits).with_host_spawn(host_spawn));
        Ok(SandboxHandle::new(id, ops))
    }
}

impl crate::shared::control::SandboxProvider for SandboxRpcClient {
    fn probe(&self) -> BoxFuture<'_, SandboxResult<Vec<crate::shared::driver::HostReport>>> {
        send_box(async move { self.probe_info().await.map(|probe| probe.reports) })
    }

    fn create(
        &self,
        spec: crate::shared::spec::SandboxSpec,
    ) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
        let stream = self.create_with_progress(spec);
        send_box(stream.finish(|_| {}))
    }

    fn create_with_progress(
        &self,
        spec: crate::shared::spec::SandboxSpec,
    ) -> crate::shared::handles::CreateStream {
        let task = self.remote_create(spec);
        let cancel = task.cancel.clone();
        match foundation_core::valtron::execute(remote_create::new(task), None) {
            Ok(iterator) => crate::shared::handles::CreateStream::new(
                Box::new(foundation_compact::SendWrapper::new(iterator)),
                Some(Box::new(move || cancel.cancel())),
            ),
            Err(error) => {
                let item: Stream<
                    SandboxResult<SandboxHandle>,
                    crate::shared::driver::CreateProgress,
                > = Stream::Next(Err(SandboxError::Io {
                    op: "create".to_string(),
                    message: error.to_string(),
                }
                .into()));
                crate::shared::handles::CreateStream::new(
                    Box::new(crate::shared::handles::NoWake::new(std::iter::once(item))),
                    None,
                )
            }
        }
    }

    fn workload_preflight(
        &self,
        requirements: crate::shared::guest_deploy::WorkloadRequirements,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadPreflight>> {
        send_box(async move {
            self.client
                .workload_preflight(
                    self.rpc_ctx(self.limits.rpc_timeout),
                    Request::new(requirements),
                )
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn workload_upload(
        &self,
        upload: crate::shared::guest_deploy::WorkloadStream,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadResult>> {
        send_box(async move {
            self.client
                .workload_upload(RpcCtx::client(self.ctx.clone()), upload)
                .await
                .map(|response| {
                    let mut receipt = response.msg;
                    if let Some(path) = &mut receipt.service_address {
                        if path.starts_with('/') {
                            *path = format!("{}{path}", self.authority.trim_end_matches('/'));
                        }
                    }
                    receipt
                })
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn workload_stage(
        &self,
        upload: crate::shared::guest_deploy::WorkloadStream,
        timeout: Option<Duration>,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadReceipt>> {
        send_box(async move {
            let ctx = RpcCtx::client(self.ctx.clone());
            let ctx = if let Some(timeout) = timeout {
                ctx.with_deadline(timeout)
            } else {
                ctx
            };
            self.client
                .workload_stage(ctx, upload)
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    #[cfg(not(target_family = "wasm"))]
    fn workload_activate(
        &self,
        receipt: crate::shared::guest_deploy::WorkloadReceipt,
        timeout: Option<Duration>,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadActivationStream>> {
        use crate::shared::guest_deploy::{WorkloadActivationEvent, WorkloadActivationStream};
        send_box(async move {
            let ctx = RpcCtx::client(self.ctx.clone());
            let ctx = if let Some(timeout) = timeout {
                ctx.with_deadline(timeout)
            } else {
                ctx
            };
            let stream = self
                .client
                .workload_activate(ctx, Request::new(receipt))
                .await
                .map_err(|error| SandboxError::from_connect(error.current_context()))?;
            let authority = self.authority.clone();
            let stream = futures::stream::unfold(stream, move |mut stream| {
                let authority = authority.clone();
                async move {
                    let event = match stream.receive().await {
                        Ok(Some(WorkloadActivationEvent::Ready(mut result))) => {
                            if let Some(path) = &mut result.service_address {
                                if path.starts_with('/') {
                                    *path = format!("{}{path}", authority.trim_end_matches('/'));
                                }
                            }
                            Ok(WorkloadActivationEvent::Ready(result))
                        }
                        Ok(Some(event)) => Ok(event),
                        Ok(None) => return None,
                        Err(error) => {
                            Err(SandboxError::from_connect(error.current_context()).into())
                        }
                    };
                    Some((event, stream))
                }
            });
            Ok(Box::pin(stream) as WorkloadActivationStream)
        })
    }

    #[cfg(not(target_family = "wasm"))]
    fn workload_status(
        &self,
        receipt: crate::shared::guest_deploy::WorkloadReceipt,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadStatus>> {
        send_box(SandboxRpcClient::workload_status(self, receipt))
    }

    fn worker_cleanup_claim(
        &self,
        request: crate::shared::worker_workload::WorkerCleanupRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::worker_workload::WorkerCleanupBatch>> {
        send_box(async move {
            self.client
                .worker_cleanup_claim(self.rpc_ctx(self.limits.rpc_timeout), Request::new(request))
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn worker_cleanup_ack(
        &self,
        ack: crate::shared::worker_workload::WorkerCleanupAck,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        send_box(async move {
            self.client
                .worker_cleanup_ack(self.rpc_ctx(self.limits.rpc_timeout), Request::new(ack))
                .await
                .map(|_| ())
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn task_history_sync(
        &self,
        request: crate::shared::task_history::TaskHistorySyncRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistorySyncResponse>> {
        send_box(async move {
            self.client
                .task_history_sync(self.rpc_ctx(self.limits.rpc_timeout), Request::new(request))
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn task_history_list(
        &self,
        request: crate::shared::task_history::TaskHistoryQuery,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistoryPage>> {
        send_box(async move {
            self.client
                .task_history_list(self.rpc_ctx(self.limits.rpc_timeout), Request::new(request))
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn task_history_recover(
        &self,
        request: crate::shared::task_history::TaskHistoryRecoverRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistorySnapshot>> {
        send_box(async move {
            self.client
                .task_history_recover(self.rpc_ctx(self.limits.rpc_timeout), Request::new(request))
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn task_history_release(
        &self,
        request: crate::shared::task_history::TaskHistoryReleaseRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistorySnapshot>> {
        send_box(async move {
            self.client
                .task_history_release(self.rpc_ctx(self.limits.rpc_timeout), Request::new(request))
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn workload_fetch(
        &self,
        id: crate::shared::ids::SandboxId,
        request: crate::shared::container::PortRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::container::PortResponse>> {
        send_box(async move {
            let scoped = Scoped {
                sandbox_id: id.to_string(),
                inner: request,
            };
            let mut stream = self
                .client
                .workload_fetch(RpcCtx::client(self.ctx.clone()), Request::new(scoped))
                .await
                .map_err(|error| SandboxError::from_connect(error.current_context()))?;
            let Some(ContainerFetchEvent::Head { status, headers }) = stream
                .receive()
                .await
                .map_err(|error| SandboxError::from_connect(error.current_context()))?
            else {
                return Err(SandboxError::StreamLost.into());
            };
            #[cfg(target_family = "wasm")]
            let stream = foundation_compact::SendWrapper::new(stream);
            let body = futures::stream::unfold(Some(stream), |stream| {
                send_box(async move {
                    let mut stream = stream?;
                    match stream.receive().await {
                        Ok(Some(ContainerFetchEvent::Chunk { data })) => {
                            Some((Ok(data), Some(stream)))
                        }
                        Ok(Some(ContainerFetchEvent::Head { .. })) => {
                            Some((Err(SandboxError::StreamLost.into()), None))
                        }
                        Ok(None) => None,
                        Err(error) => Some((
                            Err(SandboxError::from_connect(error.current_context()).into()),
                            None,
                        )),
                    }
                })
            });
            Ok(crate::shared::container::PortResponse {
                status,
                headers,
                body: Box::pin(body),
            })
        })
    }

    fn get(
        &self,
        id: crate::shared::ids::SandboxId,
    ) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
        let client = Arc::clone(&self.client);
        let ctx = self.ctx.clone();
        let limits = self.limits.clone();
        let spawn = self.host_spawn.clone();
        let rpc_ctx = self.rpc_ctx(self.limits.rpc_timeout);
        let sandbox_id = id.to_string();
        send_box(async move {
            let info = client
                .get(rpc_ctx, Request::new(SandboxRef { sandbox_id }))
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()))?;
            SandboxRpcClient::handle_with(ctx, client, limits, info, spawn)
        })
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<SandboxInfo>>> {
        let client = Arc::clone(&self.client);
        let rpc_ctx = self.rpc_ctx(self.limits.rpc_timeout);
        send_box(async move {
            client
                .list(rpc_ctx, Request::new(Empty {}))
                .await
                .map(|response| response.msg.sandboxes)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn stop(&self, id: crate::shared::ids::SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        let client = Arc::clone(&self.client);
        let rpc_ctx = self.rpc_ctx(self.limits.rpc_timeout);
        send_box(async move {
            client
                .stop(
                    rpc_ctx,
                    Request::new(SandboxRef {
                        sandbox_id: id.to_string(),
                    }),
                )
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }

    fn kill(&self, id: crate::shared::ids::SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        let client = Arc::clone(&self.client);
        let rpc_ctx = self.rpc_ctx(self.limits.rpc_timeout);
        send_box(async move {
            client
                .kill(
                    rpc_ctx,
                    Request::new(SandboxRef {
                        sandbox_id: id.to_string(),
                    }),
                )
                .await
                .map(|response| response.msg)
                .map_err(|error| SandboxError::from_connect(error.current_context()).into())
        })
    }
}
