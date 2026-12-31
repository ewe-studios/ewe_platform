#![cfg(feature = "multi")]

use crate::valtron::multi;
pub use crate::valtron::multi::{block_on, fork_ctx, get_pool};

use crate::valtron::CancellableFutureTask;
use crate::valtron::FutureTask;
use crate::valtron::ReadyValues;
use crate::valtron::StreamConfig;
use crate::valtron::StreamTask;
use crate::valtron::ThreadedValue;
use crate::valtron::{
    collect_one, collect_result, ExecutionAction, GenericResult, NotificationItem,
    NotifyQueueStreamIterator, NotifyRecvIterator, Stream, StreamIterator, TaskIterator,
    TaskStatus, WakeCallback, WakeResult, WakeableStream,
};
use crate::valtron::{FnMutReady, FnReady, OnNext, TaskReadyResolver, TaskSpawnConfig};
use core::future::Future;
use core::sync::atomic::AtomicBool;
use foundation_context::Ctx;
use std::any::Any;
use std::sync::{Arc, Mutex};

use crate::valtron::DEFAULT_MAX_TURNS;

use super::inline_action::InlineActionBehaviour;
use crate::valtron::executors::local::NotifyQueue;
use crate::valtron::{
    BoxedExecutionEngine, BoxedPanicHandler, ConsumingIter, ExecutorError, SpawnInfo,
};

/// The parts of an inline action.
///
/// The last field is the panic handler the action installs on the task it
/// spawns, so a panic in that task reaches the same handler the builder was
/// given (issue #244).
type InlineActionParts<Done, Pending, Task> = (
    InlineActionBehaviour,
    Task,
    Arc<NotifyQueue<TaskStatus<Done, Pending>>>,
    Option<BoxedPanicHandler>,
);

pub struct InlineAction<Done, Pending, Task>(Option<InlineActionParts<Done, Pending, Task>>)
where
    Task: TaskIterator<Pending = Pending, Ready = Done> + Send + 'static;

impl<Done, Pending, Task> InlineAction<Done, Pending, Task>
where
    Done: Send + 'static,
    Pending: Send + 'static,
    Task: TaskIterator<Pending = Pending, Ready = Done> + Send + 'static,
{
    pub fn new(
        behaviour: InlineActionBehaviour,
        task: Task,
        wait_cycle: std::time::Duration,
        ctx: Ctx,
    ) -> (
        Self,
        crate::valtron::executors::local::NotifyRecvIterator<TaskStatus<Done, Pending>>,
    ) {
        let iter_chan: Arc<NotifyQueue<TaskStatus<Done, Pending>>> =
            Arc::new(NotifyQueue::unbounded());
        (
            Self(Some((behaviour, task, iter_chan.clone(), None))),
            crate::valtron::executors::local::NotifyRecvIterator::from_notify_queue(
                iter_chan, wait_cycle, ctx,
            ),
        )
    }

    pub fn from_parts(
        behaviour: InlineActionBehaviour,
        task: Task,
        channel: Arc<NotifyQueue<TaskStatus<Done, Pending>>>,
    ) -> Self {
        Self(Some((behaviour, task, channel, None)))
    }

    /// Install the handler the spawned task reports a panic to.
    ///
    /// The handler runs on the thread that polls the task, so it must be
    /// `Send + Sync`. A panic in the task still evicts it and closes the result
    /// channel; the handler only receives the payload (issue #244).
    #[must_use]
    pub fn with_panic_handler<T>(mut self, handler: T) -> Self
    where
        T: Fn(Box<dyn Any + Send>) + Send + Sync + 'static,
    {
        let boxed: BoxedPanicHandler = Box::new(handler);
        if let Some(parts) = self.0.as_mut() {
            parts.3 = Some(boxed);
        }
        self
    }
}

impl<Done, Pending, Task> ExecutionAction for InlineAction<Done, Pending, Task>
where
    Done: Send + 'static,
    Pending: Send + 'static,
    Task: TaskIterator<Pending = Pending, Ready = Done> + Send + 'static,
{
    fn apply(
        &mut self,
        key: Option<crate::synca::Entry>,
        executor: BoxedExecutionEngine,
    ) -> GenericResult<SpawnInfo> {
        if let Some((behaviour, task, channel, panic_handler)) = self.0.take() {
            let consuming_iter = ConsumingIter::new(task, channel.clone());
            let consuming_iter = match panic_handler {
                Some(handler) => consuming_iter.with_panic_handler(handler),
                None => consuming_iter,
            };
            match behaviour {
                InlineActionBehaviour::Sequenced => {
                    tracing::debug!("Sequence action for InlineAction");

                    let Some(parent) = key else {
                        return Err(Box::new(ExecutorError::ParentMustBeSupplied));
                    };

                    executor
                        .sequenced(consuming_iter.into(), parent)
                        .map_err(Into::into)
                }
                InlineActionBehaviour::LiftWithParent => {
                    tracing::debug!("Lift action for InlineAction");

                    let Some(parent) = key else {
                        return Err(Box::new(ExecutorError::ParentMustBeSupplied));
                    };

                    executor
                        .lift(consuming_iter.into(), Some(parent))
                        .map_err(Into::into)
                }
                InlineActionBehaviour::Lift => {
                    tracing::debug!("Lift action for InlineAction");
                    executor
                        .lift(consuming_iter.into(), key)
                        .map_err(Into::into)
                }
                InlineActionBehaviour::Schedule => {
                    tracing::debug!("Schedule action for InlineAction");
                    executor.schedule(consuming_iter.into()).map_err(Into::into)
                }
                InlineActionBehaviour::Broadcast => {
                    tracing::debug!("Broadcast action for InlineAction");
                    executor
                        .broadcast(consuming_iter.into())
                        .map_err(Into::into)
                }
            }
        } else {
            Err("Action has being used up".into())
        }
    }
}

#[must_use]
pub fn initialize_pool(
    seed_for_rng: u64,
    user_thread_num: Option<usize>,
) -> crate::valtron::multi::PoolGuard {
    initialize_pool_with_ctx(
        seed_for_rng,
        user_thread_num,
        crate::valtron::executors::single::seeded_root_with_env(seed_for_rng, None),
    )
}

/// [`initialize_pool`] with an explicit engine root.
///
/// Every task the pool drives gets a fork of `root`. This is the startup hook
/// for a deterministic simulation test (DST).
#[must_use]
pub fn initialize_pool_with_ctx(
    seed_for_rng: u64,
    user_thread_num: Option<usize>,
    root: Ctx,
) -> crate::valtron::multi::PoolGuard {
    root.assert_minimum();
    tracing::debug!("Starting under feature=multi");
    multi::initialize_pool_with_ctx(seed_for_rng, user_thread_num, root)
}

/// [`initialize_pool_with_ctx`] with a slow-poll watchdog threshold.
///
/// WHY: both `#[valtron]` and `#[valtron_test]` must turn the watchdog on
/// without naming every other `PoolConfig` field, and the same call must
/// compile in the single-threaded build.
/// WHAT: builds a default `PoolConfig` with `slow_poll_warning` set and starts
/// the pool. `None` disables the check.
#[must_use]
pub fn initialize_pool_with_slow_poll_warning(
    seed_for_rng: u64,
    user_thread_num: Option<usize>,
    slow_poll_warning: Option<std::time::Duration>,
    root: Ctx,
) -> crate::valtron::multi::PoolGuard {
    root.assert_minimum();
    tracing::debug!("Starting under feature=multi");
    multi::initialize_pool_with_slow_poll_warning(
        seed_for_rng,
        user_thread_num,
        slow_poll_warning,
        root,
    )
}

/// Return `true` when the multi-threaded pool runs in this process.
#[must_use]
pub fn is_pool_initialized() -> bool {
    multi::is_pool_initialized()
}

/// Start the pool with a slow-poll watchdog threshold only when no pool runs.
///
/// Returns `None` when a pool already runs in this process. The caller holds
/// no guard, so exiting the caller keeps the outer pool active and does not
/// block on the pool lifecycle gate. Returns `Some(PoolGuard)` when this call
/// starts a new pool.
#[must_use]
pub fn initialize_pool_if_uninitialized_with_slow_poll_warning(
    seed_for_rng: u64,
    user_thread_num: Option<usize>,
    slow_poll_warning: Option<std::time::Duration>,
    root: Ctx,
) -> Option<crate::valtron::multi::PoolGuard> {
    root.assert_minimum();
    if multi::is_pool_initialized() {
        tracing::debug!("Valtron pool already active; skip pool initialization");
        return None;
    }
    Some(initialize_pool_with_slow_poll_warning(
        seed_for_rng,
        user_thread_num,
        slow_poll_warning,
        root,
    ))
}

/// Make the calling thread able to drive valtron work set up by
/// [`initialize_pool`] on another thread.
///
/// Under `multi` the pool is process-wide, so every thread can already reach
/// it and this is a no-op. Without `multi` the engine is thread-local and the
/// same function initializes it for the calling thread; callers use it so
/// their code is correct in both configurations.
pub fn initialize_current_thread(seed_for_rng: u64) {
    initialize_current_thread_with_ctx(
        seed_for_rng,
        crate::valtron::ctx::seeded_root(seed_for_rng),
    );
}

/// [`initialize_current_thread`] with an explicit engine root.
///
/// Under `multi` this is a no-op, because the process-wide pool already holds
/// its root.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature matches the single-threaded build, where the root is consumed"
)]
pub fn initialize_current_thread_with_ctx(_seed_for_rng: u64, root: Ctx) {
    // Under `multi` the pool is process-wide, so this is a no-op. Check the
    // boundary anyway: the same call is the startup path in the single-threaded
    // build.
    root.assert_minimum();
}

/// [`initialize_current_thread_with_ctx`] with a slow-poll watchdog threshold.
///
/// Under `multi` this is a no-op: the pool workers were started with the
/// threshold already, so the calling thread has nothing to install.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature matches the single-threaded build, where the root is consumed"
)]
pub fn initialize_current_thread_with_slow_poll_warning(
    _seed_for_rng: u64,
    _slow_poll_warning: Option<std::time::Duration>,
    root: Ctx,
) {
    // See `initialize_current_thread_with_ctx`: no-op under `multi`, checked
    // boundary.
    root.assert_minimum();
}

