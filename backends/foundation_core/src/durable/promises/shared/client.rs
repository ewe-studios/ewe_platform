//! Runtime-neutral durable task client, transport boundary, and execution builders.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! All fallible operations return [`ErrorTrace<ClientError>`].

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::{IntentKey, NameLimits};
use crate::durable::promises::shared::store::{PromiseFuture, PromiseStore};
use crate::durable::promises::shared::types::{
    CancelPromiseRequest, CreateOutcome, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest,
    Promise, PromiseDocument, PromiseHandle, PromiseId, PromisePayload, ReleaseLockRequest,
    RenewLeaseRequest, SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskId,
    UpdateDocumentRequest,
};
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::ActorSigner;
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use std::sync::Arc;

/// Boxed future returned by [`DurableTaskClient`] and [`TaskHandle`] operations.
pub type ClientFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ErrorTrace<ClientError>>> + Send + 'a>>;

/// Boxed future returned by [`DurableAction::run`].
///
/// `Ok(payload)` settles the promise as `Resolved`.
/// `Err(payload)` settles the promise as `RejectedFailed`.
pub type ActionFuture<'a> =
    Pin<Box<dyn Future<Output = Result<PromisePayload, PromisePayload>> + Send + 'a>>;

/// Typed errors returned by [`DurableTaskClient`], builders, and [`TaskHandle`].
#[derive(Debug, Display, Error)]
pub enum ClientError {
    /// Promise settled into `RejectedFailed`.
    #[display("promise settled as failed")]
    Failed(#[error(ignore)] Box<Promise>),

    /// Promise settled into `RejectedCancelled`.
    #[display("promise settled as cancelled")]
    Cancelled(#[error(ignore)] Box<Promise>),

    /// Promise settled into `RejectedTimeout`.
    #[display("promise settled as timed out")]
    TimedOut(#[error(ignore)] Box<Promise>),

    /// Store, transport, signing, validation, naming, or conflict failure.
    #[display("promise store error: {_0}")]
    Store(PromiseStoreError),

    /// Client configuration or builder deadline is invalid.
    #[display("invalid client configuration: {_0}")]
    InvalidConfig(#[error(ignore)] String),
}

/// Runtime-neutral async transport boundary mirroring [`PromiseStore`].
pub trait PromiseTransport: Send + Sync {
    /// Returns the backend [`NameLimits`] by value.
    fn name_limits(&self) -> NameLimits;

    /// Creates a taskless promise idempotently by `unique_name`.
    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome>;

    /// Atomically creates a promise and linked task idempotently by `unique_name`.
    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome>;

    /// Reads a promise by `unique_name`.
    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>>;

    /// Reads a promise by its deterministic [`PromiseId`].
    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>>;

    /// Claims a `Pending` or `Unlocked` task exclusively for the signed worker.
    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise>;

    /// Extends the active lease of a `Locked` or `Blocked` task for the owning worker.
    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise>;

    /// Voluntarily releases the active lock held by the owning worker.
    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise>;

    /// Processes server-side lease expiry when `server_now >= lock_expires_at`.
    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise>;

    /// Settles a taskless promise into `Resolved` or `RejectedFailed`.
    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise>;

    /// Atomically settles a locked task and its linked promise.
    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise>;

    /// Cancels a promise and cascades downward to still-pending descendants only.
    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise>;

    /// Processes server-side deadline expiry when `server_now >= deadline`.
    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise>;

    /// Updates or clears the attached document on a pending promise.
    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise>;

    /// Waits until the promise identified by `id` reaches a terminal status.
    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise>;
}

/// Direct in-process [`PromiseTransport`] backed by an [`Arc`] of any [`PromiseStore`].
pub struct LocalStoreTransport<S: PromiseStore> {
    #[allow(dead_code)]
    store: Arc<S>,
}

impl<S: PromiseStore> LocalStoreTransport<S> {
    /// Wraps `store` in a [`LocalStoreTransport`].
    #[must_use]
    pub const fn new(store: Arc<S>) -> Self {
        Self { store }
    }
}

impl<S: PromiseStore> PromiseTransport for LocalStoreTransport<S> {
    fn name_limits(&self) -> NameLimits {
        todo!("implemented in Step 2")
    }

    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        let _ = unique_name;
        todo!("implemented in Step 2")
    }

    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        let _ = id;
        todo!("implemented in Step 2")
    }

    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        let _ = id;
        todo!("implemented in Step 2")
    }

    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        let _ = id;
        todo!("implemented in Step 2")
    }

    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        let _ = req;
        todo!("implemented in Step 2")
    }

    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        let _ = id;
        todo!("implemented in Step 2")
    }
}

