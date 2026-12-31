//! The create task: driver choice, launch, the slave readiness wait and the
//! `Prepare` call.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Ctx;
use foundation_core::valtron::{task, Stream, StreamIteratorExt, TaskStatus};
use foundation_errstacks::ErrorTrace;
use futures::future::{select, select_all, Either};

use crate::shared::control::handle::LocalSandboxOps;
use crate::shared::control::manager::{apply_default_limits, choose_launch_driver, Inner};
use crate::shared::control::probe::{ProbeCall, SlaveProbe, Waited};
use crate::shared::control::record::{created_unix_ms, lifetime_deadline, SandboxRecord};
use crate::shared::control::slave_client::SlaveClient;
use crate::shared::control::stop::{kill_record, spawn_detached, start_watcher};
use crate::shared::control::{wait_until, SandboxState};
use crate::shared::control::{SandboxHandle, SandboxIdPolicy};
use crate::shared::driver::{
    CreateProgress, LaunchStream, SandboxDriver, SlaveEndpoint, SubstrateHandle,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::{CreateStream, ExecFileCalls};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::images::{apply_manifest, check_arch};
use crate::shared::limits::SandboxLimits;
use crate::shared::release_name::ReleaseGuestName;
use crate::shared::rpc::messages::{PrepareRequest, SlaveInfo, SlaveLimits};
use crate::shared::spec::{GuestMount, NetworkMode, RootFs, RootSetup, SandboxSpec};
use crate::shared::BoxFuture;

/// One step of the create task.
pub enum CreateState {
    /// The task chooses the driver, the identifier and the deadline.
    Choose,
    /// The task reads the launch stream of the driver.
    Launch {
        /// The sandbox identifier.
        id: SandboxId,
        /// The spec, with the manager defaults.
        spec: SandboxSpec,
        /// The progress stream of the driver.
        launch: LaunchStream,
        /// The one deadline of the whole create.
        deadline: Instant,
    },
    /// The task calls `Info` until the slave answers.
    AwaitSlave {
        /// The sandbox identifier.
        id: SandboxId,
        /// The spec, with the manager defaults.
        spec: SandboxSpec,
        /// What the driver started.
        substrate: SubstrateParts,
        /// The typed slave client.
        client: Arc<SlaveClient>,
        /// The one deadline of the whole create.
        deadline: Instant,
        /// How many `Info` attempts already failed.
        attempt: u32,
        /// How many early exits already restarted the substrate.
        restarts: u32,
    },
    /// The task calls `Prepare`.
    Prepare {
        /// The sandbox identifier.
        id: SandboxId,
        /// The spec, with the manager defaults.
        spec: SandboxSpec,
        /// The handle of the substrate.
        substrate: Arc<dyn SubstrateHandle>,
        /// The root that the driver asked the slave to prepare.
        root: RootSetup,
        /// The mounts that the driver asked the slave to prepare.
        mounts: Vec<GuestMount>,
        /// The typed slave client.
        client: Arc<SlaveClient>,
        /// What the slave answered in `Info`.
        info: SlaveInfo,
        /// How to reach the slave.
        endpoint: SlaveEndpoint,
        /// The one deadline of the whole create.
        deadline: Instant,
    },
    /// The task emits the one result.
    Finish {
        /// The ready sandbox, or the error of the create.
        result: SandboxResult<SandboxHandle>,
    },
    /// The task is done.
    Done,
}

/// What one launched substrate gives the control plane.
pub struct SubstrateParts {
    /// The handle of the substrate.
    pub handle: Arc<dyn SubstrateHandle>,
    /// Where the root comes from.
    pub root: RootSetup,
    /// The mounts of the guest.
    pub mounts: Vec<GuestMount>,
    /// How to reach the slave.
    pub endpoint: SlaveEndpoint,
}

/// One run of the create story.
pub struct CreateTask {
    /// The shared state of the manager.
    pub inner: Arc<Inner>,
    /// The current step.
    pub state: Option<CreateState>,
    /// The record, once the task chose the identifier.
    pub record: Option<Arc<SandboxRecord>>,
    /// The guard that cancels the create when its owner goes away.
    pub guard: Arc<CreateGuard>,
    /// The highest progress value already passed on.
    pub last_progress: Option<u8>,
    /// The spec that the caller gave.
    pub spec: SandboxSpec,
    /// The record work that the host already did.
    ///
    /// `Some` when the host wrote the record before the task started. The task
    /// then launches the substrate and waits for readiness, and never awaits
    /// the record store.
    prepared: Option<PreparedCreate>,
    /// Whether the task writes and removes the stored record itself.
    ///
    /// It is `true` for a task that starts on the engine and `false` for a
    /// prepared create. The host owns the store I/O of a prepared create,
    /// because a Durable Object (DO) storage promise settles only on the host
    /// coroutine.
    owns_record: bool,
    /// The host that runs the slave `Info` and `Prepare` calls, when the task
    /// must not await them itself.
    probe: Option<Arc<dyn SlaveProbe>>,
}

/// The record work of one create that the host finished.
///
/// [`prepare_create`] builds it on the host coroutine. The create task then
/// only runs the substrate lifecycle.
pub struct PreparedCreate {
    /// The driver that runs the sandbox.
    pub driver: Arc<dyn SandboxDriver>,
    /// The sandbox identifier.
    pub id: SandboxId,
    /// The spec, with the manager defaults.
    pub spec: SandboxSpec,
    /// The record, already in the registry and in the record store.
    pub record: Arc<SandboxRecord>,
}

/// One create that the host drives.
///
/// The create runs to its one result in the owning request: the stream holds
/// the buffered progress points and the result, and the probe is already
/// served. The caller only replays the stream.
pub struct HostCreate {
    /// The progress stream of the create.
    pub stream: CreateStream,
    /// The probe that the caller drives, when the create task must not await
    /// the slave itself.
    pub probe: Option<Arc<dyn SlaveProbe>>,
}

/// One `Info` call, on the host when the create task has a probe.
fn call_info(
    probe: Option<&Arc<dyn SlaveProbe>>,
    client: Arc<SlaveClient>,
    endpoint: &SlaveEndpoint,
    timeout: Duration,
) -> BoxFuture<'static, SandboxResult<SlaveInfo>> {
    match probe {
        Some(probe) => probe.info(ProbeCall {
            client,
            endpoint: endpoint.clone(),
            timeout,
        }),
        None => crate::shared::control::send_box(async move { client.info(timeout).await }),
    }
}

/// One `Prepare` call, on the host when the create task has a probe.
fn call_prepare(
    probe: Option<&Arc<dyn SlaveProbe>>,
    client: Arc<SlaveClient>,
    endpoint: &SlaveEndpoint,
    request: PrepareRequest,
    timeout: Duration,
) -> BoxFuture<'static, SandboxResult<crate::shared::rpc::messages::PrepareResponse>> {
    match probe {
        Some(probe) => probe.prepare(
            ProbeCall {
                client,
                endpoint: endpoint.clone(),
                timeout,
            },
            request,
        ),
        None => {
            crate::shared::control::send_box(async move { client.prepare(request, timeout).await })
        }
    }
}