/// Submit a blocking closure for execution on the appropriate background executor.
///
/// WHY: Unified API for background work across all platforms/configurations
/// WHAT: Delegates to `multi::run_background_job` or `single::run_background_job`
/// HOW: Uses the same `#[cfg]` dispatch pattern as `execute()` and `send()`
///
/// ## Platform Selection
///
/// | Platform | Feature | Behavior |
/// |----------|---------|----------|
/// | WASM     | any     | Inline execution (single-threaded) |
/// | Native   | none    | Inline execution (single-threaded) |
/// | Native   | `multi` | Submitted to `BackgroundJobRegistry` pool |
///
/// # Errors
///
/// Returns an error if the job cannot be submitted (pool not initialized or shut down),
/// or if the closure panics in single-threaded mode.
pub fn run_background_job(job: impl FnOnce() + Send + 'static) -> GenericResult<()> {
    #[cfg(target_family = "wasm")]
    {
        super::single::run_background_job(job)
    }

    #[cfg(not(target_family = "wasm"))]
    {
        super::multi::run_background_job(job)
    }
}

/// Execute a task using the appropriate executor for the current platform/features.
///
/// ## Platform Selection
///
/// | Platform | Feature | Executor Used |
/// |----------|---------|---------------|
/// | WASM     | any     | `single`      |
/// | Native   | none    | `single`      |
/// | Native   | `multi` | `multi`       |
///
/// ## Example
///
/// ```
/// use foundation_core::valtron::{
///     execute_as_task, initialize_pool, Ctx, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(u32);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         if self.0 == 0 {
///             return None;
///         }
///         self.0 -= 1;
///         Some(TaskStatus::Ready(self.0 + 1))
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let iter = execute_as_task(MyTask(3), None).expect("schedule the task");
/// let mut values: Vec<u32> = iter
///     .filter_map(|status| match status {
///         TaskStatus::Ready(value) => Some(value),
///         _ => None,
///     })
///     .collect();
/// values.sort_unstable();
/// assert_eq!(values, vec![1, 2, 3]);
/// ```
///
/// WHY: Provides single API that works across all platforms/configurations
/// WHAT: Auto-selects executor based on compile-time configuration
///
/// This function selects the correct executor at compile time:
/// - On `wasm32` targets it uses the single-threaded executor.
/// - On native targets without the `multi` feature it uses the single-threaded executor.
/// - On native targets with the `multi` feature it uses the multi-threaded executor.
///
/// # Arguments
///
/// - `task`: The task to execute. It must implement the [`TaskIterator`] trait and satisfy the
///   required `Send + 'static` bounds for the selected executor.
/// - `wait_cycle`: Optional polling/wait duration used by the executor when creating the iterator.
///   If `None` the function uses [`DEFAULT_WAIT_CYCLE`].
///
/// # Returns
///
/// Returns a [`GenericResult`] wrapping a `RecvIterator` over `TaskStatus`. On success the
/// `Ok` variant contains an iterator that yields `TaskStatus::Ready` / `TaskStatus::Pending`
/// values produced by the scheduled task. On error the `Err` variant contains an error from the
/// underlying scheduling/spawn operation.
///
/// # Errors
///
/// This function returns an error if scheduling the task with the chosen executor fails. Possible
/// reasons include executor initialization issues or errors returned by the spawn builder
/// (`schedule_iter` implementation). The concrete error type is the one used by [`GenericResult`]
/// in this crate and will contain additional context about the failure.
///
/// # Panics
///
/// This function does not panic under normal operation. However, panics can occur if:
/// - The provided task implementation panics when polled or when executed by the executor.
/// - The underlying executor implementation or thread pool panics internally.
///
/// In general, avoid panics in task implementations to prevent terminating worker threads or the
/// host process.
///
/// # Type bounds
///
/// The required trait bounds ensure the task and produced values are safe to send between
/// threads when the multi-threaded executor is selected.
///
/// WHY: Provides single API that works across all platforms/configurations
/// WHAT: Auto-selects executor based on compile-time configuration
pub fn execute_as_task<T>(
    task: T,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<DrivenRecvIterator<T>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    use crate::valtron::multi;

    tracing::debug!("Executing as a multi-threaded stream in no-wasm with multi=off");

    // Schedule task and get iterator
    let iter = multi::spawn()
        .with_task(task)
        .schedule_iter(wait_cycle.unwrap_or_else(|| StreamConfig::default().wait_cycle))?;

    Ok(drive_receiver(iter))
}

/// `execute_stream` unlike [`execute_as_task`] returns a `DrivenStreamIterator`
/// which hides the underlying mechanics of handling `TaskStatus`. The stream
/// iterator will internally manage different task states, send any required
/// spawn events to the executor as tasks request additional work, and present a
/// simpler, higher-level sequence of produced values to the caller.
///
/// This function follows the same platform/feature selection as [`execute`]:
/// - On `wasm32` targets it uses the single-threaded executor.
/// - On native targets without the `multi` feature it uses the single-threaded executor.
/// - On native targets with the `multi` feature it uses the multi-threaded executor.
///
/// # Arguments
///
/// - `task`: The task to execute. Must implement [`TaskIterator`] and satisfy the
///   required `Send + 'static` bounds for the selected executor.
/// - `wait_cycle`: Optional polling/wait duration used by the executor when
///   creating the stream iterator. If `None`, the function uses
///   [`DEFAULT_WAIT_CYCLE`]. This value controls how long the executor will
///   wait/poll between checks for task progress in single-threaded modes
///   (and may be used by multi-threaded executors to control scheduling
///   behavior).
///
/// # Returns
///
/// Returns a [`GenericResult`] wrapping a `DrivenStreamIterator` over the task's
/// produced values. On success the `Ok` variant contains a stream-style
/// iterator that yields ready values (and may represent pending/ready events
/// internally). On error the `Err` variant contains an error from the
/// underlying scheduling/spawn operation.
///
/// # Errors
///
/// This function returns an error if scheduling the task with the chosen
/// executor fails. Possible reasons include:
/// - Executor or thread pool initialization problems.
/// - Errors returned by the spawn/schedule builder used by the executor
///   (for example failures constructing the iterator).
///
/// The concrete error type is the one used by [`GenericResult`] in this crate
/// and will contain additional context about the failure.
///
/// # Panics
///
/// This function does not intentionally panic. However, panics may occur if:
/// - The provided task implementation panics while being polled or executed by
///   the executor.
/// - The underlying executor implementation or thread pool panics internally.
///
/// Avoid panics in task implementations to prevent terminating worker threads
/// or the host process.
///
/// # Type bounds
///
/// The required trait bounds ensure the task and produced values are safe to
/// send between threads when the multi-threaded executor is selected:
/// - `T: TaskIterator + Send + 'static`
/// - `T::Ready: Send + 'static`
/// - `T::Pending: Send + 'static`
///
/// WHY: Provides single API that works across all platforms/configurations.
/// WHAT: Auto-selects executor based on compile-time configuration and returns a
/// higher-level stream iterator that simplifies consuming produced values.
pub fn execute<T>(
    task: T,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<DrivenStreamIterator<T>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    if !multi::is_pool_initialized() {
        return Err("valtron pool not initialized (call initialize_pool or use #[valtron])".into());
    }
    tracing::debug!("Executing as a multi-threaded stream in no-wasm");

    // Schedule task and get iterator with defaults
    // Note: wait_cycle is not used directly; the StreamConfig park_duration default is used.
    let iter = multi::spawn().with_task(task).stream_iter_with_config(
        wait_cycle.unwrap_or_else(|| StreamConfig::default().park_duration),
        DEFAULT_MAX_TURNS,
    )?;

    Ok(drive_stream(iter))
}

/// Execute a task with custom [`StreamConfig`] for fine-grained control.
///
/// This function allows configuring:
/// - `wait_cycle`: Executor polling duration
/// - `max_turns`: Poll attempts before yielding in `NotifyQueueStreamIterator`
/// - `park_duration`: Thread park duration when queue is empty
///
/// # Arguments
///
/// - `task`: The task to execute
/// - `config`: `StreamConfig` with execution parameters
///
/// # Returns
///
/// Returns a [`GenericResult`] wrapping a `DrivenStreamIterator`.
///
/// # Errors
///
/// Returns an error if scheduling the task fails.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{
///     execute_with_config, initialize_pool, Ctx, Stream, StreamConfig, TaskIterator,
///     TaskStatus,
/// };
/// use std::time::Duration;
///
/// struct MyTask(u32);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         if self.0 == 0 {
///             return None;
///         }
///         self.0 -= 1;
///         Some(TaskStatus::Ready(self.0 + 1))
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let config = StreamConfig::default()
///     .with_max_turns(50)
///     .with_park_duration(Duration::from_nanos(50));
///
/// let values: Vec<u32> = execute_with_config(MyTask(3), config)
///     .expect("schedule the task")
///     .filter_map(|item| match item {
///         Stream::Next(value) => Some(value),
///         _ => None,
///     })
///     .collect();
/// assert_eq!(values, vec![3, 2, 1]);
/// ```
pub fn execute_with_config<T>(
    task: T,
    config: StreamConfig,
) -> GenericResult<DrivenStreamIterator<T>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    use crate::valtron::multi;

    tracing::debug!("Executing as a multi-threaded stream in no-wasm with config");

    // Schedule task and get iterator with config
    // Note: wait_cycle parameter is used as park_duration in NotifyQueueStreamIterator
    let iter = multi::spawn()
        .with_task(task)
        .stream_iter_with_config(config.park_duration, config.max_turns)?;

    Ok(drive_stream(iter))
}

