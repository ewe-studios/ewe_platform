//! Runtime-neutral durable task trait, task context, action registry, and worker dispatch.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! All fallible worker operations return [`ErrorTrace<WorkerError>`].

use crate::durable::promises::shared::client::PromiseTransport;
use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::PromiseName;
use crate::durable::promises::shared::types::{
    Promise, PromiseDocument, PromiseId, PromisePayload,
};
use core::fmt;
use core::future::Future;
use core::pin::Pin;
use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::ActorSigner;
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Boxed future returned by [`DurableWorker`] and [`TaskContext`] operations.
pub type WorkerFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ErrorTrace<WorkerError>>> + Send + 'a>>;

/// Boxed future returned by [`DurableTask::run`].
///
/// `Ok(payload)` settles the task as `Fulfilled` and the promise as `Resolved`.
/// `Err(payload)` settles the task as `Failed` and the promise as `RejectedFailed`.
pub type TaskRunFuture<'a> =
    Pin<Box<dyn Future<Output = Result<PromisePayload, PromisePayload>> + Send + 'a>>;

/// Typed errors returned by [`ActionRegistry`], [`WorkerConfig`], [`TaskContext`], and [`DurableWorker`].
#[derive(Debug, Display, Error)]
pub enum WorkerError {
    /// Requested promise does not exist in the store.
    #[display("promise not found: {_0}")]
    NotFound(#[error(ignore)] PromiseId),

    /// No version of the requested action is registered.
    #[display("action not registered: {action_name}@{version}")]
    ActionNotRegistered {
        /// Requested action name.
        action_name: String,
        /// Requested action version.
        version: String,
    },

    /// Action exists in the registry under different versions than requested.
    #[display("version mismatch for action {action_name}: requested {requested_version}, registered {registered_versions:?}")]
    VersionMismatch {
        /// Requested action name.
        action_name: String,
        /// Requested version string.
        requested_version: String,
        /// Sorted versions registered for this action.
        registered_versions: Vec<String>,
    },

    /// Registry already contains a handler for this `(action_name, version)` pair.
    #[display("duplicate action registration: {action_name}@{version}")]
    DuplicateRegistration {
        /// Duplicate action name.
        action_name: String,
        /// Duplicate version string.
        version: String,
    },

    /// Promise has no linked task record and cannot be dispatched by a worker.
    #[display("promise has no linked task: {_0}")]
    MissingTask(#[error(ignore)] PromiseId),

    /// Promise is already in a terminal status before dispatch.
    #[display("promise is already terminal")]
    AlreadyTerminal(#[error(ignore)] Box<Promise>),

    /// Task settled into `RejectedFailed`.
    #[display("task settled as failed")]
    Failed(#[error(ignore)] Box<Promise>),

    /// Task settled into `RejectedCancelled`.
    #[display("task settled as cancelled")]
    Cancelled(#[error(ignore)] Box<Promise>),

    /// Task settled into `RejectedTimeout`.
    #[display("task settled as timed out")]
    TimedOut(#[error(ignore)] Box<Promise>),

    /// Store, transport, signing, validation, naming, or conflict failure.
    #[display("promise store error: {_0}")]
    Store(PromiseStoreError),

    /// Worker configuration or lease duration is invalid.
    #[display("invalid worker configuration: {_0}")]
    InvalidConfig(#[error(ignore)] String),
}

/// Durable task handler executed by [`DurableWorker`].
pub trait DurableTask: Send + Sync {
    /// Returns the action name used for registry lookup and task scheduling.
    fn action_name(&self) -> &str;

    /// Returns the immutable action version string.
    fn version(&self) -> &str;

    /// Runs the task with its [`TaskContext`] and input [`PromisePayload`].
    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_>;
}

/// Concrete, cloneable context passed to a running [`DurableTask`].
///
/// Transport and signer handles stay private to protect worker credentials.
#[derive(Clone)]
pub struct TaskContext {
    ctx: Ctx,
    promise_id: PromiseId,
    promise_name: PromiseName,
    root_scope: String,
    action_name: String,
    version: String,
    fence: u64,
    document_version: Arc<AtomicU64>,
    // Used by async methods implemented in Step 2.
    #[allow(dead_code)]
    transport: Arc<dyn PromiseTransport>,
    // Used by async methods implemented in Step 2.
    #[allow(dead_code)]
    signer: Arc<dyn ActorSigner>,
}

impl fmt::Debug for TaskContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskContext")
            .field("promise_id", &self.promise_id)
            .field("promise_name", &self.promise_name)
            .field("root_scope", &self.root_scope)
            .field("action_name", &self.action_name)
            .field("version", &self.version)
            .field("fence", &self.fence)
            .field("document_version", &self.document_version())
            .finish_non_exhaustive()
    }
}

impl TaskContext {
    /// Builds a [`TaskContext`] from locked task state and private transport handles.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        ctx: Ctx,
        promise_id: PromiseId,
        promise_name: PromiseName,
        root_scope: String,
        action_name: String,
        version: String,
        fence: u64,
        document_version: u64,
        transport: Arc<dyn PromiseTransport>,
        signer: Arc<dyn ActorSigner>,
    ) -> Self {
        Self {
            ctx,
            promise_id,
            promise_name,
            root_scope,
            action_name,
            version,
            fence,
            document_version: Arc::new(AtomicU64::new(document_version)),
            transport,
            signer,
        }
    }

    /// Borrows the injected execution context.
    #[must_use]
    pub const fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// Returns the deterministic [`PromiseId`] of the running task.
    #[must_use]
    pub const fn promise_id(&self) -> PromiseId {
        self.promise_id
    }

    /// Borrows the parsed [`PromiseName`] of the running task.
    #[must_use]
    pub const fn promise_name(&self) -> &PromiseName {
        &self.promise_name
    }

    /// Borrows the root scope name of the running task.
    #[must_use]
    pub fn root_scope(&self) -> &str {
        &self.root_scope
    }

    /// Borrows the action name of the running task.
    #[must_use]
    pub fn action_name(&self) -> &str {
        &self.action_name
    }

    /// Borrows the version string of the running task.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Returns the active worker lock fence.
    #[must_use]
    pub const fn fence(&self) -> u64 {
        self.fence
    }

    /// Returns the latest observed document version for this promise.
    #[must_use]
    pub fn document_version(&self) -> u64 {
        self.document_version.load(Ordering::Acquire)
    }

    /// Renews the active worker lease using this context's fence.
    pub fn renew_lease(&self, lease_duration_ms: u64) -> WorkerFuture<'_, Promise> {
        let _ = lease_duration_ms;
        Box::pin(async move { todo!("implemented in Step 2") })
    }

    /// Updates the attached document using this context's fence and current document version.
    pub fn update_document(&self, document: PromiseDocument) -> WorkerFuture<'_, Promise> {
        let _ = document;
        Box::pin(async move { todo!("implemented in Step 2") })
    }

    /// Reads the latest [`Promise`] snapshot for this task from the store.
    pub fn get_promise(&self) -> WorkerFuture<'_, Promise> {
        Box::pin(async move { todo!("implemented in Step 2") })
    }
}

/// Registry mapping `(action_name, version)` pairs to [`DurableTask`] handlers.
#[derive(Clone, Default)]
pub struct ActionRegistry {
    // Populated and queried in Step 2.
    #[allow(dead_code)]
    actions: BTreeMap<(String, String), Arc<dyn DurableTask>>,
}

impl fmt::Debug for ActionRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keys: Vec<(&str, &str)> = self
            .actions
            .keys()
            .map(|(name, version)| (name.as_str(), version.as_str()))
            .collect();
        f.debug_struct("ActionRegistry")
            .field("actions", &keys)
            .finish()
    }
}