impl CreateTask {
    /// A task for one spec and its guard.
    #[must_use]
    pub fn new(inner: Arc<Inner>, spec: SandboxSpec, guard: Arc<CreateGuard>) -> Self {
        Self {
            inner,
            state: Some(CreateState::Choose),
            record: None,
            guard,
            last_progress: None,
            spec,
            prepared: None,
            owns_record: true,
            probe: None,
        }
    }

    /// A task for a create whose record the host already wrote.
    ///
    /// `probe` is `Some` when the host must run the slave `Info` and `Prepare`
    /// calls: the create task then awaits no host promise.
    #[must_use]
    pub fn prepared(
        inner: Arc<Inner>,
        prepared: PreparedCreate,
        guard: Arc<CreateGuard>,
        probe: Option<Arc<dyn SlaveProbe>>,
    ) -> Self {
        let record = Arc::clone(&prepared.record);
        let spec = prepared.spec.clone();
        guard.set_record(Arc::clone(&record));
        Self {
            inner,
            state: Some(CreateState::Choose),
            record: Some(record),
            guard,
            last_progress: None,
            spec,
            prepared: Some(prepared),
            owns_record: false,
            probe,
        }
    }

    fn next(mut self, state: CreateState) -> Self {
        self.state = Some(state);
        self
    }

    /// Passes a progress value on unless it is lower than the last one.
    fn progress(&mut self, progress: CreateProgress) -> bool {
        let rank = progress_rank(progress);
        if self.last_progress.is_some_and(|last| rank < last) {
            return false;
        }
        self.last_progress = Some(rank);
        true
    }
}

/// Writes one record where its store settles.
///
/// A task that the host prepared keeps the store input/output on the host: it
/// defers the write and returns at once. The host flushes it. A task that owns
/// its record awaits the store, as every native host does.
///
/// # Errors
/// The error of the record store that this task awaits itself.
async fn write_record(
    inner: &Arc<Inner>,
    owns_record: bool,
    stored: crate::shared::driver::StoredRecord,
) -> SandboxResult<()> {
    if !owns_record {
        if let Some(writer) = inner.record_writer() {
            writer.defer(stored);
            return Ok(());
        }
    }
    inner.store.put(stored).await
}

/// Removes one record where its store settles.
async fn remove_record(inner: &Arc<Inner>, owns_record: bool, id: SandboxId) {
    if !owns_record {
        if let Some(writer) = inner.record_writer() {
            writer.defer_remove(id);
            return;
        }
    }
    let _ = inner.store.remove(&id).await;
}

/// Resolves a named image to a root file and rewrites the spec (section 6.3).
///
/// A spec that names a driver sees the rewritten root, so every driver gets an
/// `Ext4Image` and no driver needs image code. A manager with no resolver
/// refuses `RootFs::Image` with `InvalidSpec { field: "rootfs" }`.
async fn resolve_image(
    inner: &Inner,
    spec: &SandboxSpec,
) -> SandboxResult<(SandboxSpec, Option<crate::shared::images::ImageManifest>)> {
    let (reference, required) = match &spec.rootfs {
        RootFs::Image(reference) => (reference.clone(), true),
        RootFs::ContainerImage(name) if ReleaseGuestName::parse(name).is_some() => {
            (crate::shared::spec::ImageRef::Tag(name.clone()), true)
        }
        RootFs::ContainerImage(name)
            if spec.driver.or(inner.config.only_driver) != Some(DriverId::Docker)
                && !name.contains('/')
                && !name.contains('\0')
                && name != "."
                && name != ".." =>
        {
            (crate::shared::spec::ImageRef::Tag(name.clone()), false)
        }
        _ => return Ok((spec.clone(), None)),
    };
    let Some(resolver) = inner.image_resolver() else {
        if !required {
            return Ok((spec.clone(), None));
        }
        return Err(SandboxError::InvalidSpec {
            field: "rootfs".to_string(),
            reason: "this manager has no image resolver".to_string(),
        }
        .into());
    };
    let (rootfs, manifest) = match resolver.resolve(&reference).await {
        Err(error)
            if !required && matches!(error.current_context(), SandboxError::NotFound { .. }) =>
        {
            return Ok((spec.clone(), None));
        }
        result => result?,
    };
    check_arch(&manifest)?;
    Ok((apply_manifest(spec, rootfs, &manifest), Some(manifest)))
}

/// The order of the progress values of one create.
fn progress_rank(progress: CreateProgress) -> u8 {
    match progress {
        CreateProgress::Heartbeat { .. }
        | CreateProgress::Accepted
        | CreateProgress::SelectingDriver
        | CreateProgress::Artifact { .. }
        | CreateProgress::Preparing => 0,
        CreateProgress::SubstrateStarted => 1,
        CreateProgress::SubstrateConfigured => 2,
        CreateProgress::Booting => 3,
        CreateProgress::SlaveConnected => 4,
        CreateProgress::SlaveReady => 5,
    }
}

impl Drop for CreateTask {
    fn drop(&mut self) {
        self.guard.cancel();
    }
}

/// The clean-up owner of one create.
///
/// The receiver of the create stream and the task share one guard. Dropping
/// either one calls [`CreateGuard::cancel`], which marks the create cancelled,
/// wakes the task out of its waits, and kills and removes any substrate that
/// the create already launched. A `Drop` cannot wait, so the kill and the
/// removal move to a background task.
///
/// The task calls [`CreateGuard::finish`] on its last success or error. A later
/// drop then has nothing to cancel.
pub struct CreateGuard {
    inner: Arc<Inner>,
    state: Mutex<GuardState>,
}

#[derive(Default)]
struct GuardState {
    kind: GuardKind,
    record: Option<Arc<SandboxRecord>>,
    wakers: Vec<Waker>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GuardKind {
    /// The create still runs.
    #[default]
    Idle,
    /// An owner went away; the create must stop.
    Cancelled,
    /// The task gave its last result.
    Finished,
}

impl CreateGuard {
    /// A guard over one manager.
    #[must_use]
    pub fn new(inner: Arc<Inner>) -> Arc<Self> {
        Arc::new(Self {
            inner,
            state: Mutex::new(GuardState::default()),
        })
    }

    /// The record that a cancel must kill and remove.
    fn set_record(&self, record: Arc<SandboxRecord>) {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .record = Some(record);
    }

    /// Whether an owner cancelled the create.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .kind
            == GuardKind::Cancelled
    }

