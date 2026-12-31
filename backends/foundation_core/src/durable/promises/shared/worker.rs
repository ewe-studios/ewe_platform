//! Runtime-neutral durable task trait, task context, action registry, and worker dispatch.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! All fallible worker operations return [`ErrorTrace<WorkerError>`].

use crate::durable::promises::shared::client::{DurableAction, PromiseTransport};
use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::{
    CompactId, IntentKey, NameLimits, NameSegment, PromiseName,
};
use crate::durable::promises::shared::routing::{
    ActionDescriptor, ActionRoutingTable, ExecutionTarget, ReadOnlyRoutingTable,
};
use crate::durable::promises::shared::scope::{
    normalize_and_validate_action_scope, DEFAULT_MAX_SCOPE_BYTES,
};
use crate::durable::promises::shared::store::PromiseFuture;
use crate::durable::promises::shared::types::{
    AncestrySnapshot, CancelPromiseRequest, CanonicalSigningPayload, CreateOutcome,
    CreatePromiseRequest, CreateTaskRequest, LockTaskRequest, Promise, PromiseDocument,
    PromiseHandle, PromiseId, PromisePayload, PromiseStatus, QuarantinePolicy, RenewLeaseRequest,
    RetryPolicy, SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskFailure, TaskId,
    TaskStatus, UpdateDocumentRequest,
};
use core::fmt;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

/// Standard result type returned by [`DurableWorker`] and [`TaskContext`] operations.
pub type WorkerResult<T> = Result<T, ErrorTrace<WorkerError>>;

/// Boxed future returned by [`DurableWorker`] and [`TaskContext`] operations.
pub type WorkerFuture<'a, T> = Pin<Box<dyn Future<Output = WorkerResult<T>> + Send + 'a>>;

/// Boxed future returned by [`DurableTask::run`].
///
/// `Ok(payload)` settles the task as `Fulfilled` and the promise as `Resolved`.
/// `Err(payload)` settles the task as `Failed` and the promise as `RejectedFailed`.
pub type TaskRunFuture<'a> =
    Pin<Box<dyn Future<Output = Result<PromisePayload, PromisePayload>> + Send + 'a>>;

/// Boxed future returned by [`DurableTask::run_task`].
///
/// `Ok(payload)` settles the task as `Fulfilled` and the promise as `Resolved`.
/// `Err(failure)` settles the task as `Failed` with `retryable = failure.is_retryable()`.
pub type TaskFailureRunFuture<'a> =
    Pin<Box<dyn Future<Output = Result<PromisePayload, TaskFailure>> + Send + 'a>>;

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

    /// Runs the task and returns a retry-aware [`TaskFailure`] on error.
    ///
    /// Defaults to calling [`Self::run`] and wrapping errors in [`TaskFailure::Permanent`].
    fn run_task(&self, ctx: TaskContext, payload: PromisePayload) -> TaskFailureRunFuture<'_> {
        Box::pin(async move { self.run(ctx, payload).await.map_err(TaskFailure::Permanent) })
    }

    /// Returns the default [`RetryPolicy`] configured for this task, if any.
    fn default_retry_policy(&self) -> Option<RetryPolicy> {
        None
    }

    /// Returns the default [`QuarantinePolicy`] configured for this task, if any.
    fn default_quarantine_policy(&self) -> Option<QuarantinePolicy> {
        None
    }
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
    deadline: u64,
    ancestry_group_id: Option<String>,
    trigger_payload: Option<PromisePayload>,
    triggered_at: Option<u64>,
    document_version: Arc<AtomicU64>,
    transport: Arc<dyn PromiseTransport>,
    signer: Arc<dyn ActorSigner>,
    routing: ReadOnlyRoutingTable,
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
            .field("deadline", &self.deadline)
            .field("ancestry_group_id", &self.ancestry_group_id)
            .field("trigger_payload", &self.trigger_payload)
            .field("triggered_at", &self.triggered_at)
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
        deadline: u64,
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
            deadline,
            ancestry_group_id: None,
            trigger_payload: None,
            triggered_at: None,
            document_version: Arc::new(AtomicU64::new(document_version)),
            transport,
            signer,
            routing: ActionRoutingTable::default().read_only_view(),
        }
    }

    /// Attaches a read-only routing view to this task context.
    #[must_use]
    pub fn with_routing_view(mut self, routing: ReadOnlyRoutingTable) -> Self {
        self.routing = routing;
        self
    }

    /// Borrows this task's read-only routing view (mutations always fail with `RoutingMutationForbidden`).
    #[must_use]
    pub const fn routing_view(&self) -> &ReadOnlyRoutingTable {
        &self.routing
    }

    /// Sets the normalized flat `ancestry_group_id` on this task context.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: Option<String>) -> Self {
        self.ancestry_group_id = group_id;
        self
    }

    /// Sets the optional external trigger payload on this task context.
    #[must_use]
    pub fn with_trigger_payload(mut self, payload: Option<PromisePayload>) -> Self {
        self.trigger_payload = payload;
        self
    }

    /// Sets the optional external trigger payload and trigger timestamp on this task context.
    #[must_use]
    pub fn with_trigger_info(
        mut self,
        payload: Option<PromisePayload>,
        triggered_at: Option<u64>,
    ) -> Self {
        self.trigger_payload = payload;
        self.triggered_at = triggered_at;
        self
    }

    /// Borrows the optional external trigger payload delivered by `trigger_promise`.
    #[must_use]
    pub const fn trigger_payload(&self) -> Option<&PromisePayload> {
        self.trigger_payload.as_ref()
    }

    /// Returns the Coordinated Universal Time (UTC) unix millisecond timestamp when this task was triggered.
    #[must_use]
    pub const fn triggered_at(&self) -> Option<u64> {
        self.triggered_at
    }

    /// Borrows the normalized flat `ancestry_group_id`, if any.
    #[must_use]
    pub fn ancestry_group_id(&self) -> Option<&str> {
        self.ancestry_group_id.as_deref()
    }

    /// Reads the current [`AncestrySnapshot`] for this task's `ancestry_group_id`,
    /// excluding `self.promise_id`.
    ///
    /// Returns `Ok(None)` immediately when this task has no `ancestry_group_id`.
    pub fn ancestry_latest(&self) -> WorkerFuture<'_, Option<AncestrySnapshot>> {
        Box::pin(async move {
            let Some(group_id) = self.ancestry_group_id.as_deref() else {
                return Ok(None);
            };
            let snapshot = self
                .transport
                .get_ancestry_latest(group_id, Some(self.promise_id))
                .await
                .map_err(map_store_err)?;
            Ok(Some(snapshot))
        })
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

    /// Returns the parent promise deadline in Coordinated Universal Time (UTC) unix milliseconds.
    #[must_use]
    pub const fn deadline(&self) -> u64 {
        self.deadline
    }

    /// Starts a [`ChildExecutionBuilder`] for any typed action or raw [`crate::durable::promises::shared::NamedAction`] child step.
    #[must_use]
    pub fn create<A: ActionDescriptor + 'static>(
        &self,
        action: A,
        payload: PromisePayload,
    ) -> ChildExecutionBuilder<'_, A> {
        let mut options = ChildBuilderOptions::new(payload);
        options.scope = action.scope().map(ToOwned::to_owned);
        ChildExecutionBuilder {
            parent: self,
            action,
            options,
        }
    }

    /// Starts a [`ChildTaskBuilder`] for a default-constructible [`DurableTask`] child.
    ///
    /// Call [`ChildTaskBuilder::execute`] to run it as a local memoized child step,
    /// or [`ChildTaskBuilder::schedule`] to schedule it as a remote task-backed child.
    #[must_use]
    pub fn task<D: DurableTask + Default + 'static>(
        &self,
        payload: PromisePayload,
    ) -> ChildTaskBuilder<'_, D> {
        let task = D::default();
        let mut options = ChildBuilderOptions::new(payload);
        options.retry_policy = task.default_retry_policy();
        options.quarantine_policy = task.default_quarantine_policy();
        ChildTaskBuilder {
            parent: self,
            task,
            options,
        }
    }

    /// Starts a [`ChildScheduleBuilder`] for a remote `(action_name, version)` child task.
    #[must_use]
    pub fn create_remote(
        &self,
        action_name: impl Into<String>,
        version: impl Into<String>,
        payload: PromisePayload,
    ) -> ChildScheduleBuilder<'_> {
        ChildScheduleBuilder {
            parent: self,
            action_name: action_name.into(),
            version: version.into(),
            options: ChildBuilderOptions::new(payload),
        }
    }

    /// Returns the latest observed document version for this promise.
    #[must_use]
    pub fn document_version(&self) -> u64 {
        self.document_version.load(Ordering::Acquire)
    }

    /// Renews the active worker lease using this context's fence.
    pub fn renew_lease(&self, lease_duration_ms: u64) -> WorkerFuture<'_, Promise> {
        Box::pin(async move {
            let lease_ms = validate_lease_duration_ms(lease_duration_ms, "lease_duration_ms")?;
            let req = RenewLeaseRequest {
                promise_id: self.promise_id,
                fence: self.fence,
                lease_duration_ms: lease_ms,
            };
            let signed = sign_request(self.signer.as_ref(), req)?;
            self.transport
                .renew_lease(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Updates the attached document using this context's fence and current document version.
    pub fn update_document(&self, document: PromiseDocument) -> WorkerFuture<'_, Promise> {
        Box::pin(async move {
            let expected_document_version = self.document_version.load(Ordering::SeqCst);
            let req = UpdateDocumentRequest {
                promise_id: self.promise_id,
                expected_fence: Some(self.fence),
                expected_document_version,
                document,
            };
            let signed = sign_request(self.signer.as_ref(), req)?;
            let updated = self
                .transport
                .update_document(signed)
                .await
                .map_err(map_store_err)?;
            self.document_version
                .store(updated.document_version, Ordering::SeqCst);
            Ok(updated)
        })
    }

    /// Reads the latest [`Promise`] snapshot for this task from the store.
    pub fn get_promise(&self) -> WorkerFuture<'_, Promise> {
        Box::pin(async move {
            self.transport
                .get_by_id(self.promise_id)
                .await
                .map_err(map_store_err)?
                .ok_or_else(|| ErrorTrace::new(WorkerError::NotFound(self.promise_id)))
        })
    }
}