/// Local durable action executed by [`ExecutionBuilder::execute`].
pub trait DurableAction: Send + Sync {
    /// Returns the action name used for promise naming and dispatch.
    fn action_name(&self) -> &str;

    /// Returns the immutable action version string.
    fn version(&self) -> &str;

    /// Runs the action with `payload` and returns `Ok` for `Resolved` or `Err` for `RejectedFailed`.
    fn run(&self, payload: PromisePayload) -> ActionFuture<'_>;
}

/// Configuration for [`DurableTaskClient`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientConfig {
    /// Default relative deadline in milliseconds when a builder does not set one.
    ///
    /// Defaults to `86_400_000` milliseconds (24 hours), matching the Resonate TypeScript SDK.
    pub default_deadline_ms: u64,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            default_deadline_ms: 86_400_000,
        }
    }
}

impl ClientConfig {
    /// Validates `default_deadline_ms` and builds a [`ClientConfig`].
    ///
    /// # Errors
    ///
    /// Returns [`ErrorTrace<ClientError>`] with [`ClientError::InvalidConfig`] when
    /// `default_deadline_ms` is zero.
    pub fn new(default_deadline_ms: u64) -> Result<Self, ErrorTrace<ClientError>> {
        let _ = default_deadline_ms;
        todo!("implemented in Step 2")
    }
}

/// Unified client for local durable execution and remote task scheduling.
pub struct DurableTaskClient<T: PromiseTransport> {
    #[allow(dead_code)]
    transport: Arc<T>,
    #[allow(dead_code)]
    signer: Arc<dyn ActorSigner>,
    #[allow(dead_code)]
    ctx: Ctx,
    #[allow(dead_code)]
    config: ClientConfig,
}

impl<T: PromiseTransport> DurableTaskClient<T> {
    /// Creates a new [`DurableTaskClient`] over `transport`.
    #[must_use]
    pub fn new(
        transport: Arc<T>,
        signer: Arc<dyn ActorSigner>,
        ctx: Ctx,
        config: ClientConfig,
    ) -> Self {
        Self {
            transport,
            signer,
            ctx,
            config,
        }
    }

    /// Starts an [`ExecutionBuilder`] for a local [`DurableAction`].
    #[must_use]
    pub fn create<A: DurableAction + 'static>(
        &self,
        action: A,
        payload: PromisePayload,
    ) -> ExecutionBuilder<'_, T, A> {
        let _ = (action, payload);
        todo!("implemented in Step 2")
    }

    /// Starts a [`RemoteScheduleBuilder`] without a local action implementation.
    #[must_use]
    pub fn create_remote(
        &self,
        action_name: impl Into<String>,
        version: impl Into<String>,
        payload: PromisePayload,
    ) -> RemoteScheduleBuilder<'_, T> {
        let _ = (action_name.into(), version.into(), payload);
        todo!("implemented in Step 2")
    }

    /// Looks up a promise by `unique_name`.
    pub fn get_by_name<'a>(&'a self, unique_name: &'a str) -> ClientFuture<'a, Option<Promise>> {
        let _ = unique_name;
        todo!("implemented in Step 2")
    }

    /// Looks up a promise by its deterministic [`PromiseId`].
    pub fn get_by_id(&self, id: PromiseId) -> ClientFuture<'_, Option<Promise>> {
        let _ = id;
        todo!("implemented in Step 2")
    }
}

/// Builder for executing a local [`DurableAction`] or scheduling it as a remote task.
pub struct ExecutionBuilder<'a, T: PromiseTransport, A: DurableAction> {
    _client: PhantomData<&'a DurableTaskClient<T>>,
    _action: PhantomData<A>,
}

impl<'a, T: PromiseTransport, A: DurableAction + 'static> ExecutionBuilder<'a, T, A> {
    /// Sets an explicit root segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_root_id(self, root_id: impl Into<String>) -> Self {
        let _ = root_id.into();
        todo!("implemented in Step 2")
    }

    /// Sets a root segment derived from `label` and `key` (last call wins with [`Self::with_root_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        let _ = (label.into(), key);
        todo!("implemented in Step 2")
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub fn with_deadline_ms(self, duration_ms: u64) -> Self {
        let _ = duration_ms;
        todo!("implemented in Step 2")
    }

    /// Sets an absolute deadline in Coordinated Universal Time (UTC) unix milliseconds
    /// (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub fn with_deadline_at(self, epoch_ms: u64) -> Self {
        let _ = epoch_ms;
        todo!("implemented in Step 2")
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let _ = (key.into(), value.into());
        todo!("implemented in Step 2")
    }

    /// Attaches an initial [`PromiseDocument`] to the promise.
    #[must_use]
    pub fn with_document(self, document: PromiseDocument) -> Self {
        let _ = document;
        todo!("implemented in Step 2")
    }

    /// Executes the action locally as a taskless promise and settles its terminal outcome.
    pub fn execute(self) -> ClientFuture<'a, Promise> {
        todo!("implemented in Step 2")
    }

    /// Schedules the action as a task-backed promise without running it locally.
    pub fn schedule(self) -> ClientFuture<'a, TaskHandle<T>> {
        todo!("implemented in Step 2")
    }
}