    /// Marks the create finished, so a later drop does nothing.
    fn finish(&self) {
        let wakers = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.kind != GuardKind::Idle {
                return;
            }
            state.kind = GuardKind::Finished;
            state.record.take();
            std::mem::take(&mut state.wakers)
        };
        for waker in wakers {
            waker.wake();
        }
    }

    /// Cancels the create and starts the kill and the removal of its record.
    fn cancel(&self) {
        let record = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.kind != GuardKind::Idle {
                return;
            }
            state.kind = GuardKind::Cancelled;
            let record = state.record.take();
            for waker in state.wakers.drain(..) {
                waker.wake();
            }
            record
        };
        if let Some(record) = record {
            let inner = Arc::clone(&self.inner);
            let kill = async move {
                let _ = kill_record(inner, record).await;
            };
            // The kill and its record removal are host input/output. On a host
            // they run on its coroutine; a native host runs them on the pool.
            match self.inner.host_spawn() {
                Some(spawn) => spawn.spawn(Box::pin(kill)),
                None => spawn_detached(kill),
            }
        }
    }

    /// Resolves when an owner cancels the create or the task finishes.
    async fn cancelled(&self) {
        futures::future::poll_fn(|context| {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.kind != GuardKind::Idle {
                return Poll::Ready(());
            }
            state.wakers.push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }
}

/// Calls cancel when the create future is dropped before it gives a result.
struct CancelOnDrop(Arc<CreateGuard>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

/// Ends a cancelled create without a result.
fn stopped(task: CreateTask) -> (CreateTask, Status) {
    task.guard.finish();
    (
        task.next(CreateState::Done),
        TaskStatus::Ready(Err(SandboxError::SandboxStopped.into())),
    )
}

type Status = TaskStatus<SandboxResult<SandboxHandle>, CreateProgress>;

/// The create state machine.
#[task]
pub async fn create_sandbox(
    ctx: Ctx,
    state: CreateTask,
) -> Option<(
    CreateTask,
    TaskStatus<SandboxResult<SandboxHandle>, CreateProgress>,
)> {
    let mut task = state;
    // The executor supplies its own context. Every clock and timer read must use
    // the manager's context, which the host seeded with the injected effects.
    drop(ctx);
    let ctx = task.inner.ctx.clone();
    if task.guard.is_cancelled() {
        return None;
    }
    let step = task.state.take()?;
    match step {
        CreateState::Choose => Some(choose(ctx, task).await),
        CreateState::Launch {
            id,
            spec,
            launch,
            deadline,
        } => Some(Box::pin(launch_state(ctx, task, id, spec, launch, deadline)).await),
        CreateState::AwaitSlave {
            id,
            spec,
            substrate,
            client,
            deadline,
            attempt,
            restarts,
        } => Some(
            Box::pin(await_slave(
                ctx, task, id, spec, substrate, client, deadline, attempt, restarts,
            ))
            .await,
        ),
        CreateState::Prepare {
            id,
            spec,
            substrate,
            root,
            mounts,
            client,
            info,
            endpoint,
            deadline,
        } => Some(
            Box::pin(prepare(
                ctx, task, id, spec, substrate, root, mounts, client, info, endpoint, deadline,
            ))
            .await,
        ),
        CreateState::Finish { result } => {
            Some((task.next(CreateState::Done), TaskStatus::Ready(result)))
        }
        CreateState::Done => None,
    }
}

/// Prepares one create on the host coroutine.
///
/// It resolves the image, applies the manager defaults, chooses the driver and
/// the identifier, builds the record, puts it in the registry and writes it
/// through the record store. The store write runs on the calling async task, so
/// a DO storage promise settles there.
///
/// A caller that drops this future before it returns removes the record from
/// the registry again. The host cannot remove a stored record without a wait,
/// so the create task defers the later writes and the host flushes them.
///
/// # Errors
/// The error of the image, the driver, the capacity or the record store.
pub(crate) async fn prepare_create(
    inner: &Inner,
    spec: SandboxSpec,
    mut progress: Option<&mut futures::channel::mpsc::Sender<CreateProgress>>,
) -> SandboxResult<PreparedCreate> {
    if let Some(progress) = progress.as_deref_mut() {
        use futures::SinkExt;
        progress
            .send(CreateProgress::SelectingDriver)
            .await
            .map_err(|_| SandboxError::StreamLost)?;
    }
    let (resolved, manifest) = resolve_image(inner, &spec).await?;
    let spec = apply_default_limits(&resolved, &inner.config.limits);
    let (driver, _report, spec) = choose_launch_driver(inner, spec, progress).await?;
    if inner.live_count() >= inner.config.max_sandboxes {
        return Err(SandboxError::TooManySessions.into());
    }
    let ctx = inner.ctx.clone();
    let id = match &inner.config.id_policy {
        SandboxIdPolicy::Random => {
            let mut chosen = SandboxId::generate(&ctx);
            while inner.record(&chosen).is_some() {
                chosen = SandboxId::generate(&ctx);
            }
            chosen
        }
        SandboxIdPolicy::Fixed(id) => {
            if inner.record(id).is_some() {
                return Err(SandboxError::TooManySessions.into());
            }
            id.clone()
        }
    };
    let created = created_unix_ms(&ctx);
    let expires_at_unix_ms = lifetime_deadline(created, spec.ttl);
    let mut record = SandboxRecord::new(
        id.clone(),
        driver.id(),
        spec.clone(),
        created,
        expires_at_unix_ms,
    );
    record.manifest = manifest;
    let record = Arc::new(record);
    inner.insert_new(Arc::clone(&record))?;
    let keep = RegistryKeep {
        inner,
        id: Some(id.clone()),
    };
    if let Err(error) = inner.store.put(record.stored()).await {
        return Err(error.current_context().clone().into());
    }
    keep.keep();
    Ok(PreparedCreate {
        driver,
        id,
        spec,
        record,
    })
}

/// Removes the registry entry of a create that did not reach its task.
struct RegistryKeep<'a> {
    inner: &'a Inner,
    id: Option<SandboxId>,
}

impl RegistryKeep<'_> {
    /// Keeps the entry for the create task.
    fn keep(mut self) {
        self.id = None;
    }
}

impl Drop for RegistryKeep<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            self.inner.remove(&id);
        }
    }
}

async fn choose(ctx: Ctx, mut task: CreateTask) -> (CreateTask, Status) {
    if let Some(prepared) = task.prepared.take() {
        let PreparedCreate {
            driver,
            id,
            spec,
            record,
        } = prepared;
        task.record = Some(Arc::clone(&record));
        task.spec.clone_from(&spec);
        let deadline = ctx.clock().now() + spec.limits.boot_timeout;
        let launch = driver.launch(ctx, id.clone(), spec.clone(), deadline);
        return (
            task.next(CreateState::Launch {
                id,
                spec,
                launch,
                deadline,
            }),
            TaskStatus::Ignore,
        );
    }
    let (resolved, manifest) = match resolve_image(&task.inner, &task.spec).await {
        Ok(value) => value,
        Err(error) => return fail(task, error.current_context().clone()).await,
    };
    let spec = apply_default_limits(&resolved, &task.inner.config.limits);
    let (driver, _report, spec) = match choose_launch_driver(&task.inner, spec, None).await {
        Ok(chosen) => chosen,
        Err(error) => return fail(task, error.current_context().clone()).await,
    };
    if task.guard.is_cancelled() {
        return stopped(task);
    }
    if task.inner.live_count() >= task.inner.config.max_sandboxes {
        return fail(task, SandboxError::TooManySessions).await;
    }
    let id = match &task.inner.config.id_policy {
        SandboxIdPolicy::Random => {
            let mut chosen = SandboxId::generate(&ctx);
            while task.inner.record(&chosen).is_some() {
                chosen = SandboxId::generate(&ctx);
            }
            chosen
        }
        SandboxIdPolicy::Fixed(id) => {
            if task.inner.record(id).is_some() {
                return fail(task, SandboxError::TooManySessions).await;
            }
            id.clone()
        }
    };
    let created = created_unix_ms(&ctx);
    let expires_at_unix_ms = lifetime_deadline(created, spec.ttl);
    let mut record = SandboxRecord::new(
        id.clone(),
        driver.id(),
        spec.clone(),
        created,
        expires_at_unix_ms,
    );
    record.manifest = manifest;
    let record = Arc::new(record);
    if let Err(error) = task.inner.insert_new(Arc::clone(&record)) {
        return fail(task, error.current_context().clone()).await;
    }
    task.record = Some(Arc::clone(&record));
    task.guard.set_record(Arc::clone(&record));
    if let Err(error) = task.inner.store.put(record.stored()).await {
        return fail(task, error.current_context().clone()).await;
    }
    if task.guard.is_cancelled() {
        return stopped(task);
    }
    let deadline = ctx.clock().now() + spec.limits.boot_timeout;
    let launch = driver.launch(ctx, id.clone(), spec.clone(), deadline);
    (
        task.next(CreateState::Launch {
            id,
            spec,
            launch,
            deadline,
        }),
        TaskStatus::Ignore,
    )
}