impl ActionRegistry {
    /// Creates an empty [`ActionRegistry`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a default-constructible [`DurableTask`] under its `(action_name, version)` key.
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::InvalidConfig`] when name or version is empty.
    /// Returns [`WorkerError::DuplicateRegistration`] when the pair already exists.
    pub fn register<T: DurableTask + Default + 'static>(
        &mut self,
    ) -> Result<(), ErrorTrace<WorkerError>> {
        self.register_instance(T::default())
    }

    /// Registers a stateful [`DurableTask`] instance under its `(action_name, version)` key.
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::InvalidConfig`] when name or version is empty.
    /// Returns [`WorkerError::DuplicateRegistration`] when the pair already exists.
    pub fn register_instance<T: DurableTask + 'static>(
        &mut self,
        task: T,
    ) -> Result<(), ErrorTrace<WorkerError>> {
        let _ = task;
        todo!("implemented in Step 2")
    }

    /// Looks up a registered [`DurableTask`] by exact `action_name` and `version`.
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::VersionMismatch`] when the action exists under other versions.
    /// Returns [`WorkerError::ActionNotRegistered`] when the action is unknown.
    pub fn lookup(
        &self,
        action_name: &str,
        version: &str,
    ) -> Result<Arc<dyn DurableTask>, ErrorTrace<WorkerError>> {
        let _ = (action_name, version);
        todo!("implemented in Step 2")
    }
}

/// Configuration for [`DurableWorker`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerConfig {
    /// Default lease duration in milliseconds when locking a task.
    ///
    /// Defaults to `30_000` milliseconds (30 seconds).
    pub default_lease_duration_ms: u64,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            default_lease_duration_ms: 30_000,
        }
    }
}

impl WorkerConfig {
    /// Validates `default_lease_duration_ms` and builds a [`WorkerConfig`].
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::InvalidConfig`] when `default_lease_duration_ms` is zero.
    pub fn new(default_lease_duration_ms: u64) -> Result<Self, ErrorTrace<WorkerError>> {
        let _ = default_lease_duration_ms;
        todo!("implemented in Step 2")
    }
}

