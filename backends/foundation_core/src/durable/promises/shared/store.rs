//! Runtime-neutral async storage trait for durable promises and tasks.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::NameLimits;
use crate::durable::promises::shared::types::{
    AncestrySnapshot, AuditDeleteFilter, AuditEventPage, AuditEventQuery, AuditStreamFilter,
    CancelPromiseRequest, ClearQuarantineRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeadLetterPage,
    DeadLetterQuery, DeleteScheduleRequest, LockTaskRequest, OperationalMetrics,
    OperationalMetricsQuery, PauseScheduleRequest, Promise, PromiseId, PromisePage,
    PromiseStreamFilter, QuarantineListQuery, QuarantinePage, QuarantineRecord, ReleaseLockRequest,
    RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId, ScheduleListQuery,
    SchedulePage, SettlePromiseRequest, SettleTaskRequest, SignedRequest, TickSchedulesReport,
    TriggerOutcome, TriggerPromiseRequest, UpdateDocumentRequest,
};
use core::future::Future;
use core::pin::Pin;

/// Boxed future returned by [`PromiseStore`] operations.
pub type PromiseFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, PromiseStoreError>> + Send + 'a>>;

/// Async persistence and state-transition boundary for durable promises and tasks.
pub trait PromiseStore: Send + Sync {
    /// Returns this backend's immutable [`NameLimits`] by value.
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

    /// Waits until the promise identified by `id` reaches a terminal status.
    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise>;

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

    /// Evaluates due active schedules under one write lock and returns fired runs plus `next_wake_at`.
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

    /// Lists one bounded page of promises matching `filter` in `(created_at ASC, id ASC)` order.
    fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> PromiseFuture<'_, PromisePage>;

    /// Lists one bounded page of audit events matching `filter` with `seq > after_seq` in `seq ASC` order.
    fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> PromiseFuture<'_, AuditEventPage>;

    /// Deletes audit log entries matching `filter` and returns the number of deleted rows.
    fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> PromiseFuture<'_, u64>;
}