enum ChildNameSpec {
    Auto,
    Explicit(String),
    IntentKey {
        label: String,
        compact_id: CompactId,
    },
}

#[derive(Clone, Copy)]
enum ChildStartAtSpec {
    Immediate,
    AbsoluteMs(u64),
    DelayMs(u64),
}

#[derive(Clone, Copy)]
enum ChildDeadlineSpec {
    InheritParent,
    RelativeMs(u64),
    AbsoluteMs(u64),
}

struct ChildBuilderOptions {
    payload: PromisePayload,
    child_name: ChildNameSpec,
    start_at: ChildStartAtSpec,
    deadline: ChildDeadlineSpec,
    metadata: BTreeMap<String, String>,
    document: PromiseDocument,
    detached: bool,
    retry_policy: Option<RetryPolicy>,
    quarantine_policy: Option<QuarantinePolicy>,
    ancestry_group_id: Option<String>,
    awaiting_trigger: bool,
    scope: Option<String>,
    execution_target: Option<ExecutionTarget>,
}

impl ChildBuilderOptions {
    fn new(payload: PromisePayload) -> Self {
        Self {
            payload,
            child_name: ChildNameSpec::Auto,
            start_at: ChildStartAtSpec::Immediate,
            deadline: ChildDeadlineSpec::InheritParent,
            metadata: BTreeMap::new(),
            document: PromiseDocument::None,
            detached: false,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
            execution_target: None,
        }
    }
}

/// Resolves and validates a nested child [`PromiseName`] under `parent_name`.
fn resolve_child_name(
    parent_name: &PromiseName,
    spec: ChildNameSpec,
    action_name: &str,
    version: &str,
    payload: &PromisePayload,
    limits: NameLimits,
) -> Result<PromiseName, ErrorTrace<WorkerError>> {
    let segment = match spec {
        ChildNameSpec::Explicit(raw) => NameSegment::parse(&raw, limits).map_err(map_store_err)?,
        ChildNameSpec::IntentKey { label, compact_id } => {
            NameSegment::from_label_and_compact_id(&label, &compact_id, limits)
                .map_err(map_store_err)?
        }
        ChildNameSpec::Auto => {
            let payload_hash = payload.compute_blake3_hash().map_err(map_store_err)?;
            let compact_id = CompactId::from_bytes(version, &payload_hash);
            NameSegment::from_label_and_compact_id(action_name, &compact_id, limits)
                .map_err(map_store_err)?
        }
    };
    parent_name.child(segment, limits).map_err(map_store_err)
}

/// Resolves an optional delayed start timestamp for a child promise in UTC unix milliseconds.
fn resolve_child_start_at(
    spec: ChildStartAtSpec,
    ctx: &Ctx,
) -> Result<Option<u64>, ErrorTrace<WorkerError>> {
    match spec {
        ChildStartAtSpec::Immediate => Ok(None),
        ChildStartAtSpec::AbsoluteMs(epoch_ms) => Ok(Some(epoch_ms)),
        ChildStartAtSpec::DelayMs(delay_ms) => {
            let wall_now = u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0);
            wall_now.checked_add(delay_ms).map(Some).ok_or_else(|| {
                ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                    "start_at timestamp overflow",
                )))
            })
        }
    }
}

/// Resolves a child deadline into UTC unix milliseconds.
///
/// Relative deadlines measure from `effective_start = start_at.unwrap_or(wall_now)`.
fn resolve_child_deadline(
    spec: ChildDeadlineSpec,
    start_at: Option<u64>,
    parent_deadline: u64,
    ctx: &Ctx,
) -> Result<u64, ErrorTrace<WorkerError>> {
    match spec {
        ChildDeadlineSpec::InheritParent => Ok(parent_deadline),
        ChildDeadlineSpec::AbsoluteMs(epoch_ms) => Ok(epoch_ms),
        ChildDeadlineSpec::RelativeMs(duration_ms) => {
            if duration_ms == 0 {
                return Err(ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                    "relative deadline duration must be greater than zero",
                ))));
            }
            let effective_start = start_at
                .unwrap_or_else(|| u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0));
            effective_start.checked_add(duration_ms).ok_or_else(|| {
                ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                    "deadline timestamp overflow",
                )))
            })
        }
    }
}

