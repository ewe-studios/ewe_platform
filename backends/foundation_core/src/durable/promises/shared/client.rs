//! Runtime-neutral durable task client, transport boundary, and execution builders.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! All fallible operations return [`ErrorTrace<ClientError>`].

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::{
    CompactId, IntentKey, NameLimits, NameSegment, PromiseName,
};
use crate::durable::promises::shared::routing::{
    ActionDescriptor, ActionRoutingTable, ExecutionTarget,
};
use crate::durable::promises::shared::store::{PromiseFuture, PromiseStore};
use crate::durable::promises::shared::types::{
    AncestrySnapshot, ApprovalDecision, ApprovalRequest, AuditEventPage, AuditEventQuery,
    CancelPromiseRequest, CanonicalSigningPayload, ClearQuarantineRequest, ConsumeApprovalRequest,
    CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome, CreateScheduleRequest,
    CreateTaskRequest, DeadLetterPage, DeadLetterQuery, DeleteScheduleRequest, GuardAuditEntry,
    GuardAuditStatus, LockTaskRequest, OperationalMetrics, OperationalMetricsQuery,
    PauseScheduleRequest, Promise, PromiseDocument, PromiseHandle, PromiseId, PromisePayload,
    PromiseStatus, QuarantineListQuery, QuarantinePage, QuarantinePolicy, QuarantineRecord,
    ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, RetryPolicy, Schedule,
    ScheduleId, ScheduleListQuery, SchedulePage, SettlePromiseRequest, SettleTaskRequest,
    SignedRequest, TaskId, TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest,
    TriggerTarget, UpdateDocumentRequest,
};
use crate::durable::promises::shared::worker::DurableTask;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;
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

    /// Lists append-only audit events matching `query` in strict ascending `seq` order.
    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage>;

    /// Returns the oldest claimable pending or unlocked task matching one of `capabilities`.
    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>>;

    /// Creates a recurring cron schedule idempotently by `unique_name`.
    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome>;

    /// Reads a schedule by its deterministic [`ScheduleId`].
    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>>;

    /// Reads a schedule by `unique_name` (case-insensitive).
    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>>;

    /// Pauses an active schedule owned by the signed requester.
    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule>;

    /// Resumes a paused schedule owned by the signed requester and recomputes `next_run_at`.
    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule>;

    /// Soft-deletes a schedule owned by the signed requester.
    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule>;

    /// Lists schedules matching `query` ordered by `unique_name ASC`.
    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage>;

    /// Evaluates due active schedules and returns fired runs plus `next_wake_at`.
    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport>;

    /// Reads the quarantine record for `(action_name, version, scope_key)`, if any.
    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>>;

    /// Lists quarantine records matching `query`.
    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage>;

    /// Manually clears a quarantined `(action_name, version, scope_key)` record.
    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>>;

    /// Reads the current [`AncestrySnapshot`] for `ancestry_group_id`,
    /// optionally excluding `exclude_promise_id`.
    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> PromiseFuture<'a, AncestrySnapshot>;

    /// Unblocks a promise awaiting an external trigger and stores its optional trigger payload.
    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome>;

    /// Aggregates operational promise counts and per-action terminal failures matching `query`.
    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics>;

    /// Lists dead-letter promises matching `query` in deterministic `(settled_at DESC, id DESC)` order.
    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage>;

    /// Polls the oldest claimable task visible to a worker with optional `worker_scope`.
    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>>;

    /// Reads a promise by identifier while enforcing `worker_scope` isolation.
    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>>;

    /// Reads a promise by unique name while enforcing `worker_scope` isolation.
    fn get_by_name_scoped<'a>(
        &'a self,
        unique_name: &'a str,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>>;

    /// Claims a task exclusively for the signed worker while enforcing `worker_scope` isolation.
    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise>;

    /// Persists a new `Pending` [`ApprovalRequest`].
    fn create_approval_request(&self, req: ApprovalRequest) -> PromiseFuture<'_, ApprovalRequest>;

    /// Deletes a `Pending` [`ApprovalRequest`] by identifier.
    fn delete_pending_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, bool>;

    /// Reads an [`ApprovalRequest`] by identifier.
    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<ApprovalRequest>>;

    /// Applies a human [`ApprovalDecision`] to a `Pending` approval request.
    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
        now_ms: u64,
    ) -> PromiseFuture<'a, ApprovalRequest>;

    /// Atomically verifies and transitions an `Approved` request to `Consumed`.
    fn consume_approval(&self, req: ConsumeApprovalRequest) -> PromiseFuture<'_, ApprovalRequest>;

    /// Persists a new server-boundary [`GuardAuditEntry`].
    fn record_guard_audit(&self, entry: GuardAuditEntry) -> PromiseFuture<'_, GuardAuditEntry>;

    /// Transitions a `Pending` [`GuardAuditEntry`] to `Succeeded` or `Failed`.
    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> PromiseFuture<'a, GuardAuditEntry>;

    /// Lists recorded server-boundary [`GuardAuditEntry`] items.
    fn list_guard_audit_entries(&self) -> PromiseFuture<'_, Vec<GuardAuditEntry>>;
}