#[allow(
    clippy::too_many_lines,
    reason = "one transition of the create state machine reads the one answer of the driver"
)]
async fn launch_state(
    ctx: Ctx,
    mut task: CreateTask,
    id: SandboxId,
    spec: SandboxSpec,
    mut launch: LaunchStream,
    deadline: Instant,
) -> (CreateTask, Status) {
    match launch.next() {
        None => fail(task, SandboxError::SlaveHandshake).await,
        Some(Stream::Pending(progress)) => {
            let status = if task.progress(progress) {
                TaskStatus::Pending(progress)
            } else {
                TaskStatus::Ignore
            };
            (
                task.next(CreateState::Launch {
                    id,
                    spec,
                    launch,
                    deadline,
                }),
                status,
            )
        }
        Some(Stream::Next(Ok(substrate))) => {
            let crate::shared::driver::Substrate {
                endpoint,
                root,
                mounts,
                handle,
            } = substrate;
            let handle: Arc<dyn SubstrateHandle> = Arc::from(handle);
            if let Some(record) = &task.record {
                let mut state = record
                    .state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                state.endpoint = Some(endpoint.clone());
                state.substrate = Some(Arc::clone(&handle));
            }
            if task.guard.is_cancelled() {
                if let Some(record) = task
                    .record
                    .as_ref()
                    .filter(|record| record.persistent_publication())
                {
                    if let Err(error) =
                        kill_record(Arc::clone(&task.inner), Arc::clone(record)).await
                    {
                        tracing::warn!(%error, "cannot confirm cleanup of the cancelled published guest");
                    }
                }
                return stopped(task);
            }
            let client = match handle.authenticated_slave().map_or_else(
                || {
                    task.inner
                        .connector
                        .connect(&ctx, &endpoint, &spec.limits)
                        .and_then(|transport| {
                            SlaveClient::new(ctx.clone(), transport, spec.limits.clone())
                        })
                        .map(Arc::new)
                },
                Ok,
            ) {
                Ok(client) => client,
                Err(error) => return fail(task, error.current_context().clone()).await,
            };
            if let Some(record) = task.record.clone() {
                // A host whose container fetch parks under valtron wraps the
                // typed calls for `Exec` and `FileRead`.
                let calls: Arc<dyn ExecFileCalls> = match task.inner.calls_factory() {
                    Some(factory) => factory.calls(Arc::clone(&client) as Arc<dyn ExecFileCalls>),
                    None => Arc::clone(&client) as Arc<dyn ExecFileCalls>,
                };
                {
                    let mut state = record
                        .state
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    state.client = Some(Arc::clone(&client));
                    state.host_calls = Some(calls);
                }
                let write = persist_created_substrate(&task.inner, task.owns_record, &record).await;
                if let Err(error) = write {
                    return fail(task, error.current_context().clone()).await;
                }
            }
            if task.guard.is_cancelled() {
                return stopped(task);
            }
            // The driver may already have restarted the start. The readiness
            // wait shares that budget (issue #1378).
            let start_restarts = handle.start_restarts();
            (
                task.next(CreateState::AwaitSlave {
                    id,
                    spec,
                    substrate: SubstrateParts {
                        handle,
                        root,
                        mounts,
                        endpoint,
                    },
                    client,
                    deadline,
                    attempt: 0,
                    restarts: start_restarts,
                }),
                TaskStatus::Ignore,
            )
        }
        Some(Stream::Next(Err(error))) => {
            // The driver cleaned up its own partial work.
            if let Some(record) = task.record.clone() {
                if !record.persistent_publication() {
                    task.inner.remove(&record.id);
                    remove_record(&task.inner, task.owns_record, record.id.clone()).await;
                }
            }
            task.guard.finish();
            (task.next(CreateState::Done), TaskStatus::Ready(Err(error)))
        }
        Some(Stream::Delayed(delay)) => (
            task.next(CreateState::Launch {
                id,
                spec,
                launch,
                deadline,
            }),
            TaskStatus::Delayed(delay),
        ),
        Some(Stream::Init | Stream::Ignore | Stream::Wait | Stream::Spread(_)) => (
            task.next(CreateState::Launch {
                id,
                spec,
                launch,
                deadline,
            }),
            TaskStatus::Ignore,
        ),
    }
}

/// One candidate of the readiness wait.
enum Wait {
    /// The slave answered `Info`.
    Info(SandboxResult<SlaveInfo>),
    /// The substrate exited.
    Exit(crate::shared::driver::SubstrateExit),
    /// The create deadline passed.
    Deadline,
    /// The timer failed.
    Timer(SandboxResult<()>),
    /// An owner dropped the create.
    Cancelled,
}

/// The readiness candidate of the host wait.
fn waited_to_wait(waited: Waited) -> Wait {
    match waited {
        Waited::Info(info) => Wait::Info(info),
        Waited::Exit(exit) => Wait::Exit(exit),
        Waited::Deadline => Wait::Deadline,
    }
}

/// One `log_tail` call: through the host probe, or on this task for a native
/// host that has no foreign promise.
async fn substrate_log_tail(
    probe: Option<Arc<dyn SlaveProbe>>,
    spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    handle: &Arc<dyn SubstrateHandle>,
    max: usize,
) -> Vec<u8> {
    if let Some(probe) = probe {
        probe.log_tail(Arc::clone(handle), max).await
    } else {
        let handle = Arc::clone(handle);
        crate::shared::control::run_on_host(
            spawn.as_ref(),
            async move { handle.log_tail(max).await },
        )
        .await
    }
}

/// One `restart` call, through the host probe when there is one.
async fn substrate_restart(
    probe: Option<Arc<dyn SlaveProbe>>,
    spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    handle: &Arc<dyn SubstrateHandle>,
) -> SandboxResult<bool> {
    if let Some(probe) = probe {
        probe.restart(Arc::clone(handle)).await
    } else {
        let handle = Arc::clone(handle);
        crate::shared::control::run_on_host(spawn.as_ref(), async move { handle.restart().await })
            .await
    }
}

