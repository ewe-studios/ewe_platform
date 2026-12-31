#![cfg(not(feature = "multi"))]

use super::single;
pub use super::single::fork_ctx;

use super::inline_action::InlineActionBehaviour;
use crate::valtron::executors::local::NotifyQueue;
use crate::valtron::StreamConfig;
use crate::valtron::{
    BoxedExecutionEngine, BoxedPanicHandler, ConsumingIter, ExecutorError, SpawnInfo,
};
use crate::valtron::{FnMutReady, FnReady, OnNext, TaskReadyResolver, TaskSpawnConfig};
use std::any::Any;
use std::sync::Arc;

#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
use crate::valtron::collect_result;
use crate::valtron::{
    collect_one, ExecutionAction, GenericResult, NotificationItem, NotifyQueueStreamIterator,
    NotifyRecvIterator, ProgressIndicator, State, Stream, StreamIterator, StreamSpread,
    TaskIterator, TaskStatus, WakeCallback, WakeResult, WakeableStream,
};
#[cfg(any(feature = "std", feature = "alloc"))]
use core::future::Future;
use foundation_context::Ctx;

/// The parts of an inline action.
///
/// The last field is the panic handler the action installs on the task it
/// spawns, so a panic in that task reaches the same handler the builder was
/// given (issue #244).
pub type InlineActionParts<Done, Pending, Task> = (
    InlineActionBehaviour,
    Task,
    Arc<NotifyQueue<TaskStatus<Done, Pending>>>,
    Option<BoxedPanicHandler>,
);

pub struct InlineAction<Done, Pending, Task>(Option<InlineActionParts<Done, Pending, Task>>)
where
    Task: TaskIterator<Pending = Pending, Ready = Done>;

impl<Done, Pending, Task> InlineAction<Done, Pending, Task>
where
    Done: 'static,
    Pending: 'static,
    Task: TaskIterator<Pending = Pending, Ready = Done> + 'static,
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
    /// A panic in the task still evicts it and closes the result channel; the
    /// handler only receives the payload (issue #244).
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
    Done: 'static,
    Pending: 'static,
    Task: TaskIterator<Pending = Pending, Ready = Done> + 'static,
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
                // No global queue under not(multi) — degrade to schedule.
                InlineActionBehaviour::Broadcast => {
                    tracing::debug!("Broadcast (-> schedule) action for InlineAction");
                    executor.schedule(consuming_iter.into()).map_err(Into::into)
                }
            }
        } else {
            Err("Action has being used up".into())
        }
    }
}

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::valtron::CancellableFutureTask;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::valtron::FutureTask;
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
use crate::valtron::ReadyValues;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::valtron::StreamTask;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::valtron::ThreadedIterFuture;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::valtron::ThreadedValue;

/// [`initialize_pool`] provides a unified method to initialize the underlying
/// thread pool for both the single and multi-threaded instances.
///
/// Returns a `PoolGuard` that must be kept alive for the pool to remain functional.
/// When the guard is dropped, all threads are shut down.
#[must_use]
pub fn initialize_pool(
    seed_for_rng: u64,
    user_thread_num: Option<usize>,
) -> super::single::PoolGuard {
    initialize_pool_with_ctx(
        seed_for_rng,
        user_thread_num,
        single::seeded_root_with_env(seed_for_rng, None),
    )
}

/// [`initialize_pool`] with an explicit engine root.
///
/// Every task the engine drives gets a fork of `root`. This is the startup hook
/// for a deterministic simulation test (DST).
#[must_use]
pub fn initialize_pool_with_ctx(
    seed_for_rng: u64,
    _user_thread_num: Option<usize>,
    root: Ctx,
) -> super::single::PoolGuard {
    root.assert_minimum();
    tracing::debug!("Starting under not(feature=multi), so single threaded");
    single::initialize_pool_with_ctx(seed_for_rng, root);
    single::PoolGuard
}

/// [`initialize_pool_with_ctx`] with a slow-poll watchdog threshold.
///
/// WHY: both `#[valtron]` and `#[valtron_test]` must turn the watchdog on, and
/// the same call must compile in the multi-threaded build (where it sets a
/// `PoolConfig` field instead).
/// WHAT: starts this thread's single-threaded engine with the threshold. A
/// thread that already has an engine keeps it, so a later call does not change
/// the threshold.
#[must_use]
pub fn initialize_pool_with_slow_poll_warning(
    seed_for_rng: u64,
    _user_thread_num: Option<usize>,
    slow_poll_warning: Option<std::time::Duration>,
    root: Ctx,
) -> super::single::PoolGuard {
    root.assert_minimum();
    tracing::debug!("Starting under not(feature=multi), so single threaded");
    single::initialize_pool_with_ctx_and_slow_poll_warning(seed_for_rng, root, slow_poll_warning);
    single::PoolGuard
}

/// Return `true` when this thread runs a single-threaded engine.
#[must_use]
pub fn is_pool_initialized() -> bool {
    single::is_initialized()
}

