//! Runtime-neutral durable promises and tasks core.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! It compiles under `--no-default-features --features std`.

pub mod client;
pub mod error;
pub mod memory;
pub mod naming;
pub mod routing;
pub mod scope;
pub mod store;
pub mod types;
pub mod worker;

pub use client::{
    ActionFuture, ClientConfig, ClientError, ClientFuture, DurableAction, DurableTaskClient,
    ExecutionBuilder, LocalStoreTransport, PromiseTransport, RemoteScheduleBuilder, TaskHandle,
};
pub use error::PromiseStoreError;
pub use foundation_compact::cron::{
    CalendarDate, DateRange, HolidayCalendar, HolidayPolicy, HolidayRule, ObservedRule, Weekday,
};
pub use foundation_storage::cas::{CasDigest, CasDocumentRef};
pub use memory::MemoryPromiseStore;
pub use naming::{CompactId, IntentKey, NameLimits, NameSegment, PromiseName, TaskName};
pub use routing::{
    ActionDescriptor, ActionRoutingTable, ExecutionTarget, NamedAction, ReadOnlyRoutingTable,
    RoutingRulesSnapshot,
};
pub use scope::{
    is_scope_equal_or_narrower, normalize_and_validate_action_scope, scope_matches_filter,
    DEFAULT_MAX_SCOPE_BYTES,
};
pub use store::{PromiseFuture, PromiseStore};
pub use types::{
    decode_quarantine_cursor, decode_stored_document, encode_quarantine_cursor,
    normalize_ancestry_group_id, validate_and_normalize_document, ActionFailureCount,
    AncestrySnapshot, ApprovalDecision, ApprovalRequest, ApprovalStatus, AuditDeleteFilter,
    AuditEntryId, AuditEventPage, AuditEventQuery, AuditEventType, AuditPage, AuditStreamFilter,
    BackoffStrategy, CancelPromiseRequest, CanonicalSigningPayload, ClearQuarantineRequest,
    ConsumeApprovalRequest, CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome,
    CreateScheduleRequest, CreateTaskRequest, DeadLetterPage, DeadLetterQuery,
    DeleteScheduleRequest, DocumentMetadata, GuardAuditEntry, GuardAuditStatus, IntoTaskFailure,
    LockTaskRequest, MetricsTimeFilter, MisfirePolicy, NoopQuarantineAlertSink, NormalizedDocument,
    OperationalMetrics, OperationalMetricsQuery, OverlapPolicy, PauseScheduleRequest, Promise,
    PromiseAuditEvent, PromiseConfig, PromiseDocument, PromiseHandle, PromiseId, PromisePage,
    PromisePayload, PromiseStatus, PromiseStreamFilter, QuarantineAlert, QuarantineAlertKind,
    QuarantineAlertSink, QuarantineListQuery, QuarantinePage, QuarantinePolicy, QuarantineRecord,
    QuarantineStatus, ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, RetryPolicy,
    RetryableError, Schedule, ScheduleId, ScheduleListQuery, SchedulePage, ScheduleStatus,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task, TaskFailure, TaskId, TaskStatus,
    TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest, TriggerTarget,
    UpdateDocumentRequest,
};
pub use worker::{
    ActionRegistry, ChildExecutionBuilder, ChildHandle, ChildScheduleBuilder, ChildTaskBuilder,
    DurableTask, DurableWorker, DurableWorkerBuilder, InlineTaskExecutor, RunningWorker,
    TaskContext, TaskExecutor, TaskFailureRunFuture, TaskRunFuture, WorkerConfig, WorkerError,
    WorkerFuture, WorkerResult,
};