/// Waits until `deadline`: through the host probe, or on this task for a host
/// that has no foreign timer.
async fn sleep_until(
    probe: Option<Arc<dyn SlaveProbe>>,
    spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    ctx: &Ctx,
    deadline: Instant,
) -> SandboxResult<()> {
    if let Some(probe) = probe {
        probe.sleep(deadline).await
    } else {
        let ctx = ctx.clone();
        crate::shared::control::run_on_host(spawn.as_ref(), async move {
            wait_until(deadline, &ctx).await
        })
        .await
    }
}

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "one transition carries the state fields and the step order that the design names"
)]
async fn await_slave(
    ctx: Ctx,
    mut task: CreateTask,
    id: SandboxId,
    spec: SandboxSpec,
    substrate: SubstrateParts,
    client: Arc<SlaveClient>,
    deadline: Instant,
    attempt: u32,
    restarts: u32,
) -> (CreateTask, Status) {
    let now = ctx.clock().now();
    if now >= deadline {
        return boot_timeout(task, &substrate.handle, "slave").await;
    }
    let left = deadline.saturating_duration_since(now);
    let timeout = left.min(spec.limits.rpc_timeout);
    let info_client = Arc::clone(&client);
    let cancel_guard = Arc::clone(&task.guard);
    let spawn = task.inner.host_spawn();
    let candidate = if let Some(probe) = task.probe.clone() {
        // The host runs the slave call, the container exit and the boot timer
        // together on the create request's own coroutine. No detached host
        // future survives the request (#1308, #1310).
        let call = ProbeCall {
            client: info_client,
            endpoint: substrate.endpoint.clone(),
            timeout,
        };
        let waited = probe.await_slave(call, Arc::clone(&substrate.handle), deadline);
        let cancel = async move { cancel_guard.cancelled().await };
        match select(waited, Box::pin(cancel)).await {
            Either::Left((waited, _cancel)) => waited_to_wait(waited),
            Either::Right(((), _waited)) => Wait::Cancelled,
        }
    } else {
        let info = call_info(None, info_client, &substrate.endpoint, timeout);
        let exit_handle = Arc::clone(&substrate.handle);
        let timer_ctx = ctx.clone();
        let futures: Vec<Pin<Box<dyn Future<Output = Wait> + Send>>> = vec![
            Box::pin(async move { Wait::Info(info.await) }),
            Box::pin(async move { Wait::Exit(exit_handle.exited().await) }),
            Box::pin(async move {
                cancel_guard.cancelled().await;
                Wait::Cancelled
            }),
            Box::pin(async move {
                match wait_until(deadline, &timer_ctx).await {
                    Ok(()) => Wait::Deadline,
                    Err(error) => Wait::Timer(Err(error)),
                }
            }),
        ];
        let (candidate, _index, _rest) = select_all(futures).await;
        candidate
    };
    match candidate {
        Wait::Info(Ok(info)) => {
            let status = if task.progress(CreateProgress::SlaveConnected) {
                TaskStatus::Pending(CreateProgress::SlaveConnected)
            } else {
                TaskStatus::Ignore
            };
            (
                task.next(CreateState::Prepare {
                    id,
                    spec,
                    substrate: substrate.handle,
                    root: substrate.root,
                    mounts: substrate.mounts,
                    client,
                    info,
                    endpoint: substrate.endpoint,
                    deadline,
                }),
                status,
            )
        }
        Wait::Info(Err(error)) => {
            if is_retryable_info_error(&error) && ctx.clock().now() < deadline {
                let backoff = retry_backoff(
                    attempt,
                    Duration::from_millis(5),
                    Duration::from_millis(100),
                );
                let slept = sleep_until(
                    task.probe.clone(),
                    task.inner.host_spawn(),
                    &ctx,
                    ctx.clock().now() + backoff,
                )
                .await;
                if let Err(error) = slept {
                    return fail(task, error.current_context().clone()).await;
                }
                (
                    task.next(CreateState::AwaitSlave {
                        id,
                        spec,
                        substrate,
                        client,
                        deadline,
                        attempt: attempt.saturating_add(1),
                        restarts,
                    }),
                    TaskStatus::Ignore,
                )
            } else {
                let error = error.current_context().clone();
                fail(task, error).await
            }
        }
        Wait::Exit(exit) => {
            // A cold container can report an exit before it is ready. The
            // exit has no code, no signal and is not forced. Start the
            // substrate again within the shared retry budget (issue #1361).
            // Each attempt gets its own boot window, so a slow cold start does
            // not use up the retries of the next start (issue #1378). A coded,
            // signalled or forced exit is a real failure and is reported at
            // once.
            let early = exit.code.is_none() && exit.signal.is_none() && !exit.forced;
            let max_log = spec.limits.max_error_message;
            if early && restarts < spec.limits.start_retry_attempts {
                let log_tail = substrate_log_tail(
                    task.probe.clone(),
                    task.inner.host_spawn(),
                    &substrate.handle,
                    max_log,
                )
                .await;
                tracing::warn!(
                    restarts,
                    log_tail = %String::from_utf8_lossy(&log_tail),
                    "the substrate exited during the start with no exit code; starting it again"
                );
                let backoff = retry_backoff(
                    restarts,
                    spec.limits.start_retry_backoff,
                    spec.limits.boot_timeout,
                );
                let slept = sleep_until(
                    task.probe.clone(),
                    task.inner.host_spawn(),
                    &ctx,
                    ctx.clock().now() + backoff,
                )
                .await;
                if let Err(error) = slept {
                    return fail(task, error.current_context().clone()).await;
                }
                match substrate_restart(
                    task.probe.clone(),
                    task.inner.host_spawn(),
                    &substrate.handle,
                )
                .await
                {
                    Ok(true) => {
                        // The new start gets a fresh readiness window.
                        let next_deadline = ctx.clock().now() + spec.limits.boot_timeout;
                        return (
                            task.next(CreateState::AwaitSlave {
                                id,
                                spec,
                                substrate,
                                client,
                                deadline: next_deadline,
                                attempt,
                                restarts: restarts.saturating_add(1),
                            }),
                            TaskStatus::Ignore,
                        );
                    }
                    Ok(false) => {
                        tracing::warn!("the substrate cannot start again");
                    }
                    Err(error) => {
                        tracing::warn!(error = %error, "the substrate did not start again");
                    }
                }
            }
            let log_tail = substrate_log_tail(
                task.probe.clone(),
                task.inner.host_spawn(),
                &substrate.handle,
                max_log,
            )
            .await;
            let error = substrate.handle.exit_error(&exit, log_tail);
            // The clean-up is a host promise. On a host it runs there; this task
            // reports the typed error without waiting for it (#1309).
            let cleanup_handle = Arc::clone(&substrate.handle);
            crate::shared::control::detach_or_await(spawn.as_ref(), async move {
                let _ = cleanup_handle.cleanup().await;
            })
            .await;
            fail_without_kill(task, error).await
        }
        Wait::Cancelled => stopped(task),
        Wait::Deadline | Wait::Timer(Ok(())) => {
            boot_timeout(task, &substrate.handle, "slave").await
        }
        Wait::Timer(Err(error)) => {
            let error = error.current_context().clone();
            fail(task, error).await
        }
    }
}