/// Start this thread's engine with a slow-poll watchdog threshold only when
/// no engine runs on this thread.
///
/// Returns `None` when an engine already runs on this thread. Returns
/// `Some(PoolGuard)` when this call starts a new engine.
#[must_use]
pub fn initialize_pool_if_uninitialized_with_slow_poll_warning(
    seed_for_rng: u64,
    user_thread_num: Option<usize>,
    slow_poll_warning: Option<std::time::Duration>,
    root: Ctx,
) -> Option<super::single::PoolGuard> {
    root.assert_minimum();
    if single::is_initialized() {
        tracing::debug!("Valtron single-threaded engine already active; skip initialization");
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
/// WHY: without `multi` the engine is thread-local, so a pool initialized on
/// one thread does not exist on a thread spawned afterwards. Code that moves
/// work onto a fresh thread (e.g. `#[valtron_test(timeout = ...)]`, which runs
/// the body on a watchdog-supervised thread) must bring that thread's engine
/// up before driving anything on it.
///
/// WHAT: initializes this thread's single-threaded engine with `seed_for_rng`.
/// Idempotent: a thread that already has an engine keeps it. Under `multi` the
/// same function is a no-op, because that pool is process-wide.
pub fn initialize_current_thread(seed_for_rng: u64) {
    initialize_current_thread_with_ctx(
        seed_for_rng,
        single::seeded_root_with_env(seed_for_rng, None),
    );
}

/// [`initialize_current_thread`] with an explicit engine root.
///
/// Idempotent like [`initialize_current_thread`]: a thread that already has an
/// engine keeps it, and keeps the root it was built with.
pub fn initialize_current_thread_with_ctx(seed_for_rng: u64, root: Ctx) {
    root.assert_minimum();
    single::initialize_pool_with_ctx(seed_for_rng, root);
}

/// [`initialize_current_thread_with_ctx`] with a slow-poll watchdog threshold.
///
/// Idempotent like [`initialize_current_thread`]: a thread that already has an
/// engine keeps it, including its warning threshold.
pub fn initialize_current_thread_with_slow_poll_warning(
    seed_for_rng: u64,
    slow_poll_warning: Option<std::time::Duration>,
    root: Ctx,
) {
    root.assert_minimum();
    single::initialize_pool_with_ctx_and_slow_poll_warning(seed_for_rng, root, slow_poll_warning);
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
pub fn run_background_job(job: impl FnOnce() + 'static) -> GenericResult<()> {
    super::single::run_background_job(job)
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    DrivenStreamIterator::new(incoming)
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    DrivenRecvIterator::new(incoming)
}

/// [`drive_iterator`] provides a convenient function to
/// provide a wrapped stream that internally automatically
/// calls the execution methods in the situations of single threaded
/// or wasm context will auto-drive the execution engine.
#[must_use]
#[tracing::instrument(skip(incoming, ctx))]
pub fn drive_iterator<T>(incoming: T, ctx: Ctx) -> DrivenTaskIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    DrivenTaskIterator::new(incoming, ctx)
}

/// Creates an `InlineAction` + `DrivenRecvIterator` pair — a convenience
/// wrapper combining [`InlineAction::new`] + [`drive_receiver`].
///
/// This is predominantly when you specifically do not want a Send action and receiver type.
#[must_use]
pub fn inlined_task<Done, Pending, Task>(
    behaviour: InlineActionBehaviour,
    task: Task,
    wait_cycle: std::time::Duration,
    ctx: Ctx,
) -> (InlineAction<Done, Pending, Task>, DrivenRecvIterator<Task>)
where
    Done: 'static,
    Pending: 'static,
    Task: TaskIterator<Pending = Pending, Ready = Done> + 'static,
{
    let (task_action, task_receiver) = InlineAction::new(behaviour, task, wait_cycle, ctx);
    (task_action, drive_receiver(task_receiver))
}

/// `from_future_stream` creates a new [`DrivenTaskIterator<StreamTask<S>>`]
/// task iterator which will internally drive the state of the stream in single threaded
/// environments or rely on the multi-threaded executor in multi-threaded environments.
///
/// This makes it easy to hide away the need to litter your project codebase with `run_until`
/// types of function calls and abstract out that portion.
///
/// It relies on the `drive_iter` method to drive the state of the stream which internally
/// uses the [`run_until_next_state`] function.
#[cfg(any(feature = "std", feature = "alloc"))]
#[must_use]
#[tracing::instrument(skip(stream, ctx))]
pub fn drive_future_stream<S>(stream: S, ctx: Ctx) -> DrivenTaskIterator<StreamTask<S>>
where
    S: futures_core::Stream + 'static,
    S::Item: 'static,
{
    drive_iterator(crate::valtron::from_stream(stream), ctx)
}

/// `drive_future` creates a new [`DrivenTaskIterator<FutureTask<F>>`]
/// task iterator which will internally drive the state of the stream in single threaded
/// environments or rely on the multi-threaded executor in multi-threaded environments.
///
/// This makes it easy to hide away the need to litter your project codebase with `run_until`
/// types of function calls and abstract out that portion.
///
/// It relies on the `drive_iter` method to drive the state of the stream which internally
/// uses the [`run_until_next_state`] function.
#[cfg(any(feature = "std", feature = "alloc"))]
pub fn drive_future<F>(future: F, ctx: Ctx) -> DrivenTaskIterator<FutureTask<F>>
where
    F: Future + 'static,
    F::Output: 'static,
{
    drive_iterator(crate::valtron::from_future(future), ctx)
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
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub fn run_stream_iter<S>(
    stream: S,
) -> GenericResult<crate::valtron::StreamValues<S::Item, DrivenStreamIterator<StreamTask<S>>>>
where
    S: futures_core::Stream + 'static,
    S::Item: 'static,
{
    Ok(crate::valtron::StreamValues::new(
        crate::valtron::next_values(execute(from_stream(stream), None)?),
    ))
}

/// Block the calling thread until `future` completes, returning its output
/// (single-threaded / wasm executor variant — Decision 00 Level 3 / feature 00-F3).
///
/// WHY: `#[valtron] async fn` / `#[valtron_test] async fn` need a run-to-completion
/// driver for the user's async body. This is the executor-agnostic entry the macro
/// expands to; the pool must already be initialized (the macro does that first).
///
/// WHAT: Wraps `future` as a `FutureTask` and cooperatively drives it — and any
/// tasks the body spawned — to completion, returning the single `Ready` result.
///
/// HOW: Iterates [`drive_future`], whose `DrivenTaskIterator` advances the
/// single-threaded executor (`run_until_next_state`) between polls. With feature
/// 00-F1 a `Pending` poll parks (returns `Depends`); the driver advances the
/// in-process producer that will wake it.
///
/// # Panics
/// Panics if the future never yields a result (a genuinely non-waking future with
/// no in-process producer — a task bug, per Decision 00).
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub fn block_on_future<F>(future: F) -> F::Output
where
    F: Future + 'static,
    F::Output: 'static,
{
    block_on_future_unchecked(future)
}

/// [`block_on_future`] without the JS-wasm gate — for valtron's own macros
/// only (`#[valtron]`, `#[valtron_test]`), via `valtron::__private`.
#[doc(hidden)]
pub fn block_on_future_unchecked<F>(future: F) -> F::Output
where
    F: Future + 'static,
    F::Output: 'static,
{
    for status in drive_future(future, single::fork_ctx()) {
        if let TaskStatus::Ready(output) = status {
            return output;
        }
    }
    panic!("block_on_future: the future produced no Ready value before the driver ended")
}

/// Wrap a future into a [`CancellableFutureTask`] (non-Send — for single-threaded / wasm).
#[cfg(any(feature = "std", feature = "alloc"))]
pub fn from_cancellable_future<F>(
    future: F,
    cancel: std::sync::Arc<core::sync::atomic::AtomicBool>,
) -> CancellableFutureTask<F>
where
    F: Future + 'static,
    F::Output: 'static,
{
    CancellableFutureTask::new(future, cancel)
}

/// Create a new cancel signal (shared `Arc<AtomicBool>` set to `false`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[must_use]
pub fn cancel_signal() -> std::sync::Arc<core::sync::atomic::AtomicBool> {
    std::sync::Arc::new(core::sync::atomic::AtomicBool::new(false))
}

/// Schedule a cancellable future on the valtron executor.
///
/// Returns `(stream, cancel_signal)` — the caller keeps the signal
/// and sets it to `true` to cancel the in-flight future. The stream
/// yields `Stream<Result<F::Output, CancelOutcome>, ()>`.
#[cfg(any(feature = "std", feature = "alloc"))]
///
/// # Errors
/// Returns the executor error when the task cannot be scheduled.
pub fn drive_cancellable_future<F>(
    future: F,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<(
    DrivenStreamIterator<CancellableFutureTask<F>>,
    std::sync::Arc<core::sync::atomic::AtomicBool>,
)>
where
    F: Future + 'static,
    F::Output: 'static,
{
    let signal = cancel_signal();
    let task = from_cancellable_future(future, std::sync::Arc::clone(&signal));
    let stream = execute(task, wait_cycle)?;
    Ok((stream, signal))
}

/// Wrap a future into a `TaskIterator` (wasm32 - no Send required).
///
/// WHY: `JsFuture` and other wasm-bindgen types are `!Send`. On wasm32 there is
/// only one thread so Send is structurally safe but the types don't implement it.
/// WHAT: Returns `FutureTask` without Send bounds for use with `drive_iterator`.
#[cfg(any(feature = "std", feature = "alloc"))]
pub fn from_future<F>(future: F) -> FutureTask<F>
where
    F: Future + 'static,
    F::Output: 'static,
{
    FutureTask::new(future)
}

/// Wrap a stream into a `TaskIterator` (WASM — Send required by unified executor trait,
/// but no actual cross-thread movement occurs since wasm32 is single-threaded).
#[cfg(any(feature = "std", feature = "alloc"))]
pub fn from_stream<S>(stream: S) -> StreamTask<S>
where
    S: futures_core::Stream + 'static,
    S::Item: 'static,
{
    StreamTask::new(stream)
}

/// Block the calling thread until `future` completes, collecting every `Ready`
/// output it produced into a `Vec` (single-threaded / wasm executor variant).
///
/// # WASM-unsafe: native-only
///
/// This is a *blocking* helper — the `collect()` is inherent, because a future
/// has no stream to return — so it never yields to the JS event loop. On wasm32
/// (a single-threaded, cooperative runtime) it deadlocks the isolate: any future
/// awaiting a `JsFuture`/promise can never resolve while the collector parks.
/// Prefer [`run_future_iter`] (a lazy iterator that yields
/// [`ThreadedValue::Waiting`] while pending) or the parking stream bridges
/// (`into_future_stream` / `into_next_stream`). Keep this helper for native
/// callers that genuinely need a run-to-completion block.
///
/// WHY: The unified executor's `DrivenRecvIterator` may yield several `Ready`
/// values (a future can spawn sub-tasks), so "run to completion" here means
/// "gather them all", not "return the first".
///
/// WHAT: Wraps `future` as a [`FutureTask`], executes it via [`execute_as_task`],
/// and gathers every `Ready` output into a `Vec`.
#[cfg(any(feature = "std", feature = "alloc"))]
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
///
/// # Errors
/// Returns the executor error when the task cannot be scheduled.
pub fn block_on_collect<F>(future: F) -> crate::valtron::GenericResult<Vec<F::Output>>
where
    F: Future + 'static,
    F::Output: 'static,
{
    let task = FutureTask::new(future);
    let iter: crate::valtron::DrivenRecvIterator<FutureTask<F>> = execute_as_task(task, None)?;

    let values_iter = ReadyValues::new(iter);
    let values: Vec<F::Output> = values_iter
        .filter_map(super::super::task::ReadyValue::inner)
        .collect();

    Ok(values)
}

/// Execute a future that produces an iterator, returning results as an Iterator.
///
/// WHY: Single unified API across all feature configurations (multi, std, `no_std`)
/// WHAT: Creates `ThreadedIterFuture` with configured `queue_size` and backpressure,
///       calls `execute()`, and returns the resulting iterator
///
/// In multi-threaded mode: Spawns background job, returns Result<Iterator, Error>
/// In single-threaded/no-std mode: Polls inline, returns Ok(Iterator)
/// # Lazy on every target
///
/// The single-threaded body polls the future once per `next()` call. It returns
/// [`ThreadedValue::Waiting`] on `Poll::Pending` and keeps the future, so the
/// next call re-polls it. A consumer must stop on `Waiting` and let the host
/// run. A synchronous loop starves the JS event loop.
#[cfg(any(feature = "std", feature = "alloc"))]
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
    F: FnOnce() -> Fut + 'static,
    Fut: Future<Output = Result<I, E>> + 'static,
    I: Iterator<Item = Result<T, E>> + 'static,
    T: 'static,
    E: 'static,
{
    // Single-threaded and no_std modes don't use queue_size or backpressure_sleep
    let _ = (queue_size, backpressure_sleep);
    Ok(ThreadedIterFuture::new(future_fn).execute(ctx))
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    use super::single;

    tracing::debug!("Executing as a single stream in wasm");

    // Schedule task and get iterator
    single::spawn().with_task(task).as_scheduled().spawn()?;

    Ok(())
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    use super::single;

    tracing::debug!("Executing as a single stream in wasm with config");

    // schedule task and get iterator with config
    // note: wait_cycle parameter is used as park_duration in NotifyQueueStreamIterator
    let iter = single::spawn()
        .with_task(task)
        .as_scheduled()
        .stream_with_config(config.park_duration, config.max_turns)?;

    Ok(drive_stream(iter))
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
/// - `T: TaskIterator  + 'static`
/// - `T::Ready:'static`
/// - `T::Pending:'static`
///
/// WHY: Provides single API that works across all platforms/configurations.
/// WHAT: Auto-selects executor based on compile-time configuration and returns a
/// higher-level stream iterator that simplifies consuming produced values.
pub fn execute<T>(
    task: T,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<DrivenStreamIterator<T>>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    use super::single;
    use crate::valtron::executors::DEFAULT_MAX_TURNS;

    tracing::debug!("Executing as a single-threaded stream in no-wasm with multi=off");

    // Schedule task and get iterator with defaults
    // Note: wait_cycle is not used directly; the StreamConfig park_duration default is used.
    let iter = single::spawn()
        .with_task(task)
        .as_scheduled()
        .stream_with_config(
            wait_cycle.unwrap_or_else(|| StreamConfig::default().park_duration),
            DEFAULT_MAX_TURNS,
        )?;

    Ok(drive_stream(iter))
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    use crate::valtron::{drive_receiver, single};

    tracing::debug!("Executing as a single-threaded stream in no-wasm");

    // Schedule task and get iterator
    let iter = single::spawn()
        .with_task(task)
        .as_scheduled()
        .recv(wait_cycle.unwrap_or_else(|| StreamConfig::default().wait_cycle))?;

    Ok(drive_receiver(iter))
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
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub fn sync_collect_one<T>(task: T) -> GenericResult<T::Ready>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    let stream = execute(task, None)?;
    collect_one(stream).ok_or_else(|| "sync_collect_one: stream produced no result".into())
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
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub fn sync_one<T>(task: T) -> GenericResult<Vec<T::Ready>>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub fn sync_all<T>(tasks: Vec<T>) -> GenericResult<Vec<T::Ready>>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    let streams: Vec<DrivenStreamIterator<T>> = tasks
        .into_iter()
        .map(|t| execute(t, wait_cycle))
        .collect::<GenericResult<_>>()?;

    Ok(CollectAllTaskStream::new(streams))
}

// ===========================================
// Runner Methods
// ===========================================

/// [`run_until_next_state`] this is a no-op in multi-threaded situations (i.e multi feature flag is on), but
/// under multi=off or wasm execution, this will  executing the execution engine until the next valid
/// state is seen to indicate task has reported progress as [`State`].
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
#[tracing::instrument()]
pub fn run_until_next_state() {
    run_until_next_acceptable_state(|candidate| {
        !matches!(
            candidate,
            State::SpawnFailed(_)
                | State::SpawnFinished(_)
                | State::Reschedule
                | State::Done
                | State::Wait
        )
    });
}

/// Whether a driver loop should hand control back to its caller: the engine
/// reported no progress and nothing in it can run, i.e. every remaining task is
/// parked on a readiness signal (or there are none).
///
/// WHY: the `run_until_next_*` helpers are called by code that drives the
/// engine between its own steps (`DrivenStreamIterator`, `DrivenTaskIterator`,
/// `block_on_future`). A parked task is often waiting on exactly that caller,
/// e.g. a producer parked on a full queue only the caller drains, or a task
/// whose cancel flag the caller sets after seeing an item. Spinning here would
/// keep it parked forever, so return and let the caller act. Timer sleepers
/// (`SpinWait`) are still waited out, since they become runnable on their own.
fn nothing_runnable(indicator: &ProgressIndicator) -> bool {
    matches!(
        indicator,
        ProgressIndicator::NoWork | ProgressIndicator::Wait | ProgressIndicator::CanProgress(None)
    ) && !single::has_runnable_work()
}

/// [`run_until_next_acceptable_state`] this is a no-op in multi-threaded situations (i.e multi feature flag is on), but
/// under multi=off or wasm execution, this will  executing the execution engine until the next valid
/// state within the provided `checker` function is seen to indicate task has reported progress as [`State`].
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
pub fn run_until_next_acceptable_state<T>(checker: T)
where
    T: Fn(&State) -> bool,
{
    #[cfg_attr(not(feature = "multi"), allow(unused_variables))]
    run_until(|indicator: ProgressIndicator| {
        if nothing_runnable(&indicator) {
            return true;
        }
        // Native: a task yielded (`TaskStatus::Wait`) and pushed `Stream::Wait`
        // for the caller. Hand control back so the caller sees it (a parking
        // bridge then returns `Poll::Pending`) instead of re-polling a task that
        // may wait forever. On JS the executor's own `Wait` arm yields to the
        // event loop on a short timer and returns, so this is native-only.
        #[cfg(not(all(
            target_family = "wasm",
            any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
        )))]
        if matches!(indicator, ProgressIndicator::Wait) {
            return true;
        }
        if let ProgressIndicator::CanProgress(Some(state)) = indicator {
            if checker(&state) {
                tracing::debug!("Valtron: checker returned true for state={state:?}");
                true
            } else {
                false
            }
        } else {
            false
        }
    });
}

/// [`run_until_next_state_within`] this is a no-op in multi-threaded situations (i.e multi feature flag is on), but
/// under multi=off or wasm execution, this will  executing the execution engine until the next valid
/// state within the provided `target_states` is seen to indicate task has reported progress as [`State`].
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
pub fn run_until_next_state_within(target_states: &[State]) {
    run_until(|indicator: ProgressIndicator| {
        if nothing_runnable(&indicator) {
            return true;
        }
        if let ProgressIndicator::CanProgress(Some(state)) = indicator {
            if target_states.contains(&state) {
                tracing::debug!("Valtron: Seen new state value from state={state:?}");
                true
            } else {
                false
            }
        } else {
            false
        }
    });
}

/// [`run_until_ready_state`] this is a no-op in multi-threaded situations (i.e multi feature flag is on), but
/// under multi=off or wasm execution, this will  executing the execution engine until the next valid
/// state ready is seen to indicate task has reported progress as [`State::ReadyValue`].
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
#[tracing::instrument()]
pub fn run_until_ready_state() {
    run_until(|indicator: ProgressIndicator| {
        if nothing_runnable(&indicator) {
            return true;
        }
        if let ProgressIndicator::CanProgress(Some(State::ReadyValue(task_id))) = indicator {
            tracing::debug!("Valtron: Seen ready value from task id={task_id:?}");
            true
        } else {
            false
        }
    });
}

/// [`run_until_receiver_has_value`] with a receiver object until the receiver object has a value(s)
/// to report or the.
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
#[tracing::instrument(skip(stream, checker))]
pub fn run_until_receiver_has_value<T, S>(
    stream: NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>,
    #[allow(unused_variables)] checker: S,
) -> NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>
where
    S: Fn(ProgressIndicator) -> bool,
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    while stream.is_empty() {
        single::run_until(&checker);
    }

    stream
}