/// Builder for executing or scheduling an [`ActionDescriptor`] child under a parent [`TaskContext`].
pub struct ChildExecutionBuilder<'a, A: ActionDescriptor> {
    parent: &'a TaskContext,
    action: A,
    options: ChildBuilderOptions,
}

impl<'a, A: ActionDescriptor + 'static> ChildExecutionBuilder<'a, A> {
    /// Sets an explicit child segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_child_id(mut self, child_id: impl Into<String>) -> Self {
        self.options.child_name = ChildNameSpec::Explicit(child_id.into());
        self
    }

    /// Sets a child segment derived from `label` and `key` (last call wins with [`Self::with_child_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        mut self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        self.options.child_name = ChildNameSpec::IntentKey {
            label: label.into(),
            compact_id: key.compact_id(self.action.version()),
        };
        self
    }

    /// Sets an absolute scheduled start timestamp in UTC unix milliseconds
    /// (last call wins with [`Self::with_delay_ms`]).
    #[must_use]
    pub const fn with_start_at(mut self, start_at_ms: u64) -> Self {
        self.options.start_at = ChildStartAtSpec::AbsoluteMs(start_at_ms);
        self
    }

    /// Sets a relative start delay in milliseconds from the injected clock
    /// (last call wins with [`Self::with_start_at`]).
    #[must_use]
    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.options.start_at = ChildStartAtSpec::DelayMs(delay_ms);
        self
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub const fn with_deadline_ms(mut self, duration_ms: u64) -> Self {
        self.options.deadline = ChildDeadlineSpec::RelativeMs(duration_ms);
        self
    }

    /// Sets an absolute deadline in UTC unix milliseconds (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub const fn with_deadline_at(mut self, epoch_ms: u64) -> Self {
        self.options.deadline = ChildDeadlineSpec::AbsoluteMs(epoch_ms);
        self
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.metadata.insert(key.into(), value.into());
        self
    }

    /// Attaches an initial [`PromiseDocument`] to the child promise.
    #[must_use]
    pub fn with_document(mut self, document: PromiseDocument) -> Self {
        self.options.document = document;
        self
    }

    /// Marks this child as detached so it never blocks parent settlement.
    #[must_use]
    pub const fn detached(mut self) -> Self {
        self.options.detached = true;
        self
    }

    /// Attaches a [`RetryPolicy`] when scheduling as a remote child task.
    #[must_use]
    pub const fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.options.retry_policy = Some(policy);
        self
    }

    /// Attaches a [`QuarantinePolicy`] override to this child promise or task.
    #[must_use]
    pub const fn with_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.options.quarantine_policy = Some(policy);
        self
    }

    /// Attaches a flat `ancestry_group_id` to this child promise or task.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.options.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Parks the scheduled child task until an external trigger arrives or an optional `start_at` elapses.
    #[must_use]
    pub const fn await_external_trigger(mut self) -> Self {
        self.options.awaiting_trigger = true;
        self
    }

    /// Sets an optional dot-delimited action scope on this child promise or task.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.options.scope = Some(scope.into());
        self
    }

    /// Overrides the execution target for this individual child creation call only.
    #[must_use]
    pub const fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.options.execution_target = Some(target);
        self
    }

    /// Resolves the effective [`ExecutionTarget`] for this child creation call.
    #[must_use]
    pub fn resolved_execution_target(&self) -> ExecutionTarget {
        self.parent
            .routing
            .resolve(self.action.action_name(), self.options.execution_target)
    }

    /// Schedules the action as a remote task-backed child promise and returns a [`ChildHandle`].
    pub fn schedule(self) -> WorkerFuture<'a, ChildHandle> {
        ChildScheduleBuilder {
            parent: self.parent,
            action_name: self.action.action_name().to_owned(),
            version: self.action.version().to_owned(),
            options: self.options,
        }
        .schedule()
    }
}

impl<'a, A: DurableAction + 'static> ChildExecutionBuilder<'a, A> {
    /// Creates, runs, and settles the local taskless child promise.
    pub fn execute(self) -> WorkerFuture<'a, Promise> {
        let Self {
            parent,
            action,
            options:
                ChildBuilderOptions {
                    payload,
                    child_name,
                    start_at,
                    deadline,
                    metadata,
                    document,
                    detached,
                    retry_policy: _,
                    quarantine_policy,
                    ancestry_group_id,
                    awaiting_trigger,
                    scope,
                    execution_target: _,
                },
        } = self;
        Box::pin(async move {
            if awaiting_trigger {
                return Err(ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                    "await_external_trigger is only supported with .schedule(), not immediate .execute()",
                ))));
            }
            let limits = parent.transport.name_limits();
            let action_name = action.action_name().to_owned();
            let version = action.version().to_owned();
            let promise_name = resolve_child_name(
                &parent.promise_name,
                child_name,
                &action_name,
                &version,
                &payload,
                limits,
            )?;
            let resolved_start_at = resolve_child_start_at(start_at, &parent.ctx)?;
            let resolved_deadline =
                resolve_child_deadline(deadline, resolved_start_at, parent.deadline, &parent.ctx)?;

            let req = CreatePromiseRequest {
                unique_name: promise_name.as_str().to_owned(),
                root_scope: parent.root_scope.clone(),
                parent: Some(parent.promise_id),
                parent_fence: Some(parent.fence),
                detached,
                action_name,
                version: Some(version.clone()),
                data: payload.clone(),
                metadata,
                start_at: resolved_start_at,
                deadline: Some(resolved_deadline),
                document,
                quarantine_policy,
                ancestry_group_id,
                awaiting_trigger: false,
                scope,
            };
            let signed_create = sign_request(parent.signer.as_ref(), req)?;
            let outcome = parent
                .transport
                .create_promise(signed_create)
                .await
                .map_err(map_store_err)?;

            let promise = outcome.into_promise();
            if promise.status != PromiseStatus::Pending {
                return map_settled_worker_promise(promise);
            }

            let promise_id = promise.id;
            let race_outcome = RaceSettledAndTaskRun {
                wait_settled: parent.transport.wait_settled(promise_id),
                task_run: Box::pin(async move {
                    action.run(payload).await.map_err(TaskFailure::Permanent)
                }),
            }
            .await;

            finish_local_child_execution(parent, promise_id, version, race_outcome).await
        })
    }
}

/// Builder for executing or scheduling a [`DurableTask`] child under a parent [`TaskContext`].
pub struct ChildTaskBuilder<'a, D: DurableTask> {
    parent: &'a TaskContext,
    task: D,
    options: ChildBuilderOptions,
}

