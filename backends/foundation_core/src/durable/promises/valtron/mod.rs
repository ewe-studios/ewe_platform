//! Valtron runtime wrapper for durable promises and tasks.
//!
//! The core types and [`PromiseStore`] live in [`crate::durable::promises::shared`] with no
//! Valtron dependency. This module pairs a [`PromiseStore`] with a Valtron [`Ctx`].

use crate::durable::promises::shared::{
    AncestrySnapshot, CancelPromiseRequest, CreateOutcome, CreatePromiseRequest, CreateTaskRequest,
    DeadLetterPage, DeadLetterQuery, DurableWorker, DurableWorkerBuilder, LockTaskRequest,
    NameLimits, OperationalMetrics, OperationalMetricsQuery, Promise, PromiseFuture, PromiseHandle,
    PromiseId, PromiseStatus, PromiseStore, PromiseStoreError, ReleaseLockRequest,
    RenewLeaseRequest, RunningWorker, SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task,
    TaskExecutor, TaskId, TriggerOutcome, TriggerPromiseRequest, UpdateDocumentRequest,
    WorkerError, WorkerFuture, WorkerResult,
};
use crate::valtron::{Ctx, FutureTask, TaskIterator, TaskStatus};
use core::future::Future;
use core::pin::Pin;
use core::time::Duration;
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Store-bound create outcome returned by [`DurablePromises`].
///
/// Wraps [`CreateOutcome`] together with its [`PromiseStore`] handle so callers
/// can await settlement with zero arguments via [`Self::into_future`].
#[derive(Clone)]
pub struct BoundCreateOutcome<S: PromiseStore> {
    outcome: CreateOutcome,
    store: Arc<S>,
}

impl<S: PromiseStore> BoundCreateOutcome<S> {
    /// Returns `true` when this outcome created a new record.
    #[must_use]
    pub const fn is_created(&self) -> bool {
        self.outcome.is_created()
    }

    /// Returns `true` when this outcome matched an existing record.
    #[must_use]
    pub const fn is_existing(&self) -> bool {
        self.outcome.is_existing()
    }

    /// Borrows the inner [`Promise`].
    #[must_use]
    pub const fn promise(&self) -> &Promise {
        self.outcome.promise()
    }

    /// Borrows the optional [`AncestrySnapshot`] returned with this outcome.
    #[must_use]
    pub const fn ancestry(&self) -> Option<&AncestrySnapshot> {
        self.outcome.ancestry()
    }

    /// Consumes this outcome and returns the inner [`Promise`].
    #[must_use]
    pub fn into_promise(self) -> Promise {
        self.outcome.into_promise()
    }

    /// Returns the deterministic [`PromiseId`].
    #[must_use]
    pub const fn id(&self) -> PromiseId {
        self.outcome.id()
    }

    /// Borrows the promise's `unique_name`.
    #[must_use]
    pub fn unique_name(&self) -> &str {
        self.outcome.unique_name()
    }

    /// Returns the promise's current [`PromiseStatus`].
    #[must_use]
    pub const fn status(&self) -> PromiseStatus {
        self.outcome.status()
    }

    /// Borrows the optional linked [`Task`].
    #[must_use]
    pub const fn task(&self) -> Option<&Task> {
        self.outcome.task()
    }

    /// Returns the optional linked [`TaskId`].
    #[must_use]
    pub fn task_id(&self) -> Option<TaskId> {
        self.outcome.task_id()
    }

    /// Builds a [`PromiseHandle`] summary from this outcome.
    #[must_use]
    pub fn handle(&self) -> PromiseHandle {
        self.outcome.handle()
    }

    /// Consumes this outcome and returns a [`PromiseHandle`] summary.
    #[must_use]
    pub fn into_handle(self) -> PromiseHandle {
        self.outcome.into_handle()
    }

    /// Borrows the underlying [`CreateOutcome`].
    #[must_use]
    pub const fn outcome(&self) -> &CreateOutcome {
        &self.outcome
    }

    /// Consumes this wrapper and returns the underlying [`CreateOutcome`].
    #[must_use]
    pub fn into_outcome(self) -> CreateOutcome {
        self.outcome
    }
}

impl<S: PromiseStore + 'static> BoundCreateOutcome<S> {
    /// Converts this outcome into a future that resolves when the promise settles.
    pub fn into_future(
        self,
    ) -> Pin<Box<dyn Future<Output = Result<Promise, PromiseStoreError>> + Send>> {
        self.outcome.into_future(self.store)
    }
}