fn is_retryable_info_error(error: &ErrorTrace<SandboxError>) -> bool {
    matches!(
        error.current_context(),
        SandboxError::Rpc { code, .. } if code == "unavailable"
    ) || matches!(
        error.current_context(),
        SandboxError::Rpc { code, .. } if code == "deadline_exceeded"
    ) || matches!(error.current_context(), SandboxError::Io { .. })
}

fn retry_backoff(attempt: u32, base: Duration, cap: Duration) -> Duration {
    let factor = 1_u32.checked_shl(attempt.min(16)).unwrap_or(u32::MAX);
    base.saturating_mul(factor).min(cap)
}

async fn boot_timeout(
    task: CreateTask,
    substrate: &Arc<dyn SubstrateHandle>,
    stage: &str,
) -> (CreateTask, Status) {
    let limits = task
        .record
        .as_ref()
        .map_or_else(SandboxLimits::default, |record| record.spec.limits.clone());
    let log_tail = substrate_log_tail(
        task.probe.clone(),
        task.inner.host_spawn(),
        substrate,
        limits.max_error_message,
    )
    .await;
    let error = SandboxError::BootTimeout {
        stage: stage.to_string(),
        log_tail,
    };
    fail(task, error).await
}

#[allow(
    clippy::too_many_arguments,
    reason = "one transition carries the state fields that the design names"
)]
async fn prepare(
    ctx: Ctx,
    mut task: CreateTask,
    id: SandboxId,
    spec: SandboxSpec,
    substrate: Arc<dyn SubstrateHandle>,
    root: RootSetup,
    mounts: Vec<GuestMount>,
    client: Arc<SlaveClient>,
    info: SlaveInfo,
    endpoint: SlaveEndpoint,
    deadline: Instant,
) -> (CreateTask, Status) {
    let now = ctx.clock().now();
    if now >= deadline {
        return boot_timeout(task, &substrate, "prepare").await;
    }
    let left = deadline.saturating_duration_since(now);
    let request = PrepareRequest {
        root,
        // An empty workdir means the guest default (issue #1031).
        workdir: spec.effective_workdir().to_string(),
        env: spec.env.clone(),
        mounts,
        dns: guest_dns(&spec, substrate.as_ref()),
        limits: slave_limits(&spec.limits),
    };
    let cancel_guard = Arc::clone(&task.guard);
    let prepare = call_prepare(task.probe.as_ref(), client, &endpoint, request, left);
    let cancel = async move { cancel_guard.cancelled().await };
    match select(Box::pin(prepare), Box::pin(cancel)).await {
        Either::Right(((), _prepare)) => stopped(task),
        Either::Left((Ok(_answer), _cancel)) => {
            let Some(record) = task.record.clone() else {
                return fail(task, SandboxError::SlaveHandshake).await;
            };
            if let Err(error) = publish_ready(
                &task.inner,
                task.owns_record,
                &record,
                substrate.as_ref(),
                info,
            )
            .await
            {
                return fail(task, error.current_context().clone()).await;
            }
            start_watcher(Arc::clone(&task.inner), Arc::clone(&record));
            let ops: Arc<dyn crate::shared::control::SandboxOps> = Arc::new(LocalSandboxOps::new(
                Arc::clone(&task.inner),
                record,
                task.inner.ctx.clone(),
                spec.limits.clone(),
            ));
            let handle = SandboxHandle::new(id, ops);
            task.guard.finish();
            let status = if task.progress(CreateProgress::SlaveReady) {
                TaskStatus::Pending(CreateProgress::SlaveReady)
            } else {
                TaskStatus::Ignore
            };
            (
                task.next(CreateState::Finish { result: Ok(handle) }),
                status,
            )
        }
        Either::Left((Err(error), _cancel)) => {
            let error = error.current_context().clone();
            fail(task, error).await
        }
    }
}

async fn persist_created_substrate(
    inner: &Arc<Inner>,
    owns_record: bool,
    record: &SandboxRecord,
) -> SandboxResult<()> {
    let _publication = if record.persistent_publication() {
        Some(record.publication.lock().await)
    } else {
        None
    };
    let stored = record.stored();
    if record.persistent_publication() {
        if stored.state != SandboxState::Creating {
            return Err(SandboxError::SandboxStopped.into());
        }
        // Queueing this write can replay Creating over the durable Ready record.
        return inner.store.put(stored).await;
    }
    write_record(inner, owns_record, stored).await
}

async fn publish_ready(
    inner: &Arc<Inner>,
    owns_record: bool,
    record: &SandboxRecord,
    substrate: &dyn SubstrateHandle,
    info: SlaveInfo,
) -> SandboxResult<()> {
    let persistent = record.persistent_publication();
    let _publication = if persistent {
        Some(record.publication.lock().await)
    } else {
        None
    };
    {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if persistent && state.state != SandboxState::Creating {
            return Err(SandboxError::SandboxStopped.into());
        }
        if !persistent {
            state.state = SandboxState::Ready;
        }
        state.slave = Some(SlaveInfo {
            prepared: true,
            ..info
        });
    }
    let mut stored = record.stored();
    stored.state = SandboxState::Ready;
    if persistent {
        // The helper can commit only after the durable Ready record exists.
        // Until it acknowledges commit, local callers still see Creating.
        inner.store.put(stored).await?;
        substrate.commit_launch().await?;
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.state != SandboxState::Creating {
            return Err(SandboxError::SandboxStopped.into());
        }
        state.state = SandboxState::Ready;
    } else {
        write_record(inner, owns_record, stored).await?;
    }
    Ok(())
}

/// Fails the create: kills and cleans up, removes the record, and emits the
/// one error result.
async fn fail(task: CreateTask, error: SandboxError) -> (CreateTask, Status) {
    if let Some(record) = task.record.clone() {
        if record.persistent_publication() {
            if let Err(cleanup) = kill_record(Arc::clone(&task.inner), record).await {
                tracing::warn!(%cleanup, "cannot confirm cleanup of the failed published guest");
            }
            task.guard.finish();
            return (
                task.next(CreateState::Done),
                TaskStatus::Ready(Err(error.into())),
            );
        }
        let substrate = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .substrate
            .clone();
        if let Some(substrate) = substrate {
            // The kill and the cleanup are host promises. On a host they run
            // there, so the create reports its typed error at once (#1309).
            let spawn = task.inner.host_spawn();
            crate::shared::control::detach_or_await(spawn.as_ref(), async move {
                let _ = substrate.kill().await;
                let _ = substrate.cleanup().await;
            })
            .await;
        }
        task.inner.remove(&record.id);
        remove_record(&task.inner, task.owns_record, record.id.clone()).await;
    }
    task.guard.finish();
    (
        task.next(CreateState::Done),
        TaskStatus::Ready(Err(error.into())),
    )
}