/// [`run_until_stream_has_value`] with a stream object until the stream object has a value(s)
/// to report or the.
///
/// In single-threaded mode, this drives the executor to make progress.
/// In multi-threaded mode, this waits for the concurrent queue to receive items.
#[tracing::instrument(skip(stream, checker))]
pub fn run_until_stream_has_value<T, S>(
    stream: NotifyQueueStreamIterator<T::Ready, T::Pending>,
    #[allow(unused_variables)] checker: S,
) -> NotifyQueueStreamIterator<T::Ready, T::Pending>
where
    S: Fn(ProgressIndicator) -> bool,
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    while stream.is_empty() && !stream.is_closed() {
        single::run_until(&checker);
    }

    stream
}

/// `run_until` provides a unified method to attempt to execute the `run_until`.
/// in a non cfg way by encapsulating that call and configuration into this method.
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
#[tracing::instrument(skip(checker))]
pub fn run_until<T>(#[allow(unused_variables)] checker: T)
where
    T: Fn(ProgressIndicator) -> bool,
{
    tracing::debug!("Executing as a single-threaded stream in no-wasm");
    single::run_until(checker);
}

/// [`run_until_complete`] provides a unified method to attempt to execute the `run_until_complete`.
/// in a non cfg way by encapsulating that call and configuration into this method.
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
#[tracing::instrument()]
pub fn run_until_complete() {
    single::run_until_complete();
}

/// `run_once` provides a unified method to attempt to execute the `run_once`.
/// in a non cfg way by encapsulating that call and configuration into this method.
///
/// This really only apply for single threaded situations (multi=off feature flag) and wasm context.
#[tracing::instrument()]
pub fn run_once() {
    tracing::trace!("Executing as a single stream in wasm");
    let _ = single::run_once();
}

// ===========================================
// Runner Methods
// ===========================================

///[`DrivenTaskIterator`] is a wrapper around a [`TaskIterator`] that drives
/// the state of the stream.
/// This is good for non send-safe types you want to use in non-send contexts.
///
/// It internally uses the [`run_until_next_state`] function.
pub struct DrivenStreamIterator<T>(
    Option<NotifyQueueStreamIterator<T::Ready, T::Pending>>,
    ConsumerWake,
)
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static;

/// What an async consumer of a [`DrivenStreamIterator`] is woken by.
///
/// WHY: the iterator drives the engine inside `next`, so while the consumer is
/// `Pending` nothing runs the engine. A parked task becomes runnable on a foreign
/// thread (the task's `ReadinessWaker` is woken) or by the clock (a deadline, a
/// readiness that must be re-checked); neither pushes to the output queue. The
/// consumer's wake is therefore also armed on those two events.
///
/// The consumer's latest wake sits in `slot`; the queue, the executor's wake
/// handle and the timer each hold a small trigger that takes it, so it fires once
/// whichever event comes first. Each source is armed at most once at a time
/// (`*_armed`), so repeated polls cannot grow the listener list or the timer map.
///
/// The executor's wake handle belongs to this thread's engine only: a wake for a
/// task of another executor never reaches this consumer, so there is no
/// process-wide traffic to space out.
struct ConsumerWake {
    slot: Arc<ConsumerSlot>,
    /// The scheduled timed wake, replaced (and so cancelled) on each poll.
    #[cfg(not(target_family = "wasm"))]
    timer: Option<crate::valtron::timer::TimerCall>,
}

#[derive(Default)]
struct ConsumerSlot {
    wake: std::sync::Mutex<Option<crate::valtron::SendWakeCallback>>,
    queue_armed: std::sync::atomic::AtomicBool,
    #[cfg(not(target_family = "wasm"))]
    executor_armed: std::sync::atomic::AtomicBool,
}

impl ConsumerSlot {
    /// Fire the consumer's wake if it is still waiting.
    fn fire(&self) {
        let wake = self
            .wake
            .lock()
            .unwrap_or_else(crate::compati::recover_poison)
            .take();
        if let Some(wake) = wake {
            wake();
        }
    }
}

impl<T> DrivenStreamIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    #[must_use]
    pub fn new(task_iterator: NotifyQueueStreamIterator<T::Ready, T::Pending>) -> Self {
        Self(
            Some(task_iterator),
            ConsumerWake {
                slot: Arc::new(ConsumerSlot::default()),
                #[cfg(not(target_family = "wasm"))]
                timer: None,
            },
        )
    }

    /// True when no item is currently buffered (nothing ready to pull).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match &self.0 {
            Some(inner) => inner.is_empty(),
            None => true,
        }
    }

    /// True once the underlying task stream is closed (the task finished and will
    /// produce no more items). Combined with `is_empty`, lets a holder detect
    /// completion without blocking.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        match &self.0 {
            Some(inner) => inner.is_closed(),
            None => true,
        }
    }
}

