// Tests build simulated clocks and signers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "valtron", feature = "test-clock"))]

//! Executable specification for Story 4 Feature 01:
//! Task authoring, `TaskContext`, and version-locked worker dispatch.
//!
//! Covers all 13 scenarios from `01-durable-task-and-worker.md` against
//! `#[valtron::durable_task]`, [`ActionRegistry`], [`TaskContext`], and [`DurableWorker`].

#[path = "../infra/mod.rs"]
mod infra;

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use ewe_specs::{AliasGenerator, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    ActionRegistry, CancelPromiseRequest, ClientConfig, CreatePromiseRequest, DocumentMetadata,
    DurableTask, DurableTaskClient, DurableWorker, LocalStoreTransport, MemoryPromiseStore,
    NameLimits, NameSegment, Promise, PromiseConfig, PromiseDocument, PromiseId, PromiseName,
    PromisePayload, PromiseStatus, PromiseStore, PromiseTransport, SignedRequest, TaskContext,
    TaskExecutor, TaskRunFuture, TaskStatus, WorkerConfig, WorkerError, WorkerFuture,
};
use foundation_core::durable::promises::valtron::ValtronTaskExecutor;
use foundation_core::valtron::{self, execute, valtron_test, StreamIteratorExt};
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

/// Test harness wiring [`PromiseFixture`], [`MemoryPromiseStore`], [`DurableTaskClient`], and worker helpers.
struct WorkerTestEnv {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
    transport: Arc<LocalStoreTransport<MemoryPromiseStore>>,
    client: DurableTaskClient<LocalStoreTransport<MemoryPromiseStore>>,
    aliases: CachedAlias<SysRng>,
}

impl WorkerTestEnv {
    fn new() -> Self {
        let fixture = PromiseFixture::new();
        let store = Arc::new(MemoryPromiseStore::new(
            &fixture.ctx,
            fixture.verifier.clone(),
            PromiseConfig::default(),
        ));
        let transport = Arc::new(LocalStoreTransport::new(store.clone()));
        let requester_signer: Arc<dyn ActorSigner> = Arc::new(fixture.requester.clone());
        let client = DurableTaskClient::new(
            transport.clone(),
            requester_signer,
            fixture.ctx.fork(),
            ClientConfig::default(),
        );
        Self {
            fixture,
            store,
            transport,
            client,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
        }
    }

    fn root_alias(&self, key: &str) -> String {
        self.aliases
            .identity(key)
            .name()
            .replace(['.', ':', ' '], "_")
    }

    fn worker(&self, registry: ActionRegistry) -> DurableWorker {
        let transport: Arc<dyn PromiseTransport> = self.transport.clone();
        let signer: Arc<dyn ActorSigner> = Arc::new(self.fixture.worker_a.clone());
        DurableWorker::new(
            transport,
            signer,
            self.fixture.ctx.fork(),
            registry,
            WorkerConfig::default(),
        )
    }

    fn sign_requester<T: foundation_core::durable::promises::shared::CanonicalSigningPayload>(
        &self,
        payload: T,
    ) -> SignedRequest<T> {
        SignedRequest::sign(&self.fixture.requester, payload).expect("sign requester request")
    }
}

fn inline_doc(blob: &[u8], content_type: &str) -> PromiseDocument {
    PromiseDocument::Inline {
        blob: blob.to_vec(),
        metadata: DocumentMetadata {
            content_type: content_type.to_owned(),
            byte_length: u64::try_from(blob.len()).unwrap_or(u64::MAX),
            content_hash: None,
            storage_uri: None,
            attributes: BTreeMap::new(),
        },
    }
}

fn payload_text(payload: &PromisePayload) -> &str {
    match payload {
        PromisePayload::Text { value, .. } => value.as_str(),
        _ => "empty",
    }
}

fn assert_invalid_config(err: &ErrorTrace<WorkerError>, context: &str) {
    assert!(
        matches!(err.current_context(), WorkerError::InvalidConfig(_)),
        "{context}: expected WorkerError::InvalidConfig, got {:?}",
        err.current_context()
    );
}

// -----------------------------------------------------------------------------
// Macro-annotated durable tasks used by the scenarios below
// -----------------------------------------------------------------------------

