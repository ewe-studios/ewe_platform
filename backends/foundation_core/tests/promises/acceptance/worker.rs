//! Executable specification for Story 4 Feature 01:
//! Task authoring, `TaskContext`, and version-locked worker dispatch.
//!
//! Covers all 14 scenarios from `01-durable-task-and-worker.md` against
//! `#[valtron_rt::durable_task]`, [`ActionRegistry`], [`TaskContext`], and [`DurableWorker`].

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use core::task::{Context, Poll};
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    ActionRegistry, CancelPromiseRequest, ClientConfig, CreatePromiseRequest, DocumentMetadata,
    DurableTask, DurableTaskClient, DurableWorker, LocalStoreTransport, MemoryPromiseStore,
    NameLimits, NameSegment, Promise, PromiseConfig, PromiseDocument, PromiseId, PromiseName,
    PromisePayload, PromiseStatus, PromiseStore, PromiseTransport, SignedRequest, TaskContext,
    TaskExecutor, TaskHandle, TaskRunFuture, TaskStatus, WorkerConfig, WorkerError, WorkerFuture,
};
use foundation_core::durable::promises::valtron::ValtronTaskExecutor;
use foundation_core::valtron::{self as valtron_rt, execute, StreamIteratorExt};
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

/// Test harness wiring [`PromiseFixture`], [`MemoryPromiseStore`], [`DurableTaskClient`], and worker helpers.
struct WorkerTestDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
    transport: Arc<LocalStoreTransport<MemoryPromiseStore>>,
    client: DurableTaskClient<LocalStoreTransport<MemoryPromiseStore>>,
    aliases: CachedAlias<SysRng>,
}

impl Default for WorkerTestDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkerTestDriver {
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
#[valtron_rt::durable_task]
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
#[valtron_rt::durable_task(name = "charge_card", version = "2.1.0")]
async fn charge_handler(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("charged-v2.1:{text}")))
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "charge_card", version = "1.0.0")]
async fn charge_v1(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Ok(PromisePayload::text("charged-v1.0"))
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "charge_card", version = "2.0.0")]
async fn charge_v2(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Ok(PromisePayload::text("charged-v2.0"))
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "failing_job", version = "1.0.0")]
async fn failing_job(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Err(PromisePayload::text("card-declined"))
}

#[valtron_rt::durable_task(name = "lease_and_doc_job", version = "1.0.0")]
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
#[valtron_rt::durable_task(name = "valtron_driven_job", version = "1.0.0")]
async fn valtron_driven_job(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("valtron-ok:{text}")))
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "bg_validate_step", version = "1.0.0")]
async fn bg_validate_step(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("validated:{text}")))
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "bg_remote_child", version = "1.0.0")]
async fn bg_remote_child(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("remote:{text}")))
}

#[valtron_rt::durable_task(name = "bg_parent_workflow", version = "1.0.0")]
async fn bg_parent_workflow(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let local = ctx
        .task::<bg_validate_step>(payload.clone())
        .with_child_id("local_validate")
        .execute()
        .await
        .map_err(|err| PromisePayload::text(format!("local step failed: {err}")))?;
    let local_text = local.result.as_ref().map_or("none", payload_text);

    let remote = ctx
        .task::<bg_remote_child>(payload)
        .with_child_id("remote_step")
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("remote schedule failed: {err}")))?
        .wait()
        .await
        .map_err(|err| PromisePayload::text(format!("remote wait failed: {err}")))?;
    let remote_text = remote.result.as_ref().map_or("none", payload_text);

    Ok(PromisePayload::text(format!("{local_text}+{remote_text}")))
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

