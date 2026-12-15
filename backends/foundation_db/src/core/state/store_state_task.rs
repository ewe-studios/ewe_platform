//! Task wrapper that stores state changes on completion.
//!
//! WHY: API operations need to automatically persist their results
//!      to the state store without boilerplate in every method.
//!
//! WHAT: Wraps any `TaskIterator` with a state machine that:
//!   1. Spawns the inner task
//!   2. On success, creates state and calls `state_store.set()`
//!   3. Polls the returned stream until exhausted
//!   4. Yields the original output
//!
//! HOW: Uses explicit `state` enum to track progress through inner task
//!      reception, state creation, and the store write. The write is an
//!      async `StateStore::set`, held as a `FutureTask` and polled from
//!      `next_status`: a write that is ready finishes in the same step, and
//!      one waiting on I/O parks the task (`Depends`) instead of blocking.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::core::errors::{StorageError, StorageResult};
use crate::core::state::hash::config_hash;
use crate::core::state::resource_identifier::ResourceIdentifier;
use crate::core::state::traits::StateStore;
use crate::core::state::types::{ResourceState, StateStatus};
use foundation_context::Ctx;
use foundation_core::valtron::{FutureTask, TaskIterator, TaskSpread, TaskStatus};
use serde::Serialize;

/// The store write a task awaits (`Send` natively; state store futures are
/// `!Send` on wasm).
#[cfg(not(target_family = "wasm"))]
type WriteFuture = Pin<Box<dyn Future<Output = StorageResult<()>> + Send>>;
#[cfg(target_family = "wasm")]
type WriteFuture =
    foundation_compact::SendWrapper<Pin<Box<dyn Future<Output = StorageResult<()>>>>>;

/// The valtron task form of a [`WriteFuture`].
type StoreWrite = FutureTask<WriteFuture>;

/// The spread items of a provider call, with their errors converted to `ProviderError`.
type SpreadItems<T, E, P> = Vec<TaskSpread<Result<T, ProviderError<E>>, StoreStatePending<P>>>;

/// Start writing `state` to `store`, as a task the caller polls.
fn start_write<St: StateStore + 'static>(store: Arc<St>, state: ResourceState) -> StoreWrite {
    let write = Box::pin(async move { store.set(&state.id, &state).await });
    #[cfg(target_family = "wasm")]
    let write = foundation_compact::SendWrapper::new(
        write as Pin<Box<dyn Future<Output = StorageResult<()>>>>,
    );
    FutureTask::new(write)
}

/// What one poll of a [`StoreWrite`] produced.
enum WritePoll<R, P> {
    /// The write finished.
    Done(StorageResult<()>),
    /// Not yet: return this status so the executor parks or re-polls.
    Waiting(TaskStatus<R, P>),
}

/// Poll a store write once, translating its status into the wrapper's.
fn poll_write<R, P>(write: &mut StoreWrite, ctx: Ctx, waiting: P) -> WritePoll<R, P> {
    match write.next_status(ctx) {
        Some(TaskStatus::Ready(result)) => WritePoll::Done(result),
        Some(TaskStatus::Depends(readiness)) => WritePoll::Waiting(TaskStatus::Depends(readiness)),
        Some(TaskStatus::Delayed(delay)) => WritePoll::Waiting(TaskStatus::Delayed(delay)),
        Some(TaskStatus::Wait) => WritePoll::Waiting(TaskStatus::Wait),
        Some(
            TaskStatus::Init
            | TaskStatus::Ignore
            | TaskStatus::Pending(())
            | TaskStatus::Spawn(_)
            | TaskStatus::Spread(_),
        ) => WritePoll::Waiting(TaskStatus::Pending(waiting)),
        // A `FutureTask` ends only after yielding its output, and the wrapper
        // drops the write once it is done, so this is never polled again.
        None => WritePoll::Done(Err(StorageError::Generic(
            "state store write polled after it finished".into(),
        ))),
    }
}

/// Provider-specific error wrapper.
///
/// WHY: Provider methods need to report errors from both:
///   1. API client operations (generic error type)
///   2. State store operations (`StorageError`)
///
/// WHAT: Single enum that can hold either error type, with Display + Error impls.
///
/// HOW: Generic over the inner error type E, with variants for state store
///      errors, serialization failures, and execution failures.
#[derive(Debug)]
pub enum ProviderError<E> {
    /// API request/operation failed
    Api(E),

    /// State store operation failed
    State(StorageError),

    /// Serialization failed (input/output to JSON)
    SerializeFailed(String),

    /// Hash computation failed
    HashFailed(String),

