mod pool_guard;

pub use pool_guard::PoolGuard;

use std::cell::OnceCell;
use std::sync::Arc;

use crate::valtron::{
    executors::constants::{
        DEFAULT_BACK_OFF_JITTER, DEFAULT_BACK_OFF_MAX_DURATION, DEFAULT_BACK_OFF_MIN_DURATION,
        DEFAULT_BACK_OFF_THREAD_FACTOR, DEFAULT_YIELD_WAIT_TIME, MAX_ROUNDS_IDLE_COUNT,
        MAX_ROUNDS_WHEN_SLEEPING_ENDS,
    },
    LocalThreadExecutor, PriorityOrder, ProcessController, ProgressIndicator, SharedTaskQueue,
    TaskIterator, TaskReadyResolver, TaskSpawnConfig,
};

use foundation_context::Ctx;

use crate::{
    retries::ExponentialBackoffDecider,
    synca::{IdleMan, SleepyMan},
};
use concurrent_queue::ConcurrentQueue;
#[cfg(target_family = "wasm")]
use foundation_nostd::primitives::SpinWaiter;

/// `NoThreadController` is the single-threaded executor's `ProcessController`:
/// what the engine does while it waits for its next timer or wake.
///
/// - **wasm**: no OS sleep is available, so it waits with an iteration-counted
///   `SpinWaiter` (bounded and interruptible).
/// - **native**: it parks the thread with `std::thread::park_timeout` for the
///   requested duration. That honours the engine's timer deadlines exactly,
///   gives the CPU back while idle, and returns early if the thread is
///   unparked. (It used to spin through `SpinWaiter::embedded()`, whose fixed
///   1,000,000-iterations-per-ms estimate made a 100 ms wait spin for seconds
///   on a desktop CPU and rounded sub-millisecond waits down to nothing.)
#[derive(Clone)]
pub struct NoThreadController {
    #[cfg(target_family = "wasm")]
    waiter: SpinWaiter,
}

impl NoThreadController {
    /// Creates a new `NoThreadController` with platform-appropriate settings.
    #[must_use]
    pub fn new() -> Self {
        Self {
            #[cfg(target_family = "wasm")]
            waiter: SpinWaiter::wasm(),
        }
    }
}

impl Default for NoThreadController {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessController for NoThreadController {
    type YieldSignal = ();

    fn yield_for(&self, dur: std::time::Duration) {
        #[cfg(target_family = "wasm")]
        self.waiter.wait(dur);

        #[cfg(not(target_family = "wasm"))]
        {
            let thread = std::thread::current();
            crate::valtron::executors::idle_wake::park_idle(
                std::sync::Arc::new(move || thread.unpark()),
                || std::thread::park_timeout(dur),
            );
        }
    }
}

// Default controller: JSThreadYielder on wasm32 (JS event loop aware),
// NoThreadController on native (iteration-based spinning). The JS yielder is
// wasm-only, so the selection is gated on the target too — a native build with a
// `js-*` feature still uses NoThreadController.
#[cfg(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
))]
use crate::valtron::wasm::JSThreadYielder as DefaultController;

// NoThreadController is defined in this same file below — no import needed for native.
#[cfg(not(all(
    target_family = "wasm",
    any(feature = "js-wasmbindgen", feature = "js-foundation-wasm")
)))]
type DefaultController = NoThreadController;

thread_local! {
    #[allow(clippy::missing_const_for_thread_local)]
    static GLOBAL_LOCAL_EXECUTOR_ENGINE: OnceCell<LocalThreadExecutor<DefaultController>> = OnceCell::new();
}

/// Optional singleton guard backing [`SingleExecutorSingleton`].
static VALTRON_SINGLETON: std::sync::Mutex<Option<PoolGuard>> = std::sync::Mutex::new(None);

/// Optional convenience wrapper for initializing the single-threaded valtron executor.
///
/// Provides "init once, get guard" semantics similar to `CfHttpAppSingleton`.
/// Only available on wasm32/wasm64 targets (where single-threaded mode is the norm).
///
/// The existing free functions (`initialize_pool`, `spawn`, `run_until_complete`, etc.)
/// continue to work independently — use this when you want explicit guard ownership.
pub struct SingleExecutorSingleton;