/// Fails the create after the substrate already stopped: it cleans up and
/// removes the record, and sends the substrate no `kill`.
async fn fail_without_kill(task: CreateTask, error: SandboxError) -> (CreateTask, Status) {
    if let Some(record) = task.record.clone() {
        if record.persistent_publication() {
            if let Err(cleanup) = kill_record(Arc::clone(&task.inner), record).await {
                tracing::warn!(%cleanup, "cannot confirm cleanup of the failed published guest");
            }
            task.guard.finish();
            return (
                task.next(CreateState::Done),
                TaskStatus::Ready(Err(error.into())),
            );
        }
        let substrate = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .substrate
            .clone();
        if let Some(substrate) = substrate {
            let spawn = task.inner.host_spawn();
            crate::shared::control::detach_or_await(spawn.as_ref(), async move {
                let _ = substrate.cleanup().await;
            })
            .await;
        }
        task.inner.remove(&record.id);
        remove_record(&task.inner, task.owns_record, record.id.clone()).await;
    }
    task.guard.finish();
    (
        task.next(CreateState::Done),
        TaskStatus::Ready(Err(error.into())),
    )
}

pub(super) fn guest_dns(spec: &SandboxSpec, substrate: &dyn SubstrateHandle) -> Vec<String> {
    match spec.network {
        NetworkMode::Host => substrate
            .dns_proxy()
            .map_or_else(|| spec.dns.clone(), |address| vec![address.to_string()]),
        NetworkMode::None => Vec::new(),
    }
}

/// The `Prepare` limits of one spec.
#[must_use]
pub fn slave_limits(limits: &SandboxLimits) -> SlaveLimits {
    let chunk = u32::try_from(limits.chunk_bytes).unwrap_or(u32::MAX);
    SlaveLimits {
        chunk_bytes: chunk,
        max_exec_sessions: u32::try_from(limits.max_exec_sessions).unwrap_or(u32::MAX),
        output_drain_timeout_ms: u32::try_from(limits.output_drain_timeout.as_millis())
            .unwrap_or(u32::MAX),
        background_result_max_bytes: u32::try_from(limits.background_result_max_bytes)
            .unwrap_or(u32::MAX),
        background_result_retention_ms: u32::try_from(
            limits.background_result_retention.as_millis(),
        )
        .unwrap_or(u32::MAX),
        upload_idle_timeout_ms: u32::try_from(limits.upload_idle_timeout.as_millis())
            .unwrap_or(u32::MAX),
        input_queue_bytes: chunk.saturating_mul(4),
        // The input pipe keeps the Linux default; the queue adds the back
        // pressure on top of it.
        input_pipe_bytes: 64 * 1024,
        max_message_bytes: u32::try_from(limits.max_message_bytes).unwrap_or(u32::MAX),
        event_queue_len: 4,
        max_unpack_entries: u32::try_from(limits.max_unpack_entries).unwrap_or(u32::MAX),
        max_unpack_bytes: limits.max_unpack_bytes,
        max_unpack_path_bytes: u32::try_from(limits.max_unpack_path_bytes).unwrap_or(u32::MAX),
    }
}

/// Runs one create to its one result.
///
/// A caller that drops this future cancels the task and kills any substrate
/// that the task already launched.
///
/// The record work runs on this host coroutine. The create task defers its
/// later writes, and this coroutine flushes them before it returns.
///
/// # Errors
/// The error of the create, or [`SandboxError::SlaveHandshake`] when the task
/// ends without a result.
pub(crate) async fn create_ready(
    inner: Arc<Inner>,
    spec: SandboxSpec,
) -> SandboxResult<SandboxHandle> {
    if spec.substrate == crate::shared::spec::SubstrateKind::None {
        return create_none(&inner, spec).await;
    }
    let prepared = prepare_create(&inner, spec, None).await?;
    let id = prepared.id.clone();
    let persistent = prepared.record.persistent_publication();
    let guard = CreateGuard::new(Arc::clone(&inner));
    let _cancel = CancelOnDrop(Arc::clone(&guard));
    let task = CreateTask::prepared(Arc::clone(&inner), prepared, Arc::clone(&guard), None);
    let stream = match foundation_core::valtron::execute(create_sandbox::new(task), None) {
        Ok(stream) => stream,
        Err(error) => {
            // No await before the return: the iterator type is not `Send`.
            guard.finish();
            discard_queued(&inner, &id);
            return Err(SandboxError::Io {
                op: "create".to_string(),
                message: error.to_string(),
            }
            .into());
        }
    };
    let Some((result, rest)) = stream.into_ready_future().await else {
        guard.finish();
        if !persistent {
            discard_queued(&inner, &id);
        }
        return Err(SandboxError::SlaveHandshake.into());
    };
    // Finish the guard first, so the later drop of the task does not cancel
    // the sandbox that just became ready. Then drop the rest of the iterator
    // before the host awaits the store.
    guard.finish();
    drop(rest);
    // The create task deferred its record writes. Write them here, on the host
    // coroutine, where the store settles. A failed flush leaves no record.
    if let Some(writer) = inner.record_writer().filter(|_| !persistent) {
        if let Err(error) = writer.flush().await {
            discard_created(&inner, &id).await;
            if result.is_ok() {
                return Err(error);
            }
        }
    }
    result
}

/// Removes one record from the registry and queues its removal.
///
/// A caller that cannot await the store calls this. The next flush removes the
/// stored record.
fn discard_queued(inner: &Inner, id: &SandboxId) {
    inner.remove(id);
    if let Some(writer) = inner.record_writer() {
        writer.defer_remove(id.clone());
    }
}

/// Removes one record from the registry and the store on the host coroutine.
///
/// It also queues one removal, so a later flush does not write the operation
/// that a failed flush kept and its record again.
async fn discard_created(inner: &Inner, id: &SandboxId) {
    inner.remove(id);
    if let Err(error) = inner.store.remove(id).await {
        tracing::warn!(error = %error, %id, "the failed create left the stored record");
    }
    if let Some(writer) = inner.record_writer() {
        writer.defer_remove(id.clone());
    }
}

/// The progress stream of one create.
///
/// Dropping the stream cancels the task and kills any substrate that the task
/// already launched.
pub(crate) fn create_stream(inner: Arc<Inner>, spec: SandboxSpec) -> CreateStream {
    if spec.substrate == crate::shared::spec::SubstrateKind::None {
        return none_stream(inner, spec);
    }
    let guard = CreateGuard::new(Arc::clone(&inner));
    let task = CreateTask::new(inner, spec, Arc::clone(&guard));
    start_stream(task, guard)
}

/// One create stream for a sandbox with no substrate.
///
/// The task writes the record and yields the ready handle. No driver, no slave
/// and no timer take part.
fn none_stream(inner: Arc<Inner>, spec: SandboxSpec) -> CreateStream {
    match foundation_core::valtron::execute(create_none_task::new(Some((inner, spec))), None) {
        Ok(iterator) => CreateStream::new(
            Box::new(foundation_compact::SendWrapper::new(iterator)),
            None,
        ),
        Err(error) => {
            let item: Stream<SandboxResult<SandboxHandle>, CreateProgress> =
                Stream::Next(Err(SandboxError::Io {
                    op: "create".to_string(),
                    message: error.to_string(),
                }
                .into()));
            CreateStream::new(
                Box::new(crate::shared::handles::NoWake::new(std::iter::once(item))),
                None,
            )
        }
    }
}