/// Valtron-integrated handle over any [`PromiseStore`].
#[derive(Clone)]
pub struct DurablePromises<S: PromiseStore> {
    store: Arc<S>,
    ctx: Ctx,
}

impl<S: PromiseStore> DurablePromises<S> {
    /// Builds a Valtron durable promises handle.
    #[must_use]
    pub fn new(store: Arc<S>, ctx: Ctx) -> Self {
        Self { store, ctx }
    }

    /// Borrows the underlying store.
    #[must_use]
    pub fn store(&self) -> &S {
        self.store.as_ref()
    }

    /// Borrows the Valtron context.
    #[must_use]
    pub const fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// Returns the underlying backend's immutable [`NameLimits`] by value.
    #[must_use]
    pub fn name_limits(&self) -> NameLimits {
        self.store.name_limits()
    }

    /// Creates a taskless promise idempotently by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when validation, signature check, or storage fails.
    pub async fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> Result<BoundCreateOutcome<S>, PromiseStoreError> {
        let outcome = self.store.create_promise(req).await?;
        Ok(BoundCreateOutcome {
            outcome,
            store: Arc::clone(&self.store),
        })
    }

    /// Atomically creates a promise and linked task idempotently by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when validation, signature check, or storage fails.
    pub async fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> Result<BoundCreateOutcome<S>, PromiseStoreError> {
        let outcome = self.store.create_task(req).await?;
        Ok(BoundCreateOutcome {
            outcome,
            store: Arc::clone(&self.store),
        })
    }

    /// Waits until the promise identified by `id` reaches a terminal status.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when the promise does not exist or storage fails.
    pub async fn wait_settled(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        self.store.wait_settled(id).await
    }

    /// Reads a promise by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when storage fails.
    pub async fn get_by_name(
        &self,
        unique_name: &str,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        self.store.get_by_name(unique_name).await
    }

    /// Reads a promise by its deterministic [`PromiseId`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when storage fails.
    pub async fn get_by_id(&self, id: PromiseId) -> Result<Option<Promise>, PromiseStoreError> {
        self.store.get_by_id(id).await
    }

    /// Claims a `Pending` or `Unlocked` task exclusively for the signed worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when locking fails.
    pub async fn lock_task(
        &self,
        req: SignedRequest<LockTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.lock_task(req).await
    }

    /// Extends the active lease of a `Locked` or `Blocked` task.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when renewal fails.
    pub async fn renew_lease(
        &self,
        req: SignedRequest<RenewLeaseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.renew_lease(req).await
    }

    /// Voluntarily releases the active lock held by the owning worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when release fails.
    pub async fn release_lock(
        &self,
        req: SignedRequest<ReleaseLockRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.release_lock(req).await
    }

    /// Processes server-side lease expiry.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when the promise does not exist or expiry fails.
    pub async fn expire_lease(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        self.store.expire_lease(id).await
    }

    /// Settles a taskless promise into `Resolved` or `RejectedFailed`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when settlement fails.
    pub async fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.settle_promise(req).await
    }

    /// Atomically settles a locked task and its linked promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when settlement fails.
    pub async fn settle_task(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.settle_task(req).await
    }

    /// Cancels a promise and cascades downward to still-pending descendants only.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when cancellation fails.
    pub async fn cancel(
        &self,
        req: SignedRequest<CancelPromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.cancel(req).await
    }

    /// Processes server-side deadline expiry.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when the promise does not exist or expiry fails.
    pub async fn expire_deadline(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        self.store.expire_deadline(id).await
    }

    /// Updates or clears the attached document on a pending promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when signature, authority, version, or document validation fails.
    pub async fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        self.store.update_document(req).await
    }

    /// Reads the current [`AncestrySnapshot`] for `ancestry_group_id`,
    /// optionally excluding `exclude_promise_id`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when validation or storage fails.
    pub async fn get_ancestry_latest(
        &self,
        ancestry_group_id: &str,
        exclude_promise_id: Option<PromiseId>,
    ) -> Result<AncestrySnapshot, PromiseStoreError> {
        self.store
            .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
            .await
    }

    /// Unblocks a promise awaiting an external trigger and stores its optional trigger payload.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when verification, lookup, or state transition fails.
    pub async fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> Result<TriggerOutcome, PromiseStoreError> {
        self.store.trigger_promise(req).await
    }

    /// Aggregates operational promise counts and per-action terminal failures matching `query`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when query validation or storage fails.
    pub async fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> Result<OperationalMetrics, PromiseStoreError> {
        self.store.get_operational_metrics(query).await
    }

    /// Lists dead-letter promises matching `query` in deterministic `(settled_at DESC, id DESC)` order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError`] when query validation or storage fails.
    pub async fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> Result<DeadLetterPage, PromiseStoreError> {
        self.store.list_dead_letters(query).await
    }
}