#[allow(clippy::unused_async)]
#[valtron::durable_task]
async fn process_order(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!(
        "processed:{}:{text}",
        ctx.action_name()
    )))
}

#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "charge_card", version = "2.1.0")]
async fn charge_handler(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("charged-v2.1:{text}")))
}

#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "charge_card", version = "1.0.0")]
async fn charge_v1(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Ok(PromisePayload::text("charged-v1.0"))
}

#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "charge_card", version = "2.0.0")]
async fn charge_v2(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Ok(PromisePayload::text("charged-v2.0"))
}

#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "failing_job", version = "1.0.0")]
async fn failing_job(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Err(PromisePayload::text("card-declined"))
}

#[valtron::durable_task(name = "lease_and_doc_job", version = "1.0.0")]
async fn lease_and_doc_job(
    ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let renewed = ctx
        .renew_lease(60_000)
        .await
        .map_err(|err| PromisePayload::text(format!("renew_lease failed: {err}")))?;
    assert_eq!(
        renewed.task.as_ref().expect("task present").fence,
        ctx.fence()
    );

    let first_doc = inline_doc(b"{\"step\":1}", "application/json");
    let after_first = ctx
        .update_document(first_doc)
        .await
        .map_err(|err| PromisePayload::text(format!("first update_document failed: {err}")))?;
    assert_eq!(after_first.document_version, 1);
    assert_eq!(ctx.document_version(), 1);

    let second_doc = inline_doc(b"{\"step\":2}", "application/json");
    let after_second = ctx
        .update_document(second_doc)
        .await
        .map_err(|err| PromisePayload::text(format!("second update_document failed: {err}")))?;
    assert_eq!(after_second.document_version, 2);
    assert_eq!(ctx.document_version(), 2);

    Ok(PromisePayload::text("lease-and-doc-complete"))
}

#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "valtron_driven_job", version = "1.0.0")]
async fn valtron_driven_job(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("valtron-ok:{text}")))
}

/// Snapshot of [`TaskContext`] fields observed inside a running handler.
#[derive(Debug, Clone)]
struct ObservedContext {
    promise_id: PromiseId,
    promise_name: String,
    root_scope: String,
    action_name: String,
    version: String,
    fence: u64,
    document_version: u64,
    wall_now_non_zero_or_readable: bool,
}

/// Task that captures its [`TaskContext`] metadata into a shared slot.
struct InspectingTask {
    observed: Arc<Mutex<Option<ObservedContext>>>,
}

impl DurableTask for InspectingTask {
    fn action_name(&self) -> &'static str {
        "process_order"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let observed = self.observed.clone();
        Box::pin(async move {
            let _ = ctx.ctx().clock().wall_now();
            let snapshot = ObservedContext {
                promise_id: ctx.promise_id(),
                promise_name: ctx.promise_name().as_str().to_owned(),
                root_scope: ctx.root_scope().to_owned(),
                action_name: ctx.action_name().to_owned(),
                version: ctx.version().to_owned(),
                fence: ctx.fence(),
                document_version: ctx.document_version(),
                wall_now_non_zero_or_readable: true,
            };
            *observed.lock().expect("lock observed") = Some(snapshot);
            let input = payload_text(&payload);
            Ok(PromisePayload::text(format!("done:{input}")))
        })
    }
}

/// Task that calls `ctx.renew_lease(0)` and records the returned error.
struct ZeroLeaseCheckTask {
    recorded_error: Arc<Mutex<Option<ErrorTrace<WorkerError>>>>,
}

impl DurableTask for ZeroLeaseCheckTask {
    fn action_name(&self) -> &'static str {
        "check_zero_lease"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        let recorded_error = self.recorded_error.clone();
        Box::pin(async move {
            let err = ctx
                .renew_lease(0)
                .await
                .expect_err("renew_lease(0) must fail with InvalidConfig");
            *recorded_error.lock().expect("lock recorded_error") = Some(err);
            Ok(PromisePayload::text("checked"))
        })
    }
}

/// Future that never completes and records when it is dropped.
struct PendingForeverTaskFuture {
    started: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
}

impl Future for PendingForeverTaskFuture {
    type Output = Result<PromisePayload, PromisePayload>;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.started.store(true, Ordering::SeqCst);
        Poll::Pending
    }
}