/// One create of a sandbox with no substrate, driven by the progress stream.
#[task]
async fn create_none_task(
    ctx: Ctx,
    state: Option<(Arc<Inner>, SandboxSpec)>,
) -> Option<(
    Option<(Arc<Inner>, SandboxSpec)>,
    TaskStatus<SandboxResult<SandboxHandle>, CreateProgress>,
)> {
    drop(ctx);
    let (inner, spec) = state?;
    let result = create_none(&inner, spec).await;
    Some((None, TaskStatus::Ready(result)))
}

/// Creates one sandbox with no substrate.
///
/// It starts no driver and no slave. The record is `ready`, and a command or a
/// file call answers [`SandboxError::NoContainer`].
pub(crate) async fn create_none(
    inner: &Arc<Inner>,
    spec: SandboxSpec,
) -> SandboxResult<SandboxHandle> {
    inner.check_requested_driver(Some(DriverId::None))?;
    let spec = apply_default_limits(&spec, &inner.config.limits);
    if inner.live_count() >= inner.config.max_sandboxes {
        return Err(SandboxError::TooManySessions.into());
    }
    let ctx = inner.ctx.clone();
    let id = match &inner.config.id_policy {
        SandboxIdPolicy::Random => {
            let mut chosen = SandboxId::generate(&ctx);
            while inner.record(&chosen).is_some() {
                chosen = SandboxId::generate(&ctx);
            }
            chosen
        }
        SandboxIdPolicy::Fixed(id) => {
            if inner.record(id).is_some() {
                return Err(SandboxError::TooManySessions.into());
            }
            id.clone()
        }
    };
    let created = created_unix_ms(&ctx);
    let expires_at_unix_ms = lifetime_deadline(created, spec.ttl);
    let record = SandboxRecord::new(
        id.clone(),
        crate::shared::ids::DriverId::None,
        spec,
        created,
        expires_at_unix_ms,
    );
    {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.state = SandboxState::Ready;
    }
    let record = Arc::new(record);
    inner.insert_new(Arc::clone(&record))?;
    if let Err(error) = inner.store.put(record.stored()).await {
        inner.remove(&id);
        return Err(error.current_context().clone().into());
    }
    let ops: Arc<dyn crate::shared::control::SandboxOps> = Arc::new(LocalSandboxOps::new(
        Arc::clone(inner),
        record,
        ctx,
        inner.config.limits.clone(),
    ));
    Ok(SandboxHandle::new(id, ops))
}

/// Creates one sandbox with its record work on the host coroutine.
///
/// On a Durable Object, the host drives the transitions directly on the response
/// request and sends progress as each transition completes. It flushes the record
/// before yielding the terminal result. A native host returns its existing driven
/// task stream.
///
/// # Errors
/// The error of [`prepare_create`]. A failure writes no record.
pub(crate) async fn create_on_host(
    inner: Arc<Inner>,
    spec: SandboxSpec,
    progress: Option<&mut futures::channel::mpsc::Sender<CreateProgress>>,
) -> SandboxResult<HostCreate> {
    if spec.substrate == crate::shared::spec::SubstrateKind::None {
        // The record is written here, on the host coroutine, where the DO
        // storage promise settles. The stream carries the ready handle.
        let handle = create_none(&inner, spec).await?;
        return Ok(finished_create(Ok(handle)));
    }

    #[cfg(not(target_family = "wasm"))]
    let probe = {
        let probe = inner.slave_probe();
        if let Some(probe) = &probe {
            // A canceled create can leave an answer that no task reads.
            probe.reset();
        }
        probe
    };
    #[cfg(not(target_family = "wasm"))]
    let prepared = prepare_create(&inner, spec, progress).await?;

    #[cfg(target_family = "wasm")]
    let mut progress = progress;
    #[cfg(target_family = "wasm")]
    let prepared = prepare_create(&inner, spec, progress.as_deref_mut()).await?;
    let guard = CreateGuard::new(Arc::clone(&inner));

    #[cfg(target_family = "wasm")]
    {
        let id = prepared.id.clone();
        let _cancel = CancelOnDrop(Arc::clone(&guard));
        let persistent = prepared.record.persistent_publication();
        let task = CreateTask::prepared(Arc::clone(&inner), prepared, guard, None);
        let mut result = Box::pin(drive_create_in_request(task, progress)).await;
        if let Some(writer) = inner.record_writer().filter(|_| !persistent) {
            if let Err(error) = writer.flush().await {
                discard_created(&inner, &id).await;
                if result.is_ok() {
                    result = Err(error);
                } else {
                    let bound = inner.config.limits.max_error_message;
                    tracing::warn!(
                        error = %crate::shared::error::cut(&error.to_string(), bound),
                        %id,
                        "the record flush failed after a create that already failed"
                    );
                }
            }
        }
        Ok(finished_create(result))
    }

    #[cfg(not(target_family = "wasm"))]
    {
        let task = CreateTask::prepared(inner, prepared, Arc::clone(&guard), probe.clone());
        Ok(HostCreate {
            stream: start_stream(task, guard),
            probe,
        })
    }
}

fn finished_create(result: SandboxResult<SandboxHandle>) -> HostCreate {
    let stream = CreateStream::new(
        Box::new(crate::shared::handles::NoWake::new(std::iter::once(
            Stream::Next(result),
        ))),
        None,
    );
    HostCreate {
        stream,
        probe: None,
    }
}

/// Drives the create without moving Durable Object promises to the isolate pool.
#[cfg(target_family = "wasm")]
async fn drive_create_in_request(
    mut task: CreateTask,
    mut progress: Option<&mut futures::channel::mpsc::Sender<CreateProgress>>,
) -> SandboxResult<SandboxHandle> {
    use futures::SinkExt;

    let ctx = task.inner.ctx.clone();
    while let Some((next, status)) = create_sandbox(ctx.clone(), task).await {
        task = next;
        match status {
            TaskStatus::Ready(result) => return result,
            TaskStatus::Pending(event) => {
                if let Some(sender) = progress.as_deref_mut() {
                    sender
                        .send(event)
                        .await
                        .map_err(|_| SandboxError::SandboxStopped)?;
                }
            }
            TaskStatus::Delayed(delay) => wait_until(ctx.clock().now() + delay, &ctx).await?,
            TaskStatus::Init | TaskStatus::Ignore => {}
            _ => break,
        }
    }
    Err(SandboxError::StreamLost.into())
}

/// Starts the engine of one create task and boxes it as a create stream.
fn start_stream(task: CreateTask, guard: Arc<CreateGuard>) -> CreateStream {
    match foundation_core::valtron::execute(create_sandbox::new(task), None) {
        Ok(iterator) => CreateStream::new(
            Box::new(foundation_compact::SendWrapper::new(iterator)),
            Some(Box::new(move || guard.cancel())),
        ),
        Err(error) => {
            let item: Stream<SandboxResult<SandboxHandle>, CreateProgress> =
                Stream::Next(Err(SandboxError::Io {
                    op: "create".to_string(),
                    message: error.to_string(),
                }
                .into()));
            CreateStream::new(
                Box::new(crate::shared::handles::NoWake::new(std::iter::once(item))),
                None,
            )
        }
    }
}