/// Send a task for execution without a need to get back any replies
/// using the appropriate executor for the current platform/features.
///
/// # Errors
///
/// Returns an error if scheduling the task with the chosen executor fails. Possible
/// reasons include executor initialization issues or errors returned by the spawn builder.
///
/// WHY: Provides single API that works across all platforms/configurations
/// WHAT: Auto-selects executor based on compile-time configuration
pub fn send<T>(task: T) -> GenericResult<()>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    if !multi::is_pool_initialized() {
        return Err("valtron pool not initialized (call initialize_pool or use #[valtron])".into());
    }
    tracing::debug!("Executing as a multi-threaded stream in no-wasm");

    // Schedule task and get iterator
    multi::spawn().with_task(task).schedule()?;

    Ok(())
}

// ============================================================================
// run_future_iter - Unified Future executor (all feature configurations)
// ============================================================================

/// Execute a future that produces an iterator, returning results as an Iterator.
///
/// WHY: Single unified API across all feature configurations (multi, std, `no_std`)
/// WHAT: Creates `ThreadedIterFuture` with configured `queue_size` and backpressure,
///       calls `execute()`, and returns the resulting iterator
///
/// In multi-threaded mode: Spawns background job, returns Result<Iterator, Error>
/// In single-threaded/no-std mode: Polls inline, returns Ok(Iterator)
///
/// # Errors
/// This function does not return an error. The result is always `Ok`.
pub fn run_future_iter<F, Fut, I, T, E>(
    future_fn: F,
    queue_size: Option<usize>,
    backpressure_sleep: Option<std::time::Duration>,
    ctx: Ctx,
) -> crate::valtron::GenericResult<impl Iterator<Item = ThreadedValue<T, E>>>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = Result<I, E>> + 'static,
    I: Iterator<Item = Result<T, E>> + 'static,
    T: Send + 'static,
    E: Send + 'static,
{
    use crate::valtron::ThreadedIterFuture;

    let defaults = crate::valtron::ThreadedIterFutureConfig::default();
    tracing::debug!("Executing as a multi-threaded future iterator");
    let threaded = ThreadedIterFuture::with_backpressure_wait(
        future_fn,
        queue_size.unwrap_or(defaults.queue_size),
        backpressure_sleep.or(defaults.backpressure_wait),
    );
    threaded.execute(ctx)
}

// ============================================================================
// block_on_collect - Execute Future through unified executor
// ============================================================================

/// Block the calling thread until `future` completes, collecting every `Ready`
/// output it produced into a `Vec` (native — requires `Send`).
///
/// # WASM-unsafe: native-only
///
/// This is a *blocking* helper — the `collect()` is inherent, because a future
/// has no stream to return — so it never yields to the JS event loop and
/// deadlocks the single-threaded wasm isolate. Prefer [`run_future_iter`] (a
/// lazy iterator that yields [`ThreadedValue::Waiting`] while pending) or the
/// parking stream bridges (`into_future_stream` / `into_next_stream`). Keep this
/// helper for native callers that genuinely need a run-to-completion block.
///
/// WHY: The unified executor's `DrivenRecvIterator` may yield several `Ready`
/// values (a future can spawn sub-tasks), so "run to completion" here means
/// "gather them all", not "return the first".
///
/// WHAT: Wraps future in `FutureTask` and executes via unified executor.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn block_on_collect<F>(future: F) -> crate::valtron::GenericResult<Vec<F::Output>>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let task = FutureTask::new(future);

    let iter: DrivenRecvIterator<FutureTask<F>> = execute_as_task(task, None)?;
    let values_iter = ReadyValues::new(iter);
    let values: Vec<F::Output> = values_iter
        .filter_map(super::super::task::ReadyValue::inner)
        .collect();

    Ok(values)
}

// ============================================================================
// Convenience Functions
// ============================================================================

/// Wrap a stream into a `TaskIterator` (native - requires Send).
///
/// WHY: Convenient helper to create `StreamTask`
/// WHAT: Returns `StreamTask` wrapping the given stream
pub fn from_stream<S>(stream: S) -> StreamTask<S>
where
    S: futures_core::Stream + Send + 'static,
    S::Item: Send + 'static,
{
    StreamTask::new(stream)
}

/// Wrap a future into a `TaskIterator` (native - requires Send).
///
/// WHY: Convenient helper to create `FutureTask`
/// WHAT: Returns `FutureTask` wrapping the given future
pub fn from_future<F>(future: F) -> FutureTask<F>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    FutureTask::new(future)
}

// ===========================================
// Future based iterators methods
// ===========================================

/// `from_future` creates a new [`DrivenTaskIterator<FutureTask<S>>`]
/// task iterator which will internally drive the state of the stream in single threaded
/// environments or rely on the multi-threaded executor in multi-threaded environments.
///
/// This makes it easy to hide away the need to litter your project codebase with `run_until`
/// types of function calls and abstract out that portion.
///
/// It relies on the `drive_iter` method to drive the state of the stream which internally
/// uses the [`run_until_next_state`] function.
pub fn drive_future<F>(future: F, ctx: Ctx) -> DrivenTaskIterator<FutureTask<F>>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    drive_iterator(crate::valtron::from_future(future), ctx)
}

/// `drive_future_stream` creates a new [`DrivenTaskIterator<StreamTask<S>>`]
/// task iterator which will internally drive the state of the stream in single threaded
/// environments or rely on the multi-threaded executor in multi-threaded environments.
///
/// This makes it easy to hide away the need to litter your project codebase with `run_until`
/// types of function calls and abstract out that portion.
///
/// It relies on the `drive_iter` method to drive the state of the stream which internally
/// uses the [`run_until_next_state`] function.
pub fn drive_future_stream<S>(stream: S, ctx: Ctx) -> DrivenTaskIterator<StreamTask<S>>
where
    S: futures_core::Stream + Send + 'static,
    S::Item: Send + 'static,
{
    drive_iterator(crate::valtron::from_stream(stream), ctx)
}

/// Wrap a future into a [`CancellableFutureTask`] (native — requires Send).
pub fn from_cancellable_future<F>(future: F, cancel: Arc<AtomicBool>) -> CancellableFutureTask<F>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    CancellableFutureTask::new(future, cancel)
}

/// Create a new cancel signal (shared `Arc<AtomicBool>` set to `false`).
#[must_use]
pub fn cancel_signal() -> Arc<AtomicBool> {
    Arc::new(AtomicBool::new(false))
}

/// Schedule a cancellable future on the valtron executor.
///
/// Returns `(stream, cancel_signal)` — the caller keeps the signal
/// and sets it to `true` to cancel the in-flight future. The stream
/// yields `Stream<Result<F::Output, CancelOutcome>, ()>`.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn drive_cancellable_future<F>(
    future: F,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<(
    DrivenStreamIterator<CancellableFutureTask<F>>,
    Arc<AtomicBool>,
)>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let signal = cancel_signal();
    let task = from_cancellable_future(future, Arc::clone(&signal));
    let stream = execute(task, wait_cycle)?;
    Ok((stream, signal))
}

/// The streams and cancel signals returned by a cancellable fan-out.
pub type CancellableFuturesResult<F> = GenericResult<(
    CollectNextFromAllStream<CancellableFutureTask<F>>,
    Vec<Arc<AtomicBool>>,
)>;

/// Schedule multiple cancellable futures in parallel and collect results as they arrive.
///
/// Returns `(stream, cancel_signals)` — one signal per future. Setting any
/// signal cancels the corresponding future.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn execute_cancellable_futures<F>(
    futures: Vec<F>,
    wait_cycle: Option<std::time::Duration>,
) -> CancellableFuturesResult<F>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let mut signals = Vec::with_capacity(futures.len());
    let tasks: Vec<CancellableFutureTask<F>> = futures
        .into_iter()
        .map(|f| {
            let sig = cancel_signal();
            signals.push(Arc::clone(&sig));
            from_cancellable_future(f, sig)
        })
        .collect();
    let stream = execute_collect_next_from_all(tasks, wait_cycle)?;
    Ok((stream, signals))
}

// ===========================================
// inline iterator creation methods
// ===========================================

// ===========================================
// inline iterator creation methods
// ===========================================

/// Creates an `InlineAction` + `DrivenRecvIterator` pair — a convenience
/// wrapper combining [`InlineAction::new`] + [`drive_receiver`].
#[must_use]
pub fn inlined_task<Done, Pending, Task>(
    behaviour: InlineActionBehaviour,
    task: Task,
    wait_cycle: std::time::Duration,
    ctx: Ctx,
) -> (InlineAction<Done, Pending, Task>, DrivenRecvIterator<Task>)
where
    Done: Send + 'static,
    Pending: Send + 'static,
    Task: TaskIterator<Pending = Pending, Ready = Done> + Send + 'static,
{
    let (task_action, task_receiver) = InlineAction::new(behaviour, task, wait_cycle, ctx);
    (task_action, drive_receiver(task_receiver))
}

// ===========================================
// Iterator driver methods
// ===========================================

/// [`drive_iterator`] provides a convenient function to
/// provide a wrapped stream that internally automatically
/// calls the execution methods in the situations of single threaded
/// or wasm context will auto-drive the execution engine.
#[must_use]
#[tracing::instrument(skip(incoming, ctx))]
pub fn drive_iterator<T>(incoming: T, ctx: Ctx) -> DrivenTaskIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    DrivenTaskIterator::new(incoming, ctx)
}

/// [`drive_receiver`] provides a convenient function to
/// provide a wrapped stream that internally automatically
/// calls the execution methods in the situations of single threaded
/// or wasm context will auto-drive the execution engine.
#[must_use]
#[tracing::instrument(skip(incoming))]
pub fn drive_receiver<T>(
    incoming: NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>,
) -> DrivenRecvIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    DrivenRecvIterator::new(incoming)
}

/// [`drive_stream`] provides a convenient function to
/// provide a wrapped stream that internally automatically
/// calls the execution methods in the situations of single threaded
/// or wasm context will auto-drive the execution engine.
#[must_use]
#[tracing::instrument(skip(incoming))]
pub fn drive_stream<T>(
    incoming: NotifyQueueStreamIterator<T::Ready, T::Pending>,
) -> DrivenStreamIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    DrivenStreamIterator::new(incoming)
}