impl Drop for PendingForeverTaskFuture {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

/// Durable task whose future stays pending until cancelled and dropped.
struct PendingForeverDurableTask {
    started: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
}

impl DurableTask for PendingForeverDurableTask {
    fn action_name(&self) -> &'static str {
        "hang_forever"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, _ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(PendingForeverTaskFuture {
            started: self.started.clone(),
            dropped: self.dropped.clone(),
        })
    }
}

// -----------------------------------------------------------------------------
// Rule 1: #[valtron::durable_task] emits a same-named braced DurableTask struct
// with optional name and version (Scenarios 1..=2)
// -----------------------------------------------------------------------------

#[valtron_test]
async fn default_durable_task_uses_function_name_and_version_0_0_1_while_keeping_function_callable()
{
    let env = WorkerTestEnv::new();

    assert_eq!(process_order::ACTION_NAME, "process_order");
    assert_eq!(process_order::VERSION, "0.0.1");

    let task = process_order::new();
    assert_eq!(task.action_name(), "process_order");
    assert_eq!(task.version(), "0.0.1");

    let mut registry = ActionRegistry::new();
    registry
        .register::<process_order>()
        .expect("registering default durable task must succeed");
    let found = registry
        .lookup("process_order", "0.0.1")
        .expect("registered task must be found");
    assert_eq!(found.action_name(), "process_order");
    assert_eq!(found.version(), "0.0.1");

    // Calling the annotated async fn directly still compiles and runs.
    let limits = NameLimits::in_memory_default();
    let root = env.root_alias("direct_call");
    let segment = NameSegment::parse(&root, limits).expect("valid root segment");
    let promise_name = PromiseName::root(segment, limits).expect("valid root promise name");
    let transport: Arc<dyn PromiseTransport> = env.transport.clone();
    let signer: Arc<dyn ActorSigner> = Arc::new(env.fixture.worker_a.clone());
    let ctx = TaskContext::new(
        env.fixture.ctx.fork(),
        PromiseId::from_unique_name(promise_name.as_str()),
        promise_name.clone(),
        promise_name.root_name().to_owned(),
        "process_order".to_owned(),
        "0.0.1".to_owned(),
        1,
        0,
        transport,
        signer,
    );

    let direct_out = process_order(ctx, PromisePayload::text("direct"))
        .await
        .expect("direct async fn call must succeed");
    assert_eq!(
        direct_out,
        PromisePayload::text("processed:process_order:direct")
    );
}