struct DurableWorkerInner {
    // Used by dispatch implementation in Step 2.
    #[allow(dead_code)]
    transport: Arc<dyn PromiseTransport>,
    #[allow(dead_code)]
    signer: Arc<dyn ActorSigner>,
    #[allow(dead_code)]
    ctx: Ctx,
    #[allow(dead_code)]
    registry: ActionRegistry,
    #[allow(dead_code)]
    config: WorkerConfig,
}

/// Runtime-neutral worker that claims, runs, and settles version-locked durable tasks.
#[derive(Clone)]
pub struct DurableWorker {
    inner: Arc<DurableWorkerInner>,
}

impl fmt::Debug for DurableWorker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DurableWorker")
            .field("registry", &self.inner.registry)
            .field("config", &self.inner.config)
            .finish_non_exhaustive()
    }
}

impl DurableWorker {
    /// Creates a new [`DurableWorker`] backed by shared state.
    #[must_use]
    pub fn new(
        transport: Arc<dyn PromiseTransport>,
        signer: Arc<dyn ActorSigner>,
        ctx: Ctx,
        registry: ActionRegistry,
        config: WorkerConfig,
    ) -> Self {
        Self {
            inner: Arc::new(DurableWorkerInner {
                transport,
                signer,
                ctx,
                registry,
                config,
            }),
        }
    }

    /// Loads, version-checks, locks, runs, and settles the task for `promise_id`.
    pub fn dispatch_promise(&self, promise_id: PromiseId) -> WorkerFuture<'_, Promise> {
        let _ = promise_id;
        Box::pin(async move { todo!("implemented in Step 2") })
    }

    /// Owned variant of [`Self::dispatch_promise`] returning a `'static` future.
    pub fn dispatch_promise_owned(self, promise_id: PromiseId) -> WorkerFuture<'static, Promise> {
        let _ = promise_id;
        Box::pin(async move { todo!("implemented in Step 2") })
    }
}