// ============================================================================
// Sync boundary helpers
// ============================================================================

/// WHY: Many operations produce a single result. Callers want `Result<T>`,
/// not `Result<Vec<T>>`.
///
/// WHAT: Schedules a `TaskIterator` on the Valtron executor, blocks until
/// the first `Stream::Next` value, and returns it directly.
///
/// HOW: Calls `execute(task, None)` to schedule, then `collect_one` to
/// extract the first result.
///
/// Use sparingly — prefer returning streams to callers. This is the
/// single-value counterpart to `sync_one` (which returns `Vec`).
///
/// # Errors
///
/// Returns an error if the task could not be scheduled, or if the stream
/// exhausted without producing any `Next` value.
///
/// # Examples
///
/// ```
/// use foundation_core::valtron::{
///     initialize_pool, sync_collect_one, Ctx, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(Option<u32>);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         self.0.take().map(TaskStatus::Ready)
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let value: u32 = sync_collect_one(MyTask(Some(42))).expect("run the task");
/// assert_eq!(value, 42);
/// ```
pub fn sync_collect_one<T>(task: T) -> GenericResult<T::Ready>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    let stream = execute(task, None)?;
    collect_one(stream).ok_or_else(|| "sync_collect_one: stream produced no result".into())
}

/// Iterate an async stream from synchronous code: the sync boundary for an
/// async-first API (`for event in run_stream_iter(turn.events())? { .. }`).
///
/// WHY: APIs are written once, async (they wait by parking, so they work on
/// every target). Sync callers should not need a second API — they wrap the
/// async one here, the stream counterpart of [`run_future_iter`] and [`block_on_future`].
///
/// WHAT: Schedules `stream` as a valtron task ([`from_stream`]) and returns a
/// plain `Iterator` over its items ([`next_values`](crate::valtron::next_values)).
/// Each `next()` waits for the next item the way [`block_on_future`] waits
/// for its result; the iterator ends when the stream does.
///
/// Not for single-threaded wasm request handlers: there, consume the stream
/// with `.await` so the event loop can deliver its I/O.
///
/// # Errors
///
/// When the task cannot be scheduled (e.g. the pool is not initialized).
pub fn run_stream_iter<S>(
    stream: S,
) -> GenericResult<crate::valtron::StreamValues<S::Item, DrivenStreamIterator<StreamTask<S>>>>
where
    S: futures_core::Stream + Send + 'static,
    S::Item: Send + 'static,
{
    Ok(crate::valtron::StreamValues::new(
        crate::valtron::next_values(execute(from_stream(stream), None)?),
    ))
}

/// Block the calling thread until `future` completes, returning its output
/// (multi-threaded executor variant — Decision 00 Level 3 / feature 00-F3).
///
/// WHY: `#[valtron] async fn` / `#[valtron_test] async fn` need a run-to-completion
/// driver for the user's async body. This is the executor-agnostic entry the macro
/// expands to; the pool must already be initialized (the macro does that first).
///
/// WHAT: Wraps `future` as a `FutureTask`, schedules it on the running pool, and
/// blocks the caller until the single `Ready` result arrives.
///
/// HOW: `sync_collect_one(from_future(future))` — the pool workers poll the future,
/// which **parks** on `Pending` (feature 00-F1) rather than busy-spinning, while the
/// caller blocks on the result channel (no spin).
///
/// # Panics
/// Panics if the future never yields a result — only possible if the pool was not
/// initialized or was torn down before completion (a setup bug).
/// [`block_on_future`], for valtron's own macros (via `valtron::__private`).
#[doc(hidden)]
pub fn block_on_future_unchecked<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    block_on_future(future)
}

/// # Panics
/// Re-raises the panic of the future when the future panics on a pool worker,
/// so the caller sees the original message. Panics with its own message if the
/// future produced no result, which happens when the pool is not initialized or
/// is torn down early.
pub fn block_on_future<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    // The pool polls the future on a worker thread. If that poll panics, the
    // executor's `catch_unwind` keeps the worker alive, closes the result
    // channel, and drops the payload. Without capturing the payload the caller
    // would see the generic "produced no result" panic, which hides the real
    // assertion failure (issue #242). Capture it and re-raise it here.
    //
    // WHY this design: the payload is produced on a worker and the caller waits
    // on the result stream, so the payload needs a channel of its own. The
    // builder's panic handler is that channel; it runs on the worker inside the
    // same `catch_unwind` arm that closes the result queue, so by the time
    // `collect_one` returns `None` the slot is written.
    let panic_slot: Arc<Mutex<Option<Box<dyn Any + Send>>>> = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&panic_slot);

    let stream = execute_with_panic_handler(from_future(future), None, move |payload| {
        let mut slot = capture
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Keep the first payload: the first panic is the root cause.
        if slot.is_none() {
            *slot = Some(payload);
        }
    });

    let output = match stream {
        Ok(stream) => collect_one(stream),
        // Scheduling failed. That is the genuine "pool not initialized or torn
        // down early" case, so keep the original message and add the cause.
        Err(err) => panic!(
            "block_on_future: the future produced no result (pool not initialized or torn down early): {err}"
        ),
    };

    let Some(output) = output else {
        // The stream ended without a value. If a worker captured a panic
        // payload, the task panicked: re-raise the original panic.
        let payload = panic_slot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        match payload {
            Some(payload) => std::panic::resume_unwind(payload),
            None => panic!(
                "block_on_future: the future produced no result (pool not initialized or torn down early)"
            ),
        }
    };
    output
}

/// Schedule `task` on the pool with a panic handler attached.
///
/// WHY: [`execute`] drops the payload of a task that panics on a worker (the
/// worker's `catch_unwind` reports the panic and closes the result channel).
/// A caller that must re-raise the original panic — [`block_on_future`] on
/// behalf of `#[valtron]`/`#[valtron_test]` (issue #242) — supplies this
/// handler to receive the payload on the worker thread.
/// WHAT: like [`execute`], but the builder's panic handler is wired into the
/// stream consumer.
fn execute_with_panic_handler<T, H>(
    task: T,
    wait_cycle: Option<std::time::Duration>,
    panic_handler: H,
) -> GenericResult<DrivenStreamIterator<T>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
    H: Fn(Box<dyn Any + Send>) + Send + Sync + 'static,
{
    if !multi::is_pool_initialized() {
        return Err("valtron pool not initialized (call initialize_pool or use #[valtron])".into());
    }

    let iter = multi::spawn()
        .with_task(task)
        .with_panic_handler(panic_handler)
        .stream_iter_with_config(
            wait_cycle.unwrap_or_else(|| StreamConfig::default().park_duration),
            DEFAULT_MAX_TURNS,
        )?;

    Ok(drive_stream(iter))
}

/// WHY: Provides an ergonomic sync escape hatch for executing a single task
/// and blocking until all results are collected.
///
/// WHAT: Schedules a `TaskIterator` on the Valtron executor via `execute()`,
/// then drains the returned stream with `collect_result`.
///
/// HOW: Calls `execute(task, None)` to schedule, then `collect_result` to
/// block and collect all `Stream::Next` values.
///
/// Use sparingly — prefer returning streams to callers so they can compose
/// and parallelize. This is appropriate for one-shot initializations,
/// migrations, or CLI tools where there is nothing to parallelize.
///
/// # Errors
///
/// Returns an error if the task could not be scheduled on the executor
/// (e.g., pool not initialized).
///
/// # Examples
///
/// ```
/// use foundation_core::valtron::{
///     initialize_pool, sync_one, Ctx, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(u32);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         if self.0 == 0 {
///             return None;
///         }
///         self.0 -= 1;
///         Some(TaskStatus::Ready(self.0 + 1))
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let mut results: Vec<u32> = sync_one(MyTask(3)).expect("run the task");
/// results.sort_unstable();
/// assert_eq!(results, vec![1, 2, 3]);
/// ```
pub fn sync_one<T>(task: T) -> GenericResult<Vec<T::Ready>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    let stream = execute(task, None)?;
    Ok(collect_result(stream))
}

/// WHY: Enables parallel execution of multiple homogeneous tasks with a
/// single blocking collection point.
///
/// WHAT: Schedules all tasks in parallel via `execute_collect_all`, then
/// blocks until every task has produced its result.
///
/// HOW: `execute_collect_all` buffers results internally and yields a single
/// `Stream::Next(Vec<T::Ready>)` when all tasks complete. We drain with
/// `collect_result` and flatten into the final `Vec<T::Ready>`.
///
/// For heterogeneous tasks (different `Ready` types), call `execute()`
/// on each individually — they still run in parallel on the pool — then
/// `collect_result` each stream at the boundary.
///
/// # Errors
///
/// Returns an error if any task could not be scheduled on the executor.
///
/// # Examples
///
/// ```
/// use foundation_core::valtron::{
///     initialize_pool, sync_all, Ctx, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(u32);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         if self.0 == 0 {
///             return None;
///         }
///         self.0 -= 1;
///         Some(TaskStatus::Ready(self.0 + 1))
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let tasks = vec![MyTask(3), MyTask(2), MyTask(1)];
/// let mut all_results: Vec<u32> = sync_all(tasks).expect("run every task");
/// all_results.sort_unstable();
/// assert_eq!(all_results, vec![1, 1, 1, 2, 2, 3]);
/// ```
pub fn sync_all<T>(tasks: Vec<T>) -> GenericResult<Vec<T::Ready>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    if tasks.is_empty() {
        return Err("empty tasks not allowed".into());
    }

    let mut stream = execute_collect_all(tasks, None)?;
    // execute_collect_all yields Pending(count) while in flight, then a single
    // Next(Vec<T::Ready>) when all complete. filter_map skips non-Next items.
    stream
        .find_map(|s| match s {
            Stream::Next(v) => Some(v),
            _ => None,
        })
        .ok_or_else(|| "sync_all: no results produced by execute_collect_all".into())
}

// ============================================================================
// Feature 03: Collection Combinators
// ============================================================================