#[valtron_test]
async fn durable_task_with_name_and_version_overrides_both_attributes() {
    let env = WorkerTestEnv::new();

    assert_eq!(charge_handler::ACTION_NAME, "charge_card");
    assert_eq!(charge_handler::VERSION, "2.1.0");

    let task = charge_handler::new();
    assert_eq!(task.action_name(), "charge_card");
    assert_eq!(task.version(), "2.1.0");

    let mut registry = ActionRegistry::new();
    registry
        .register::<charge_handler>()
        .expect("registering overridden durable task must succeed");

    let root = env.root_alias("override_schedule");
    let handle = env
        .client
        .task::<charge_handler>(PromisePayload::text("4242"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("task::<charge_handler>().schedule() must succeed");

    assert_eq!(handle.initial_promise().action_name, "charge_card");
    assert_eq!(handle.initial_promise().version, "2.1.0");
}

// -----------------------------------------------------------------------------
// Rule 2: ActionRegistry and DurableWorker enforce version locking before
// claiming tasks (Scenarios 3..=7)
// -----------------------------------------------------------------------------

#[valtron_test]
async fn registering_duplicate_action_name_and_version_fails_with_duplicate_registration() {
    let mut registry = ActionRegistry::new();
    registry
        .register::<charge_v1>()
        .expect("first registration must succeed");

    let err = registry
        .register::<charge_v1>()
        .expect_err("duplicate registration must fail");

    match err.current_context() {
        WorkerError::DuplicateRegistration {
            action_name,
            version,
        } => {
            assert_eq!(action_name, "charge_card");
            assert_eq!(version, "1.0.0");
        }
        other => panic!("expected WorkerError::DuplicateRegistration, got {other:?}"),
    }
}

#[valtron_test]
async fn registering_two_versions_of_the_same_action_succeeds_independently() {
    let env = WorkerTestEnv::new();
    let mut registry = ActionRegistry::new();
    registry
        .register::<charge_v1>()
        .expect("register v1.0.0 must succeed");
    registry
        .register::<charge_v2>()
        .expect("register v2.0.0 must succeed");

    let worker = env.worker(registry);

    let root_v1 = env.root_alias("two_versions_v1");
    let root_v2 = env.root_alias("two_versions_v2");
    let h1 = env
        .client
        .task::<charge_v1>(PromisePayload::text("pay-1"))
        .with_root_id(&root_v1)
        .schedule()
        .await
        .expect("schedule v1");
    let h2 = env
        .client
        .task::<charge_v2>(PromisePayload::text("pay-2"))
        .with_root_id(&root_v2)
        .schedule()
        .await
        .expect("schedule v2");

    let settled_v1 = worker
        .dispatch_promise(h1.id())
        .await
        .expect("dispatch v1 must resolve");
    let settled_v2 = worker
        .dispatch_promise(h2.id())
        .await
        .expect("dispatch v2 must resolve");

    assert_eq!(settled_v1.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_v1.result,
        Some(PromisePayload::text("charged-v1.0"))
    );
    assert_eq!(settled_v2.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_v2.result,
        Some(PromisePayload::text("charged-v2.0"))
    );
}

#[valtron_test]
async fn dispatching_mismatched_version_fails_with_version_mismatch_without_locking() {
    let env = WorkerTestEnv::new();
    let mut registry = ActionRegistry::new();
    registry
        .register::<charge_v1>()
        .expect("register v1.0.0 only");
    let worker = env.worker(registry);

    let root = env.root_alias("version_mismatch");
    let handle = env
        .client
        .create_remote("charge_card", "2.0.0", PromisePayload::text("pay"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule v2.0.0 task");

    let err = worker
        .dispatch_promise(handle.id())
        .await
        .expect_err("dispatching mismatched version must fail");

    match err.current_context() {
        WorkerError::VersionMismatch {
            action_name,
            requested_version,
            registered_versions,
        } => {
            assert_eq!(action_name, "charge_card");
            assert_eq!(requested_version, "2.0.0");
            assert_eq!(registered_versions, &vec![String::from("1.0.0")]);
        }
        other => panic!("expected WorkerError::VersionMismatch, got {other:?}"),
    }

    let stored = env
        .store
        .get_by_id(handle.id())
        .await
        .expect("store get_by_id")
        .expect("promise must exist");
    assert_eq!(stored.status, PromiseStatus::Pending);
    let task = stored.task.as_ref().expect("task must exist");
    assert_eq!(task.status, TaskStatus::Pending);
    assert!(task.locked_by.is_none());
    assert_eq!(task.fence, 0);
}

#[valtron_test]
async fn dispatching_unregistered_action_fails_with_action_not_registered_without_locking() {
    let env = WorkerTestEnv::new();
    let worker = env.worker(ActionRegistry::new());

    let root = env.root_alias("unregistered_action");
    let handle = env
        .client
        .create_remote("unknown_action", "1.0.0", PromisePayload::text("payload"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule unknown_action task");

    let err = worker
        .dispatch_promise(handle.id())
        .await
        .expect_err("dispatching unregistered action must fail");

    match err.current_context() {
        WorkerError::ActionNotRegistered {
            action_name,
            version,
        } => {
            assert_eq!(action_name, "unknown_action");
            assert_eq!(version, "1.0.0");
        }
        other => panic!("expected WorkerError::ActionNotRegistered, got {other:?}"),
    }

    let stored = env
        .store
        .get_by_id(handle.id())
        .await
        .expect("store get_by_id")
        .expect("promise must exist");
    assert_eq!(stored.status, PromiseStatus::Pending);
    let task = stored.task.as_ref().expect("task must exist");
    assert_eq!(task.status, TaskStatus::Pending);
    assert!(task.locked_by.is_none());
    assert_eq!(task.fence, 0);
}

#[valtron_test]
async fn dispatching_missing_or_taskless_promise_fails_with_not_found_or_missing_task() {
    let env = WorkerTestEnv::new();
    let worker = env.worker(ActionRegistry::new());

    // 1. Unknown PromiseId -> NotFound.
    let unknown_id = PromiseId::from_unique_name("never-created-promise");
    let not_found_err = worker
        .dispatch_promise(unknown_id)
        .await
        .expect_err("unknown PromiseId must fail");
    match not_found_err.current_context() {
        WorkerError::NotFound(id) => assert_eq!(*id, unknown_id),
        other => panic!("expected WorkerError::NotFound, got {other:?}"),
    }

    // 2. Taskless Pending promise -> MissingTask.
    let root = env.root_alias("taskless_promise");
    let created = env
        .store
        .create_promise(env.sign_requester(CreatePromiseRequest {
            unique_name: root.clone(),
            root_scope: root,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "local_only".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::text("data"),
            metadata: BTreeMap::new(),
            deadline: Some(env.fixture.now_ms() + 60_000),
            document: PromiseDocument::None,
        }))
        .await
        .expect("create taskless promise")
        .into_promise();

    let missing_task_err = worker
        .dispatch_promise(created.id)
        .await
        .expect_err("taskless promise must fail");
    match missing_task_err.current_context() {
        WorkerError::MissingTask(id) => assert_eq!(*id, created.id),
        other => panic!("expected WorkerError::MissingTask, got {other:?}"),
    }
}

// -----------------------------------------------------------------------------
// Rule 3: DurableWorker locks, injects TaskContext, runs the handler, and
// settles atomically (Scenarios 8..=13)
// -----------------------------------------------------------------------------

#[valtron_test]
async fn dispatching_matching_task_locks_runs_handler_with_task_context_and_returns_ok_resolved() {
    let env = WorkerTestEnv::new();
    let observed = Arc::new(Mutex::new(None));
    let mut registry = ActionRegistry::new();
    registry
        .register_instance(InspectingTask {
            observed: observed.clone(),
        })
        .expect("register inspecting task");
    let worker = env.worker(registry);

    let root = env.root_alias("matching_dispatch");
    let handle = env
        .client
        .create_remote("process_order", "1.0.0", PromisePayload::text("order-99"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule matching task");

    let settled = worker
        .dispatch_promise(handle.id())
        .await
        .expect("dispatch matching task must resolve");

    assert_eq!(settled.status, PromiseStatus::Resolved);
    assert_eq!(settled.result, Some(PromisePayload::text("done:order-99")));
    assert_eq!(
        settled.task.as_ref().expect("task present").status,
        TaskStatus::Fulfilled
    );

    let snapshot = observed
        .lock()
        .expect("lock observed")
        .clone()
        .expect("handler must have run");
    assert_eq!(snapshot.promise_id, handle.id());
    assert_eq!(snapshot.promise_name, handle.initial_promise().unique_name);
    assert_eq!(snapshot.root_scope, handle.initial_promise().root_scope);
    assert_eq!(snapshot.action_name, "process_order");
    assert_eq!(snapshot.version, "1.0.0");
    assert_eq!(snapshot.fence, 1);
    assert_eq!(snapshot.document_version, 0);
    assert!(snapshot.wall_now_non_zero_or_readable);
}

#[valtron_test]
async fn handler_returning_err_settles_failed_and_returns_err_worker_error_failed() {
    let env = WorkerTestEnv::new();
    let mut registry = ActionRegistry::new();
    registry
        .register::<failing_job>()
        .expect("register failing_job");
    let worker = env.worker(registry);

    let root = env.root_alias("failing_dispatch");
    let handle = env
        .client
        .task::<failing_job>(PromisePayload::text("bad-card"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule failing_job");

    let err = worker
        .dispatch_promise(handle.id())
        .await
        .expect_err("handler returning Err must return Err(WorkerError::Failed)");

    match err.current_context() {
        WorkerError::Failed(settled) => {
            assert_eq!(settled.id, handle.id());
            assert_eq!(settled.status, PromiseStatus::RejectedFailed);
            assert_eq!(settled.result, Some(PromisePayload::text("card-declined")));
            assert_eq!(
                settled.task.as_ref().expect("task present").status,
                TaskStatus::Failed
            );
        }
        other => panic!("expected WorkerError::Failed, got {other:?}"),
    }
}

#[valtron_test]
async fn handler_renew_lease_and_update_document_use_active_fence_and_synced_document_version() {
    let env = WorkerTestEnv::new();
    let mut registry = ActionRegistry::new();
    registry
        .register::<lease_and_doc_job>()
        .expect("register lease_and_doc_job");
    let worker = env.worker(registry);

    let root = env.root_alias("lease_and_doc");
    let handle = env
        .client
        .task::<lease_and_doc_job>(PromisePayload::empty())
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule lease_and_doc_job");

    let settled = worker
        .dispatch_promise(handle.id())
        .await
        .expect("dispatch lease_and_doc_job must resolve");

    assert_eq!(settled.status, PromiseStatus::Resolved);
    assert_eq!(
        settled.result,
        Some(PromisePayload::text("lease-and-doc-complete"))
    );
    assert_eq!(settled.document_version, 2);
    match &settled.document {
        PromiseDocument::Inline { blob, .. } => assert_eq!(blob, b"{\"step\":2}"),
        other => panic!("expected latest Inline document, got {other:?}"),
    }
}

#[valtron_test]
async fn task_context_renew_lease_zero_and_worker_config_new_zero_fail_with_invalid_config() {
    let config_err = WorkerConfig::new(0).expect_err("WorkerConfig::new(0) must fail");
    assert_invalid_config(&config_err, "WorkerConfig::new(0)");

    let env = WorkerTestEnv::new();
    let recorded_error = Arc::new(Mutex::new(None));
    let mut registry = ActionRegistry::new();
    registry
        .register_instance(ZeroLeaseCheckTask {
            recorded_error: recorded_error.clone(),
        })
        .expect("register ZeroLeaseCheckTask");
    let worker = env.worker(registry);

    let root = env.root_alias("zero_lease_check");
    let handle = env
        .client
        .create_remote("check_zero_lease", "1.0.0", PromisePayload::empty())
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule zero lease check");

    let settled = worker
        .dispatch_promise(handle.id())
        .await
        .expect("dispatch zero lease check must resolve");
    assert_eq!(settled.status, PromiseStatus::Resolved);

    let renew_err = recorded_error
        .lock()
        .expect("lock recorded_error")
        .take()
        .expect("handler must record renew_lease(0) error");
    assert_invalid_config(&renew_err, "TaskContext::renew_lease(0)");
}

#[valtron_test]
async fn cancelling_in_flight_task_drops_handler_immediately_and_returns_worker_error_cancelled() {
    let env = WorkerTestEnv::new();
    let started = Arc::new(AtomicBool::new(false));
    let dropped = Arc::new(AtomicBool::new(false));
    let mut registry = ActionRegistry::new();
    registry
        .register_instance(PendingForeverDurableTask {
            started: started.clone(),
            dropped: dropped.clone(),
        })
        .expect("register PendingForeverDurableTask");
    let worker = env.worker(registry);

    let root = env.root_alias("cancel_in_flight_worker");
    let handle = env
        .client
        .create_remote("hang_forever", "1.0.0", PromisePayload::text("work"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule hang_forever");

    let mut dispatch_fut = worker.dispatch_promise(handle.id());
    assert!(
        futures_lite::future::poll_once(&mut dispatch_fut)
            .await
            .is_none(),
        "in-flight dispatch_promise must stay pending before cancel"
    );
    assert!(
        started.load(Ordering::SeqCst),
        "handler future must have been polled at least once"
    );
    assert!(!dropped.load(Ordering::SeqCst));

    let cancel_payload = PromisePayload::text("requester-cancelled");
    env.store
        .cancel(env.sign_requester(CancelPromiseRequest {
            promise_id: handle.id(),
            fence: None,
            result: Some(cancel_payload.clone()),
        }))
        .await
        .expect("cancel in-flight promise");

    let err = dispatch_fut
        .await
        .expect_err("cancelled dispatch_promise must return Err");
    assert!(
        dropped.load(Ordering::SeqCst),
        "handler future must be dropped immediately on cancel"
    );
    match err.current_context() {
        WorkerError::Cancelled(settled) => {
            assert_eq!(settled.id, handle.id());
            assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
            assert_eq!(settled.result, Some(cancel_payload));
        }
        other => panic!("expected WorkerError::Cancelled, got {other:?}"),
    }
}

#[valtron_test]
async fn dispatching_through_valtron_task_for_drives_completion_via_execute_and_into_ready_future()
{
    let env = WorkerTestEnv::new();
    let mut registry = ActionRegistry::new();
    registry
        .register::<valtron_driven_job>()
        .expect("register valtron_driven_job");
    let worker = env.worker(registry);

    let root = env.root_alias("valtron_task_for");
    let handle = env
        .client
        .task::<valtron_driven_job>(PromisePayload::text("ping"))
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule valtron_driven_job");

    let (dispatch_result, _rest) = execute(worker.task_for(handle.id()), None)
        .expect("schedule worker.task_for on Valtron")
        .into_ready_future()
        .await
        .expect("Valtron task_for must yield a ready result");

    let settled = dispatch_result.expect("Valtron-driven dispatch must resolve");
    assert_eq!(settled.id, handle.id());
    assert_eq!(settled.status, PromiseStatus::Resolved);
    assert_eq!(
        settled.result,
        Some(PromisePayload::text("valtron-ok:ping"))
    );
}

/// Custom [`TaskExecutor`] that counts dispatched task executions.
struct CountingTaskExecutor {
    executions: Arc<AtomicUsize>,
}

impl TaskExecutor for CountingTaskExecutor {
    fn execute_task(&self, fut: WorkerFuture<'static, Promise>) -> WorkerFuture<'static, Promise> {
        self.executions.fetch_add(1, Ordering::SeqCst);
        fut
    }
}

#[valtron_test]
async fn durable_worker_builder_supports_valtron_and_custom_task_executors() {
    let env = WorkerTestEnv::new();
    let mut registry = ActionRegistry::new();
    registry
        .register::<valtron_driven_job>()
        .expect("register valtron_driven_job");

    let transport: Arc<dyn PromiseTransport> = env.transport.clone();
    let signer: Arc<dyn ActorSigner> = Arc::new(env.fixture.worker_a.clone());

    // 1. Builder with ValtronTaskExecutor.
    let valtron_worker = DurableWorker::builder(
        transport.clone(),
        signer.clone(),
        env.fixture.ctx.fork(),
        registry.clone(),
    )
    .with_config(WorkerConfig::new(45_000).expect("valid worker config"))
    .with_executor(Arc::new(ValtronTaskExecutor::new()))
    .build();

    let root_valtron = env.root_alias("builder_valtron_executor");
    let handle_valtron = env
        .client
        .task::<valtron_driven_job>(PromisePayload::text("via-valtron"))
        .with_root_id(&root_valtron)
        .schedule()
        .await
        .expect("schedule valtron executor task");

    let settled_valtron = valtron_worker
        .execute(handle_valtron.id())
        .await
        .expect("ValtronTaskExecutor dispatch must resolve");
    assert_eq!(settled_valtron.id, handle_valtron.id());
    assert_eq!(settled_valtron.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_valtron.result,
        Some(PromisePayload::text("valtron-ok:via-valtron"))
    );

    // 2. Builder with a custom TaskExecutor.
    let executions = Arc::new(AtomicUsize::new(0));
    let custom_worker = DurableWorker::builder(transport, signer, env.fixture.ctx.fork(), registry)
        .with_executor(Arc::new(CountingTaskExecutor {
            executions: executions.clone(),
        }))
        .build();

    let root_custom = env.root_alias("builder_custom_executor");
    let handle_custom = env
        .client
        .task::<valtron_driven_job>(PromisePayload::text("via-custom"))
        .with_root_id(&root_custom)
        .schedule()
        .await
        .expect("schedule custom executor task");

    let settled_custom = custom_worker
        .execute(handle_custom.id())
        .await
        .expect("custom TaskExecutor dispatch must resolve");
    assert_eq!(executions.load(Ordering::SeqCst), 1);
    assert_eq!(settled_custom.id, handle_custom.id());
    assert_eq!(settled_custom.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_custom.result,
        Some(PromisePayload::text("valtron-ok:via-custom"))
    );
}