impl SingleExecutorSingleton {
    /// Initialize the executor and return a `PoolGuard`.
    ///
    /// On first call: calls `initialize_pool(seed)`, stores a `PoolGuard`,
    /// runs the setup closure. On subsequent calls: returns a cloned guard
    /// (`PoolGuard` is zero-sized in single mode).
    ///
    /// # Panics
    /// Panics if the singleton lock is poisoned.
    pub fn get_or_init<F: FnOnce(&PoolGuard)>(seed: u64, setup: F) -> PoolGuard {
        initialize_pool(seed);
        let mut guard = VALTRON_SINGLETON.lock().unwrap();
        if guard.is_none() {
            *guard = Some(PoolGuard);
        }
        setup(guard.as_ref().unwrap());
        guard.clone().unwrap()
    }

    /// Get a `PoolGuard`.
    ///
    /// # Panics
    /// Panics if `get_or_init` has not been called, or if the singleton lock is
    /// poisoned.
    pub fn guard() -> PoolGuard {
        VALTRON_SINGLETON
            .lock()
            .unwrap()
            .clone()
            .expect("Valtron not initialized — call SingleExecutorSingleton::get_or_init() first")
    }

    /// Check if the singleton has been initialized.
    ///
    /// # Panics
    /// Panics if the singleton lock is poisoned.
    pub fn is_initialized() -> bool {
        VALTRON_SINGLETON.lock().unwrap().is_some()
    }
}

/// The configuration of the single-threaded engine.
///
/// A host builds it once per thread. Use [`initialize_pool_with`] to start the
/// engine from it.
#[derive(Debug, Clone)]
pub struct SingleConfig {
    /// The seed of the shared random number generator.
    pub seed_for_rng: u64,
    /// The effects of this program. `None` builds the host effects with
    /// [`crate::env::system`].
    pub env: Option<crate::env::Env>,
}

/// Build a seeded root with the effects installed.
///
/// `None` builds the host effects. A failure stops the program with a clear
/// message, because the entropy source is absent.
pub(crate) fn seeded_root_with_env(seed_for_rng: u64, env: Option<crate::env::Env>) -> Ctx {
    let root = crate::valtron::ctx::seeded_root(seed_for_rng);
    let env = env.unwrap_or_else(|| {
        crate::env::system(&root).unwrap_or_else(|error| {
            panic!("the host could not build the effect environment: {error}")
        })
    });
    root.store(env);
    root
}

/// Start the single-threaded engine from a [`SingleConfig`].
///
/// Idempotent: a thread that already has an engine keeps it, so a later call
/// does not change the root or the effects.
pub fn initialize_pool_with(config: SingleConfig) {
    initialize_pool_with_ctx(
        config.seed_for_rng,
        seeded_root_with_env(config.seed_for_rng, config.env),
    );
}

/// `initialize` initializes the local single-threaded
/// execution engine, and is required to call this as your
/// first call when using this in WebAssembly or `SingleThreaded`
/// environment.
pub fn initialize_pool(seed_for_rng: u64) {
    initialize_pool_with(SingleConfig {
        seed_for_rng,
        env: None,
    });
}

/// [`initialize_pool`] with an explicit engine root.
///
/// A thread that already has an engine keeps it, so this is idempotent like
/// [`initialize_pool`]. Every task the engine drives gets a fork of `root`.
pub fn initialize_pool_with_ctx(seed_for_rng: u64, root: Ctx) {
    initialize_pool_with_ctx_and_slow_poll_warning(seed_for_rng, root, None);
}

/// [`initialize_pool_with_ctx`] with a slow-poll watchdog threshold.
///
/// Idempotent: a thread that already has an engine keeps it, so a later call
/// does not change the threshold.
pub fn initialize_pool_with_ctx_and_slow_poll_warning(
    seed_for_rng: u64,
    root: Ctx,
    slow_poll_warning: Option<std::time::Duration>,
) {
    root.assert_minimum();
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| {
        let _ = pool.get_or_init(|| {
            // `SharedTaskQueue` is `Arc<…>` in BOTH cfgs so one alias serves the
            // multi-threaded (Send) and single-threaded (non-Send) executors; in
            // this thread-local engine the Arc never crosses a thread, so the
            // non-Send contents are fine.
            #[allow(clippy::arc_with_non_send_sync)]
            let tasks: SharedTaskQueue = Arc::new(ConcurrentQueue::unbounded());
            LocalThreadExecutor::from_seed_with_root(
                seed_for_rng,
                "single-thread-pool".to_string(),
                tasks,
                IdleMan::new(
                    MAX_ROUNDS_IDLE_COUNT,
                    None,
                    SleepyMan::new(
                        MAX_ROUNDS_WHEN_SLEEPING_ENDS,
                        ExponentialBackoffDecider::with_seed(
                            DEFAULT_BACK_OFF_THREAD_FACTOR,
                            DEFAULT_BACK_OFF_JITTER,
                            DEFAULT_BACK_OFF_MIN_DURATION,
                            Some(DEFAULT_BACK_OFF_MAX_DURATION),
                            seed_for_rng,
                        ),
                    ),
                ),
                PriorityOrder::Top,
                DefaultController::new(),
                DEFAULT_YIELD_WAIT_TIME,
                None,
                None,
                root,
            )
            .with_slow_poll_warning(slow_poll_warning)
        });
    });
}