/// Execute multiple `TaskIterators` in parallel and collect their results.
///
/// This function takes a vector of `TaskIterators`, executes them in parallel
/// using `execute()`, and returns a `CollectAllStream` that aggregates their
/// outputs. The returned iterator yields `Stream<Vec<D>, P>` variants:
/// - `Stream::Pending(count)` while any sources are still pending
/// - `Stream::Next(Vec<D>)` when all sources complete
/// - `Stream::Delayed(duration)` if any source is delayed
///
/// # Arguments
///
/// * `tasks` - Vector of `TaskIterators` to execute in parallel
/// * `wait_cycle` - Optional polling duration (defaults to `DEFAULT_WAIT_CYCLE`)
///
/// # Returns
///
/// Returns a `CollectAllStream` that aggregates outputs from all tasks.
///
/// # Errors
///
/// Returns an error if scheduling any of the provided tasks fails. This includes
/// executor initialization issues or errors returned by the spawn builder for
/// any individual task in the vector.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{
///     execute_collect_all, initialize_pool, Ctx, Stream, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(u32);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         if self.0 == 0 {
///             return None;
///         }
///         self.0 -= 1;
///         Some(TaskStatus::Ready(self.0 + 1))
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let tasks = vec![MyTask(3), MyTask(2)];
/// let collected = execute_collect_all(tasks, None).expect("schedule the tasks");
///
/// let mut results = Vec::new();
/// for stream_item in collected {
///     match stream_item {
///         Stream::Pending(_) => continue,
///         Stream::Next(values) => results.extend(values),
///         _ => continue,
///     }
/// }
/// results.sort_unstable();
/// assert_eq!(results, vec![1, 1, 2, 2, 3]);
/// ```
pub fn execute_collect_all<T>(
    tasks: Vec<T>,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<CollectAllTaskStream<T>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    let streams: Vec<DrivenStreamIterator<T>> = tasks
        .into_iter()
        .map(|t| execute(t, wait_cycle))
        .collect::<GenericResult<_>>()?;

    Ok(CollectAllTaskStream::new(streams))
}

// ===========================================
// Iterator Execution Drivenrs: Making seamless call to next without
// bothering about driving execution directly in your business logic.
// ===========================================

///[`DrivenTaskIterator`] is a wrapper around a [`TaskIterator`] that drives the state of the stream.
/// This is good for send-safe types you want to be send-safe.
///
/// It internally uses the [`run_until_next_state`] function.
pub struct DrivenTaskIterator<T>(Option<T>, Ctx)
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static;

impl<T> DrivenTaskIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    pub fn new(task_iterator: T, ctx: Ctx) -> Self {
        // The task boundary: reject a context that lost an engine-minimum
        // element on a path the compiler cannot check.
        ctx.assert_minimum();
        Self(Some(task_iterator), ctx)
    }
}

unsafe impl<T> Send for DrivenTaskIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
}

impl<T> Iterator for DrivenTaskIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    type Item = TaskStatus<T::Ready, T::Pending>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut task_iterator) = self.0.take() {
            let next_value = task_iterator.next_status(self.1.clone());

            // if the next value is Some(_) then set back the
            // executor for the next call.
            if next_value.is_some() {
                self.0.replace(task_iterator);
            }

            next_value
        } else {
            None
        }
    }
}

pub struct DrivenStreamIterator<T>(Option<NotifyQueueStreamIterator<T::Ready, T::Pending>>)
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static;

impl<T> DrivenStreamIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    #[must_use]
    pub fn new(task_iterator: NotifyQueueStreamIterator<T::Ready, T::Pending>) -> Self {
        Self(Some(task_iterator))
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        match &self.0 {
            Some(inner) => inner.is_empty(),
            None => true,
        }
    }

    /// True once the underlying task stream is closed (the task finished and
    /// will produce no more items). Combined with `is_empty`, lets a holder detect
    /// completion without blocking.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        match &self.0 {
            Some(inner) => inner.is_closed(),
            None => true,
        }
    }
}

unsafe impl<T> Send for DrivenStreamIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
}

impl<T> Iterator for DrivenStreamIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    type Item = Stream<T::Ready, T::Pending>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut task_iterator) = self.0.take() {
            let next_value = task_iterator.next();

            // if the next value is Some(_) then set back the
            // executor for the next call.
            if next_value.is_some() {
                self.0.replace(task_iterator);
            }

            next_value
        } else {
            None
        }
    }
}

impl<T> WakeableStream for DrivenStreamIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        // Forward to the waking terminal held inside. If the inner has been
        // taken out (exhausted), there is nothing left to register against.
        if let Some(inner) = self.0.as_mut() {
            inner.wake(cb)
        } else {
            let _ = cb;
            WakeResult::NotSupported
        }
    }

    fn drives_its_producer(&self) -> bool {
        // `next()` runs the engine, so a `Wait` can mean "run it again". The
        // parking adapters re-drive it with a bounded budget on every engine.
        true
    }

    fn announce(&mut self) {
        // Forward the idempotent async-consumer announcement down to the waking
        // terminal, so its first empty pull answers `Wait` at once too.
        if let Some(inner) = self.0.as_mut() {
            inner.announce();
        }
    }
}

pub struct DrivenRecvIterator<T>(Option<NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>>)
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static;

impl<T> DrivenRecvIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    #[must_use]
    pub fn new(task_iterator: NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>) -> Self {
        Self(Some(task_iterator))
    }

    /// Take the child's next status without waiting.
    ///
    /// An empty child queue returns [`TaskStatus::Wait`], so the caller yields
    /// to its executor instead of blocking the worker for the child's wait
    /// cycle (issue #1392).
    pub fn try_next(&mut self) -> Option<TaskStatus<T::Ready, T::Pending>> {
        let mut task_iterator = self.0.take()?;
        match task_iterator.try_next() {
            Some(NotificationItem::Ready(status)) => {
                self.0.replace(task_iterator);
                Some(status)
            }
            Some(NotificationItem::None) => {
                self.0.replace(task_iterator);
                Some(TaskStatus::Wait)
            }
            None => None,
        }
    }
}

// This is safe to send since it contains a type `NotifyRecvIterator`
// which is safe to send.
unsafe impl<T> Send for DrivenRecvIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
}

impl<T> Iterator for DrivenRecvIterator<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    type Item = TaskStatus<T::Ready, T::Pending>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut task_iterator) = self.0.take() {
            let next_value = task_iterator.next();

            // Handle NotificationItem from NotifyRecvIterator
            match next_value {
                Some(NotificationItem::Ready(status)) => {
                    self.0.replace(task_iterator);
                    Some(status)
                }
                Some(NotificationItem::None) => {
                    // Queue open but empty — signal Wait to executor
                    self.0.replace(task_iterator);
                    Some(TaskStatus::Wait)
                }
                None => None, // Queue closed
            }
        } else {
            None
        }
    }
}

/// Collects outputs from multiple `TaskIterators` executed via `execute()`.
///
/// This type holds the `DrivenStreamIterator`s returned from `execute()` and
/// polls them one at a time, yielding `Stream::Pending` while any
/// sources are pending, and `Stream::Next(Vec<D>)` when all complete.
pub struct CollectAllTaskStream<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    collected: Vec<T::Ready>,
    done: bool,
    current_index: usize,
}

impl<T> CollectAllTaskStream<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    /// Create a new `CollectAllTaskStream` from a vector of `DrivenStreamIterator`s.
    #[must_use]
    pub fn new(sources: Vec<DrivenStreamIterator<T>>) -> Self {
        Self {
            sources,
            collected: Vec::new(),
            done: false,
            current_index: 0,
        }
    }
}

impl<T> Iterator for CollectAllTaskStream<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    type Item = Stream<Vec<T::Ready>, usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        if self.sources.is_empty() {
            self.done = true;
            if self.collected.is_empty() {
                return None;
            }
            return Some(Stream::Next(std::mem::take(&mut self.collected)));
        }

        // Poll exactly ONE source per next() call
        let idx = self.current_index;
        match self.sources[idx].next() {
            Some(Stream::Next(value)) => {
                self.collected.push(value);
                self.current_index = (self.current_index + 1) % self.sources.len();
                Some(Stream::Pending(self.sources.len()))
            }
            Some(Stream::Delayed(d)) => {
                self.current_index = (self.current_index + 1) % self.sources.len();
                Some(Stream::Delayed(d))
            }
            Some(Stream::Pending(_) | Stream::Init | Stream::Ignore | Stream::Wait) => {
                self.current_index = (self.current_index + 1) % self.sources.len();
                Some(Stream::Pending(self.sources.len()))
            }
            Some(Stream::Spread(items)) => {
                for item in items {
                    if let crate::valtron::streams::StreamSpread::Done(d) = item {
                        self.collected.push(d);
                    }
                }
                self.current_index = (self.current_index + 1) % self.sources.len();
                Some(Stream::Pending(self.sources.len()))
            }
            None => {
                // Source exhausted - remove it using swap_remove for O(1) complexity
                self.sources.swap_remove(idx);
                if self.current_index >= self.sources.len() && !self.sources.is_empty() {
                    self.current_index = 0;
                }
                // Check if all done
                if self.sources.is_empty() {
                    self.done = true;
                    if self.collected.is_empty() {
                        return None;
                    }
                    Some(Stream::Next(std::mem::take(&mut self.collected)))
                } else {
                    Some(Stream::Pending(self.sources.len()))
                }
            }
        }
    }
}

// impl<T> crate::synca::mpp::StreamIterator for CollectAllStream<T>
// where
//     T: TaskIterator + Send + 'static,
//     T::Ready: + Send + 'static,
//     T::Pending: + Send + 'static,
// {
//     type D = Vec<T::Ready>;
//     type P = usize;
// }

// ============================================================================
// StreamIterator collect_all
// ============================================================================