/// Builder for scheduling a remote task without a local [`DurableAction`].
///
/// Exposes [`Self::schedule`] only and does not expose local execution.
pub struct RemoteScheduleBuilder<'a, T: PromiseTransport> {
    _client: PhantomData<&'a DurableTaskClient<T>>,
}

impl<'a, T: PromiseTransport> RemoteScheduleBuilder<'a, T> {
    /// Sets an explicit root segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_root_id(self, root_id: impl Into<String>) -> Self {
        let _ = root_id.into();
        todo!("implemented in Step 2")
    }

    /// Sets a root segment derived from `label` and `key` (last call wins with [`Self::with_root_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        let _ = (label.into(), key);
        todo!("implemented in Step 2")
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub fn with_deadline_ms(self, duration_ms: u64) -> Self {
        let _ = duration_ms;
        todo!("implemented in Step 2")
    }

    /// Sets an absolute deadline in UTC unix milliseconds (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub fn with_deadline_at(self, epoch_ms: u64) -> Self {
        let _ = epoch_ms;
        todo!("implemented in Step 2")
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let _ = (key.into(), value.into());
        todo!("implemented in Step 2")
    }

    /// Attaches an initial [`PromiseDocument`] to the scheduled promise.
    #[must_use]
    pub fn with_document(self, document: PromiseDocument) -> Self {
        let _ = document;
        todo!("implemented in Step 2")
    }

    /// Schedules the remote task and returns a [`TaskHandle`].
    pub fn schedule(self) -> ClientFuture<'a, TaskHandle<T>> {
        todo!("implemented in Step 2")
    }
}

/// Handle to a scheduled task-backed promise returned by `.schedule()`.
pub struct TaskHandle<T: PromiseTransport> {
    _transport: PhantomData<Arc<T>>,
}

impl<T: PromiseTransport> core::fmt::Debug for TaskHandle<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TaskHandle").finish_non_exhaustive()
    }
}

impl<T: PromiseTransport> TaskHandle<T> {
    /// Returns `true` when scheduling created a new promise and task.
    #[must_use]
    pub fn is_created(&self) -> bool {
        todo!("implemented in Step 2")
    }

    /// Returns `true` when scheduling matched an existing promise and task.
    #[must_use]
    pub fn is_existing(&self) -> bool {
        todo!("implemented in Step 2")
    }

    /// Returns a summary [`PromiseHandle`] for the initial promise snapshot.
    #[must_use]
    pub fn handle(&self) -> PromiseHandle {
        todo!("implemented in Step 2")
    }

    /// Borrows the initial [`Promise`] returned at scheduling time.
    #[must_use]
    pub fn initial_promise(&self) -> &Promise {
        todo!("implemented in Step 2")
    }

    /// Returns the deterministic [`PromiseId`].
    #[must_use]
    pub fn id(&self) -> PromiseId {
        todo!("implemented in Step 2")
    }

    /// Returns the optional linked [`TaskId`].
    #[must_use]
    pub fn task_id(&self) -> Option<TaskId> {
        todo!("implemented in Step 2")
    }

    /// Waits until the scheduled promise settles and maps terminal states to `Ok` or typed `Err`.
    pub fn wait(&self) -> ClientFuture<'_, Promise> {
        todo!("implemented in Step 2")
    }

    /// Fetches the latest [`Promise`] state through the transport.
    pub fn refresh(&self) -> ClientFuture<'_, Promise> {
        todo!("implemented in Step 2")
    }

    /// Signs and sends a cancellation request for this promise.
    pub fn cancel(&self, result: Option<PromisePayload>) -> ClientFuture<'_, Promise> {
        let _ = result;
        todo!("implemented in Step 2")
    }
}

impl<T: PromiseTransport + 'static> TaskHandle<T> {
    /// Consumes this handle and returns an owned future resolving when the promise settles.
    pub fn into_future(self) -> ClientFuture<'static, Promise> {
        todo!("implemented in Step 2")
    }
}