/// Direct in-process [`PromiseTransport`] backed by an [`Arc`] of any [`PromiseStore`].
pub struct LocalStoreTransport<S: PromiseStore> {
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
        self.store.name_limits()
    }

    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        self.store.create_promise(req)
    }

    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        self.store.create_task(req)
    }

    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        self.store.get_by_name(unique_name)
    }

    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        self.store.get_by_id(id)
    }

    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        self.store.lock_task(req)
    }

    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        self.store.renew_lease(req)
    }

    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        self.store.release_lock(req)
    }

    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.store.expire_lease(id)
    }

    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        self.store.settle_promise(req)
    }

    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        self.store.settle_task(req)
    }

    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        self.store.cancel(req)
    }

    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.store.expire_deadline(id)
    }

    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        self.store.update_document(req)
    }

    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.store.wait_settled(id)
    }

    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        self.store.list_audit_events(query)
    }

    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>> {
        self.store.poll_pending_task(capabilities)
    }

    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        self.store.create_schedule(req)
    }

    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        self.store.get_schedule_by_id(id)
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        self.store.get_schedule_by_name(unique_name)
    }

    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.store.pause_schedule(req)
    }

    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.store.resume_schedule(req)
    }

    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.store.delete_schedule(req)
    }

    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        self.store.list_schedules(query)
    }

    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        self.store.tick_schedules()
    }

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        self.store.get_quarantine(action_name, version, scope_key)
    }

    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        self.store.list_quarantines(query)
    }

    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>> {
        self.store.clear_quarantine(req)
    }

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> PromiseFuture<'a, AncestrySnapshot> {
        self.store
            .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
    }

    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome> {
        self.store.trigger_promise(req)
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics> {
        self.store.get_operational_metrics(query)
    }

    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage> {
        self.store.list_dead_letters(query)
    }

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.store
            .poll_pending_task_scoped(capabilities, worker_scope)
    }

    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.store.get_by_id_scoped(id, worker_scope)
    }

    fn get_by_name_scoped<'a>(
        &'a self,
        unique_name: &'a str,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.store.get_by_name_scoped(unique_name, worker_scope)
    }

    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise> {
        self.store.lock_task_scoped(req, worker_scope)
    }

    fn create_approval_request(&self, req: ApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        self.store.create_approval_request(req)
    }

    fn delete_pending_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, bool> {
        self.store.delete_pending_approval_request(approval_id)
    }

    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<ApprovalRequest>> {
        self.store.get_approval_request(approval_id)
    }

    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
        now_ms: u64,
    ) -> PromiseFuture<'a, ApprovalRequest> {
        self.store
            .decide_approval(approval_id, decider_subject, decision, now_ms)
    }

    fn consume_approval(&self, req: ConsumeApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        self.store.consume_approval(req)
    }

    fn record_guard_audit(&self, entry: GuardAuditEntry) -> PromiseFuture<'_, GuardAuditEntry> {
        self.store.record_guard_audit(entry)
    }

    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> PromiseFuture<'a, GuardAuditEntry> {
        self.store
            .update_guard_audit_outcome(audit_id, status, reason, updated_at_ms, details)
    }

    fn list_guard_audit_entries(&self) -> PromiseFuture<'_, Vec<GuardAuditEntry>> {
        self.store.list_guard_audit_entries()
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
    /// Default execution target when no routing rule or per-call override matches.
    ///
    /// Defaults to [`ExecutionTarget::Local`].
    pub default_execution_target: ExecutionTarget,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            default_deadline_ms: 86_400_000,
            default_execution_target: ExecutionTarget::Local,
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
        if default_deadline_ms == 0 {
            return Err(ErrorTrace::new(ClientError::InvalidConfig(String::from(
                "default_deadline_ms must be greater than zero",
            ))));
        }
        Ok(Self {
            default_deadline_ms,
            default_execution_target: ExecutionTarget::Local,
        })
    }

    /// Sets the default execution target for this client configuration.
    #[must_use]
    pub const fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.default_execution_target = target;
        self
    }
}

/// Wraps a [`PromiseStoreError`] into an [`ErrorTrace<ClientError>`].
fn map_store_err(err: PromiseStoreError) -> ErrorTrace<ClientError> {
    ErrorTrace::new(ClientError::Store(err))
}

/// Maps a terminal [`Promise`] into `Ok` for `Resolved` or a typed [`ClientError`] trace.
fn map_settled_promise(promise: Promise) -> Result<Promise, ErrorTrace<ClientError>> {
    match promise.status {
        PromiseStatus::Resolved => Ok(promise),
        PromiseStatus::RejectedFailed => {
            let context = format!(
                "promise_id={} unique_name={}",
                promise.id, promise.unique_name
            );
            Err(ErrorTrace::new(ClientError::Failed(Box::new(promise))).attach(context))
        }
        PromiseStatus::RejectedCancelled => {
            let context = format!(
                "promise_id={} unique_name={}",
                promise.id, promise.unique_name
            );
            Err(ErrorTrace::new(ClientError::Cancelled(Box::new(promise))).attach(context))
        }
        PromiseStatus::RejectedTimeout => {
            let context = format!(
                "promise_id={} unique_name={}",
                promise.id, promise.unique_name
            );
            Err(ErrorTrace::new(ClientError::TimedOut(Box::new(promise))).attach(context))
        }
        PromiseStatus::Pending => Err(ErrorTrace::new(ClientError::Store(
            PromiseStoreError::Storage(String::from("expected settled promise, got pending")),
        ))),
    }
}