impl<T> Iterator for DrivenStreamIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    type Item = Stream<T::Ready, T::Pending>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut task_iterator) = self.0.take() {
            // execute the execution engine until the next state is ready.
            run_until_next_state();

            // On this one thread only driving the engine produces items, so
            // waiting on the queue while work is still runnable only sleeps
            // out its timeout (the engine may have run another task this
            // time): report `Wait` and let the caller drive again. Block only
            // when nothing here can run — then the item can only come from
            // another thread.
            #[cfg_attr(target_family = "wasm", allow(unused_mut))]
            let mut pulled = task_iterator.try_next();

            // Only parked sleepers remain: the item can come from this very
            // thread, when a sleeper matures. Sleep as long as the sleepers
            // allow (their nearest deadline, a resume) instead of blocking on
            // the queue, which a sleeper cannot fill, then drive the engine once
            // more so a sleeper that matured (or was resumed) produces its item.
            // The wait is bounded by the executor's `max_yield_duration`; then
            // the caller gets `Wait` and decides whether to poll again.
            #[cfg(not(target_family = "wasm"))]
            if pulled.is_none() && !single::has_runnable_work() {
                let until = single::clock().now() + single::sleeper_budget();
                while pulled.is_none() && single::wait_for_sleepers(until) {
                    run_until_next_state();
                    pulled = task_iterator.try_next();
                    if pulled.is_none() && single::clock().now() >= until {
                        pulled = Some(Some(Stream::Wait));
                    }
                }
            }