    /// Valtron execution failed (scheduling error)
    ExecuteFailed(String),
}

impl<E> ProviderError<E> {
    /// Wrap an API error into `ProviderError`.
    pub fn api(err: E) -> Self {
        Self::Api(err)
    }

    /// Wrap a [`StorageError`] into `ProviderError`.
    #[must_use]
    pub fn state(err: StorageError) -> Self {
        Self::State(err)
    }

    /// Map the error type.
    pub fn map<F>(self, f: impl FnOnce(E) -> F) -> ProviderError<F> {
        match self {
            ProviderError::Api(e) => ProviderError::Api(f(e)),
            ProviderError::State(e) => ProviderError::State(e),
            ProviderError::SerializeFailed(s) => ProviderError::SerializeFailed(s),
            ProviderError::HashFailed(s) => ProviderError::HashFailed(s),
            ProviderError::ExecuteFailed(s) => ProviderError::ExecuteFailed(s),
        }
    }
}

impl<E> From<StorageError> for ProviderError<E> {
    fn from(err: StorageError) -> Self {
        Self::State(err)
    }
}

impl<E> std::fmt::Display for ProviderError<E>
where
    E: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Api(e) => write!(f, "API error: {e}"),
            Self::State(e) => write!(f, "state store error: {e}"),
            Self::SerializeFailed(e) => write!(f, "serialization failed: {e}"),
            Self::HashFailed(e) => write!(f, "hash failed: {e}"),
            Self::ExecuteFailed(e) => write!(f, "execution failed: {e}"),
        }
    }
}

impl<E> std::error::Error for ProviderError<E>
where
    E: std::error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Api(e) => Some(e),
            Self::State(e) => Some(e),
            _ => None,
        }
    }
}

/// Pending states for `StoreStateTask`.
#[derive(Debug, Clone)]
pub enum StoreStatePending<P> {
    /// Waiting for inner task to produce a result
    WaitingInner(P),
    /// Waiting for the state store write to finish
    WaitingStore,
}

/// State machine for `StoreStateTask` with pre-computed resource info.
enum StoreStatePrecomputed<Inner, St, I, D>
where
    Inner: TaskIterator,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    D: Serialize + Send + 'static,
{
    /// Initial state - delegate to inner task
    Inner {
        inner: Inner,
        state_store: Arc<St>,
        resource_id: String,
        resource_kind: String,
        provider: String,
        input: I,
        environment: Option<String>,
    },
    /// Inner task succeeded - storing result
    Storing { output: D, write: StoreWrite },
    /// Done - no more states
    Done,
}

impl<Inner, St, I, D> std::fmt::Debug for StoreStatePrecomputed<Inner, St, I, D>
where
    Inner: TaskIterator + std::fmt::Debug,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    D: Serialize + Send + 'static,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Inner { resource_id, .. } => f
                .debug_struct("StoreStatePrecomputed::Inner")
                .field("resource_id", resource_id)
                .finish(),
            Self::Storing { .. } => f.debug_struct("StoreStatePrecomputed::Storing").finish(),
            Self::Done => write!(f, "StoreStatePrecomputed::Done"),
        }
    }
}

/// Task wrapper that stores state changes on completion (pre-computed resource info).
///
/// WHY: Operations need to automatically persist their results
///      to the state store without boilerplate in every method.
///
/// WHAT: Wraps any `TaskIterator` with pre-computed resource info,
///       spawns it, monitors for successful completion,
///       calls `state_store.set()` and processes the returned stream, then yields
///       the original output.
///
/// HOW: State machine with three states:
///   1. `Inner` - delegate to inner task
///   2. `Storing` - poll the state store stream
///   3. `Done` - complete
#[derive(Debug)]
pub struct StoreStateTask<Inner, St, I, D>
where
    Inner: TaskIterator,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    D: Serialize + Send + 'static,
{
    state: Option<StoreStatePrecomputed<Inner, St, I, D>>,
}

impl<Inner, St, I, D> StoreStateTask<Inner, St, I, D>
where
    Inner: TaskIterator,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    D: Serialize + Send + 'static,
{
    /// Create new store state task with pre-computed resource info.
    ///
    /// # Arguments
    ///
    /// * `inner` - The inner task to wrap (e.g., from `_task()` method)
    /// * `state_store` - State store for persistence
    /// * `resource_id` - Unique identifier for this resource
    /// * `resource_kind` - Type of resource (e.g., `gcp::cloudkms::AutoKeyConfig`)
    /// * `provider` - Provider name (e.g., `gcp`)
    /// * `input` - Input configuration to store as snapshot
    /// * `environment` - Optional environment name
    pub fn new(
        inner: Inner,
        state_store: Arc<St>,
        resource_id: String,
        resource_kind: String,
        provider: String,
        input: I,
        environment: Option<String>,
    ) -> Self {
        Self {
            state: Some(StoreStatePrecomputed::Inner {
                inner,
                state_store,
                resource_id,
                resource_kind,
                provider,
                input,
                environment,
            }),
        }
    }
}