#[derive(Default)]
struct ValtronExecutorSlot {
    outcome: Option<Result<Promise, ErrorTrace<WorkerError>>>,
    waker: Option<core::task::Waker>,
}

struct ValtronExecutorFuture {
    slot: Arc<std::sync::Mutex<ValtronExecutorSlot>>,
}

impl Future for ValtronExecutorFuture {
    type Output = Result<Promise, ErrorTrace<WorkerError>>;

    fn poll(
        self: Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        let mut guard = self
            .slot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(outcome) = guard.outcome.take() {
            return core::task::Poll::Ready(outcome);
        }
        guard.waker = Some(cx.waker().clone());
        core::task::Poll::Pending
    }
}

/// [`TaskExecutor`] that schedules worker dispatch futures on Valtron.
#[derive(Clone, Copy, Debug, Default)]
pub struct ValtronTaskExecutor;

impl ValtronTaskExecutor {
    /// Creates a [`ValtronTaskExecutor`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl TaskExecutor for ValtronTaskExecutor {
    fn execute_task(&self, fut: WorkerFuture<'static, Promise>) -> WorkerFuture<'static, Promise> {
        Box::pin(async move {
            let slot = Arc::new(std::sync::Mutex::new(ValtronExecutorSlot::default()));
            let writer = Arc::clone(&slot);
            let task = crate::valtron::from_future(async move {
                let outcome = fut.await;
                let waker = {
                    let mut guard = writer
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.outcome = Some(outcome);
                    guard.waker.take()
                };
                if let Some(waker) = waker {
                    waker.wake();
                }
            });

            #[cfg(feature = "multi")]
            crate::valtron::multi::spawn()
                .with_task(task)
                .schedule()
                .map_err(|err| {
                    ErrorTrace::new(WorkerError::Store(PromiseStoreError::Storage(format!(
                        "valtron schedule failed: {err}"
                    ))))
                })?;

            #[cfg(not(feature = "multi"))]
            crate::valtron::single::spawn()
                .with_task(task)
                .as_scheduled()
                .spawn()
                .map_err(|err| {
                    ErrorTrace::new(WorkerError::Store(PromiseStoreError::Storage(format!(
                        "valtron spawn failed: {err}"
                    ))))
                })?;

            ValtronExecutorFuture { slot }.await
        })
    }
}

impl DurableWorkerBuilder {
    /// Configures the worker to run tasks through [`ValtronTaskExecutor`].
    #[must_use]
    pub fn with_valtron_executor(self) -> Self {
        self.with_executor(Arc::new(ValtronTaskExecutor::new()))
    }
}

/// Drops an in-flight promise identifier from the worker tracking set on completion or abort.
struct InFlightGuard {
    in_flight: Arc<Mutex<BTreeSet<PromiseId>>>,
    promise_id: PromiseId,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        let mut guard = self
            .in_flight
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.remove(&self.promise_id);
    }
}

enum WorkerPollState {
    Idle,
    Polling(FutureTask<PromiseFuture<'static, Option<Promise>>>),
}

/// Valtron [`TaskIterator`] state machine that polls for pending tasks and dispatches them.
///
/// Valtron drives each poll transition and manages idle delays via [`TaskStatus::Delayed`].
pub struct DurableWorkerTask {
    worker: DurableWorker,
    capabilities: Vec<(String, String)>,
    stop: Arc<AtomicBool>,
    in_flight: Arc<Mutex<BTreeSet<PromiseId>>>,
    state: WorkerPollState,
}

impl DurableWorkerTask {
    /// Creates a new [`DurableWorkerTask`] for `worker`.
    #[must_use]
    fn new(worker: DurableWorker, stop: Arc<AtomicBool>) -> Self {
        let capabilities = worker.registry().capabilities();
        Self {
            worker,
            capabilities,
            stop,
            in_flight: Arc::new(Mutex::new(BTreeSet::new())),
            state: WorkerPollState::Idle,
        }
    }