            let next_value = match pulled {
                Some(item) => item,
                None if single::has_runnable_work() => Some(Stream::Wait),
                // On wasm there is no other thread to push an item, and the
                // only producer left is JavaScript async work (a fetch, a
                // stream read). Blocking on the queue there spins without
                // letting the event loop run; the host clock can even stay
                // fixed inside the current microtask, so the timed wait never
                // ends (#1327). Report `Wait` and let the async consumer park
                // on the queue wake instead.
                #[cfg(target_family = "wasm")]
                None => Some(Stream::Wait),
                #[cfg(not(target_family = "wasm"))]
                None => task_iterator.next(),
            };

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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        // Register on the queue only. Do NOT forward to the inner
        // `NotifyQueueStreamIterator::wake`: that also switches the inner to its
        // non-blocking "async consumer" mode, which answers an empty pull with
        // `Wait` and relies on a producer thread pushing to fire the wake.
        // Here the producer is the engine this very iterator drives in `next`,
        // and a parked task becomes runnable when a foreign thread flips its
        // readiness signal (`WakeSignal`, a future's waker, a socket), which
        // pushes nothing and fires nothing. With the non-blocking mode the
        // consumer would park on a wake that no one fires and `next` would never
        // drive the engine again (smol/tokio `into_collect_future` hung).
        // Keeping the inner blocking preserves "block only when nothing here can
        // run" in `next`: the one real boundary of a thread that is its own
        // executor.
        if let Some(inner) = self.0.as_ref() {
            inner.chan().register_wake(cb);
            WakeResult::Successful
        } else {
            let _ = cb;
            WakeResult::NotSupported
        }
    }

    /// Wake the consumer on the three events that can make a parked task
    /// runnable: the output queue gets an item (as [`Self::wake`]); a foreign
    /// thread wakes the waker of a task parked in this engine; the clock
    /// reaches the nearest sleeper deadline, or the readiness poll quantum for a
    /// sleeper that must be re-checked.
    ///
    /// The inner stream stays blocking (see [`Self::wake`]).
    ///
    /// Runnable engine work on this thread is not one of those events. The
    /// engine advances only while a caller drives this iterator. A parked
    /// consumer would run that work never. So this method reports
    /// [`WakeResult::NotSupported`] in that state, and the caller self-wakes and
    /// re-polls. Every other state arms a real event.
    fn wake_send(&mut self, cb: crate::valtron::SendWakeCallback) -> WakeResult {
        let Some(inner) = self.0.as_ref() else {
            let _ = cb;
            return WakeResult::NotSupported;
        };
        // Runnable work on this thread is a wake no event can deliver. The
        // engine advances only while a caller drives this iterator, so a parked
        // consumer would run that work never. Report `NotSupported`: the caller
        // self-wakes, re-polls, and runs the work. Every other state arms a real
        // event (a queue push, a foreign readiness wake, or a sleeper timer).
        if single::has_runnable_work() {
            let _ = cb;
            return WakeResult::NotSupported;
        }
        let slot = Arc::clone(&self.1.slot);
        *slot
            .wake
            .lock()
            .unwrap_or_else(crate::compati::recover_poison) = Some(cb);

        // 1. The output queue.
        if !slot
            .queue_armed
            .swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            let queue_slot = Arc::clone(&slot);
            inner.chan().register_wake(Box::new(move || {
                queue_slot
                    .queue_armed
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                queue_slot.fire();
            }));
        }

        #[cfg(not(target_family = "wasm"))]
        {
            // 2. A foreign thread wakes the waker of a task parked in this engine.
            if !slot
                .executor_armed
                .swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                let executor_slot = Arc::clone(&slot);
                super::idle_wake::current().on_wake(Box::new(move || {
                    executor_slot
                        .executor_armed
                        .store(false, std::sync::atomic::Ordering::SeqCst);
                    executor_slot.fire();
                }));
            }

            // 3. The clock: a sleeper's deadline, or a sleeper that is re-checked
            // on the readiness quantum. Replacing the handle cancels the last one.
            self.1.timer = single::parked_wake_after().map(|after| {
                let timer_slot = Arc::clone(&slot);
                // The stream iterator keeps the `Ctx` it was built with, so the
                // timed wake reads that clock and no `Ctx` is forked per park.
                let ctx = inner.ctx();
                crate::valtron::timer::call_at(ctx.clock().now() + after, ctx, move || {
                    timer_slot.fire();
                })
            });
        }
        WakeResult::Successful
    }

    fn drives_its_producer(&self) -> bool {
        // `next()` runs the engine on this thread, so a `Wait` means "run it
        // again"; on a single-threaded engine no other thread will send a wake.
        true
    }

    fn can_make_progress(&self) -> bool {
        // `next()` returns a cheap `Wait` only when the engine has runnable
        // work. Otherwise it blocks on the output queue, so a re-poll would
        // sleep out the driver's budget and change nothing.
        single::has_runnable_work()
    }
}