impl<'a, D: DurableTask + 'static> ChildTaskBuilder<'a, D> {
    /// Sets an explicit child segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_child_id(mut self, child_id: impl Into<String>) -> Self {
        self.options.child_name = ChildNameSpec::Explicit(child_id.into());
        self
    }

    /// Sets a child segment derived from `label` and `key` (last call wins with [`Self::with_child_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        mut self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        self.options.child_name = ChildNameSpec::IntentKey {
            label: label.into(),
            compact_id: key.compact_id(self.task.version()),
        };
        self
    }

    /// Sets an absolute scheduled start timestamp in UTC unix milliseconds
    /// (last call wins with [`Self::with_delay_ms`]).
    #[must_use]
    pub const fn with_start_at(mut self, start_at_ms: u64) -> Self {
        self.options.start_at = ChildStartAtSpec::AbsoluteMs(start_at_ms);
        self
    }

    /// Sets a relative start delay in milliseconds from the injected clock
    /// (last call wins with [`Self::with_start_at`]).
    #[must_use]
    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.options.start_at = ChildStartAtSpec::DelayMs(delay_ms);
        self
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub const fn with_deadline_ms(mut self, duration_ms: u64) -> Self {
        self.options.deadline = ChildDeadlineSpec::RelativeMs(duration_ms);
        self
    }

    /// Sets an absolute deadline in UTC unix milliseconds (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub const fn with_deadline_at(mut self, epoch_ms: u64) -> Self {
        self.options.deadline = ChildDeadlineSpec::AbsoluteMs(epoch_ms);
        self
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.metadata.insert(key.into(), value.into());
        self
    }

    /// Attaches an initial [`PromiseDocument`] to the child promise.
    #[must_use]
    pub fn with_document(mut self, document: PromiseDocument) -> Self {
        self.options.document = document;
        self
    }

    /// Marks this child as detached so it never blocks parent settlement.
    #[must_use]
    pub const fn detached(mut self) -> Self {
        self.options.detached = true;
        self
    }

    /// Attaches a [`RetryPolicy`] when scheduling as a remote child task.
    #[must_use]
    pub const fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.options.retry_policy = Some(policy);
        self
    }

    /// Attaches a [`QuarantinePolicy`] override to this child promise or task.
    #[must_use]
    pub const fn with_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.options.quarantine_policy = Some(policy);
        self
    }

    /// Attaches a flat `ancestry_group_id` to this child promise or task.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.options.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Parks the scheduled child task until an external trigger arrives or an optional `start_at` elapses.
    #[must_use]
    pub const fn await_external_trigger(mut self) -> Self {
        self.options.awaiting_trigger = true;
        self
    }

    /// Sets an optional dot-delimited action scope on this child promise or task.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.options.scope = Some(scope.into());
        self
    }

    /// Overrides the execution target for this individual child creation call only.
    #[must_use]
    pub const fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.options.execution_target = Some(target);
        self
    }

    /// Resolves the effective [`ExecutionTarget`] for this child creation call.
    #[must_use]
    pub fn resolved_execution_target(&self) -> ExecutionTarget {
        self.parent
            .routing
            .resolve(self.task.action_name(), self.options.execution_target)
    }

    /// Creates, runs, and settles the task as a local memoized taskless child promise.
    pub fn execute(self) -> WorkerFuture<'a, Promise> {
        let Self {
            parent,
            task,
            options:
                ChildBuilderOptions {
                    payload,
                    child_name,
                    start_at,
                    deadline,
                    metadata,
                    document,
                    detached,
                    retry_policy: _,
                    quarantine_policy,
                    ancestry_group_id,
                    awaiting_trigger,
                    scope,
                    execution_target: _,
                },
        } = self;
        Box::pin(async move {
            if awaiting_trigger {
                return Err(ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                    "await_external_trigger is only supported with .schedule(), not immediate .execute()",
                ))));
            }
            let limits = parent.transport.name_limits();
            let action_name = task.action_name().to_owned();
            let version = task.version().to_owned();
            let promise_name = resolve_child_name(
                &parent.promise_name,
                child_name,
                &action_name,
                &version,
                &payload,
                limits,
            )?;
            let resolved_start_at = resolve_child_start_at(start_at, &parent.ctx)?;
            let resolved_deadline =
                resolve_child_deadline(deadline, resolved_start_at, parent.deadline, &parent.ctx)?;

            let req = CreatePromiseRequest {
                unique_name: promise_name.as_str().to_owned(),
                root_scope: parent.root_scope.clone(),
                parent: Some(parent.promise_id),
                parent_fence: Some(parent.fence),
                detached,
                action_name: action_name.clone(),
                version: Some(version.clone()),
                data: payload.clone(),
                metadata,
                start_at: resolved_start_at,
                deadline: Some(resolved_deadline),
                document,
                quarantine_policy,
                ancestry_group_id,
                awaiting_trigger: false,
                scope,
            };
            let signed_create = sign_request(parent.signer.as_ref(), req)?;
            let outcome = parent
                .transport
                .create_promise(signed_create)
                .await
                .map_err(map_store_err)?;

            let promise = outcome.into_promise();
            if promise.status != PromiseStatus::Pending {
                return map_settled_worker_promise(promise);
            }

            let promise_id = promise.id;
            let child_ctx = TaskContext::new(
                parent.ctx.fork(),
                promise_id,
                promise_name,
                parent.root_scope.clone(),
                action_name,
                version.clone(),
                parent.fence,
                promise.deadline,
                promise.document_version,
                Arc::clone(&parent.transport),
                Arc::clone(&parent.signer),
            )
            .with_ancestry_group_id(promise.ancestry_group_id.clone())
            .with_trigger_info(promise.trigger_payload.clone(), promise.triggered_at);
            let race_outcome = RaceSettledAndTaskRun {
                wait_settled: parent.transport.wait_settled(promise_id),
                task_run: task.run_task(child_ctx, payload),
            }
            .await;
            finish_local_child_execution(parent, promise_id, version, race_outcome).await
        })
    }

    /// Schedules the task as a remote task-backed child promise and returns a [`ChildHandle`].
    pub fn schedule(self) -> WorkerFuture<'a, ChildHandle> {
        ChildScheduleBuilder {
            parent: self.parent,
            action_name: self.task.action_name().to_owned(),
            version: self.task.version().to_owned(),
            options: self.options,
        }
        .schedule()
    }
}

/// Settles or resolves a local memoized child promise after racing its handler with settlement.
async fn finish_local_child_execution(
    parent: &TaskContext,
    promise_id: PromiseId,
    version: String,
    race_outcome: WorkerRaceOutcome,
) -> WorkerResult<Promise> {
    match race_outcome {
        WorkerRaceOutcome::Settled(res) => {
            let settled = (*res).map_err(map_store_err)?;
            map_settled_worker_promise(settled)
        }
        WorkerRaceOutcome::TaskFinished(action_result) => {
            let (status, result_payload) = match action_result {
                Ok(out) => (PromiseStatus::Resolved, Some(out)),
                Err(err_out) => (PromiseStatus::RejectedFailed, Some(err_out.into_payload())),
            };
            let settle_req = SettlePromiseRequest {
                promise_id,
                version,
                status,
                result: result_payload,
            };
            let signed_settle = sign_request(parent.signer.as_ref(), settle_req)?;
            match parent.transport.settle_promise(signed_settle).await {
                Ok(settled) => map_settled_worker_promise(settled),
                Err(PromiseStoreError::AlreadySettled(settled)) => {
                    map_settled_worker_promise(*settled)
                }
                Err(PromiseStoreError::DeadlineExpired) => {
                    match parent.transport.get_by_id(promise_id).await {
                        Ok(Some(settled)) => map_settled_worker_promise(settled),
                        _ => Err(map_store_err(PromiseStoreError::DeadlineExpired)),
                    }
                }
                Err(other) => Err(map_store_err(other)),
            }
        }
    }
}