/// Whether this thread's engine has work it can run right now: an active or
/// in-flight task, or a queued one waiting to be picked up. `false` means every
/// remaining task (if any) is parked, waiting on a timer or a readiness signal.
///
/// Returns `false` when the engine has not been initialized.
#[must_use]
pub fn has_runnable_work() -> bool {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| {
        pool.get()
            .is_some_and(LocalThreadExecutor::has_runnable_work)
    })
}

/// Native: sleep this thread while only parked sleepers remain, as long as the
/// sleepers allow. Returns `true` if it slept. See
/// [`LocalThreadExecutor::wait_for_sleepers`].
///
/// Returns `false` when the engine has not been initialized.
#[cfg(not(target_family = "wasm"))]
#[must_use]
pub fn wait_for_sleepers(until: foundation_compact::Instant) -> bool {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| {
        pool.get()
            .is_some_and(|engine| engine.wait_for_sleepers(until))
    })
}

/// Native: how long one call of a caller that drives this engine may wait for
/// parked sleepers (the executor's `max_yield_duration`).
#[cfg(not(target_family = "wasm"))]
#[must_use]
pub fn sleeper_budget() -> std::time::Duration {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| {
        pool.get().map_or(
            std::time::Duration::ZERO,
            LocalThreadExecutor::sleeper_budget,
        )
    })
}

/// How long a consumer driving this thread's engine may stay parked before it
/// must look again: the nearest sleeper deadline, or the readiness poll quantum
/// when a sleeper needs polling. `None` when no sleeper needs a timed wake, or
/// the engine has not been initialized. See
/// [`LocalThreadExecutor::parked_wake_after`].
#[must_use]
pub fn parked_wake_after() -> Option<core::time::Duration> {
    GLOBAL_LOCAL_EXECUTOR_ENGINE
        .with(|pool| pool.get().and_then(LocalThreadExecutor::parked_wake_after))
}

/// This thread's engine readiness poll quantum, or the default when the engine
/// has not been initialized. See [`LocalThreadExecutor::readiness_poll_quantum`].
#[cfg(not(target_family = "wasm"))]
#[must_use]
pub fn readiness_poll_quantum() -> core::time::Duration {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| {
        pool.get().map_or(
            super::constants::DEFAULT_READINESS_POLL_QUANTUM,
            LocalThreadExecutor::readiness_poll_quantum,
        )
    })
}

/// Whether this thread's engine has been initialized ([`initialize_pool`]).
///
/// Host callbacks that resume the executor (a JS timer or microtask queued by a
/// yield) check this first: such a callback can fire on a thread that never
/// created a pool, and with nothing to resume it must be a no-op rather than
/// [`run_until`]'s panic.
#[must_use]
pub fn is_initialized() -> bool {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| pool.get().is_some())
}

/// `run_until` calls the `LocalExecution` queue and processes
/// the next pending message by moving it forward just until
/// the provided function returns true indicating it should stop.
///
/// This lets you review the state or some internal conditions
/// upon which you wish to stop processing.
///
/// It works like [`run_once`] but not just executed once but till
/// the condition is met.
///
/// # Panics
///
/// 1. Will panic if no pool exists.
///
/// # Returns
///
/// The progress indicator from the execution
pub fn run_until<S>(checker: S)
where
    S: Fn(ProgressIndicator) -> bool,
{
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => pool.run_until(checker),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    });
}

/// Fork a fresh [`Ctx`] from the current engine's stable root.
///
/// The single-threaded engine owns one root [`Ctx`] seeded at construction and
/// forks it per task. This exposes that same root-fork to code that drives a
/// task alongside the engine (e.g. [`super::non_sendables::DrivenTaskIterator`])
/// so it never mints an unrelated `Ctx::host()`.
///
/// # Panics
///
/// Panics if the pool has not been initialized (mirrors [`run_until`]).
#[must_use]
pub fn fork_ctx() -> Ctx {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => pool.fork_ctx(),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    })
}