impl<Inner, St, I, D, E, P> TaskIterator for StoreStateTask<Inner, St, I, D>
where
    Inner: TaskIterator<Ready = Result<D, E>, Pending = P>,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    D: Serialize + Send + 'static,
    P: Clone + Send + 'static,
    E: std::fmt::Display + Send + 'static,
{
    type Ready = Result<D, ProviderError<E>>;
    type Pending = StoreStatePending<P>;

    #[allow(clippy::missing_panics_doc, clippy::too_many_lines)]
    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        match self.state.take()? {
            StoreStatePrecomputed::Inner {
                mut inner,
                state_store,
                resource_id,
                resource_kind,
                provider,
                input,
                environment,
            } => {
                match inner.next_status(ctx.clone())? {
                    TaskStatus::Ready(Ok(output)) => {
                        // Inner task succeeded - build state and call state_store.set()
                        let config_snapshot = match serde_json::to_value(&input) {
                            Ok(v) => v,
                            Err(e) => {
                                return Some(TaskStatus::Ready(Err(
                                    ProviderError::SerializeFailed(e.to_string()),
                                )))
                            }
                        };

                        let output_value: serde_json::Value = match serde_json::to_value(&output) {
                            Ok(v) => v,
                            Err(e) => {
                                return Some(TaskStatus::Ready(Err(
                                    ProviderError::SerializeFailed(e.to_string()),
                                )))
                            }
                        };

                        let config_hash_value = match config_hash(&config_snapshot) {
                            Ok(h) => h,
                            Err(e) => {
                                return Some(TaskStatus::Ready(Err(ProviderError::HashFailed(
                                    e.to_string(),
                                ))))
                            }
                        };

                        // The row's timestamps come from the task's injected
                        // clock, never from a global clock. An out-of-range
                        // value falls back to the UNIX epoch.
                        let now_ms = foundation_compact::time::unix_millis(ctx.clock().wall_now());
                        let now = chrono::DateTime::from_timestamp_millis(now_ms)
                            .unwrap_or(chrono::DateTime::UNIX_EPOCH);

                        let state = ResourceState {
                            id: resource_id.clone(),
                            kind: resource_kind.clone(),
                            provider: provider.clone(),
                            status: StateStatus::Created,
                            environment: environment.clone(),
                            config_hash: config_hash_value,
                            output: output_value,
                            config_snapshot,
                            created_at: now,
                            updated_at: now,
                        };

                        // Poll the write in this same step: a ready store
                        // finishes without an extra round trip.
                        self.state = Some(StoreStatePrecomputed::Storing {
                            output,
                            write: start_write(state_store, state),
                        });
                        self.next_status(ctx)
                    }
                    TaskStatus::Ready(Err(e)) => {
                        self.state = Some(StoreStatePrecomputed::Done);
                        Some(TaskStatus::Ready(Err(ProviderError::ExecuteFailed(
                            e.to_string(),
                        ))))
                    }
                    TaskStatus::Pending(p) => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Pending(StoreStatePending::WaitingInner(p)))
                    }
                    TaskStatus::Init => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Init)
                    }
                    TaskStatus::Delayed(d) => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Delayed(d))
                    }
                    TaskStatus::Spawn(action) => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Spawn(action))
                    }
                    TaskStatus::Ignore => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Ignore)
                    }
                    TaskStatus::Wait => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Wait)
                    }
                    TaskStatus::Depends(signal) => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Depends(signal))
                    }
                    TaskStatus::Spread(items) => {
                        self.state = Some(StoreStatePrecomputed::Inner {
                            inner,
                            state_store,
                            resource_id,
                            resource_kind,
                            provider,
                            input,
                            environment,
                        });
                        let converted: SpreadItems<D, E, P> = items
                            .into_iter()
                            .map(|item| match item {
                                TaskSpread::Ready(d) => TaskSpread::Ready(
                                    d.map_err(|e| ProviderError::ExecuteFailed(e.to_string())),
                                ),
                                TaskSpread::Pending(p) => {
                                    TaskSpread::Pending(StoreStatePending::WaitingInner(p))
                                }
                            })
                            .collect();
                        Some(TaskStatus::Spread(converted))
                    }
                }
            }
            StoreStatePrecomputed::Storing { output, mut write } => {
                match poll_write(&mut write, ctx, StoreStatePending::WaitingStore) {
                    WritePoll::Done(Ok(())) => {
                        self.state = Some(StoreStatePrecomputed::Done);
                        Some(TaskStatus::Ready(Ok(output)))
                    }
                    WritePoll::Done(Err(e)) => {
                        self.state = Some(StoreStatePrecomputed::Done);
                        Some(TaskStatus::Ready(Err(ProviderError::State(e))))
                    }
                    WritePoll::Waiting(status) => {
                        self.state = Some(StoreStatePrecomputed::Storing { output, write });
                        Some(status)
                    }
                }
            }
            StoreStatePrecomputed::Done => None,
        }
    }
}