pub struct DrivenTaskIterator<T>(Option<T>, Ctx)
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static;

impl<T> DrivenTaskIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    pub fn new(task_iterator: T, ctx: Ctx) -> Self {
        // The task boundary: reject a context that lost an engine-minimum
        // element on a path the compiler cannot check.
        ctx.assert_minimum();
        Self(Some(task_iterator), ctx)
    }
}

impl<T> Iterator for DrivenTaskIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    type Item = TaskStatus<T::Ready, T::Pending>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut task_iterator) = self.0.take() {
            // execute the execution engine until the next state is ready.
            run_until_next_state();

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

pub struct DrivenRecvIterator<T>(Option<NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>>)
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static;

impl<T> DrivenRecvIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    #[must_use]
    pub fn new(task_iterator: NotifyRecvIterator<TaskStatus<T::Ready, T::Pending>>) -> Self {
        Self(Some(task_iterator))
    }
}

impl<T> Iterator for DrivenRecvIterator<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    type Item = TaskStatus<T::Ready, T::Pending>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut task_iterator) = self.0.take() {
            // execute the execution engine until the next state is ready.
            run_until_next_state();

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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    collected: Vec<T::Ready>,
    done: bool,
    current_index: usize,
}

impl<T> CollectAllTaskStream<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
                let pending_count = items
                    .iter()
                    .filter(|i| matches!(i, StreamSpread::Pending(_)))
                    .count();
                for item in items {
                    if let StreamSpread::Done(d) = item {
                        self.collected.push(d);
                    }
                }
                self.current_index = (self.current_index + 1) % self.sources.len();
                Some(Stream::Pending(self.sources.len() + pending_count))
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
//     T: TaskIterator +  'static,
//     T::Ready:  'static,
//     T::Pending:  'static,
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
    S: StreamIterator<P = usize> + 'static,
    S::D: 'static,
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
    D: 'static,
    P: 'static,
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
    D: 'static,
    P: 'static,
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
    S: StreamIterator<P = usize> + 'static,
    S::D: 'static,
{
    sources: Vec<S>,
    collected: Vec<S::D>,
    done: bool,
    current_index: usize,
}