/// Signs `payload` with `signer` and maps signing errors to [`ClientError::Store`].
fn sign_request<P: CanonicalSigningPayload>(
    signer: &dyn ActorSigner,
    payload: P,
) -> Result<SignedRequest<P>, ErrorTrace<ClientError>> {
    SignedRequest::sign(signer, payload)
        .map_err(|_| ErrorTrace::new(ClientError::Store(PromiseStoreError::InvalidSignature)))
}

enum RootNameSpec {
    Auto,
    Explicit(String),
    IntentKey {
        label: String,
        compact_id: CompactId,
    },
}

#[derive(Clone, Copy)]
enum StartAtSpec {
    Immediate,
    AbsoluteMs(u64),
    DelayMs(u64),
}

#[derive(Clone, Copy)]
enum DeadlineSpec {
    Default,
    RelativeMs(u64),
    AbsoluteMs(u64),
}

struct BuilderOptions {
    payload: PromisePayload,
    root_name: RootNameSpec,
    start_at: StartAtSpec,
    deadline: DeadlineSpec,
    metadata: BTreeMap<String, String>,
    document: PromiseDocument,
    retry_policy: Option<RetryPolicy>,
    quarantine_policy: Option<QuarantinePolicy>,
    ancestry_group_id: Option<String>,
    awaiting_trigger: bool,
    scope: Option<String>,
    execution_target: Option<ExecutionTarget>,
}

impl BuilderOptions {
    fn new(payload: PromisePayload) -> Self {
        Self {
            payload,
            root_name: RootNameSpec::Auto,
            start_at: StartAtSpec::Immediate,
            deadline: DeadlineSpec::Default,
            metadata: BTreeMap::new(),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
            execution_target: None,
        }
    }
}

/// Resolves and validates the canonical lowercase root [`PromiseName`].
fn resolve_root_name(
    spec: RootNameSpec,
    action_name: &str,
    version: &str,
    payload: &PromisePayload,
    limits: NameLimits,
) -> Result<PromiseName, ErrorTrace<ClientError>> {
    let segment = match spec {
        RootNameSpec::Explicit(raw) => NameSegment::parse(&raw, limits).map_err(map_store_err)?,
        RootNameSpec::IntentKey { label, compact_id } => {
            NameSegment::from_label_and_compact_id(&label, &compact_id, limits)
                .map_err(map_store_err)?
        }
        RootNameSpec::Auto => {
            let payload_hash = payload.compute_blake3_hash().map_err(map_store_err)?;
            let compact_id = CompactId::from_bytes(version, &payload_hash);
            NameSegment::from_label_and_compact_id(action_name, &compact_id, limits)
                .map_err(map_store_err)?
        }
    };
    PromiseName::root(segment, limits).map_err(map_store_err)
}

/// Resolves an optional delayed start timestamp in UTC unix milliseconds.
fn resolve_start_at(spec: StartAtSpec, ctx: &Ctx) -> Result<Option<u64>, ErrorTrace<ClientError>> {
    match spec {
        StartAtSpec::Immediate => Ok(None),
        StartAtSpec::AbsoluteMs(epoch_ms) => Ok(Some(epoch_ms)),
        StartAtSpec::DelayMs(delay_ms) => {
            let wall_now = u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0);
            wall_now.checked_add(delay_ms).map(Some).ok_or_else(|| {
                ErrorTrace::new(ClientError::InvalidConfig(String::from(
                    "start_at timestamp overflow",
                )))
            })
        }
    }
}

/// Resolves a relative or absolute deadline into Coordinated Universal Time (UTC) unix milliseconds.
///
/// Relative and default deadlines measure from `effective_start = start_at.unwrap_or(wall_now)`.
fn resolve_deadline(
    spec: DeadlineSpec,
    start_at: Option<u64>,
    config: &ClientConfig,
    ctx: &Ctx,
) -> Result<u64, ErrorTrace<ClientError>> {
    match spec {
        DeadlineSpec::AbsoluteMs(epoch_ms) => Ok(epoch_ms),
        DeadlineSpec::RelativeMs(duration_ms) => {
            if duration_ms == 0 {
                return Err(ErrorTrace::new(ClientError::InvalidConfig(String::from(
                    "relative deadline duration must be greater than zero",
                ))));
            }
            let effective_start = start_at
                .unwrap_or_else(|| u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0));
            effective_start.checked_add(duration_ms).ok_or_else(|| {
                ErrorTrace::new(ClientError::InvalidConfig(String::from(
                    "deadline timestamp overflow",
                )))
            })
        }
        DeadlineSpec::Default => {
            if config.default_deadline_ms == 0 {
                return Err(ErrorTrace::new(ClientError::InvalidConfig(String::from(
                    "default_deadline_ms must be greater than zero",
                ))));
            }
            let effective_start = start_at
                .unwrap_or_else(|| u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0));
            effective_start
                .checked_add(config.default_deadline_ms)
                .ok_or_else(|| {
                    ErrorTrace::new(ClientError::InvalidConfig(String::from(
                        "default deadline timestamp overflow",
                    )))
                })
        }
    }
}

enum RaceOutcome {
    Settled(Box<Result<Promise, PromiseStoreError>>),
    ActionFinished(Result<PromisePayload, PromisePayload>),
}

/// Runtime-neutral race future that polls `wait_settled` before `action_run` on every poll.
struct RaceSettledAndRun<'a> {
    wait_settled: PromiseFuture<'a, Promise>,
    action_run: ActionFuture<'a>,
}