/// Builder for scheduling a task-backed child promise under a parent [`TaskContext`].
pub struct ChildScheduleBuilder<'a> {
    parent: &'a TaskContext,
    action_name: String,
    version: String,
    options: ChildBuilderOptions,
}

impl<'a> ChildScheduleBuilder<'a> {
    /// Sets an explicit child segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_child_id(mut self, child_id: impl Into<String>) -> Self {
        self.options.child_name = ChildNameSpec::Explicit(child_id.into());
        self
    }

    /// Sets a child segment derived from `label` and `key` (last call wins with [`Self::with_child_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        mut self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        self.options.child_name = ChildNameSpec::IntentKey {
            label: label.into(),
            compact_id: key.compact_id(&self.version),
        };
        self
    }

    /// Sets an absolute scheduled start timestamp in UTC unix milliseconds
    /// (last call wins with [`Self::with_delay_ms`]).
    #[must_use]
    pub const fn with_start_at(mut self, start_at_ms: u64) -> Self {
        self.options.start_at = ChildStartAtSpec::AbsoluteMs(start_at_ms);
        self
    }

    /// Sets a relative start delay in milliseconds from the injected clock
    /// (last call wins with [`Self::with_start_at`]).
    #[must_use]
    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.options.start_at = ChildStartAtSpec::DelayMs(delay_ms);
        self
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub const fn with_deadline_ms(mut self, duration_ms: u64) -> Self {
        self.options.deadline = ChildDeadlineSpec::RelativeMs(duration_ms);
        self
    }

    /// Sets an absolute deadline in UTC unix milliseconds (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub const fn with_deadline_at(mut self, epoch_ms: u64) -> Self {
        self.options.deadline = ChildDeadlineSpec::AbsoluteMs(epoch_ms);
        self
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.metadata.insert(key.into(), value.into());
        self
    }

    /// Attaches an initial [`PromiseDocument`] to the child promise.
    #[must_use]
    pub fn with_document(mut self, document: PromiseDocument) -> Self {
        self.options.document = document;
        self
    }

    /// Marks this child as detached so it never blocks parent settlement.
    #[must_use]
    pub const fn detached(mut self) -> Self {
        self.options.detached = true;
        self
    }

    /// Attaches a [`RetryPolicy`] to the scheduled child task.
    #[must_use]
    pub const fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.options.retry_policy = Some(policy);
        self
    }

    /// Attaches a [`QuarantinePolicy`] override to the scheduled child task.
    #[must_use]
    pub const fn with_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.options.quarantine_policy = Some(policy);
        self
    }

    /// Attaches a flat `ancestry_group_id` to the scheduled child task.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.options.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Parks the scheduled child task until an external trigger arrives or an optional `start_at` elapses.
    #[must_use]
    pub const fn await_external_trigger(mut self) -> Self {
        self.options.awaiting_trigger = true;
        self
    }

    /// Sets an optional dot-delimited action scope on this scheduled child task.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.options.scope = Some(scope.into());
        self
    }

    /// Overrides the execution target for this individual child creation call only.
    #[must_use]
    pub const fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.options.execution_target = Some(target);
        self
    }

    /// Resolves the effective [`ExecutionTarget`] for this child creation call.
    #[must_use]
    pub fn resolved_execution_target(&self) -> ExecutionTarget {
        self.parent
            .routing
            .resolve(&self.action_name, self.options.execution_target)
    }

    /// Schedules the task-backed child promise and returns a [`ChildHandle`].
    pub fn schedule(self) -> WorkerFuture<'a, ChildHandle> {
        let Self {
            parent,
            action_name,
            version,
            options:
                ChildBuilderOptions {
                    payload,
                    child_name,
                    start_at,
                    deadline,
                    metadata,
                    document,
                    detached,
                    retry_policy,
                    quarantine_policy,
                    ancestry_group_id,
                    awaiting_trigger,
                    scope,
                    execution_target: _,
                },
        } = self;
        Box::pin(async move {
            let limits = parent.transport.name_limits();
            let promise_name = resolve_child_name(
                &parent.promise_name,
                child_name,
                &action_name,
                &version,
                &payload,
                limits,
            )?;
            let resolved_start_at = resolve_child_start_at(start_at, &parent.ctx)?;
            let resolved_deadline =
                resolve_child_deadline(deadline, resolved_start_at, parent.deadline, &parent.ctx)?;

            let req = CreateTaskRequest {
                unique_name: promise_name.as_str().to_owned(),
                root_scope: parent.root_scope.clone(),
                parent: Some(parent.promise_id),
                parent_fence: Some(parent.fence),
                detached,
                action_name,
                version,
                data: payload,
                metadata,
                start_at: resolved_start_at,
                deadline: Some(resolved_deadline),
                document,
                retry_policy,
                quarantine_policy,
                ancestry_group_id,
                awaiting_trigger,
                scope,
            };
            let signed_create = sign_request(parent.signer.as_ref(), req)?;
            let outcome = parent
                .transport
                .create_task(signed_create)
                .await
                .map_err(map_store_err)?;

            Ok(ChildHandle {
                outcome,
                transport: Arc::clone(&parent.transport),
                signer: Arc::clone(&parent.signer),
                ctx: parent.ctx.fork(),
            })
        })
    }
}

/// Concrete, cloneable handle to a scheduled task-backed child promise.
///
/// Transport and signer handles stay private to protect worker credentials.
#[derive(Clone)]
pub struct ChildHandle {
    outcome: CreateOutcome,
    transport: Arc<dyn PromiseTransport>,
    signer: Arc<dyn ActorSigner>,
    ctx: Ctx,
}

impl fmt::Debug for ChildHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChildHandle")
            .field("outcome", &self.outcome)
            .finish_non_exhaustive()
    }
}

impl ChildHandle {
    /// Returns `true` when scheduling created a new child promise and task.
    #[must_use]
    pub const fn is_created(&self) -> bool {
        self.outcome.is_created()
    }

    /// Returns `true` when scheduling matched an existing child promise and task.
    #[must_use]
    pub const fn is_existing(&self) -> bool {
        self.outcome.is_existing()
    }

    /// Returns a summary [`PromiseHandle`] for the initial child promise snapshot.
    #[must_use]
    pub fn handle(&self) -> PromiseHandle {
        self.outcome.handle()
    }

    /// Borrows the initial [`Promise`] returned at scheduling time.
    #[must_use]
    pub const fn initial_promise(&self) -> &Promise {
        self.outcome.promise()
    }

    /// Borrows the optional [`AncestrySnapshot`] returned at scheduling time.
    #[must_use]
    pub const fn ancestry(&self) -> Option<&AncestrySnapshot> {
        self.outcome.ancestry()
    }

    /// Returns the deterministic [`PromiseId`] of the child promise.
    #[must_use]
    pub const fn id(&self) -> PromiseId {
        self.outcome.id()
    }

    /// Returns the optional linked [`TaskId`] of the child promise.
    #[must_use]
    pub fn task_id(&self) -> Option<TaskId> {
        self.outcome.task_id()
    }