impl<S> CollectAllStreams<S>
where
    S: StreamIterator<P = usize> + 'static,
    S::D: 'static,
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
    S: StreamIterator<P = usize> + 'static,
    S::D: 'static,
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
                        if let StreamSpread::Done(d) = item {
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

/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn execute_map_all<T, F, O>(
    tasks: Vec<T>,
    mapper: F,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<MapAllDoneStream<T, F, O>>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    mapper: F,
    buffer: Vec<Option<T::Ready>>,
    done: bool,
    _phantom: std::marker::PhantomData<O>,
}

impl<T, F, O> MapAllDoneStream<T, F, O>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
                Some(Stream::Spread(items)) => {
                    for item in items {
                        match item {
                            StreamSpread::Done(d) => {
                                self.buffer[i] = Some(d);
                            }
                            StreamSpread::Pending(_) => {
                                all_done = false;
                                has_pending = true;
                            }
                        }
                    }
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

/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn execute_map_all_pending_and_done<T, F, O, R>(
    tasks: Vec<T>,
    mapper: F,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<MapAllPendingAndDoneStream<T, F, O, R>>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
    F: Fn(Vec<Stream<T::Ready, T::Pending>>) -> Vec<Stream<O, R>> + 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    mapper: F,
    done: bool,
    _phantom: std::marker::PhantomData<(O, R)>,
}

impl<T, F, O, R> MapAllPendingAndDoneStream<T, F, O, R>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
    F: Fn(Vec<Stream<T::Ready, T::Pending>>) -> Vec<Stream<O, R>>,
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
//     T: TaskIterator +  'static,
//     T::Ready:  'static,
//     T::Pending:  'static,
//     F: Fn(Vec<Stream<T::Ready, T::Pending>>) -> O +  'static,
//     O:  'static,
// {
//     type D = O;
//     type P = usize;
// }

// ============================================================================
// Collect Next From All (New Feature)
// ============================================================================

/// # Errors
/// Returns the executor error when a task cannot be scheduled.
pub fn execute_collect_next_from_all<T>(
    tasks: Vec<T>,
    wait_cycle: Option<std::time::Duration>,
) -> GenericResult<CollectNextFromAllStream<T>>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    sources: Vec<DrivenStreamIterator<T>>,
    current_index: usize,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> CollectNextFromAllStream<T>
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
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
                    // Forward Spread items: Done values pass through,
                    // Pending values are mapped to the outer type
                    let mapped: Vec<StreamSpread<T::Ready, usize>> = items
                        .into_iter()
                        .map(|item| match item {
                            StreamSpread::Done(d) => StreamSpread::Done(d),
                            StreamSpread::Pending(_) => StreamSpread::Pending(self.sources.len()),
                        })
                        .collect();
                    return Some(Stream::Spread(mapped));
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
// Future → Stream helpers (non-Send — for wasm32 / single-threaded)
// ============================================================================

/// Schedule a future, returning a stream that yields `Stream<Result<T, E>, ()>`.
/// Errors are preserved as `Stream::Next(Err(e))`.
///
/// # Errors
/// Returns the executor error when a task cannot be scheduled.
#[cfg(any(feature = "std", feature = "alloc"))]
pub fn schedule_future<T, E, F>(
    future: F,
) -> GenericResult<impl Iterator<Item = Stream<Result<T, E>, ()>> + 'static>
where
    F: Future<Output = Result<T, E>> + 'static,
    F::Output: 'static,
    T: 'static,
    E: 'static,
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
                        StreamSpread::Done(result) => StreamSpread::Done(result),
                        StreamSpread::Pending(()) => StreamSpread::Pending(()),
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
#[cfg(any(feature = "std", feature = "alloc"))]
pub fn exec_future<T, E, F>(future: F) -> GenericResult<Result<T, E>>
where
    F: Future<Output = Result<T, E>> + 'static,
    F::Output: 'static,
    T: 'static,
    E: 'static,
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
) -> crate::valtron::GenericResult<DrivenStreamIterator<super::sleep::SleepingTask>> {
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
) -> crate::valtron::GenericResult<DrivenStreamIterator<super::sleep::SleepingTask>> {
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
#[cfg(any(feature = "std", feature = "alloc"))]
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

// --- Task builders and `OnNext` constructors (single-threaded: nothing moves to another thread, so no `Send` bound.)

/// `typed_task` allows you to create a task builder but requiring specific
/// definitions for your `Task` and `Resolver` types.
#[must_use]
pub fn typed_task<Task, Resolver>(
    engine: BoxedExecutionEngine,
) -> TaskSpawnConfig<Task::Ready, Task::Pending, Resolver, Task>
where
    Task: TaskIterator + 'static,
    Resolver: TaskReadyResolver<Task::Ready, Task::Pending> + 'static,
{
    TaskSpawnConfig::new(engine)
}

/// A boxed resolver over a task's ready and pending types.
pub type BoxedResolver<Done, Pending> = Box<dyn TaskReadyResolver<Done, Pending> + 'static>;

/// A task builder whose resolver is boxed over `Task`.
pub type BoxedResolverTaskSpawnConfig<Task> = TaskSpawnConfig<
    <Task as TaskIterator>::Ready,
    <Task as TaskIterator>::Pending,
    BoxedResolver<<Task as TaskIterator>::Ready, <Task as TaskIterator>::Pending>,
    Task,
>;

/// `any_task` allows you to create a task builder with less restrictive type
/// requirements for the builder, specifically resolvers are Boxed.
#[must_use]
pub fn any_task<Task>(engine: BoxedExecutionEngine) -> BoxedResolverTaskSpawnConfig<Task>
where
    Task: TaskIterator + 'static,
{
    TaskSpawnConfig::new(engine)
}

#[allow(clippy::self_named_constructors)]
impl<F, Task, Done, Pending> OnNext<FnReady<F>, Task, Done, Pending>
where
    Task: TaskIterator<Pending = Pending, Ready = Done> + 'static,
    F: Fn(TaskStatus<Done, Pending>, BoxedExecutionEngine) + 'static,
{
    pub fn on_next(t: Task, f: F) -> Self {
        OnNext::new(t, FnReady::new(f))
    }
}

impl<F, Task, Done, Pending> OnNext<FnMutReady<F>, Task, Done, Pending>
where
    Task: TaskIterator<Pending = Pending, Ready = Done> + 'static,
    F: FnMut(TaskStatus<Done, Pending>, BoxedExecutionEngine) + 'static,
{
    pub fn on_next_mut(t: Task, f: F) -> Self {
        OnNext::new(t, FnMutReady::new(f))
    }
}

/// `.block()` on any future: [`block_on_future`] as a method — the sync
/// boundary for an async-first API (`let answer = session.ask(q).block()?;`).
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub trait BlockingFutureExt: Future + Sized + 'static
where
    Self::Output: 'static,
{
    /// Wait for the future on the calling thread and return its output.
    fn block(self) -> Self::Output {
        block_on_future(self)
    }
}

#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
impl<F> BlockingFutureExt for F
where
    F: Future + 'static,
    F::Output: 'static,
{
}

/// `.blocking()?` on any async stream: [`run_stream_iter`] as a method — a
/// plain `Iterator` to `for`-loop or `collect()` at a sync boundary.
/// **Not available on JS-hosted wasm** (`js-wasmbindgen`, `js-foundation-wasm`):
/// it would block the isolate's only thread, so the I/O it waits on could never
/// complete. There, `.await` the future/stream instead.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
pub trait BlockingStreamExt: futures_core::Stream + Sized + 'static
where
    Self::Item: 'static,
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

#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
impl<S> BlockingStreamExt for S
where
    S: futures_core::Stream + 'static,
    S::Item: 'static,
{
}