/// State machine for `StoreStateIdentifierTask` (uses `ResourceIdentifier` trait).
enum StoreStateIdentifierInner<Inner, St, I, O>
where
    Inner: TaskIterator,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    O: Serialize + Send + 'static,
{
    /// Initial state - delegate to inner task
    Inner {
        inner: Inner,
        state_store: Arc<St>,
        input: I,
        environment: Option<String>,
    },
    /// Inner task succeeded - storing result
    Storing { output: O, write: StoreWrite },
    /// Done - no more states
    Done,
}

impl<Inner, St, I, O> std::fmt::Debug for StoreStateIdentifierInner<Inner, St, I, O>
where
    Inner: TaskIterator + std::fmt::Debug,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    O: Serialize + Send + 'static,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Inner { .. } => f.debug_struct("StoreStateIdentifierInner::Inner").finish(),
            Self::Storing { .. } => f
                .debug_struct("StoreStateIdentifierInner::Storing")
                .finish(),
            Self::Done => write!(f, "StoreStateIdentifierInner::Done"),
        }
    }
}

/// Task wrapper that stores state changes on completion using `ResourceIdentifier` trait.
///
/// WHY: For output types that implement `ResourceIdentifier<Input>`, we can defer resource ID
///      computation until the output is available, avoiding the need to pre-compute it.
///
/// WHAT: Wraps any `TaskIterator` where the output implements `ResourceIdentifier<Input>`.
///
/// HOW: On successful completion, calls `generate_resource_id` on the output to get
///      the resource ID, then stores state via a polled stream.
#[derive(Debug)]
pub struct StoreStateIdentifierTask<Inner, St, I, O>
where
    Inner: TaskIterator,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    O: Serialize + Send + 'static,
{
    state: Option<StoreStateIdentifierInner<Inner, St, I, O>>,
}

impl<Inner, St, I, O> StoreStateIdentifierTask<Inner, St, I, O>
where
    Inner: TaskIterator,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    O: Serialize + Send + 'static,
{
    /// Create new store state task using `ResourceIdentifier` trait.
    ///
    /// This constructor defers resource ID computation until the output is available.
    /// The output type must implement `ResourceIdentifier<Input>`.
    ///
    /// # Arguments
    ///
    /// * `inner` - The inner task to wrap (e.g., from `_task()` method)
    /// * `state_store` - State store for persistence
    /// * `input` - Input configuration to store as snapshot
    /// * `environment` - Optional environment name
    pub fn new(inner: Inner, state_store: Arc<St>, input: I, environment: Option<String>) -> Self {
        Self {
            state: Some(StoreStateIdentifierInner::Inner {
                inner,
                state_store,
                input,
                environment,
            }),
        }
    }
}