impl Future for RaceSettledAndRun<'_> {
    type Output = RaceOutcome;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(settled) = self.wait_settled.as_mut().poll(cx) {
            return Poll::Ready(RaceOutcome::Settled(Box::new(settled)));
        }
        if let Poll::Ready(outcome) = self.action_run.as_mut().poll(cx) {
            return Poll::Ready(RaceOutcome::ActionFinished(outcome));
        }
        Poll::Pending
    }
}

/// Schedules a task-backed promise and wraps the result in a [`TaskHandle`].
fn schedule_task<T: PromiseTransport>(
    client: &DurableTaskClient<T>,
    action_name: String,
    version: String,
    options: BuilderOptions,
) -> ClientFuture<'_, TaskHandle<T>> {
    Box::pin(async move {
        let limits = client.transport.name_limits();
        let promise_name = resolve_root_name(
            options.root_name,
            &action_name,
            &version,
            &options.payload,
            limits,
        )?;
        let start_at = resolve_start_at(options.start_at, &client.ctx)?;
        let deadline = resolve_deadline(options.deadline, start_at, &client.config, &client.ctx)?;
        let req = CreateTaskRequest {
            unique_name: promise_name.as_str().to_owned(),
            root_scope: promise_name.root_name().to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name,
            version,
            data: options.payload,
            metadata: options.metadata,
            start_at,
            deadline: Some(deadline),
            document: options.document,
            retry_policy: options.retry_policy,
            quarantine_policy: options.quarantine_policy,
            ancestry_group_id: options.ancestry_group_id,
            awaiting_trigger: options.awaiting_trigger,
            scope: options.scope,
        };
        let signed = sign_request(client.signer.as_ref(), req)?;
        let outcome = client
            .transport
            .create_task(signed)
            .await
            .map_err(map_store_err)?;
        Ok(TaskHandle {
            outcome,
            transport: Arc::clone(&client.transport),
            signer: Arc::clone(&client.signer),
        })
    })
}