/// Domain-specific language (DSL) for task authoring and worker dispatch scenarios.
struct PromiseWorkerDsl<'a> {
    env: &'a mut WorkerTestDriver,
    registry: ActionRegistry,
    handles: BTreeMap<String, TaskHandle<LocalStoreTransport<MemoryPromiseStore>>>,
    promises: BTreeMap<String, Promise>,
    errors: BTreeMap<String, ErrorTrace<WorkerError>>,
    ids: BTreeMap<String, PromiseId>,
    observed: Arc<Mutex<Option<ObservedContext>>>,
    recorded_error: Arc<Mutex<Option<ErrorTrace<WorkerError>>>>,
    started_flag: Arc<AtomicBool>,
    dropped_flag: Arc<AtomicBool>,
    executor_runs: Arc<AtomicUsize>,
    direct_call_output: Option<PromisePayload>,
}

impl<'a> PromiseWorkerDsl<'a> {
    fn new(env: &'a mut WorkerTestDriver) -> Self {
        Self {
            env,
            registry: ActionRegistry::new(),
            handles: BTreeMap::new(),
            promises: BTreeMap::new(),
            errors: BTreeMap::new(),
            ids: BTreeMap::new(),
            observed: Arc::new(Mutex::new(None)),
            recorded_error: Arc::new(Mutex::new(None)),
            started_flag: Arc::new(AtomicBool::new(false)),
            dropped_flag: Arc::new(AtomicBool::new(false)),
            executor_runs: Arc::new(AtomicUsize::new(0)),
            direct_call_output: None,
        }
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    fn given_an_empty_worker_registry(&mut self) {
        assert!(self.registry.lookup("process_order", "0.0.1").is_err());
    }

    fn given_registered_charge_v1(&mut self) {
        self.registry
            .register::<charge_v1>()
            .expect("register charge_v1 must succeed");
    }

    fn given_registered_charge_v1_and_v2(&mut self) {
        self.registry
            .register::<charge_v1>()
            .expect("register v1.0.0 must succeed");
        self.registry
            .register::<charge_v2>()
            .expect("register v2.0.0 must succeed");
    }

    fn given_registered_inspecting_task(&mut self) {
        self.registry
            .register_instance(InspectingTask {
                observed: self.observed.clone(),
            })
            .expect("register inspecting task");
    }

    fn given_registered_failing_job(&mut self) {
        self.registry
            .register::<failing_job>()
            .expect("register failing_job");
    }

    fn given_registered_lease_and_doc_job(&mut self) {
        self.registry
            .register::<lease_and_doc_job>()
            .expect("register lease_and_doc_job");
    }

    fn given_registered_zero_lease_check_task(&mut self) {
        self.registry
            .register_instance(ZeroLeaseCheckTask {
                recorded_error: self.recorded_error.clone(),
            })
            .expect("register ZeroLeaseCheckTask");
    }

    fn given_registered_pending_forever_task(&mut self) {
        self.registry
            .register_instance(PendingForeverDurableTask {
                started: self.started_flag.clone(),
                dropped: self.dropped_flag.clone(),
            })
            .expect("register PendingForeverDurableTask");
    }

    fn given_registered_valtron_driven_job(&mut self) {
        self.registry
            .register::<valtron_driven_job>()
            .expect("register valtron_driven_job");
    }

    fn given_background_parent_and_child_tasks(&mut self) {
        self.registry
            .register::<bg_parent_workflow>()
            .expect("register bg_parent_workflow");
        self.registry
            .register::<bg_remote_child>()
            .expect("register bg_remote_child");
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    fn when_registering_duplicate_charge_v1(&mut self) {
        let err = self
            .registry
            .register::<charge_v1>()
            .expect_err("duplicate registration must fail");
        self.errors.insert("dup".to_owned(), err);
    }

    async fn when_scheduling_overridden_charge_handler(&mut self) {
        assert_eq!(charge_handler::ACTION_NAME, "charge_card");
        assert_eq!(charge_handler::VERSION, "2.1.0");
        let task = charge_handler::new();
        assert_eq!(task.action_name(), "charge_card");
        assert_eq!(task.version(), "2.1.0");

        self.registry
            .register::<charge_handler>()
            .expect("registering overridden durable task must succeed");

        let root = self.env.root_alias("override_schedule");
        let handle = self
            .env
            .client
            .task::<charge_handler>(PromisePayload::text("4242"))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("task::<charge_handler>().schedule() must succeed");
        self.handles.insert("override".to_owned(), handle);
    }

    async fn when_scheduling_and_dispatching_charge_v1_and_v2(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let root_v1 = self.env.root_alias("two_versions_v1");
        let root_v2 = self.env.root_alias("two_versions_v2");
        let h1 = self
            .env
            .client
            .task::<charge_v1>(PromisePayload::text("pay-1"))
            .with_root_id(&root_v1)
            .schedule()
            .await
            .expect("schedule v1");
        let h2 = self
            .env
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
        self.promises.insert("v1".to_owned(), settled_v1);
        self.promises.insert("v2".to_owned(), settled_v2);
    }

    async fn when_dispatching_remote_task_expecting_error(
        &mut self,
        label: &str,
        action: &str,
        version: &str,
        payload: &str,
    ) {
        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias(label);
        let handle = self
            .env
            .client
            .create_remote(action, version, PromisePayload::text(payload))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule remote task");
        let err = worker
            .dispatch_promise(handle.id())
            .await
            .expect_err("dispatch must fail");
        self.handles.insert(label.to_owned(), handle);
        self.errors.insert(label.to_owned(), err);
    }

    async fn when_dispatching_missing_and_taskless_promises(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let unknown_id = PromiseId::from_unique_name("never-created-promise");
        let not_found_err = worker
            .dispatch_promise(unknown_id)
            .await
            .expect_err("unknown PromiseId must fail");
        self.ids.insert("unknown".to_owned(), unknown_id);
        self.errors.insert("not_found".to_owned(), not_found_err);

        let root = self.env.root_alias("taskless_promise");
        let created = self
            .env
            .store
            .create_promise(self.env.sign_requester(CreatePromiseRequest {
                unique_name: root.clone(),
                root_scope: root,
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: "local_only".to_owned(),
                version: Some("1.0.0".to_owned()),
                data: PromisePayload::text("data"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(self.env.fixture.now_ms() + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            }))
            .await
            .expect("create taskless promise")
            .into_promise();
        let missing_task_err = worker
            .dispatch_promise(created.id)
            .await
            .expect_err("taskless promise must fail");
        self.ids.insert("taskless".to_owned(), created.id);
        self.errors
            .insert("missing_task".to_owned(), missing_task_err);
    }

    async fn when_dispatching_matching_inspecting_task(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias("matching_dispatch");
        let handle = self
            .env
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
        self.handles.insert("matching".to_owned(), handle);
        self.promises.insert("matching".to_owned(), settled);
    }

    async fn when_dispatching_failing_job(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias("failing_dispatch");
        let handle = self
            .env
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
        self.handles.insert("failing".to_owned(), handle);
        self.errors.insert("failing".to_owned(), err);
    }

    async fn when_dispatching_lease_and_doc_job(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias("lease_and_doc");
        let handle = self
            .env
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
        self.promises.insert("lease_and_doc".to_owned(), settled);
    }

    async fn when_dispatching_zero_lease_check_task(&mut self) {
        let config_err = WorkerConfig::new(0).expect_err("WorkerConfig::new(0) must fail");
        self.errors.insert("config_zero".to_owned(), config_err);

        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias("zero_lease_check");
        let handle = self
            .env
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
        self.promises.insert("zero_lease".to_owned(), settled);
    }

    async fn when_cancelling_in_flight_pending_task(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias("cancel_in_flight_worker");
        let handle = self
            .env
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
            self.started_flag.load(Ordering::SeqCst),
            "handler future must have been polled at least once"
        );
        assert!(!self.dropped_flag.load(Ordering::SeqCst));

        self.env
            .store
            .cancel(self.env.sign_requester(CancelPromiseRequest {
                promise_id: handle.id(),
                fence: None,
                result: Some(PromisePayload::text("requester-cancelled")),
            }))
            .await
            .expect("cancel in-flight promise");

        let err = dispatch_fut
            .await
            .expect_err("cancelled dispatch_promise must return Err");
        self.handles.insert("cancelled".to_owned(), handle);
        self.errors.insert("cancelled".to_owned(), err);
    }

    async fn when_dispatching_via_valtron_task_for(&mut self) {
        let worker = self.env.worker(self.registry.clone());
        let root = self.env.root_alias("valtron_task_for");
        let handle = self
            .env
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
        self.handles.insert("valtron_task".to_owned(), handle);
        self.promises.insert("valtron_task".to_owned(), settled);
    }

    async fn when_dispatching_via_valtron_and_custom_executors(&mut self) {
        let transport: Arc<dyn PromiseTransport> = self.env.transport.clone();
        let signer: Arc<dyn ActorSigner> = Arc::new(self.env.fixture.worker_a.clone());

        let valtron_worker = DurableWorker::builder(
            transport.clone(),
            signer.clone(),
            self.env.fixture.ctx.fork(),
            self.registry.clone(),
        )
        .with_config(WorkerConfig::new(45_000).expect("valid worker config"))
        .with_executor(Arc::new(ValtronTaskExecutor::new()))
        .build();

        let root_valtron = self.env.root_alias("builder_valtron_executor");
        let handle_valtron = self
            .env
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
        self.handles
            .insert("exec_valtron".to_owned(), handle_valtron);
        self.promises
            .insert("exec_valtron".to_owned(), settled_valtron);

        let custom_worker = DurableWorker::builder(
            transport,
            signer,
            self.env.fixture.ctx.fork(),
            self.registry.clone(),
        )
        .with_executor(Arc::new(CountingTaskExecutor {
            executions: self.executor_runs.clone(),
        }))
        .build();

        let root_custom = self.env.root_alias("builder_custom_executor");
        let handle_custom = self
            .env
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
        self.handles.insert("exec_custom".to_owned(), handle_custom);
        self.promises
            .insert("exec_custom".to_owned(), settled_custom);
    }

    async fn when_starting_background_workers_and_scheduling_parent_workflow(&mut self) {
        let mut parent_registry = ActionRegistry::new();
        parent_registry
            .register::<bg_parent_workflow>()
            .expect("register parent task");
        let mut child_registry = ActionRegistry::new();
        child_registry
            .register::<bg_remote_child>()
            .expect("register child task");

        let transport: Arc<dyn PromiseTransport> = self.env.transport.clone();
        let parent_worker = DurableWorker::builder(
            transport.clone(),
            Arc::new(self.env.fixture.worker_a.clone()),
            self.env.fixture.ctx.fork(),
            parent_registry,
        )
        .with_config(WorkerConfig::default().with_poll_interval_ms(5))
        .build()
        .start()
        .expect("start parent background worker");

        let child_worker = DurableWorker::builder(
            transport,
            Arc::new(self.env.fixture.worker_b.clone()),
            self.env.fixture.ctx.fork(),
            child_registry,
        )
        .with_config(WorkerConfig::default().with_poll_interval_ms(5))
        .build()
        .start()
        .expect("start child background worker");

        let root = self.env.root_alias("background_start_workflow");
        let settled = self
            .env
            .client
            .task::<bg_parent_workflow>(PromisePayload::text("order-77"))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule background parent workflow")
            .wait()
            .await
            .expect("background workers must settle parent and child workflow");

        parent_worker.stop();
        child_worker.stop();
        assert!(parent_worker.is_stopped());
        assert!(child_worker.is_stopped());

        self.promises
            .insert("background_parent".to_owned(), settled);
    }

    // -------------------------------------------------------------------------
    // Then steps
    // -------------------------------------------------------------------------

    async fn when_registering_and_invoking_default_durable_task(&mut self) {
        self.registry
            .register::<process_order>()
            .expect("registering default durable task must succeed");

        let limits = NameLimits::in_memory_default();
        let root = self.env.root_alias("direct_call");
        let segment = NameSegment::parse(&root, limits).expect("valid root segment");
        let promise_name = PromiseName::root(segment, limits).expect("valid root promise name");
        let transport: Arc<dyn PromiseTransport> = self.env.transport.clone();
        let signer: Arc<dyn ActorSigner> = Arc::new(self.env.fixture.worker_a.clone());
        let ctx = TaskContext::new(
            self.env.fixture.ctx.fork(),
            PromiseId::from_unique_name(promise_name.as_str()),
            promise_name.clone(),
            promise_name.root_name().to_owned(),
            "process_order".to_owned(),
            "0.0.1".to_owned(),
            1,
            self.env.fixture.now_ms() + 60_000,
            0,
            transport,
            signer,
        );

        let direct_out = process_order(ctx, PromisePayload::text("direct"))
            .await
            .expect("direct async fn call must succeed");
        self.direct_call_output = Some(direct_out);
    }

    fn then_default_durable_task_registered_and_remained_directly_callable(&self) {
        assert_eq!(process_order::ACTION_NAME, "process_order");
        assert_eq!(process_order::VERSION, "0.0.1");

        let task = process_order::new();
        assert_eq!(task.action_name(), "process_order");
        assert_eq!(task.version(), "0.0.1");

        let found = self
            .registry
            .lookup("process_order", "0.0.1")
            .expect("registered task must be found");
        assert_eq!(found.action_name(), "process_order");
        assert_eq!(found.version(), "0.0.1");

        assert_eq!(
            self.direct_call_output.as_ref(),
            Some(&PromisePayload::text("processed:process_order:direct"))
        );
    }

    fn then_overridden_handle_records_custom_name_and_version(&self) {
        let handle = self.handles.get("override").expect("override handle");
        assert_eq!(handle.initial_promise().action_name, "charge_card");
        assert_eq!(handle.initial_promise().version, "2.1.0");
    }

    fn then_duplicate_registration_error_reports_action_and_version(&self) {
        match self.errors.get("dup").expect("dup err").current_context() {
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

    fn then_both_versions_resolved_independently(&self) {
        let settled_v1 = self.promises.get("v1").expect("v1");
        let settled_v2 = self.promises.get("v2").expect("v2");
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

    async fn then_version_mismatch_failed_without_locking(&self, label: &str) {
        match self.errors.get(label).expect("err").current_context() {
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
        self.assert_task_unlocked_at_fence_zero(label).await;
    }

    async fn then_unregistered_action_failed_without_locking(&self, label: &str) {
        match self.errors.get(label).expect("err").current_context() {
            WorkerError::ActionNotRegistered {
                action_name,
                version,
            } => {
                assert_eq!(action_name, "unknown_action");
                assert_eq!(version, "1.0.0");
            }
            other => panic!("expected WorkerError::ActionNotRegistered, got {other:?}"),
        }
        self.assert_task_unlocked_at_fence_zero(label).await;
    }

    async fn assert_task_unlocked_at_fence_zero(&self, label: &str) {
        let handle = self.handles.get(label).expect("handle");
        let stored = self
            .env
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

    fn then_missing_and_taskless_dispatches_returned_expected_errors(&self) {
        let unknown_id = *self.ids.get("unknown").expect("unknown id");
        match self
            .errors
            .get("not_found")
            .expect("not_found")
            .current_context()
        {
            WorkerError::NotFound(id) => assert_eq!(*id, unknown_id),
            other => panic!("expected WorkerError::NotFound, got {other:?}"),
        }

        let taskless_id = *self.ids.get("taskless").expect("taskless id");
        match self
            .errors
            .get("missing_task")
            .expect("missing_task")
            .current_context()
        {
            WorkerError::MissingTask(id) => assert_eq!(*id, taskless_id),
            other => panic!("expected WorkerError::MissingTask, got {other:?}"),
        }
    }

    fn then_matching_task_resolved_and_observed_full_task_context(&self) {
        let handle = self.handles.get("matching").expect("handle");
        let settled = self.promises.get("matching").expect("settled");
        assert_eq!(settled.status, PromiseStatus::Resolved);
        assert_eq!(settled.result, Some(PromisePayload::text("done:order-99")));
        assert_eq!(
            settled.task.as_ref().expect("task present").status,
            TaskStatus::Fulfilled
        );

        let snapshot = self
            .observed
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

    fn then_failing_job_settled_failed_and_returned_worker_error_failed(&self) {
        let handle = self.handles.get("failing").expect("handle");
        match self
            .errors
            .get("failing")
            .expect("failing err")
            .current_context()
        {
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

    fn then_lease_and_doc_job_resolved_with_document_version_two(&self) {
        let settled = self.promises.get("lease_and_doc").expect("settled");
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

    fn then_zero_worker_config_and_renew_lease_both_failed_with_invalid_config(&self) {
        assert_invalid_config(
            self.errors.get("config_zero").expect("config_zero"),
            "WorkerConfig::new(0)",
        );
        assert_eq!(
            self.promises.get("zero_lease").expect("settled").status,
            PromiseStatus::Resolved
        );
        let renew_err = self
            .recorded_error
            .lock()
            .expect("lock recorded_error")
            .take()
            .expect("handler must record renew_lease(0) error");
        assert_invalid_config(&renew_err, "TaskContext::renew_lease(0)");
    }

    fn then_cancelled_handler_was_dropped_and_returned_worker_error_cancelled(&self) {
        assert!(
            self.dropped_flag.load(Ordering::SeqCst),
            "handler future must be dropped immediately on cancel"
        );
        let handle = self.handles.get("cancelled").expect("handle");
        match self
            .errors
            .get("cancelled")
            .expect("cancel err")
            .current_context()
        {
            WorkerError::Cancelled(settled) => {
                assert_eq!(settled.id, handle.id());
                assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
                assert_eq!(
                    settled.result,
                    Some(PromisePayload::text("requester-cancelled"))
                );
            }
            other => panic!("expected WorkerError::Cancelled, got {other:?}"),
        }
    }

    fn then_valtron_task_for_resolved_expected_result(&self) {
        let handle = self.handles.get("valtron_task").expect("handle");
        let settled = self.promises.get("valtron_task").expect("settled");
        assert_eq!(settled.id, handle.id());
        assert_eq!(settled.status, PromiseStatus::Resolved);
        assert_eq!(
            settled.result,
            Some(PromisePayload::text("valtron-ok:ping"))
        );
    }

    fn then_valtron_and_custom_executors_both_resolved_tasks(&self) {
        let handle_valtron = self.handles.get("exec_valtron").expect("valtron handle");
        let settled_valtron = self.promises.get("exec_valtron").expect("valtron settled");
        assert_eq!(settled_valtron.id, handle_valtron.id());
        assert_eq!(settled_valtron.status, PromiseStatus::Resolved);
        assert_eq!(
            settled_valtron.result,
            Some(PromisePayload::text("valtron-ok:via-valtron"))
        );

        let handle_custom = self.handles.get("exec_custom").expect("custom handle");
        let settled_custom = self.promises.get("exec_custom").expect("custom settled");
        assert_eq!(self.executor_runs.load(Ordering::SeqCst), 1);
        assert_eq!(settled_custom.id, handle_custom.id());
        assert_eq!(settled_custom.status, PromiseStatus::Resolved);
        assert_eq!(
            settled_custom.result,
            Some(PromisePayload::text("valtron-ok:via-custom"))
        );
    }

    async fn then_background_workers_settled_parent_and_child_tasks(&self) {
        let settled = self
            .promises
            .get("background_parent")
            .expect("background_parent settled promise");
        assert_eq!(settled.status, PromiseStatus::Resolved);
        assert_eq!(
            settled.result,
            Some(PromisePayload::text("validated:order-77+remote:order-77"))
        );

        let local_name = format!("{}.local_validate", settled.unique_name);
        let local_child = self
            .env
            .client
            .get_by_name(&local_name)
            .await
            .expect("lookup local child")
            .expect("local child must exist");
        assert_eq!(local_child.status, PromiseStatus::Resolved);
        assert_eq!(
            local_child.result,
            Some(PromisePayload::text("validated:order-77"))
        );

        let remote_name = format!("{}.remote_step", settled.unique_name);
        let remote_child = self
            .env
            .client
            .get_by_name(&remote_name)
            .await
            .expect("lookup remote child")
            .expect("remote child must exist");
        assert_eq!(remote_child.status, PromiseStatus::Resolved);
        assert_eq!(
            remote_child.result,
            Some(PromisePayload::text("remote:order-77"))
        );
    }
}

/// Async fixture owning one durable worker driver instance.
struct WorkerFixture {
    driver: WorkerTestDriver,
}

impl AsyncFixture for WorkerFixture {
    type ProtocolDriver = WorkerTestDriver;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: WorkerTestDriver::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut WorkerTestDriver {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 4 Feature 01: Task authoring and worker dispatch.
struct PromiseWorkerSpec<'a> {
    dsl: PromiseWorkerDsl<'a>,
}

impl<'a> Deref for PromiseWorkerSpec<'a> {
    type Target = PromiseWorkerDsl<'a>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl DerefMut for PromiseWorkerSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

// `ewe_specs::specification(..., async_fixture)` requires every `#[scenario]` to be `async fn`.
#[allow(clippy::unused_async)]
#[specification(tests = worker_cases, async_fixture)]
impl<'a> PromiseWorkerSpec<'a> {
    pub(crate) fn new(fixture: &'a mut WorkerFixture) -> Self {
        Self {
            dsl: PromiseWorkerDsl::new(&mut fixture.driver),
        }
    }

    // -------------------------------------------------------------------------
    // Rule 1: #[valtron_rt::durable_task] emits a same-named braced DurableTask
    // struct with optional name and version (Scenarios 1..=2)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn default_durable_task_uses_function_name_and_version_0_0_1_while_keeping_function_callable(
        &mut self,
    ) {
        self.given_an_empty_worker_registry();
        self.when_registering_and_invoking_default_durable_task()
            .await;
        self.then_default_durable_task_registered_and_remained_directly_callable();
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_task_with_name_and_version_overrides_both_attributes(&mut self) {
        self.given_an_empty_worker_registry();
        self.when_scheduling_overridden_charge_handler().await;
        self.then_overridden_handle_records_custom_name_and_version();
    }

    // -------------------------------------------------------------------------
    // Rule 2: ActionRegistry and DurableWorker enforce version locking before
    // claiming tasks (Scenarios 3..=7)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn registering_duplicate_action_name_and_version_fails_with_duplicate_registration(
        &mut self,
    ) {
        self.given_registered_charge_v1();
        self.when_registering_duplicate_charge_v1();
        self.then_duplicate_registration_error_reports_action_and_version();
    }

    #[scenario]
    #[valtron::test]
    pub async fn registering_two_versions_of_the_same_action_succeeds_independently(&mut self) {
        self.given_registered_charge_v1_and_v2();
        self.when_scheduling_and_dispatching_charge_v1_and_v2()
            .await;
        self.then_both_versions_resolved_independently();
    }

    #[scenario]
    #[valtron::test]
    pub async fn dispatching_mismatched_version_fails_with_version_mismatch_without_locking(
        &mut self,
    ) {
        self.given_registered_charge_v1();
        self.when_dispatching_remote_task_expecting_error(
            "version_mismatch",
            "charge_card",
            "2.0.0",
            "pay",
        )
        .await;
        self.then_version_mismatch_failed_without_locking("version_mismatch")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn dispatching_unregistered_action_fails_with_action_not_registered_without_locking(
        &mut self,
    ) {
        self.given_an_empty_worker_registry();
        self.when_dispatching_remote_task_expecting_error(
            "unregistered_action",
            "unknown_action",
            "1.0.0",
            "payload",
        )
        .await;
        self.then_unregistered_action_failed_without_locking("unregistered_action")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn dispatching_missing_or_taskless_promise_fails_with_not_found_or_missing_task(
        &mut self,
    ) {
        self.given_an_empty_worker_registry();
        self.when_dispatching_missing_and_taskless_promises().await;
        self.then_missing_and_taskless_dispatches_returned_expected_errors();
    }

    // -------------------------------------------------------------------------
    // Rule 3: DurableWorker locks, injects TaskContext, runs the handler, and
    // settles atomically (Scenarios 8..=14)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn dispatching_matching_task_locks_runs_handler_with_task_context_and_returns_ok_resolved(
        &mut self,
    ) {
        self.given_registered_inspecting_task();
        self.when_dispatching_matching_inspecting_task().await;
        self.then_matching_task_resolved_and_observed_full_task_context();
    }

    #[scenario]
    #[valtron::test]
    pub async fn handler_returning_err_settles_failed_and_returns_err_worker_error_failed(
        &mut self,
    ) {
        self.given_registered_failing_job();
        self.when_dispatching_failing_job().await;
        self.then_failing_job_settled_failed_and_returned_worker_error_failed();
    }

    #[scenario]
    #[valtron::test]
    pub async fn handler_renew_lease_and_update_document_use_active_fence_and_synced_document_version(
        &mut self,
    ) {
        self.given_registered_lease_and_doc_job();
        self.when_dispatching_lease_and_doc_job().await;
        self.then_lease_and_doc_job_resolved_with_document_version_two();
    }

    #[scenario]
    #[valtron::test]
    pub async fn task_context_renew_lease_zero_and_worker_config_new_zero_fail_with_invalid_config(
        &mut self,
    ) {
        self.given_registered_zero_lease_check_task();
        self.when_dispatching_zero_lease_check_task().await;
        self.then_zero_worker_config_and_renew_lease_both_failed_with_invalid_config();
    }

    #[scenario]
    #[valtron::test]
    pub async fn cancelling_in_flight_task_drops_handler_immediately_and_returns_worker_error_cancelled(
        &mut self,
    ) {
        self.given_registered_pending_forever_task();
        self.when_cancelling_in_flight_pending_task().await;
        self.then_cancelled_handler_was_dropped_and_returned_worker_error_cancelled();
    }

    #[scenario]
    #[valtron::test]
    pub async fn dispatching_through_valtron_task_for_drives_completion_via_execute_and_into_ready_future(
        &mut self,
    ) {
        self.given_registered_valtron_driven_job();
        self.when_dispatching_via_valtron_task_for().await;
        self.then_valtron_task_for_resolved_expected_result();
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_worker_builder_supports_valtron_and_custom_task_executors(&mut self) {
        self.given_registered_valtron_driven_job();
        self.when_dispatching_via_valtron_and_custom_executors()
            .await;
        self.then_valtron_and_custom_executors_both_resolved_tasks();
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_worker_start_automatically_claims_and_settles_parent_and_remote_child_tasks(
        &mut self,
    ) {
        self.given_background_parent_and_child_tasks();
        self.when_starting_background_workers_and_scheduling_parent_workflow()
            .await;
        self.then_background_workers_settled_parent_and_child_tasks()
            .await;
    }
}

worker_cases!(memory, WorkerFixture);