    /// Borrows the injected execution context.
    #[must_use]
    pub const fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// Waits until the child promise settles and maps terminal states to `Ok` or typed `Err`.
    pub fn wait(&self) -> WorkerFuture<'_, Promise> {
        Box::pin(async move {
            let settled = self
                .transport
                .wait_settled(self.id())
                .await
                .map_err(map_store_err)?;
            map_settled_worker_promise(settled)
        })
    }

    /// Consumes this handle and returns an owned future resolving when the child promise settles.
    pub fn into_future(self) -> WorkerFuture<'static, Promise> {
        let id = self.id();
        let transport = self.transport;
        Box::pin(async move {
            let settled = transport.wait_settled(id).await.map_err(map_store_err)?;
            map_settled_worker_promise(settled)
        })
    }

    /// Fetches the latest [`Promise`] snapshot for this child from the store.
    pub fn refresh(&self) -> WorkerFuture<'_, Promise> {
        Box::pin(async move {
            self.transport
                .get_by_id(self.id())
                .await
                .map_err(map_store_err)?
                .ok_or_else(|| ErrorTrace::new(WorkerError::NotFound(self.id())))
        })
    }

    /// Signs and sends a cancellation request for this child promise.
    pub fn cancel(&self, result: Option<PromisePayload>) -> WorkerFuture<'_, Promise> {
        Box::pin(async move {
            let req = CancelPromiseRequest {
                promise_id: self.id(),
                fence: None,
                result,
            };
            let signed = sign_request(self.signer.as_ref(), req)?;
            self.transport.cancel(signed).await.map_err(map_store_err)
        })
    }
}

/// Registry mapping `(action_name, version)` pairs to [`DurableTask`] handlers.
#[derive(Clone, Default)]
pub struct ActionRegistry {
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
        let action_name = task.action_name();
        if action_name.trim().is_empty()
            || action_name
                .chars()
                .any(|ch| ch == '.' || ch == ':' || ch.is_whitespace() || ch.is_control())
        {
            return Err(ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                "action_name must be nonempty and contain no '.', ':', whitespace, or control characters",
            ))));
        }

        let version = task.version();
        if version.trim().is_empty() || version.chars().any(char::is_control) {
            return Err(ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                "version must be nonempty and contain no control characters",
            ))));
        }

        let key = (action_name.to_owned(), version.to_owned());
        if self.actions.contains_key(&key) {
            return Err(ErrorTrace::new(WorkerError::DuplicateRegistration {
                action_name: key.0,
                version: key.1,
            }));
        }

        self.actions.insert(key, Arc::new(task));
        Ok(())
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
        let key = (action_name.to_owned(), version.to_owned());
        if let Some(task) = self.actions.get(&key) {
            return Ok(Arc::clone(task));
        }

        let registered_versions: Vec<String> = self
            .actions
            .keys()
            .filter(|(name, _)| name == action_name)
            .map(|(_, ver)| ver.clone())
            .collect();

        if !registered_versions.is_empty() {
            return Err(ErrorTrace::new(WorkerError::VersionMismatch {
                action_name: action_name.to_owned(),
                requested_version: version.to_owned(),
                registered_versions,
            }));
        }

        Err(ErrorTrace::new(WorkerError::ActionNotRegistered {
            action_name: action_name.to_owned(),
            version: version.to_owned(),
        }))
    }

    /// Returns all registered `(action_name, version)` pairs in sorted order.
    #[must_use]
    pub fn capabilities(&self) -> Vec<(String, String)> {
        self.actions.keys().cloned().collect()
    }
}