/// Unified client for local durable execution and remote task scheduling.
pub struct DurableTaskClient<T: PromiseTransport> {
    transport: Arc<T>,
    signer: Arc<dyn ActorSigner>,
    ctx: Ctx,
    config: ClientConfig,
    routing: ActionRoutingTable,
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
        let routing = ActionRoutingTable::new(config.default_execution_target);
        Self {
            transport,
            signer,
            ctx,
            config,
            routing,
        }
    }

    /// Overrides the client's default execution target on its owned routing table.
    #[must_use]
    pub fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.config.default_execution_target = target;
        self.routing.set_default_target(target);
        self
    }

    /// Replaces the client's owned [`ActionRoutingTable`].
    #[must_use]
    pub fn with_routing_table(mut self, routing: ActionRoutingTable) -> Self {
        self.config.default_execution_target = routing.default_target();
        self.routing = routing;
        self
    }

    /// Borrows this client's independent [`ActionRoutingTable`].
    #[must_use]
    pub const fn routing(&self) -> &ActionRoutingTable {
        &self.routing
    }

    /// Starts an [`ExecutionBuilder`] for any typed action or raw [`crate::durable::promises::shared::NamedAction`].
    #[must_use]
    pub fn create<A: ActionDescriptor + 'static>(
        &self,
        action: A,
        payload: PromisePayload,
    ) -> ExecutionBuilder<'_, T, A> {
        let mut options = BuilderOptions::new(payload);
        options.scope = action.scope().map(ToOwned::to_owned);
        ExecutionBuilder {
            client: self,
            action,
            options,
        }
    }

    /// Starts a [`RemoteScheduleBuilder`] without a local action implementation.
    #[must_use]
    pub fn create_remote(
        &self,
        action_name: impl Into<String>,
        version: impl Into<String>,
        payload: PromisePayload,
    ) -> RemoteScheduleBuilder<'_, T> {
        RemoteScheduleBuilder {
            client: self,
            action_name: action_name.into(),
            version: version.into(),
            options: BuilderOptions::new(payload),
        }
    }

    /// Starts a [`RemoteScheduleBuilder`] for a default-constructible [`DurableTask`].
    #[must_use]
    pub fn task<D: DurableTask + Default>(
        &self,
        payload: PromisePayload,
    ) -> RemoteScheduleBuilder<'_, T> {
        let task = D::default();
        let mut builder = self.create_remote(task.action_name(), task.version(), payload);
        if let Some(retry_policy) = task.default_retry_policy() {
            builder = builder.with_retry_policy(retry_policy);
        }
        if let Some(quarantine_policy) = task.default_quarantine_policy() {
            builder = builder.with_quarantine_policy(quarantine_policy);
        }
        builder
    }

    /// Looks up a promise by `unique_name`.
    pub fn get_by_name<'a>(&'a self, unique_name: &'a str) -> ClientFuture<'a, Option<Promise>> {
        Box::pin(async move {
            self.transport
                .get_by_name(unique_name)
                .await
                .map_err(map_store_err)
        })
    }

    /// Looks up a promise by its deterministic [`PromiseId`].
    pub fn get_by_id(&self, id: PromiseId) -> ClientFuture<'_, Option<Promise>> {
        Box::pin(async move { self.transport.get_by_id(id).await.map_err(map_store_err) })
    }

    /// Lists append-only audit events matching `query` in strict ascending `seq` order.
    pub fn list_audit_events(&self, query: AuditEventQuery) -> ClientFuture<'_, AuditEventPage> {
        Box::pin(async move {
            self.transport
                .list_audit_events(query)
                .await
                .map_err(map_store_err)
        })
    }

    /// Creates a recurring cron schedule idempotently by `unique_name`.
    pub fn create_schedule(
        &self,
        req: CreateScheduleRequest,
    ) -> ClientFuture<'_, CreateScheduleOutcome> {
        Box::pin(async move {
            let signed = sign_request(self.signer.as_ref(), req)?;
            self.transport
                .create_schedule(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Looks up a schedule by its deterministic [`ScheduleId`].
    pub fn get_schedule_by_id(&self, id: ScheduleId) -> ClientFuture<'_, Option<Schedule>> {
        Box::pin(async move {
            self.transport
                .get_schedule_by_id(id)
                .await
                .map_err(map_store_err)
        })
    }

    /// Looks up a schedule by `unique_name` (case-insensitive).
    pub fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> ClientFuture<'a, Option<Schedule>> {
        Box::pin(async move {
            self.transport
                .get_schedule_by_name(unique_name)
                .await
                .map_err(map_store_err)
        })
    }

    /// Pauses an active schedule owned by this client's signer.
    pub fn pause_schedule(&self, schedule_id: ScheduleId) -> ClientFuture<'_, Schedule> {
        Box::pin(async move {
            let signed = sign_request(self.signer.as_ref(), PauseScheduleRequest { schedule_id })?;
            self.transport
                .pause_schedule(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Resumes a paused schedule owned by this client's signer.
    pub fn resume_schedule(&self, schedule_id: ScheduleId) -> ClientFuture<'_, Schedule> {
        Box::pin(async move {
            let signed = sign_request(self.signer.as_ref(), ResumeScheduleRequest { schedule_id })?;
            self.transport
                .resume_schedule(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Soft-deletes a schedule owned by this client's signer.
    pub fn delete_schedule(&self, schedule_id: ScheduleId) -> ClientFuture<'_, Schedule> {
        Box::pin(async move {
            let signed = sign_request(self.signer.as_ref(), DeleteScheduleRequest { schedule_id })?;
            self.transport
                .delete_schedule(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Lists schedules matching `query` ordered by `unique_name ASC`.
    pub fn list_schedules(&self, query: ScheduleListQuery) -> ClientFuture<'_, SchedulePage> {
        Box::pin(async move {
            self.transport
                .list_schedules(query)
                .await
                .map_err(map_store_err)
        })
    }

    /// Evaluates due active schedules and returns fired runs plus `next_wake_at`.
    pub fn tick_schedules(&self) -> ClientFuture<'_, TickSchedulesReport> {
        Box::pin(async move { self.transport.tick_schedules().await.map_err(map_store_err) })
    }

    /// Reads the quarantine record for `(action_name, version, scope_key)`, if any.
    pub fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> ClientFuture<'a, Option<QuarantineRecord>> {
        Box::pin(async move {
            self.transport
                .get_quarantine(action_name, version, scope_key)
                .await
                .map_err(map_store_err)
        })
    }

    /// Lists quarantine records matching `query`.
    pub fn list_quarantines(&self, query: QuarantineListQuery) -> ClientFuture<'_, QuarantinePage> {
        Box::pin(async move {
            self.transport
                .list_quarantines(query)
                .await
                .map_err(map_store_err)
        })
    }

    /// Signs and sends a request to manually clear a quarantine record.
    pub fn clear_quarantine(
        &self,
        action_name: impl Into<String>,
        version: impl Into<String>,
        scope_key: impl Into<String>,
    ) -> ClientFuture<'_, Option<QuarantineRecord>> {
        let req = ClearQuarantineRequest {
            action_name: action_name.into(),
            version: version.into(),
            scope_key: scope_key.into(),
        };
        Box::pin(async move {
            let signed = sign_request(self.signer.as_ref(), req)?;
            self.transport
                .clear_quarantine(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Reads the current [`AncestrySnapshot`] for `ancestry_group_id`.
    pub fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
    ) -> ClientFuture<'a, AncestrySnapshot> {
        Box::pin(async move {
            self.transport
                .get_ancestry_latest(ancestry_group_id, None)
                .await
                .map_err(map_store_err)
        })
    }

    /// Reads the current [`AncestrySnapshot`] for `ancestry_group_id` excluding `exclude_promise_id`.
    pub fn get_ancestry_latest_excluding<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: PromiseId,
    ) -> ClientFuture<'a, AncestrySnapshot> {
        Box::pin(async move {
            self.transport
                .get_ancestry_latest(ancestry_group_id, Some(exclude_promise_id))
                .await
                .map_err(map_store_err)
        })
    }

    /// Signs and sends a `trigger_promise` request through the transport.
    pub fn trigger_promise(&self, req: TriggerPromiseRequest) -> ClientFuture<'_, TriggerOutcome> {
        Box::pin(async move {
            let signed = sign_request(self.signer.as_ref(), req)?;
            self.transport
                .trigger_promise(signed)
                .await
                .map_err(map_store_err)
        })
    }

    /// Signs and triggers a waiting promise by [`PromiseId`].
    pub fn trigger_by_id(
        &self,
        id: PromiseId,
        payload: Option<PromisePayload>,
    ) -> ClientFuture<'_, TriggerOutcome> {
        self.trigger_promise(TriggerPromiseRequest {
            target: TriggerTarget::ById(id),
            trigger_payload: payload,
            idempotency_key: None,
        })
    }

    /// Signs and triggers a waiting promise by `unique_name` (matched case-insensitively).
    pub fn trigger_by_name(
        &self,
        unique_name: impl Into<String>,
        payload: Option<PromisePayload>,
    ) -> ClientFuture<'_, TriggerOutcome> {
        self.trigger_promise(TriggerPromiseRequest {
            target: TriggerTarget::ByName(unique_name.into()),
            trigger_payload: payload,
            idempotency_key: None,
        })
    }

    /// Aggregates operational promise counts and per-action terminal failures matching `query`.
    pub fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> ClientFuture<'_, OperationalMetrics> {
        Box::pin(async move {
            self.transport
                .get_operational_metrics(query)
                .await
                .map_err(map_store_err)
        })
    }

    /// Lists dead-letter promises matching `query` in deterministic `(settled_at DESC, id DESC)` order.
    pub fn list_dead_letters(&self, query: DeadLetterQuery) -> ClientFuture<'_, DeadLetterPage> {
        Box::pin(async move {
            self.transport
                .list_dead_letters(query)
                .await
                .map_err(map_store_err)
        })
    }
}