impl<Inner, St, I, O, E, P> TaskIterator for StoreStateIdentifierTask<Inner, St, I, O>
where
    Inner: TaskIterator<Ready = Result<O, E>, Pending = P>,
    St: StateStore + 'static,
    I: Serialize + Clone + Send + 'static,
    O: Serialize + Send + 'static + ResourceIdentifier<I>,
    P: Clone + Send + 'static,
    E: std::fmt::Display + Send + 'static,
{
    type Ready = Result<O, ProviderError<E>>;
    type Pending = StoreStatePending<P>;

    #[allow(clippy::missing_panics_doc, clippy::too_many_lines)]
    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        match self.state.take()? {
            StoreStateIdentifierInner::Inner {
                mut inner,
                state_store,
                input,
                environment,
            } => {
                match inner.next_status(ctx.clone())? {
                    TaskStatus::Ready(Ok(output)) => {
                        // Inner task succeeded - compute resource info from output
                        let resource_id = output.generate_resource_id(&input);
                        let resource_kind = output.resource_kind();
                        let provider = output.provider();

                        let config_snapshot = match serde_json::to_value(&input) {
                            Ok(v) => v,
                            Err(e) => {
                                return Some(TaskStatus::Ready(Err(
                                    ProviderError::SerializeFailed(e.to_string()),
                                )))
                            }
                        };

                        let output_str = match serde_json::to_string(&output) {
                            Ok(s) => s,
                            Err(e) => {
                                return Some(TaskStatus::Ready(Err(
                                    ProviderError::SerializeFailed(e.to_string()),
                                )))
                            }
                        };

                        let output_value: serde_json::Value =
                            match serde_json::from_str(&output_str) {
                                Ok(v) => v,
                                Err(e) => {
                                    return Some(TaskStatus::Ready(Err(
                                        ProviderError::SerializeFailed(e.to_string()),
                                    )))
                                }
                            };

                        let config_hash_value = match config_hash(&config_snapshot) {
                            Ok(h) => h,
                            Err(e) => {
                                return Some(TaskStatus::Ready(Err(ProviderError::HashFailed(
                                    e.to_string(),
                                ))))
                            }
                        };

                        // The row's timestamps come from the task's injected
                        // clock, never from a global clock. An out-of-range
                        // value falls back to the UNIX epoch.
                        let now_ms = foundation_compact::time::unix_millis(ctx.clock().wall_now());
                        let now = chrono::DateTime::from_timestamp_millis(now_ms)
                            .unwrap_or(chrono::DateTime::UNIX_EPOCH);

                        let state = ResourceState {
                            id: resource_id,
                            kind: resource_kind.to_string(),
                            provider: provider.to_string(),
                            status: StateStatus::Created,
                            environment: environment.clone(),
                            config_hash: config_hash_value,
                            output: output_value,
                            config_snapshot,
                            created_at: now,
                            updated_at: now,
                        };

                        // Poll the write in this same step: a ready store
                        // finishes without an extra round trip.
                        self.state = Some(StoreStateIdentifierInner::Storing {
                            output,
                            write: start_write(state_store, state),
                        });
                        self.next_status(ctx)
                    }
                    TaskStatus::Ready(Err(e)) => {
                        self.state = Some(StoreStateIdentifierInner::Done);
                        Some(TaskStatus::Ready(Err(ProviderError::ExecuteFailed(
                            e.to_string(),
                        ))))
                    }
                    TaskStatus::Pending(p) => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Pending(StoreStatePending::WaitingInner(p)))
                    }
                    TaskStatus::Init => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Init)
                    }
                    TaskStatus::Delayed(d) => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Delayed(d))
                    }
                    TaskStatus::Spawn(action) => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Spawn(action))
                    }
                    TaskStatus::Ignore => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Ignore)
                    }
                    TaskStatus::Wait => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Wait)
                    }
                    TaskStatus::Depends(signal) => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        Some(TaskStatus::Depends(signal))
                    }
                    TaskStatus::Spread(items) => {
                        self.state = Some(StoreStateIdentifierInner::Inner {
                            inner,
                            state_store,
                            input,
                            environment,
                        });
                        let converted: SpreadItems<O, E, P> = items
                            .into_iter()
                            .map(|item| match item {
                                TaskSpread::Ready(d) => TaskSpread::Ready(
                                    d.map_err(|e| ProviderError::ExecuteFailed(e.to_string())),
                                ),
                                TaskSpread::Pending(p) => {
                                    TaskSpread::Pending(StoreStatePending::WaitingInner(p))
                                }
                            })
                            .collect();
                        Some(TaskStatus::Spread(converted))
                    }
                }
            }
            StoreStateIdentifierInner::Storing { output, mut write } => {
                match poll_write(&mut write, ctx, StoreStatePending::WaitingStore) {
                    WritePoll::Done(Ok(())) => {
                        self.state = Some(StoreStateIdentifierInner::Done);
                        Some(TaskStatus::Ready(Ok(output)))
                    }
                    WritePoll::Done(Err(e)) => {
                        self.state = Some(StoreStateIdentifierInner::Done);
                        Some(TaskStatus::Ready(Err(ProviderError::State(e))))
                    }
                    WritePoll::Waiting(status) => {
                        self.state = Some(StoreStateIdentifierInner::Storing { output, write });
                        Some(status)
                    }
                }
            }
            StoreStateIdentifierInner::Done => None,
        }
    }
}
