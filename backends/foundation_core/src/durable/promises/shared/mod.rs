//! Runtime-neutral durable promises and tasks core.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! It compiles under `--no-default-features --features std`.

pub mod client;
pub mod error;
pub mod memory;
pub mod naming;
pub mod store;
pub mod types;
pub mod worker;

pub use client::{
    ActionFuture, ClientConfig, ClientError, ClientFuture, DurableAction, DurableTaskClient,
    ExecutionBuilder, LocalStoreTransport, PromiseTransport, RemoteScheduleBuilder, TaskHandle,
};
pub use error::PromiseStoreError;
pub use memory::MemoryPromiseStore;
pub use naming::{CompactId, IntentKey, NameLimits, NameSegment, PromiseName, TaskName};
pub use store::{PromiseFuture, PromiseStore};
pub use types::{
    decode_stored_document, validate_and_normalize_document, AuditEventPage, AuditEventQuery,
    AuditEventType, CancelPromiseRequest, CanonicalSigningPayload, CreateOutcome,
    CreatePromiseRequest, CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest,
    DeleteScheduleRequest, DocumentMetadata, LockTaskRequest, MisfirePolicy, NormalizedDocument,
    OverlapPolicy, PauseScheduleRequest, Promise, PromiseAuditEvent, PromiseConfig,
    PromiseDocument, PromiseHandle, PromiseId, PromisePayload, PromiseStatus, ReleaseLockRequest,
    RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId, ScheduleListQuery,
    SchedulePage, ScheduleStatus, SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task,
    TaskId, TaskStatus, TickSchedulesReport, UpdateDocumentRequest,
};
pub use worker::{
    ActionRegistry, ChildExecutionBuilder, ChildHandle, ChildScheduleBuilder, ChildTaskBuilder,
    DurableTask, DurableWorker, DurableWorkerBuilder, InlineTaskExecutor, RunningWorker,
    TaskContext, TaskExecutor, TaskRunFuture, WorkerConfig, WorkerError, WorkerFuture,
    WorkerResult,
};