/// Builder for executing a local [`DurableAction`] or scheduling any [`ActionDescriptor`] as a remote task.
pub struct ExecutionBuilder<'a, T: PromiseTransport, A: ActionDescriptor> {
    client: &'a DurableTaskClient<T>,
    action: A,
    options: BuilderOptions,
}

impl<'a, T: PromiseTransport, A: ActionDescriptor + 'static> ExecutionBuilder<'a, T, A> {
    /// Sets an explicit root segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_root_id(mut self, root_id: impl Into<String>) -> Self {
        self.options.root_name = RootNameSpec::Explicit(root_id.into());
        self
    }

    /// Sets a root segment derived from `label` and `key` (last call wins with [`Self::with_root_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        mut self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        self.options.root_name = RootNameSpec::IntentKey {
            label: label.into(),
            compact_id: key.compact_id(self.action.version()),
        };
        self
    }

    /// Sets an absolute scheduled start timestamp in UTC unix milliseconds
    /// (last call wins with [`Self::with_delay_ms`]).
    #[must_use]
    pub const fn with_start_at(mut self, start_at_ms: u64) -> Self {
        self.options.start_at = StartAtSpec::AbsoluteMs(start_at_ms);
        self
    }

    /// Sets a relative start delay in milliseconds from the injected clock
    /// (last call wins with [`Self::with_start_at`]).
    #[must_use]
    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.options.start_at = StartAtSpec::DelayMs(delay_ms);
        self
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub const fn with_deadline_ms(mut self, duration_ms: u64) -> Self {
        self.options.deadline = DeadlineSpec::RelativeMs(duration_ms);
        self
    }

    /// Sets an absolute deadline in Coordinated Universal Time (UTC) unix milliseconds
    /// (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub const fn with_deadline_at(mut self, epoch_ms: u64) -> Self {
        self.options.deadline = DeadlineSpec::AbsoluteMs(epoch_ms);
        self
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.metadata.insert(key.into(), value.into());
        self
    }

    /// Attaches an initial [`PromiseDocument`] to the promise.
    #[must_use]
    pub fn with_document(mut self, document: PromiseDocument) -> Self {
        self.options.document = document;
        self
    }

    /// Attaches a [`RetryPolicy`] when scheduling as a remote task.
    #[must_use]
    pub const fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.options.retry_policy = Some(policy);
        self
    }

    /// Attaches a [`QuarantinePolicy`] override to the promise or scheduled task.
    #[must_use]
    pub const fn with_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.options.quarantine_policy = Some(policy);
        self
    }

    /// Attaches a flat `ancestry_group_id` to the promise or scheduled task.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.options.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Parks the scheduled task until an external trigger arrives or an optional `start_at` elapses.
    #[must_use]
    pub const fn await_external_trigger(mut self) -> Self {
        self.options.awaiting_trigger = true;
        self
    }

    /// Sets an optional dot-delimited action scope on the promise or task.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.options.scope = Some(scope.into());
        self
    }

    /// Overrides the execution target for this individual creation call only.
    #[must_use]
    pub const fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.options.execution_target = Some(target);
        self
    }

    /// Resolves the effective [`ExecutionTarget`] using per-call override, exact rule, longest prefix, then default.
    #[must_use]
    pub fn resolved_execution_target(&self) -> ExecutionTarget {
        self.client
            .routing
            .resolve(self.action.action_name(), self.options.execution_target)
    }

    /// Schedules the action as a task-backed promise without running it locally.
    pub fn schedule(self) -> ClientFuture<'a, TaskHandle<T>> {
        let action_name = self.action.action_name().to_owned();
        let version = self.action.version().to_owned();
        schedule_task(self.client, action_name, version, self.options)
    }
}