    /// Returns the idle status used between poll attempts.
    #[must_use]
    fn idle_delay_status(&self) -> TaskStatus<(), ()> {
        let poll_ms = self.worker.config().poll_interval_ms;
        if poll_ms == 0 {
            TaskStatus::Ignore
        } else {
            TaskStatus::Delayed(Duration::from_millis(poll_ms))
        }
    }
}

impl TaskIterator for DurableWorkerTask {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.stop.load(Ordering::Acquire) {
            return None;
        }

        if matches!(self.state, WorkerPollState::Idle) {
            let at_capacity = {
                let guard = self
                    .in_flight
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                guard.len() >= self.worker.config().max_concurrent_tasks
            };
            if at_capacity {
                return Some(self.idle_delay_status());
            }

            let transport = Arc::clone(self.worker.transport());
            let capabilities = self.capabilities.clone();
            let poll_fut: PromiseFuture<'static, Option<Promise>> =
                Box::pin(async move { transport.poll_pending_task(&capabilities).await });
            self.state = WorkerPollState::Polling(crate::valtron::from_future(poll_fut));
        }

        let WorkerPollState::Polling(poll_task) = &mut self.state else {
            return Some(self.idle_delay_status());
        };

        match poll_task.next_status(ctx) {
            Some(TaskStatus::Ready(Ok(Some(promise)))) => {
                self.state = WorkerPollState::Idle;
                let inserted = {
                    let mut guard = self
                        .in_flight
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.insert(promise.id)
                };
                if !inserted {
                    return Some(self.idle_delay_status());
                }

                let worker = self.worker.clone();
                let promise_id = promise.id;
                let in_flight = Arc::clone(&self.in_flight);
                let dispatch_task = crate::valtron::from_future(async move {
                    let _guard = InFlightGuard {
                        in_flight,
                        promise_id,
                    };
                    let _ = worker.dispatch_promise_owned(promise_id).await;
                });

                if crate::valtron::send(dispatch_task).is_err() {
                    let mut guard = self
                        .in_flight
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    guard.remove(&promise_id);
                    return Some(self.idle_delay_status());
                }

                Some(TaskStatus::Ignore)
            }
            Some(TaskStatus::Ready(Ok(None) | Err(_))) | None => {
                self.state = WorkerPollState::Idle;
                Some(self.idle_delay_status())
            }
            Some(TaskStatus::Depends(readiness)) => Some(TaskStatus::Depends(readiness)),
            Some(TaskStatus::Delayed(duration)) => Some(TaskStatus::Delayed(duration)),
            Some(TaskStatus::Pending(())) => Some(TaskStatus::Pending(())),
            Some(TaskStatus::Ignore | TaskStatus::Spread(_)) => Some(TaskStatus::Ignore),
            Some(TaskStatus::Wait) => Some(TaskStatus::Wait),
            Some(TaskStatus::Init) => Some(TaskStatus::Init),
            Some(TaskStatus::Spawn(action)) => Some(TaskStatus::Spawn(action)),
        }
    }
}

impl DurableWorker {
    /// Returns a worker handle that runs tasks through [`ValtronTaskExecutor`].
    #[must_use]
    pub fn with_valtron_executor(self) -> Self {
        self.with_executor(Arc::new(ValtronTaskExecutor::new()))
    }

    /// Registers this worker on the active Valtron runtime and returns a [`RunningWorker`] handle.
    ///
    /// Valtron drives the worker's [`DurableWorkerTask`] state machine and runs claimed tasks
    /// concurrently up to [`WorkerConfig::max_concurrent_tasks`](crate::durable::promises::shared::WorkerConfig::max_concurrent_tasks).
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::InvalidConfig`] when the worker configuration is invalid.
    /// Returns [`WorkerError::Store`] when Valtron cannot schedule the worker task.
    pub fn start(self) -> WorkerResult<RunningWorker> {
        self.validate_start_config()?;
        let stop = Arc::new(AtomicBool::new(false));
        let task = DurableWorkerTask::new(self, Arc::clone(&stop));
        crate::valtron::send(task).map_err(|err| {
            ErrorTrace::new(WorkerError::Store(PromiseStoreError::Storage(format!(
                "valtron worker start failed: {err}"
            ))))
        })?;
        Ok(RunningWorker::new(stop))
    }

    /// Wraps [`DurableWorker::dispatch_promise_owned`] in a Valtron [`TaskIterator`].
    #[must_use]
    pub fn task_for(
        &self,
        promise_id: PromiseId,
    ) -> impl TaskIterator<Ready = Result<Promise, ErrorTrace<WorkerError>>, Pending = ()> + Send + 'static
    {
        crate::valtron::from_future(self.clone().dispatch_promise_owned(promise_id))
    }
}