/// Collect results from multiple `StreamIterator`s executed in parallel.
///
/// This function takes a vector of `StreamIterator`s and combines them into
/// a single stream that yields all results when complete. The returned iterator
/// yields:
/// - `Stream::Pending(count)` while any sources are still pending
/// - `Stream::Next(Vec<D>)` when all sources complete
/// - `Stream::Delayed(duration)` if any source is delayed
///
/// # Arguments
///
/// * `streams` - Vector of `StreamIterator`s to execute in parallel
///
/// # Returns
///
/// Returns a `CollectAllStreams` that combines all sources.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{collect_all_streams, Stream};
///
/// struct Source(u32, u32);
///
/// impl Iterator for Source {
///     type Item = Stream<u32, usize>;
///
///     fn next(&mut self) -> Option<Self::Item> {
///         if self.0 == self.1 {
///             return None;
///         }
///         self.0 += 1;
///         Some(Stream::Next(self.0))
///     }
/// }
///
/// let combined = collect_all_streams(vec![Source(0, 2), Source(10, 12)]);
///
/// let mut results = Vec::new();
/// for item in combined {
///     match item {
///         Stream::Pending(_) => continue,
///         Stream::Next(values) => results.extend(values),
///         _ => continue,
///     }
/// }
/// results.sort_unstable();
/// assert_eq!(results, vec![1, 2, 11, 12]);
/// ```
#[must_use]
pub fn collect_all_streams<S>(streams: Vec<S>) -> CollectAllStreams<S>
where
    S: StreamIterator<P = usize> + Send + 'static,
    S::D: Send + 'static,
{
    CollectAllStreams::new(streams)
}

/// Create a `StreamIterator` that yields a single value and then completes.
///
/// This is useful for creating error streams or wrapping a single result
/// in a `StreamIterator` for combinator chains.
///
/// # Arguments
///
/// * `value` - The value to yield as `Stream::Next`
///
/// # Returns
///
/// Returns a `OneShotStream` that yields the value once then completes.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{one_shot, Stream};
///
/// let mut stream = one_shot::<Result<&str, &str>, ()>(Ok("file.txt"));
///
/// assert_eq!(stream.next(), Some(Stream::Next(Ok("file.txt"))));
/// assert_eq!(stream.next(), None);
/// ```
pub fn one_shot<D, P>(value: D) -> OneShotStream<D, P>
where
    D: Send + 'static,
    P: Send + 'static,
{
    OneShotStream {
        value: Some(value),
        _phantom: std::marker::PhantomData,
    }
}

/// A `StreamIterator` that yields a single value and then completes.
pub struct OneShotStream<D, P> {
    value: Option<D>,
    _phantom: std::marker::PhantomData<P>,
}

impl<D, P> Iterator for OneShotStream<D, P>
where
    D: Send + 'static,
    P: Send + 'static,
{
    type Item = Stream<D, P>;

    fn next(&mut self) -> Option<Self::Item> {
        self.value.take().map(Stream::Next)
    }
}

// Note: StreamIterator impl is provided by the blanket impl in synca/mpp.rs

/// Collects outputs from multiple `StreamIterator`s in parallel.
///
/// This type holds the `StreamIterator`s and polls them one at a time,
/// yielding `Stream::Pending` while any sources are pending, and
/// `Stream::Next(Vec<D>)` when all complete.
pub struct CollectAllStreams<S>
where
    S: StreamIterator<P = usize> + Send + 'static,
    S::D: Send + 'static,
{
    sources: Vec<S>,
    collected: Vec<S::D>,
    done: bool,
    current_index: usize,
}

impl<S> CollectAllStreams<S>
where
    S: StreamIterator<P = usize> + Send + 'static,
    S::D: Send + 'static,
{
    /// Create a new `CollectAllStreams` from a vector of `StreamIterator`s.
    #[must_use]
    pub fn new(sources: Vec<S>) -> Self {
        Self {
            sources,
            collected: Vec::new(),
            done: false,
            current_index: 0,
        }
    }
}

impl<S> Iterator for CollectAllStreams<S>
where
    S: StreamIterator<P = usize> + Send + 'static,
    S::D: Send + 'static,
{
    type Item = Stream<Vec<S::D>, usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        if self.sources.is_empty() {
            self.done = true;
            if self.collected.is_empty() {
                return None;
            }
            return Some(Stream::Next(std::mem::take(&mut self.collected)));
        }

        let mut exhausted_indices = Vec::new();

        // One pass through sources starting at current_index
        for _ in 0..self.sources.len() {
            let idx = self.current_index;
            match self.sources[idx].next() {
                Some(Stream::Next(value)) => {
                    self.collected.push(value);
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Pending(self.sources.len()));
                }
                Some(Stream::Delayed(d)) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Delayed(d));
                }
                Some(Stream::Pending(_) | Stream::Init) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Pending(self.sources.len()));
                }
                Some(Stream::Ignore | Stream::Wait) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    // Continue to next source in same pass
                }
                Some(Stream::Spread(items)) => {
                    for item in items {
                        if let crate::valtron::streams::StreamSpread::Done(d) = item {
                            self.collected.push(d);
                        }
                    }
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Pending(self.sources.len()));
                }
                None => {
                    exhausted_indices.push(idx);
                    self.current_index = (self.current_index + 1) % self.sources.len();
                }
            }
        }

        // Remove exhausted sources after the pass
        // Sort in descending order so swap_remove doesn't invalidate subsequent indices
        exhausted_indices.sort_by(|a, b| b.cmp(a));
        for idx in exhausted_indices {
            self.sources.swap_remove(idx);
        }

        // Adjust current_index if it now points beyond the new length
        if !self.sources.is_empty() && self.current_index >= self.sources.len() {
            self.current_index = 0;
        }

        if self.sources.is_empty() {
            self.done = true;
            if self.collected.is_empty() {
                return None;
            }
            return Some(Stream::Next(std::mem::take(&mut self.collected)));
        }

        Some(Stream::Pending(self.sources.len()))
    }
}
// Note: StreamIterator is auto-implemented via blanket impl for Iterator<Item = Stream<D, P>>

// ============================================================================
// Feature 04: Mapping Combinators
// ============================================================================

/// Execute multiple `TaskIterators` and apply a mapper when all complete.
///
/// This function takes a vector of `TaskIterators` and a mapper function,
/// executes them in parallel, and applies the mapper only when all sources
/// have produced their values. The returned iterator yields:
/// - `Stream::Pending(count)` while any sources are still pending
/// - `Stream::Next(O)` when all sources complete and mapper is applied
/// - `Stream::Delayed(duration)` if any source is delayed
///
/// # Arguments
///
/// * `tasks` - Vector of `TaskIterators` to execute in parallel
/// * `mapper` - Function that transforms `Vec<T::Ready>` into output type `O`
/// * `wait_cycle` - Optional polling duration (defaults to `DEFAULT_WAIT_CYCLE`)
///
/// # Returns
///
/// Returns a `MapAllDoneStream` that applies the mapper when all complete.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{
///     execute_map_all, initialize_pool, Ctx, Stream, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(Option<u32>);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         self.0.take().map(TaskStatus::Ready)
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let tasks = vec![MyTask(Some(1)), MyTask(Some(2)), MyTask(Some(3))];
/// let merged = execute_map_all(tasks, |results| results.into_iter().sum::<u32>(), None)
///     .expect("schedule the tasks");
///
/// let mut totals = Vec::new();
/// for stream_item in merged {
///     match stream_item {
///         Stream::Pending(_) => continue,
///         Stream::Next(total) => totals.push(total),
///         _ => continue,
///     }
/// }
/// assert_eq!(totals, vec![6]);
/// ```
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn execute_map_all<T, F, O>(
    tasks: Vec<T>,
    mapper: F,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<MapAllDoneStream<T, F, O>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
    F: Fn(Vec<T::Ready>) -> O + Send + 'static,
    O: Send + 'static,
{
    let streams: Vec<DrivenStreamIterator<T>> = tasks
        .into_iter()
        .map(|t| execute(t, wait_cycle))
        .collect::<GenericResult<_>>()?;

    Ok(MapAllDoneStream::new(streams, mapper))
}

/// Maps values from multiple `TaskIterators` only when all sources reach Done state.
///
/// This type holds the `DrivenStreamIterator`s returned from `execute()` and
/// buffers values as they arrive. When all sources complete, it applies the
/// mapper function to the collected values and yields the result.
pub struct MapAllDoneStream<T, F, O>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    mapper: F,
    buffer: Vec<Option<T::Ready>>,
    done: bool,
    _phantom: std::marker::PhantomData<O>,
}