/// A fork of the current engine's root [`Ctx`].
///
/// The fork shares the root's clock, config, random number generator and typed
/// entries, including the [`crate::env::Env`]. A host that polls a future
/// outside the engine (the Worker `fetch` entry) passes this value to the code
/// that runs the future, so the code can read the same effects.
///
/// # Panics
///
/// Panics if the pool has not been initialized (mirrors [`fork_ctx`]).
#[must_use]
pub fn root_ctx() -> Ctx {
    fork_ctx()
}

/// The clock of the current engine's stable root.
///
/// A caller that drives the engine alongside its own steps (see
/// [`super::non_sendables::DrivenStreamIterator`]) times its waits on this
/// clock, so a simulated clock controls them as it controls the tasks.
///
/// # Panics
///
/// Panics if the pool has not been initialized (mirrors [`fork_ctx`]).
/// Kept: executor root plumbing; it returns the clock of the engine root `Ctx`.
#[must_use]
pub fn clock() -> std::sync::Arc<dyn foundation_context::Clock> {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => pool.state_clock(),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    })
}

/// `run_once` calls the `LocalExecution` queue and processes
/// the next pending message by moving it forward just once.
///
/// I rearly see you using this, but there might be situations
/// where more fine-grained control on how much work you wish
/// to do matters and you do not want a [`run_until_complete`]
/// where the underlying point of stopping is not controlled
/// by you.
///
/// # Panics
///
/// 1. Will panic if no pool exists.
///
/// # Returns
///
/// The progress indicator from the execution
#[must_use]
pub fn run_once() -> ProgressIndicator {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => pool.run_once(),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    })
}

/// `run_until_complete` calls the `LocalExecution` queue and processes
/// all pending messages till they are completed.
///
/// # Panics
///
/// 1. Will panic if no pool exists.
///
pub fn run_until_complete() {
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => pool.block_until_finished(),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    });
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

/// `spawn` provides a builder which specifically allows you to build out
/// the underlying tasks to be scheduled into the global queue.
///
/// It expects you infer the type of `Task` and `Action` from the
/// type implementing `TaskIterator`.
///
/// # Panics
///
/// 1. Will panic if no pool exists.
///
/// # Returns
///
/// A builder for creating a task iterator
#[must_use]
pub fn spawn<Task>() -> BoxedResolverTaskSpawnConfig<Task>
where
    Task::Ready: 'static,
    Task::Pending: 'static,
    Task: TaskIterator + 'static,
{
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => TaskSpawnConfig::new(pool.boxed_engine()),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    })
}

/// `spawn2` provides a builder which specifically allows you to build out
/// the underlying tasks to be scheduled into the global queue.
///
/// It expects you to provide the `Resolver` type explicitly.
///
/// # Panics
///
/// 1. Will panic if no pool exists.
///
/// # Returns
///
/// A builder for creating a task iterator
#[must_use]
pub fn spawn2<Task, Resolver>() -> TaskSpawnConfig<Task::Ready, Task::Pending, Resolver, Task>
where
    Task::Ready: 'static,
    Task::Pending: 'static,
    Task: TaskIterator + 'static,
    Resolver: TaskReadyResolver<Task::Ready, Task::Pending> + 'static,
{
    GLOBAL_LOCAL_EXECUTOR_ENGINE.with(|pool| match pool.get() {
        Some(pool) => TaskSpawnConfig::new(pool.boxed_engine()),
        None => panic!("Thread pool not initialized, ensure to call initialize() first"),
    })
}

/// Execute a blocking closure inline on the current thread.
///
/// WHY: Single-threaded environments have no background threads — run immediately
/// WHAT: Executes the closure with `catch_unwind` for consistency with multi behavior
/// HOW: Wraps in `AssertUnwindSafe` and calls `catch_unwind`
///
/// # Errors
///
/// Returns an error if the closure panics.
pub fn run_background_job(job: impl FnOnce() + 'static) -> crate::valtron::GenericResult<()> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
    match result {
        Ok(()) => Ok(()),
        Err(panic_info) => {
            tracing::error!("Background job panicked (single-threaded): {panic_info:?}");
            Err("Background job panicked".into())
        }
    }
}