impl<'a, T: PromiseTransport, A: DurableAction + 'static> ExecutionBuilder<'a, T, A> {
    /// Executes the action locally as a taskless promise and settles its terminal outcome.
    #[allow(clippy::too_many_lines)]
    pub fn execute(self) -> ClientFuture<'a, Promise> {
        let Self {
            client,
            action,
            options,
        } = self;
        Box::pin(async move {
            if options.awaiting_trigger {
                return Err(ErrorTrace::new(ClientError::InvalidConfig(String::from(
                    "await_external_trigger is only supported with .schedule(), not immediate .execute()",
                ))));
            }
            let limits = client.transport.name_limits();
            let promise_name = resolve_root_name(
                options.root_name,
                action.action_name(),
                action.version(),
                &options.payload,
                limits,
            )?;
            let start_at = resolve_start_at(options.start_at, &client.ctx)?;
            let deadline =
                resolve_deadline(options.deadline, start_at, &client.config, &client.ctx)?;
            let create_req = CreatePromiseRequest {
                unique_name: promise_name.as_str().to_owned(),
                root_scope: promise_name.root_name().to_owned(),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: action.action_name().to_owned(),
                version: Some(action.version().to_owned()),
                data: options.payload.clone(),
                metadata: options.metadata,
                start_at,
                deadline: Some(deadline),
                document: options.document,
                quarantine_policy: options.quarantine_policy,
                ancestry_group_id: options.ancestry_group_id,
                awaiting_trigger: false,
                scope: options.scope,
            };
            let signed_create = sign_request(client.signer.as_ref(), create_req)?;
            let outcome = client
                .transport
                .create_promise(signed_create)
                .await
                .map_err(map_store_err)?;

            match outcome {
                CreateOutcome::Created { promise, .. } => {
                    if promise.status != PromiseStatus::Pending {
                        return map_settled_promise(promise);
                    }
                    let promise_id = promise.id;
                    let race_outcome = RaceSettledAndRun {
                        wait_settled: client.transport.wait_settled(promise_id),
                        action_run: action.run(options.payload),
                    }
                    .await;
                    match race_outcome {
                        RaceOutcome::Settled(res) => {
                            let settled = (*res).map_err(map_store_err)?;
                            map_settled_promise(settled)
                        }
                        RaceOutcome::ActionFinished(action_result) => {
                            let (status, result_payload) = match action_result {
                                Ok(out) => (PromiseStatus::Resolved, Some(out)),
                                Err(err_out) => (PromiseStatus::RejectedFailed, Some(err_out)),
                            };
                            let settle_req = SettlePromiseRequest {
                                promise_id,
                                version: action.version().to_owned(),
                                status,
                                result: result_payload,
                            };
                            let signed_settle = sign_request(client.signer.as_ref(), settle_req)?;
                            match client.transport.settle_promise(signed_settle).await {
                                Ok(settled) => map_settled_promise(settled),
                                Err(PromiseStoreError::AlreadySettled(settled)) => {
                                    map_settled_promise(*settled)
                                }
                                Err(PromiseStoreError::DeadlineExpired) => {
                                    match client.transport.get_by_id(promise_id).await {
                                        Ok(Some(settled)) => map_settled_promise(settled),
                                        _ => Err(map_store_err(PromiseStoreError::DeadlineExpired)),
                                    }
                                }
                                Err(other) => Err(map_store_err(other)),
                            }
                        }
                    }
                }
                CreateOutcome::Existing { promise, .. } => {
                    if promise.status != PromiseStatus::Pending {
                        return map_settled_promise(promise);
                    }
                    let settled = client
                        .transport
                        .wait_settled(promise.id)
                        .await
                        .map_err(map_store_err)?;
                    map_settled_promise(settled)
                }
            }
        })
    }
}

/// Builder for scheduling a remote task without a local [`DurableAction`].
///
/// Exposes [`Self::schedule`] only and does not expose local execution.
pub struct RemoteScheduleBuilder<'a, T: PromiseTransport> {
    client: &'a DurableTaskClient<T>,
    action_name: String,
    version: String,
    options: BuilderOptions,
}

impl<'a, T: PromiseTransport> RemoteScheduleBuilder<'a, T> {
    /// Sets an explicit root segment identifier (last call wins with [`Self::with_intent_key`]).
    #[must_use]
    pub fn with_root_id(mut self, root_id: impl Into<String>) -> Self {
        self.options.root_name = RootNameSpec::Explicit(root_id.into());
        self
    }

    /// Sets a root segment derived from `label` and `key` (last call wins with [`Self::with_root_id`]).
    #[must_use]
    pub fn with_intent_key<K: IntentKey + ?Sized>(
        mut self,
        label: impl Into<String>,
        key: &K,
    ) -> Self {
        self.options.root_name = RootNameSpec::IntentKey {
            label: label.into(),
            compact_id: key.compact_id(&self.version),
        };
        self
    }

    /// Sets an absolute scheduled start timestamp in UTC unix milliseconds
    /// (last call wins with [`Self::with_delay_ms`]).
    #[must_use]
    pub const fn with_start_at(mut self, start_at_ms: u64) -> Self {
        self.options.start_at = StartAtSpec::AbsoluteMs(start_at_ms);
        self
    }