impl<T, F, O> MapAllDoneStream<T, F, O>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    /// Create a new `MapAllDoneStream` from sources and a mapper function.
    pub fn new(sources: Vec<DrivenStreamIterator<T>>, mapper: F) -> Self {
        let len = sources.len();
        Self {
            sources,
            mapper,
            buffer: (0..len).map(|_| None).collect(),
            done: false,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<T, F, O> Iterator for MapAllDoneStream<T, F, O>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
    F: Fn(Vec<T::Ready>) -> O,
{
    type Item = Stream<O, usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let mut all_done = true;
        let mut has_pending = false;
        let mut max_delayed: Option<std::time::Duration> = None;

        for (i, source) in self.sources.iter_mut().enumerate() {
            if self.buffer[i].is_some() {
                continue; // Already have value from this source
            }

            match source.next() {
                Some(Stream::Next(value)) => {
                    self.buffer[i] = Some(value);
                }
                Some(Stream::Pending(_)) => {
                    all_done = false;
                    has_pending = true;
                }
                Some(Stream::Delayed(d)) => {
                    all_done = false;
                    max_delayed = Some(match max_delayed {
                        Some(current) => current.max(d),
                        None => d,
                    });
                }
                Some(Stream::Init | Stream::Ignore | Stream::Wait) => {
                    all_done = false;
                }
                Some(Stream::Spread(values)) => {
                    if let Some(last) = values.into_iter().find_map(|item| match item {
                        crate::valtron::streams::StreamSpread::Done(d) => Some(d),
                        crate::valtron::streams::StreamSpread::Pending(_) => None,
                    }) {
                        self.buffer[i] = Some(last);
                    }
                    all_done = false;
                    has_pending = true;
                }
                None => {
                    // Source exhausted without producing
                }
            }
        }

        // Check if all sources have produced a value
        if self.buffer.iter().all(std::option::Option::is_some) {
            self.done = true;
            let values: Vec<T::Ready> = self.buffer.drain(..).flatten().collect();
            let result = (self.mapper)(values);
            return Some(Stream::Next(result));
        }

        if all_done {
            // All sources exhausted but not all produced values
            self.done = true;
            return None;
        }

        if let Some(delay) = max_delayed {
            Some(Stream::Delayed(delay))
        } else if has_pending {
            let collected: usize = self.buffer.iter().filter(|x| x.is_some()).count();
            Some(Stream::Pending(collected))
        } else {
            Some(Stream::Init)
        }
    }
}

// impl<T, F, O> crate::synca::mpp::StreamIterator for MapAllDoneStream<T, F, O>
// where
//     T: TaskIterator + Send + 'static,
//     T::Ready: + Send + 'static,
//     T::Pending: + Send + 'static,
//     F: Fn(Vec<T::Ready>) -> O + Send + 'static,
//     O: + Send + 'static,
// {
//     type D = O;
//     type P = usize;
// }

/// Execute multiple `TaskIterators` with state-aware mapping.
///
/// This function takes a vector of `TaskIterators` and a mapper function that
/// receives the current `Stream<D, P>` state from each source. This enables
/// progress tracking and partial result visibility.
///
/// # Arguments
///
/// * `tasks` - Vector of `TaskIterators` to execute in parallel
/// * `mapper` - Function that transforms `Vec<Stream<D, P>>` into output type `O`.
///   **Warning:** The vector only contains states from active sources. When a
///   source completes, it is removed from the vector. Do not rely on positional
///   indexing - the position of a source in this vector changes as other sources
///   complete.
/// * `wait_cycle` - Optional polling duration (defaults to `DEFAULT_WAIT_CYCLE`)
///
/// # Returns
///
/// Returns a `MapAllPendingAndDoneStream` that applies the mapper each poll.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{
///     execute_map_all_pending_and_done, initialize_pool, Ctx, Stream, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(Option<u32>);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         self.0.take().map(TaskStatus::Ready)
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let tasks = vec![MyTask(Some(1)), MyTask(Some(2))];
/// let mapped = execute_map_all_pending_and_done(
///     tasks,
///     |states| {
///         states
///             .into_iter()
///             .filter(|state| matches!(state, Stream::Next(_)))
///             .collect::<Vec<Stream<u32, ()>>>()
///     },
///     None,
/// )
/// .expect("schedule the tasks");
///
/// let mut seen = Vec::new();
/// for item in mapped {
///     if let Stream::Next(states) = item {
///         for state in states {
///             if let Stream::Next(value) = state {
///                 seen.push(value);
///             }
///         }
///     }
/// }
/// seen.sort_unstable();
/// seen.dedup();
/// assert_eq!(seen, vec![1, 2]);
/// ```
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn execute_map_all_pending_and_done<T, F, O, R>(
    tasks: Vec<T>,
    mapper: F,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<MapAllPendingAndDoneStream<T, F, O, R>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
    F: Fn(Vec<Stream<T::Ready, T::Pending>>) -> Vec<Stream<O, R>> + Send + 'static,
    O: Send + 'static,
    R: Send + 'static,
{
    let streams: Vec<DrivenStreamIterator<T>> = tasks
        .into_iter()
        .map(|t| execute(t, wait_cycle))
        .collect::<GenericResult<_>>()?;

    Ok(MapAllPendingAndDoneStream::new(streams, mapper))
}

/// Maps values from multiple `TaskIterators` with full state visibility.
///
/// This type holds the `DrivenStreamIterator`s and applies the mapper function
/// to the current state of all sources on each poll. This enables progress
/// tracking and state-aware transformations.
///
/// # Important Note on Positional Indexing
///
/// The mapper receives a `Vec<Stream<T::Ready, T::Pending>>` containing only
/// the states of active (non-exhausted) sources. When a source completes,
/// it is removed from this vector. **Do not rely on positional indexing**
/// into this vector - if you need to track individual source progress,
/// use unique identifiers in your task outputs.
///
/// For example, if source at index 1 completes before source at index 0,
/// the mapper will receive a 1-element vector on the next poll:
/// - Before: `[Stream::Next(0), Stream::Next(1)]` (2 elements)
/// - After source 1 completes: `[Stream::Next(0)]` (1 element, was at index 0)
pub struct MapAllPendingAndDoneStream<T, F, O, R>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    mapper: F,
    done: bool,
    _phantom: std::marker::PhantomData<(O, R)>,
}

impl<T, F, O, R> MapAllPendingAndDoneStream<T, F, O, R>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    /// Create a new `MapAllPendingAndDoneStream` from sources and a mapper.
    pub fn new(sources: Vec<DrivenStreamIterator<T>>, mapper: F) -> Self {
        Self {
            sources,
            mapper,
            done: false,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<T, F, O, R> Iterator for MapAllPendingAndDoneStream<T, F, O, R>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
    F: Fn(Vec<Stream<T::Ready, T::Pending>>) -> Vec<Stream<O, R>>,
    O: Send + 'static,
    R: Send + 'static,
{
    type Item = Stream<Vec<Stream<O, R>>, ()>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let mut states: Vec<Stream<T::Ready, T::Pending>> = Vec::with_capacity(self.sources.len());

        for source in &mut self.sources {
            if let Some(state) = source.next() {
                states.push(state);
            }
        }

        if states.is_empty() {
            self.done = true;
            return None;
        }

        Some(Stream::Next((self.mapper)(states)))
    }
}

// impl<T, F, O> crate::synca::mpp::StreamIterator for MapAllPendingAndDoneStream<T, F, O>
// where
//     T: TaskIterator + Send + 'static,
//     T::Ready: + Send + 'static,
//     T::Pending: + Send + 'static,
//     F: Fn(Vec<Stream<T::Ready, T::Pending>>) -> O + Send + 'static,
//     O: + Send + 'static,
// {
//     type D = O;
//     type P = usize;
// }

// ============================================================================
// Collect Next From All (New Feature)
// ============================================================================

/// Execute multiple `TaskIterator`s and yield individual values as they arrive.
///
/// Unlike `execute_collect_all` which buffers all values and returns them when complete,
/// this function yields each `Stream::Next(D)` value individually as soon as any task
/// produces it. When a task is exhausted (returns `None`), it is removed from the pool.
/// Yields `Stream::Pending(count)` while any tasks are still pending.
/// Returns `None` when all tasks are exhausted.
///
/// # Arguments
///
/// * `tasks` - Vector of `TaskIterator`s to execute in parallel
/// * `wait_cycle` - Optional polling duration (defaults to `DEFAULT_WAIT_CYCLE`)
///
/// # Returns
///
/// Returns a `CollectNextFromAllStream` that yields values as they arrive.
///
/// # Example
///
/// ```
/// use foundation_core::valtron::{
///     execute_collect_next_from_all, initialize_pool, Ctx, Stream, TaskIterator, TaskStatus,
/// };
///
/// struct MyTask(u32);
///
/// impl TaskIterator for MyTask {
///     type Ready = u32;
///     type Pending = ();
///
///     fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
///         if self.0 == 0 {
///             return None;
///         }
///         self.0 -= 1;
///         Some(TaskStatus::Ready(self.0 + 1))
///     }
/// }
///
/// # let _pool = initialize_pool(7, Some(3));
/// let tasks = vec![MyTask(3), MyTask(2)];
/// let stream = execute_collect_next_from_all(tasks, None).expect("schedule the tasks");
///
/// let mut values = Vec::new();
/// for item in stream {
///     match item {
///         Stream::Next(value) => values.push(value),
///         Stream::Pending(_) => continue,
///         _ => continue,
///     }
/// }
/// values.sort_unstable();
/// assert_eq!(values, vec![1, 1, 2, 2, 3]);
/// ```
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
#[cfg(feature = "multi")]
pub fn execute_collect_next_from_all<T>(
    tasks: Vec<T>,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<CollectNextFromAllStream<T>>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    let streams: Vec<DrivenStreamIterator<T>> = tasks
        .into_iter()
        .map(|t| execute(t, wait_cycle))
        .collect::<GenericResult<_>>()?;

    Ok(CollectNextFromAllStream::new(streams))
}

/// Collects outputs from multiple `TaskIterator`s executed via `execute()`,
/// yielding individual values as they arrive and removing completed streams.
///
/// Unlike `CollectAllStream` which buffers all values and returns them when complete,
/// this type yields each `Next(D)` value individually as soon as any stream produces it.
/// When a stream is exhausted (returns `None`), it is removed from the pool.
/// Yields `Stream::Pending(count)` while any streams are still pending.
/// Returns `None` when all streams are exhausted.
pub struct CollectNextFromAllStream<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    current_index: usize,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> CollectNextFromAllStream<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    /// Create a new `CollectNextFromAllStream` from a vector of `DrivenStreamIterator`s.
    #[must_use]
    pub fn new(sources: Vec<DrivenStreamIterator<T>>) -> Self {
        Self {
            sources,
            current_index: 0,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<T> Iterator for CollectNextFromAllStream<T>
where
    T: TaskIterator + Send + 'static,
    T::Ready: Send + 'static,
    T::Pending: Send + 'static,
{
    type Item = Stream<T::Ready, usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.sources.is_empty() {
            return None;
        }

        let mut exhausted_indices = Vec::new();

        // One pass through sources starting at current_index
        for _ in 0..self.sources.len() {
            let idx = self.current_index;
            match self.sources[idx].next() {
                Some(Stream::Next(value)) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Next(value));
                }
                Some(Stream::Delayed(d)) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Delayed(d));
                }
                Some(Stream::Pending(_) | Stream::Init) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    return Some(Stream::Pending(self.sources.len()));
                }
                Some(Stream::Ignore | Stream::Wait) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    // Continue to next source in same pass
                }
                Some(Stream::Spread(items)) => {
                    self.current_index = (self.current_index + 1) % self.sources.len();
                    for item in items {
                        if let crate::valtron::streams::StreamSpread::Done(first) = item {
                            return Some(Stream::Next(first));
                        }
                    }
                }
                None => {
                    exhausted_indices.push(idx);
                    self.current_index = (self.current_index + 1) % self.sources.len();
                }
            }
        }

        // Remove exhausted sources after the pass
        // Sort in descending order so swap_remove doesn't invalidate subsequent indices
        exhausted_indices.sort_by(|a, b| b.cmp(a));
        for idx in exhausted_indices {
            self.sources.swap_remove(idx);
        }

        // Adjust current_index if it now points beyond the new length
        if !self.sources.is_empty() && self.current_index >= self.sources.len() {
            self.current_index = 0;
        }

        if self.sources.is_empty() {
            return None;
        }

        Some(Stream::Pending(self.sources.len()))
    }
}