/// Configuration for [`DurableWorker`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerConfig {
    /// Default lease duration in milliseconds when locking a task.
    ///
    /// Defaults to `30_000` milliseconds (30 seconds).
    pub default_lease_duration_ms: u64,

    /// Delay in milliseconds between idle poll ticks in [`DurableWorker::start`].
    ///
    /// Defaults to `10` milliseconds so background workers stay responsive without spinning.
    pub poll_interval_ms: u64,

    /// Maximum number of tasks this worker dispatches concurrently.
    ///
    /// Defaults to `16` concurrent tasks.
    pub max_concurrent_tasks: usize,

    /// Optional validated dot-delimited worker scope restricting task visibility.
    ///
    /// Defaults to `None` (unscoped worker sees only unscoped tasks).
    pub scope: Option<String>,

    /// Maximum UTF-8 byte length allowed for `scope`.
    ///
    /// Defaults to [`DEFAULT_MAX_SCOPE_BYTES`] (`256` bytes).
    pub max_scope_bytes: usize,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            default_lease_duration_ms: 30_000,
            poll_interval_ms: 10,
            max_concurrent_tasks: 16,
            scope: None,
            max_scope_bytes: DEFAULT_MAX_SCOPE_BYTES,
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
        let _ = validate_lease_duration_ms(default_lease_duration_ms, "default_lease_duration_ms")?;
        Ok(Self {
            default_lease_duration_ms,
            ..Self::default()
        })
    }

    /// Sets the idle poll delay in milliseconds for background worker execution.
    #[must_use]
    pub const fn with_poll_interval_ms(mut self, poll_interval_ms: u64) -> Self {
        self.poll_interval_ms = poll_interval_ms;
        self
    }

    /// Sets the maximum number of concurrent tasks dispatched by a background worker.
    #[must_use]
    pub const fn with_max_concurrent_tasks(mut self, max_concurrent_tasks: usize) -> Self {
        self.max_concurrent_tasks = max_concurrent_tasks;
        self
    }

    /// Sets the maximum scope byte length enforced by [`Self::with_scope`].
    #[must_use]
    pub const fn with_max_scope_bytes(mut self, max_scope_bytes: usize) -> Self {
        self.max_scope_bytes = max_scope_bytes;
        self
    }

    /// Validates and sets the worker scope using the shared scope validator.
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::Store`] wrapping [`PromiseStoreError::InvalidScope`] when invalid.
    pub fn with_scope(mut self, scope: impl Into<String>) -> Result<Self, ErrorTrace<WorkerError>> {
        let raw = scope.into();
        let validated = normalize_and_validate_action_scope(&raw, self.max_scope_bytes)
            .map_err(map_store_err)?;
        self.scope = Some(validated);
        Ok(self)
    }
}

/// Handle to a running background [`DurableWorker`] registered with its runtime.
///
/// Dropping this handle signals the worker to stop cleanly.
#[derive(Debug)]
pub struct RunningWorker {
    stop: Arc<AtomicBool>,
}

impl RunningWorker {
    /// Creates a [`RunningWorker`] backed by a shared stop flag.
    #[cfg(feature = "valtron")]
    #[must_use]
    pub(crate) fn new(stop: Arc<AtomicBool>) -> Self {
        Self { stop }
    }

    /// Signals the background worker to stop polling for new tasks.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    /// Returns `true` when stop has been signalled.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
}

impl Drop for RunningWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Wraps a [`PromiseStoreError`] into an [`ErrorTrace<WorkerError>`].
fn map_store_err(err: PromiseStoreError) -> ErrorTrace<WorkerError> {
    ErrorTrace::new(WorkerError::Store(err))
}

/// Signs `payload` with `signer` and maps signing errors to [`WorkerError::Store`].
fn sign_request<P: CanonicalSigningPayload>(
    signer: &dyn ActorSigner,
    payload: P,
) -> Result<SignedRequest<P>, ErrorTrace<WorkerError>> {
    SignedRequest::sign(signer, payload)
        .map_err(|_| ErrorTrace::new(WorkerError::Store(PromiseStoreError::InvalidSignature)))
}

/// Validates a strictly positive lease duration and converts it into a signed 64-bit integer.
fn validate_lease_duration_ms(
    lease_duration_ms: u64,
    field: &str,
) -> Result<i64, ErrorTrace<WorkerError>> {
    if lease_duration_ms == 0 {
        return Err(ErrorTrace::new(WorkerError::InvalidConfig(format!(
            "{field} must be > 0"
        ))));
    }
    i64::try_from(lease_duration_ms).map_err(|_| {
        ErrorTrace::new(WorkerError::InvalidConfig(format!(
            "{field} exceeds maximum signed 64-bit integer"
        )))
    })
}

/// Maps a terminal [`Promise`] into `Ok` for `Resolved` or a typed [`WorkerError`] trace.
fn map_settled_worker_promise(promise: Promise) -> Result<Promise, ErrorTrace<WorkerError>> {
    match promise.status {
        PromiseStatus::Resolved => Ok(promise),
        PromiseStatus::RejectedFailed => {
            let context = format!(
                "promise_id={} unique_name={}",
                promise.id, promise.unique_name
            );
            Err(ErrorTrace::new(WorkerError::Failed(Box::new(promise))).attach(context))
        }
        PromiseStatus::RejectedCancelled => {
            let context = format!(
                "promise_id={} unique_name={}",
                promise.id, promise.unique_name
            );
            Err(ErrorTrace::new(WorkerError::Cancelled(Box::new(promise))).attach(context))
        }
        PromiseStatus::RejectedTimeout => {
            let context = format!(
                "promise_id={} unique_name={}",
                promise.id, promise.unique_name
            );
            Err(ErrorTrace::new(WorkerError::TimedOut(Box::new(promise))).attach(context))
        }
        PromiseStatus::Pending => Err(ErrorTrace::new(WorkerError::Store(
            PromiseStoreError::Storage(String::from("expected settled promise, got pending")),
        ))),
    }
}

enum WorkerRaceOutcome {
    Settled(Box<Result<Promise, PromiseStoreError>>),
    TaskFinished(Result<PromisePayload, TaskFailure>),
}

/// Runtime-neutral race future that polls `wait_settled` before `task_run` on every poll.
struct RaceSettledAndTaskRun<'a> {
    wait_settled: PromiseFuture<'a, Promise>,
    task_run: TaskFailureRunFuture<'a>,
}

impl Future for RaceSettledAndTaskRun<'_> {
    type Output = WorkerRaceOutcome;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(settled) = self.wait_settled.as_mut().poll(cx) {
            return Poll::Ready(WorkerRaceOutcome::Settled(Box::new(settled)));
        }
        if let Poll::Ready(outcome) = self.task_run.as_mut().poll(cx) {
            return Poll::Ready(WorkerRaceOutcome::TaskFinished(outcome));
        }
        Poll::Pending
    }
}

/// Runtime-neutral execution boundary for dispatched worker futures.
///
/// Implementations decide how each dispatched task future runs.
pub trait TaskExecutor: Send + Sync {
    /// Schedules and runs a boxed worker dispatch future.
    fn execute_task(&self, fut: WorkerFuture<'static, Promise>) -> WorkerFuture<'static, Promise>;
}

/// Pass-through [`TaskExecutor`] that returns the dispatch future unchanged.
///
/// Use this executor when no external runtime scheduler is attached.
#[derive(Clone, Copy, Debug, Default)]
pub struct InlineTaskExecutor;

impl InlineTaskExecutor {
    /// Creates an [`InlineTaskExecutor`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl TaskExecutor for InlineTaskExecutor {
    fn execute_task(&self, fut: WorkerFuture<'static, Promise>) -> WorkerFuture<'static, Promise> {
        fut
    }
}

struct DurableWorkerInner {
    transport: Arc<dyn PromiseTransport>,
    signer: Arc<dyn ActorSigner>,
    ctx: Ctx,
    registry: ActionRegistry,
    config: WorkerConfig,
    executor: Arc<dyn TaskExecutor>,
}

/// Executes the full version-locked dispatch lifecycle for `promise_id`.
async fn dispatch_inner(
    inner: &DurableWorkerInner,
    promise_id: PromiseId,
) -> Result<Promise, ErrorTrace<WorkerError>> {
    let Some(promise) = inner
        .transport
        .get_by_id(promise_id)
        .await
        .map_err(map_store_err)?
    else {
        return Err(ErrorTrace::new(WorkerError::NotFound(promise_id)));
    };

    if promise.task.is_none() {
        return Err(ErrorTrace::new(WorkerError::MissingTask(promise_id)));
    }
    if promise.status != PromiseStatus::Pending {
        return Err(ErrorTrace::new(WorkerError::AlreadyTerminal(Box::new(
            promise,
        ))));
    }

    // Check version lock in the registry before claiming the task.
    let task = inner
        .registry
        .lookup(&promise.action_name, &promise.version)?;

    let lease_duration_ms = validate_lease_duration_ms(
        inner.config.default_lease_duration_ms,
        "default_lease_duration_ms",
    )?;
    let lock_req = LockTaskRequest {
        promise_id,
        lease_duration_ms,
    };
    let signed_lock = sign_request(inner.signer.as_ref(), lock_req)?;
    let locked = inner
        .transport
        .lock_task(signed_lock)
        .await
        .map_err(map_store_err)?;

    let fence = locked
        .task
        .as_ref()
        .ok_or_else(|| ErrorTrace::new(WorkerError::MissingTask(promise_id)))?
        .fence;

    let promise_name = PromiseName::parse(&locked.unique_name, inner.transport.name_limits())
        .map_err(map_store_err)?;

    let task_ctx = TaskContext::new(
        inner.ctx.fork(),
        locked.id,
        promise_name,
        locked.root_scope,
        locked.action_name,
        locked.version,
        fence,
        locked.deadline,
        locked.document_version,
        Arc::clone(&inner.transport),
        Arc::clone(&inner.signer),
    )
    .with_ancestry_group_id(locked.ancestry_group_id)
    .with_trigger_info(locked.trigger_payload, locked.triggered_at);

    let race_outcome = RaceSettledAndTaskRun {
        wait_settled: inner.transport.wait_settled(promise_id),
        task_run: task.run_task(task_ctx, locked.data),
    }
    .await;

    match race_outcome {
        WorkerRaceOutcome::Settled(res) => {
            let settled = (*res).map_err(map_store_err)?;
            map_settled_worker_promise(settled)
        }
        WorkerRaceOutcome::TaskFinished(task_result) => {
            settle_dispatched_task(inner, promise_id, fence, task.version(), task_result).await
        }
    }
}

/// Settles a finished dispatched task, returning `Ok(promise)` cleanly when rescheduled for retry.
async fn settle_dispatched_task(
    inner: &DurableWorkerInner,
    promise_id: PromiseId,
    fence: u64,
    version: &str,
    task_result: Result<PromisePayload, TaskFailure>,
) -> Result<Promise, ErrorTrace<WorkerError>> {
    let (status, result_payload, retryable) = match task_result {
        Ok(out) => (TaskStatus::Fulfilled, Some(out), false),
        Err(failure) => {
            let retryable = failure.is_retryable();
            (TaskStatus::Failed, Some(failure.into_payload()), retryable)
        }
    };
    let settle_req = SettleTaskRequest {
        promise_id,
        fence,
        version: version.to_owned(),
        status,
        result: result_payload,
        retryable,
    };
    let signed_settle = sign_request(inner.signer.as_ref(), settle_req)?;
    match inner.transport.settle_task(signed_settle).await {
        Ok(settled) => {
            if settled.status == PromiseStatus::Pending {
                Ok(settled)
            } else {
                map_settled_worker_promise(settled)
            }
        }
        Err(PromiseStoreError::AlreadySettled(settled)) => map_settled_worker_promise(*settled),
        Err(PromiseStoreError::DeadlineExpired) => {
            match inner.transport.get_by_id(promise_id).await {
                Ok(Some(settled)) => map_settled_worker_promise(settled),
                _ => Err(map_store_err(PromiseStoreError::DeadlineExpired)),
            }
        }
        Err(other) => Err(map_store_err(other)),
    }
}

/// Builder for configuring and constructing a [`DurableWorker`].
pub struct DurableWorkerBuilder {
    transport: Arc<dyn PromiseTransport>,
    signer: Arc<dyn ActorSigner>,
    ctx: Ctx,
    registry: ActionRegistry,
    config: WorkerConfig,
    executor: Arc<dyn TaskExecutor>,
}

impl fmt::Debug for DurableWorkerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DurableWorkerBuilder")
            .field("registry", &self.registry)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl DurableWorkerBuilder {
    /// Overrides the worker configuration.
    #[must_use]
    pub fn with_config(mut self, config: WorkerConfig) -> Self {
        self.config = config;
        self
    }

    /// Overrides the [`TaskExecutor`] used by [`DurableWorker::execute`].
    #[must_use]
    pub fn with_executor(mut self, executor: Arc<dyn TaskExecutor>) -> Self {
        self.executor = executor;
        self
    }

    /// Validates and sets the worker scope on this builder's configuration.
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::Store`] wrapping [`PromiseStoreError::InvalidScope`] when invalid.
    pub fn with_scope(mut self, scope: impl Into<String>) -> Result<Self, ErrorTrace<WorkerError>> {
        self.config = self.config.with_scope(scope)?;
        Ok(self)
    }

    /// Builds the configured [`DurableWorker`].
    #[must_use]
    pub fn build(self) -> DurableWorker {
        DurableWorker {
            inner: Arc::new(DurableWorkerInner {
                transport: self.transport,
                signer: self.signer,
                ctx: self.ctx,
                registry: self.registry,
                config: self.config,
                executor: self.executor,
            }),
        }
    }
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
    /// Starts a [`DurableWorkerBuilder`] with default config and [`InlineTaskExecutor`].
    #[must_use]
    pub fn builder(
        transport: Arc<dyn PromiseTransport>,
        signer: Arc<dyn ActorSigner>,
        ctx: Ctx,
        registry: ActionRegistry,
    ) -> DurableWorkerBuilder {
        DurableWorkerBuilder {
            transport,
            signer,
            ctx,
            registry,
            config: WorkerConfig::default(),
            executor: Arc::new(InlineTaskExecutor::new()),
        }
    }

    /// Creates a new [`DurableWorker`] backed by shared state and [`InlineTaskExecutor`].
    #[must_use]
    pub fn new(
        transport: Arc<dyn PromiseTransport>,
        signer: Arc<dyn ActorSigner>,
        ctx: Ctx,
        registry: ActionRegistry,
        config: WorkerConfig,
    ) -> Self {
        Self::builder(transport, signer, ctx, registry)
            .with_config(config)
            .build()
    }

    /// Returns a worker handle that uses `executor` for [`Self::execute`].
    #[must_use]
    pub fn with_executor(self, executor: Arc<dyn TaskExecutor>) -> Self {
        Self {
            inner: Arc::new(DurableWorkerInner {
                transport: Arc::clone(&self.inner.transport),
                signer: Arc::clone(&self.inner.signer),
                ctx: self.inner.ctx.fork(),
                registry: self.inner.registry.clone(),
                config: self.inner.config.clone(),
                executor,
            }),
        }
    }

    /// Returns a worker handle with a validated dot-delimited scope filter.
    ///
    /// # Errors
    ///
    /// Returns [`WorkerError::Store`] wrapping [`PromiseStoreError::InvalidScope`] when invalid.
    pub fn with_scope(self, scope: impl Into<String>) -> Result<Self, ErrorTrace<WorkerError>> {
        let config = self.inner.config.clone().with_scope(scope)?;
        Ok(Self {
            inner: Arc::new(DurableWorkerInner {
                transport: Arc::clone(&self.inner.transport),
                signer: Arc::clone(&self.inner.signer),
                ctx: self.inner.ctx.fork(),
                registry: self.inner.registry.clone(),
                config,
                executor: Arc::clone(&self.inner.executor),
            }),
        })
    }

    /// Borrows this worker's configured scope filter, if any.
    #[must_use]
    pub fn scope(&self) -> Option<&str> {
        self.inner.config.scope.as_deref()
    }

    /// Loads, version-checks, locks, runs, and settles the task for `promise_id`.
    pub fn dispatch_promise(&self, promise_id: PromiseId) -> WorkerFuture<'_, Promise> {
        Box::pin(dispatch_inner(&self.inner, promise_id))
    }

    /// Owned variant of [`Self::dispatch_promise`] returning a `'static` future.
    pub fn dispatch_promise_owned(self, promise_id: PromiseId) -> WorkerFuture<'static, Promise> {
        Box::pin(async move { dispatch_inner(&self.inner, promise_id).await })
    }

    /// Dispatches `promise_id` through the configured [`TaskExecutor`].
    pub fn execute(&self, promise_id: PromiseId) -> WorkerFuture<'static, Promise> {
        self.inner
            .executor
            .execute_task(self.clone().dispatch_promise_owned(promise_id))
    }

    /// Borrows the worker's transport handle.
    #[cfg(feature = "valtron")]
    #[must_use]
    pub(crate) fn transport(&self) -> &Arc<dyn PromiseTransport> {
        &self.inner.transport
    }

    /// Borrows the worker's action registry.
    #[cfg(feature = "valtron")]
    #[must_use]
    pub(crate) fn registry(&self) -> &ActionRegistry {
        &self.inner.registry
    }

    /// Borrows the worker's configuration.
    #[cfg(feature = "valtron")]
    #[must_use]
    pub(crate) fn config(&self) -> &WorkerConfig {
        &self.inner.config
    }

    /// Validates worker configuration before starting background execution.
    #[cfg(feature = "valtron")]
    pub(crate) fn validate_start_config(&self) -> WorkerResult<()> {
        let _ = validate_lease_duration_ms(
            self.inner.config.default_lease_duration_ms,
            "default_lease_duration_ms",
        )?;
        if self.inner.config.max_concurrent_tasks == 0 {
            return Err(ErrorTrace::new(WorkerError::InvalidConfig(String::from(
                "max_concurrent_tasks must be > 0",
            ))));
        }
        Ok(())
    }
}