    /// Sets a relative start delay in milliseconds from the injected clock
    /// (last call wins with [`Self::with_start_at`]).
    #[must_use]
    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.options.start_at = StartAtSpec::DelayMs(delay_ms);
        self
    }

    /// Sets a relative deadline duration in milliseconds (last call wins with [`Self::with_deadline_at`]).
    #[must_use]
    pub const fn with_deadline_ms(mut self, duration_ms: u64) -> Self {
        self.options.deadline = DeadlineSpec::RelativeMs(duration_ms);
        self
    }

    /// Sets an absolute deadline in UTC unix milliseconds (last call wins with [`Self::with_deadline_ms`]).
    #[must_use]
    pub const fn with_deadline_at(mut self, epoch_ms: u64) -> Self {
        self.options.deadline = DeadlineSpec::AbsoluteMs(epoch_ms);
        self
    }

    /// Inserts a metadata key-value entry (last call wins for duplicate keys).
    #[must_use]
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.metadata.insert(key.into(), value.into());
        self
    }

    /// Attaches an initial [`PromiseDocument`] to the scheduled promise.
    #[must_use]
    pub fn with_document(mut self, document: PromiseDocument) -> Self {
        self.options.document = document;
        self
    }

    /// Attaches a [`RetryPolicy`] to the scheduled task.
    #[must_use]
    pub const fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.options.retry_policy = Some(policy);
        self
    }

    /// Attaches a [`QuarantinePolicy`] override to the scheduled task.
    #[must_use]
    pub const fn with_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self {
        self.options.quarantine_policy = Some(policy);
        self
    }

    /// Attaches a flat `ancestry_group_id` to the scheduled task.
    #[must_use]
    pub fn with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self {
        self.options.ancestry_group_id = Some(group_id.into());
        self
    }

    /// Parks the scheduled task until an external trigger arrives or an optional `start_at` elapses.
    #[must_use]
    pub const fn await_external_trigger(mut self) -> Self {
        self.options.awaiting_trigger = true;
        self
    }

    /// Sets an optional dot-delimited action scope on the scheduled task.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.options.scope = Some(scope.into());
        self
    }

    /// Overrides the execution target for this individual creation call only.
    #[must_use]
    pub const fn with_execution(mut self, target: ExecutionTarget) -> Self {
        self.options.execution_target = Some(target);
        self
    }

    /// Resolves the effective [`ExecutionTarget`] using per-call override, exact rule, longest prefix, then default.
    #[must_use]
    pub fn resolved_execution_target(&self) -> ExecutionTarget {
        self.client
            .routing
            .resolve(&self.action_name, self.options.execution_target)
    }

    /// Schedules the remote task and returns a [`TaskHandle`].
    pub fn schedule(self) -> ClientFuture<'a, TaskHandle<T>> {
        schedule_task(self.client, self.action_name, self.version, self.options)
    }
}

/// Handle to a scheduled task-backed promise returned by `.schedule()`.
pub struct TaskHandle<T: PromiseTransport> {
    outcome: CreateOutcome,
    transport: Arc<T>,
    signer: Arc<dyn ActorSigner>,
}

impl<T: PromiseTransport> core::fmt::Debug for TaskHandle<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TaskHandle")
            .field("outcome", &self.outcome)
            .finish_non_exhaustive()
    }
}

impl<T: PromiseTransport> TaskHandle<T> {
    /// Returns `true` when scheduling created a new promise and task.
    #[must_use]
    pub const fn is_created(&self) -> bool {
        self.outcome.is_created()
    }

    /// Returns `true` when scheduling matched an existing promise and task.
    #[must_use]
    pub const fn is_existing(&self) -> bool {
        self.outcome.is_existing()
    }

    /// Returns a summary [`PromiseHandle`] for the initial promise snapshot.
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

    /// Returns the deterministic [`PromiseId`].
    #[must_use]
    pub const fn id(&self) -> PromiseId {
        self.outcome.id()
    }

    /// Returns the optional linked [`TaskId`].
    #[must_use]
    pub fn task_id(&self) -> Option<TaskId> {
        self.outcome.task_id()
    }

    /// Waits until the scheduled promise settles and maps terminal states to `Ok` or typed `Err`.
    pub fn wait(&self) -> ClientFuture<'_, Promise> {
        let id = self.id();
        Box::pin(async move {
            let settled = self
                .transport
                .wait_settled(id)
                .await
                .map_err(map_store_err)?;
            map_settled_promise(settled)
        })
    }

    /// Fetches the latest [`Promise`] state through the transport.
    pub fn refresh(&self) -> ClientFuture<'_, Promise> {
        let id = self.id();
        Box::pin(async move {
            let found = self.transport.get_by_id(id).await.map_err(map_store_err)?;
            found.ok_or_else(|| map_store_err(PromiseStoreError::NotFound))
        })
    }

    /// Signs and sends a cancellation request for this promise.
    pub fn cancel(&self, result: Option<PromisePayload>) -> ClientFuture<'_, Promise> {
        let id = self.id();
        Box::pin(async move {
            let req = CancelPromiseRequest {
                promise_id: id,
                fence: None,
                result,
            };
            let signed = sign_request(self.signer.as_ref(), req)?;
            self.transport.cancel(signed).await.map_err(map_store_err)
        })
    }
}

impl<T: PromiseTransport + 'static> TaskHandle<T> {
    /// Consumes this handle and returns an owned future resolving when the promise settles.
    pub fn into_future(self) -> ClientFuture<'static, Promise> {
        let id = self.id();
        let transport = self.transport;
        Box::pin(async move {
            let settled = transport.wait_settled(id).await.map_err(map_store_err)?;
            map_settled_promise(settled)
        })
    }
}