// ============================================================================
// Future → Stream helpers
// ============================================================================

/// Schedule a future, returning a stream that yields `Stream<Result<T, E>, ()>`.
/// Errors are preserved as `Stream::Next(Err(e))`.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn schedule_future<T, E, F>(
    future: F,
) -> GenericResult<impl Iterator<Item = Stream<Result<T, E>, ()>> + Send + 'static>
where
    F: Future<Output = Result<T, E>> + Send + 'static,
    F::Output: Send + 'static,
    T: Send + 'static,
    E: Send + 'static,
{
    let task = from_future(future);
    execute(task, None).map(|stream| {
        stream.map(|item| match item {
            Stream::Next(result) => Stream::Next(result),
            Stream::Pending(()) => Stream::Pending(()),
            Stream::Init => Stream::Init,
            Stream::Ignore => Stream::Ignore,
            Stream::Wait => Stream::Wait,
            Stream::Delayed(d) => Stream::Delayed(d),
            Stream::Spread(items) => Stream::Spread(
                items
                    .into_iter()
                    .map(|item| match item {
                        crate::valtron::streams::StreamSpread::Done(result) => {
                            crate::valtron::streams::StreamSpread::Done(result)
                        }
                        crate::valtron::streams::StreamSpread::Pending(()) => {
                            crate::valtron::streams::StreamSpread::Pending(())
                        }
                    })
                    .collect(),
            ),
        })
    })
}

/// One-shot blocking bridge: execute a future and return the first `Next` result.
///
/// # Errors
/// Returns the executor error when the task cannot be scheduled, and an error
/// when the future produced no result.
pub fn exec_future<T, E, F>(future: F) -> GenericResult<Result<T, E>>
where
    F: Future<Output = Result<T, E>> + Send + 'static,
    F::Output: Send + 'static,
    T: Send + 'static,
    E: Send + 'static,
{
    let task = from_future(future);
    let stream = execute(task, None)?;
    let result: Option<Result<T, E>> = collect_one(stream);
    match result {
        Some(Ok(v)) => Ok(Ok(v)),
        Some(Err(e)) => Ok(Err(e)),
        None => Err("no result from future execution".into()),
    }
}

// ── Cooperative sleep ─────────────────────────────────────────────────

/// Schedule a sleep for `duration`. Returns a stream that completes after the
/// duration elapses.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn sleep(
    duration: std::time::Duration,
) -> crate::valtron::GenericResult<super::DrivenStreamIterator<super::sleep::SleepingTask>> {
    execute(super::sleep::SleepingTask::sleep(duration), None)
}

/// Schedule a sleep until an absolute deadline on the clock of `ctx`.
///
/// Use it when the deadline is already known, so a delay in scheduling cannot
/// stretch the wait past it.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn sleep_until(
    deadline: foundation_compact::Instant,
) -> crate::valtron::GenericResult<super::DrivenStreamIterator<super::sleep::SleepingTask>> {
    execute(super::sleep::SleepingTask::new(deadline), None)
}

/// Return a [`Future`](std::future::Future) that completes at `deadline` on the
/// clock of `ctx`.
///
/// Native: a [`timer`](crate::valtron::timer) future, woken by the timer
/// thread. Wasm: a valtron [`sleep_until()`] task, bridged with
/// [`into_ready_future()`](crate::valtron::StreamIteratorExt::into_ready_future).
pub fn sleep_until_async(
    deadline: foundation_compact::Instant,
    ctx: &Ctx,
) -> impl std::future::Future<Output = ()> {
    let ctx = ctx.clone();
    async move {
        #[cfg(all(feature = "std", not(target_family = "wasm")))]
        crate::valtron::timer::sleep_until(deadline, &ctx).await;

        #[cfg(not(all(feature = "std", not(target_family = "wasm"))))]
        {
            use crate::valtron::StreamIteratorExt;
            let _ = &ctx;
            match sleep_until(deadline) {
                Ok(timer) => {
                    let _ = timer.into_ready_future().await;
                }
                // No executor to run the timer: return rather than panic.
                Err(e) => {
                    tracing::error!(error = ?e, "sleep_until_async could not schedule its timer");
                }
            }
        }
    }
}

/// Return a [`Future`](std::future::Future) that completes after `duration`.
///
/// Native: a [`timer`](crate::valtron::timer) future, woken by the timer
/// thread. It schedules no valtron task, so it fires even when every worker is
/// busy or the pool is shutting down (racing it as a `select` timeout used to
/// hang then). Wasm: a valtron [`sleep()`] task, bridged with
/// [`into_ready_future()`](crate::valtron::StreamIteratorExt::into_ready_future).
///
/// The wait reads the clock of `ctx`. The returned future owns a copy of `ctx`,
/// so it does not borrow the argument.
pub fn sleep_async(
    duration: std::time::Duration,
    ctx: &Ctx,
) -> impl std::future::Future<Output = ()> {
    let ctx = ctx.clone();
    async move {
        #[cfg(all(feature = "std", not(target_family = "wasm")))]
        crate::valtron::timer::sleep_for(duration, &ctx).await;

        #[cfg(not(all(feature = "std", not(target_family = "wasm"))))]
        {
            use crate::valtron::StreamIteratorExt;
            let _ = &ctx;
            match sleep(duration) {
                Ok(timer) => {
                    let _ = timer.into_ready_future().await;
                }
                // No executor to run the timer: return rather than panic.
                Err(e) => tracing::error!(error = ?e, "sleep_async could not schedule its timer"),
            }
        }
    }
}

// --- Task builders and `OnNext` constructors (`multi`: the task and resolver may move to another thread, so both must be `Send`.)

/// `typed_task` allows you to create a task builder but requiring specific
/// definitions for your `Task` and `Resolver` types.
#[must_use]
pub fn typed_task<Task, Resolver>(
    engine: BoxedExecutionEngine,
) -> TaskSpawnConfig<Task::Ready, Task::Pending, Resolver, Task>
where
    Task::Ready: Send,
    Task::Pending: Send,
    Task: TaskIterator + Send + 'static,
    Resolver: TaskReadyResolver<Task::Ready, Task::Pending> + 'static,
{
    TaskSpawnConfig::new(engine)
}

/// A task builder whose resolver is boxed over `Task`.
type BoxedResolverTaskSpawnConfig<Task> = TaskSpawnConfig<
    <Task as TaskIterator>::Ready,
    <Task as TaskIterator>::Pending,
    Box<
        dyn TaskReadyResolver<<Task as TaskIterator>::Ready, <Task as TaskIterator>::Pending>
            + 'static,
    >,
    Task,
>;

/// `any_task` allows you to create a task builder with less restrictive type
/// requirements for the builder, specifically resolvers are Boxed.
#[must_use]
pub fn any_task<Task>(engine: BoxedExecutionEngine) -> BoxedResolverTaskSpawnConfig<Task>
where
    Task::Ready: Send,
    Task::Pending: Send,
    Task: TaskIterator + Send + 'static,
{
    TaskSpawnConfig::new(engine)
}

#[allow(clippy::self_named_constructors)]
impl<F, Task, Done, Pending> OnNext<FnReady<F>, Task, Done, Pending>
where
    Done: Send,
    Pending: Send,
    Task: TaskIterator<Pending = Pending, Ready = Done> + Send + 'static,
    F: Fn(TaskStatus<Done, Pending>, BoxedExecutionEngine) + Send + 'static,
{
    pub fn on_next(t: Task, f: F) -> Self {
        OnNext::new(t, FnReady::new(f))
    }
}

impl<F, Task, Done, Pending> OnNext<FnMutReady<F>, Task, Done, Pending>
where
    Done: Send,
    Pending: Send,
    Task: TaskIterator<Pending = Pending, Ready = Done> + Send + 'static,
    F: FnMut(TaskStatus<Done, Pending>, BoxedExecutionEngine) + Send + 'static,
{
    pub fn on_next_mut(t: Task, f: F) -> Self {
        OnNext::new(t, FnMutReady::new(f))
    }
}

/// `.block()` on any future: [`block_on_future`] as a method — the sync
/// boundary for an async-first API (`let answer = session.ask(q).block()?;`).
pub trait BlockingFutureExt: Future + Send + Sized + 'static
where
    Self::Output: Send + 'static,
{
    /// Wait for the future on the calling thread and return its output.
    fn block(self) -> Self::Output {
        block_on_future(self)
    }
}

impl<F> BlockingFutureExt for F
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
}

/// `.blocking()?` on any async stream: [`run_stream_iter`] as a method — a
/// plain `Iterator` to `for`-loop or `collect()` at a sync boundary.
pub trait BlockingStreamExt: futures_core::Stream + Send + Sized + 'static
where
    Self::Item: Send + 'static,
{
    /// Iterate the stream on the calling thread.
    ///
    /// # Errors
    /// When the stream cannot be scheduled (e.g. the pool is not initialized).
    fn blocking(
        self,
    ) -> GenericResult<
        crate::valtron::StreamValues<Self::Item, DrivenStreamIterator<StreamTask<Self>>>,
    > {
        run_stream_iter(self)
    }
}

impl<S> BlockingStreamExt for S
where
    S: futures_core::Stream + Send + 'static,
    S::Item: Send + 'static,
{
}
