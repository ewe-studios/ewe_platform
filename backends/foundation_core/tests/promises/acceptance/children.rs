//! Executable specification for Story 5 Feature 01:
//! Child steps, handles, and idempotent replay on [`TaskContext`].
//!
//! Covers all 11 frozen scenarios from `01-child-steps-and-handles.md` against
//! [`TaskContext::create`], [`TaskContext::task`], [`TaskContext::create_remote`],
//! [`ChildExecutionBuilder`], [`ChildScheduleBuilder`], and [`ChildHandle`].

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    ActionFuture, ActionRegistry, ClientConfig, CreatePromiseRequest, DurableAction, DurableTask,
    DurableTaskClient, DurableWorker, LocalStoreTransport, LockTaskRequest, MemoryPromiseStore,
    NameSegment, Promise, PromiseConfig, PromiseDocument, PromiseHandle, PromiseId, PromiseName,
    PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError, PromiseTransport,
    SignedRequest, TaskContext, TaskHandle, TaskRunFuture, TaskStatus, WorkerConfig, WorkerError,
};
use foundation_core::valtron as valtron_rt;
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

/// Test harness wiring [`PromiseFixture`], [`MemoryPromiseStore`], [`DurableTaskClient`], and workers.
struct ChildrenTestDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
    transport: Arc<LocalStoreTransport<MemoryPromiseStore>>,
    client: DurableTaskClient<LocalStoreTransport<MemoryPromiseStore>>,
    aliases: CachedAlias<SysRng>,
}

impl Default for ChildrenTestDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl ChildrenTestDriver {
    fn new() -> Self {
        Self::with_promise_config(PromiseConfig::default())
    }

    fn with_promise_config(config: PromiseConfig) -> Self {
        let fixture = PromiseFixture::with_config(config.clone());
        let store = Arc::new(MemoryPromiseStore::new(
            &fixture.ctx,
            fixture.verifier.clone(),
            config,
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

    fn reconfigure(&mut self, config: PromiseConfig) {
        *self = Self::with_promise_config(config);
    }

    fn root_alias(&self, key: &str) -> String {
        self.aliases
            .identity(key)
            .name()
            .replace(['.', ':', ' '], "_")
    }

    fn worker_a(&self, registry: ActionRegistry) -> DurableWorker {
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

    fn worker_b(&self, registry: ActionRegistry) -> DurableWorker {
        let transport: Arc<dyn PromiseTransport> = self.transport.clone();
        let signer: Arc<dyn ActorSigner> = Arc::new(self.fixture.worker_b.clone());
        DurableWorker::new(
            transport,
            signer,
            self.fixture.ctx.fork(),
            registry,
            WorkerConfig::default(),
        )
    }

    fn sign_worker_a<T: foundation_core::durable::promises::shared::CanonicalSigningPayload>(
        &self,
        payload: T,
    ) -> SignedRequest<T> {
        SignedRequest::sign(&self.fixture.worker_a, payload).expect("sign worker_a request")
    }

    fn sign_worker_b<T: foundation_core::durable::promises::shared::CanonicalSigningPayload>(
        &self,
        payload: T,
    ) -> SignedRequest<T> {
        SignedRequest::sign(&self.fixture.worker_b, payload).expect("sign worker_b request")
    }
}

fn payload_text(payload: &PromisePayload) -> &str {
    match payload {
        PromisePayload::Text { value, .. } => value.as_str(),
        _ => "empty",
    }
}

// -----------------------------------------------------------------------------
// Local DurableAction helpers used inside parent and child tasks
// -----------------------------------------------------------------------------

/// Local memoized action that validates an order payload and counts invocations.
struct ValidateOrderAction {
    version: String,
    runs: Arc<AtomicUsize>,
}

impl ValidateOrderAction {
    fn new(version: &str, runs: Arc<AtomicUsize>) -> Self {
        Self {
            version: version.to_owned(),
            runs,
        }
    }
}

impl DurableAction for ValidateOrderAction {
    fn action_name(&self) -> &'static str {
        "validate_order"
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        let version = self.version.clone();
        let runs = self.runs.clone();
        Box::pin(async move {
            runs.fetch_add(1, Ordering::SeqCst);
            let text = payload_text(&payload);
            Ok(PromisePayload::text(format!("validated-{version}:{text}")))
        })
    }
}

/// Local memoized action that generates a receipt inside a child task.
struct ReceiptAction;

impl DurableAction for ReceiptAction {
    fn action_name(&self) -> &'static str {
        "issue_receipt"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(async move {
            let text = payload_text(&payload);
            Ok(PromisePayload::text(format!("receipt:{text}")))
        })
    }
}

/// Counting local memoized action for replay and resurrection scenarios.
struct CountingStepAction {
    name: &'static str,
    version: &'static str,
    runs: Arc<AtomicUsize>,
}

impl DurableAction for CountingStepAction {
    fn action_name(&self) -> &str {
        self.name
    }

    fn version(&self) -> &str {
        self.version
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        let name = self.name;
        let runs = self.runs.clone();
        Box::pin(async move {
            runs.fetch_add(1, Ordering::SeqCst);
            let text = payload_text(&payload);
            Ok(PromisePayload::text(format!("{name}-done:{text}")))
        })
    }
}

// -----------------------------------------------------------------------------
// Macro-annotated and stateful DurableTask handlers for the 11 scenarios
// -----------------------------------------------------------------------------

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "charge_card", version = "1.0.0")]
async fn charge_card(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("charged:{text}")))
}

#[valtron_rt::durable_task(name = "charge_with_receipt", version = "1.0.0")]
async fn charge_with_receipt(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let receipt = ctx
        .create(ReceiptAction, payload)
        .with_child_id("receipt")
        .execute()
        .await
        .map_err(|err| PromisePayload::text(format!("receipt error: {err}")))?;
    let receipt_text = receipt.result.as_ref().map_or("none", payload_text);
    Ok(PromisePayload::text(format!("charged+{receipt_text}")))
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "remote_step2", version = "1.0.0")]
async fn remote_step2(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("step2-remote:{text}")))
}

/// Parent task for Scenario 1: executes a local taskless child step via `ctx.create(...).execute()`.
struct LocalChildParentTask {
    runs: Arc<AtomicUsize>,
}

impl DurableTask for LocalChildParentTask {
    fn action_name(&self) -> &'static str {
        "local_child_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let runs = self.runs.clone();
        Box::pin(async move {
            let child = ctx
                .create(ValidateOrderAction::new("1.0.0", runs), payload)
                .with_child_id("validate")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("child failed: {err}")))?;
            let child_out = child.result.as_ref().map_or("none", payload_text);
            Ok(PromisePayload::text(format!("parent+{child_out}")))
        })
    }
}

/// Parent task for scheduling a [`DurableAction`] remotely via `ctx.create(action, payload).schedule()`.
struct ScheduleActionChildParentTask {
    local_runs: Arc<AtomicUsize>,
    is_created: Arc<AtomicBool>,
    has_task_id: Arc<AtomicBool>,
    child_id: Arc<Mutex<Option<PromiseId>>>,
}

impl DurableTask for ScheduleActionChildParentTask {
    fn action_name(&self) -> &'static str {
        "schedule_action_child_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let local_runs = self.local_runs.clone();
        let is_created = self.is_created.clone();
        let has_task_id = self.has_task_id.clone();
        let child_id = self.child_id.clone();
        Box::pin(async move {
            let action = CountingStepAction {
                name: "charge_card",
                version: "1.0.0",
                runs: local_runs,
            };
            let handle = ctx
                .create(action, payload)
                .with_child_id("charge_action")
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("schedule failed: {err}")))?;
            is_created.store(handle.is_created(), Ordering::SeqCst);
            has_task_id.store(handle.task_id().is_some(), Ordering::SeqCst);
            *child_id.lock().expect("lock child id") = Some(handle.id());

            let settled = handle
                .wait()
                .await
                .map_err(|err| PromisePayload::text(format!("wait failed: {err}")))?;
            let child_out = settled.result.as_ref().map_or("none", payload_text);
            Ok(PromisePayload::text(format!("order-complete:{child_out}")))
        })
    }
}

/// Parent task for Scenario 2: schedules `charge_card` via `ctx.task::<charge_card>` and awaits `wait()`.
struct RemoteChildParentTask {
    is_created: Arc<AtomicBool>,
    has_task_id: Arc<AtomicBool>,
    child_id: Arc<Mutex<Option<PromiseId>>>,
}

impl DurableTask for RemoteChildParentTask {
    fn action_name(&self) -> &'static str {
        "remote_child_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let is_created = self.is_created.clone();
        let has_task_id = self.has_task_id.clone();
        let child_id = self.child_id.clone();
        Box::pin(async move {
            let handle = ctx
                .task::<charge_card>(payload)
                .with_child_id("charge")
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("schedule failed: {err}")))?;
            is_created.store(handle.is_created(), Ordering::SeqCst);
            has_task_id.store(handle.task_id().is_some(), Ordering::SeqCst);
            *child_id.lock().expect("lock child id") = Some(handle.id());

            let settled = handle
                .wait()
                .await
                .map_err(|err| PromisePayload::text(format!("wait failed: {err}")))?;
            let child_out = settled.result.as_ref().map_or("none", payload_text);
            Ok(PromisePayload::text(format!("order-complete:{child_out}")))
        })
    }
}

/// Parent task for Scenario 3: schedules `charge_with_receipt` so the child creates a `::receipt` sub-child.
struct NestedLineageParentTask {
    observed_child_id: Arc<Mutex<Option<PromiseId>>>,
}

impl DurableTask for NestedLineageParentTask {
    fn action_name(&self) -> &'static str {
        "nested_lineage_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let observed_child_id = self.observed_child_id.clone();
        Box::pin(async move {
            let handle = ctx
                .task::<charge_with_receipt>(payload)
                .with_child_id("charge")
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("schedule failed: {err}")))?;
            *observed_child_id.lock().expect("lock child id") = Some(handle.id());
            let settled = handle
                .wait()
                .await
                .map_err(|err| PromisePayload::text(format!("wait failed: {err}")))?;
            let child_out = settled.result.as_ref().map_or("none", payload_text);
            Ok(PromisePayload::text(format!("root+{child_out}")))
        })
    }
}

/// Parent task for Scenario 4: executes v1 and v2 of the same action and payload without `with_child_id`.
struct AutoDerivedVersionParentTask {
    observed_names: Arc<Mutex<Vec<String>>>,
}

impl DurableTask for AutoDerivedVersionParentTask {
    fn action_name(&self) -> &'static str {
        "auto_version_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let observed_names = self.observed_names.clone();
        Box::pin(async move {
            let p1 = ctx
                .create(
                    ValidateOrderAction::new("1.0.0", Arc::new(AtomicUsize::new(0))),
                    payload.clone(),
                )
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("v1 failed: {err}")))?;
            let p2 = ctx
                .create(
                    ValidateOrderAction::new("2.0.0", Arc::new(AtomicUsize::new(0))),
                    payload,
                )
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("v2 failed: {err}")))?;
            let mut names = observed_names.lock().expect("lock observed names");
            names.push(p1.unique_name.clone());
            names.push(p2.unique_name.clone());
            Ok(PromisePayload::text("both-versions-ok"))
        })
    }
}

/// Observations collected by Scenario 5's `ChildHandle` inspection, cancel, refresh, and wait flow.
#[derive(Debug, Default)]
struct HandleInspectionState {
    summary: Option<PromiseHandle>,
    cancelled_promise: Option<Promise>,
    refreshed_promise: Option<Promise>,
    wait_error: Option<ErrorTrace<WorkerError>>,
}

/// Parent task for Scenario 5: schedules `slow_job`, inspects `handle()`, cancels, refreshes, and waits.
struct HandleInspectAndCancelParentTask {
    state: Arc<Mutex<HandleInspectionState>>,
}

impl DurableTask for HandleInspectAndCancelParentTask {
    fn action_name(&self) -> &'static str {
        "inspect_cancel_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let state = self.state.clone();
        Box::pin(async move {
            let handle = ctx
                .create_remote("slow_job", "1.0.0", payload)
                .with_child_id("slow")
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("schedule failed: {err}")))?;
            let summary = handle.handle();
            let cancelled = handle
                .cancel(Some(PromisePayload::text("no-longer-needed")))
                .await
                .map_err(|err| PromisePayload::text(format!("cancel failed: {err}")))?;
            let refreshed = handle
                .refresh()
                .await
                .map_err(|err| PromisePayload::text(format!("refresh failed: {err}")))?;
            let wait_err = handle
                .wait()
                .await
                .expect_err("wait on cancelled child must return Err");

            let mut guard = state.lock().expect("lock inspection state");
            guard.summary = Some(summary);
            guard.cancelled_promise = Some(cancelled);
            guard.refreshed_promise = Some(refreshed);
            guard.wait_error = Some(wait_err);
            Ok(PromisePayload::text("parent-unblocked-cleanly"))
        })
    }
}

/// Parent task for Scenario 6: spawns a detached child and verifies parent stays `Locked`.
struct DetachedChildParentTask {
    observed_parent_status_after_spawn: Arc<Mutex<Option<TaskStatus>>>,
}

impl DurableTask for DetachedChildParentTask {
    fn action_name(&self) -> &'static str {
        "detached_child_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let observed = self.observed_parent_status_after_spawn.clone();
        Box::pin(async move {
            let _handle = ctx
                .create_remote("audit_log", "1.0.0", payload)
                .with_child_id("audit")
                .detached()
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("detached schedule failed: {err}")))?;
            let snapshot = ctx
                .get_promise()
                .await
                .map_err(|err| PromisePayload::text(format!("get_promise failed: {err}")))?;
            *observed.lock().expect("lock observed status") =
                snapshot.task.as_ref().map(|task| task.status);
            Ok(PromisePayload::text("parent-finished-independently"))
        })
    }
}

/// Parent task for Scenario 7: runs step 1 (local), schedules step 2 (remote), waits, then runs step 3.
struct ReplayParentTask {
    step1_runs: Arc<AtomicUsize>,
    step3_runs: Arc<AtomicUsize>,
    step2_existing_flags: Arc<Mutex<Vec<bool>>>,
    step2_child_id: Arc<Mutex<Option<PromiseId>>>,
}

impl DurableTask for ReplayParentTask {
    fn action_name(&self) -> &'static str {
        "replay_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let step1_runs = self.step1_runs.clone();
        let step3_runs = self.step3_runs.clone();
        let step2_existing_flags = self.step2_existing_flags.clone();
        let step2_child_id = self.step2_child_id.clone();
        Box::pin(async move {
            let s1 = ctx
                .create(
                    CountingStepAction {
                        name: "step1",
                        version: "1.0.0",
                        runs: step1_runs,
                    },
                    payload.clone(),
                )
                .with_child_id("step1")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("step1 failed: {err}")))?;

            let s2_handle = ctx
                .task::<remote_step2>(payload.clone())
                .with_child_id("step2")
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("step2 schedule failed: {err}")))?;
            step2_existing_flags
                .lock()
                .expect("lock step2 flags")
                .push(s2_handle.is_existing());
            *step2_child_id.lock().expect("lock step2 id") = Some(s2_handle.id());

            let s2 = s2_handle
                .wait()
                .await
                .map_err(|err| PromisePayload::text(format!("step2 wait failed: {err}")))?;

            let s3 = ctx
                .create(
                    CountingStepAction {
                        name: "step3",
                        version: "1.0.0",
                        runs: step3_runs,
                    },
                    payload,
                )
                .with_child_id("step3")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("step3 failed: {err}")))?;

            let r1 = s1.result.as_ref().map_or("none", payload_text);
            let r2 = s2.result.as_ref().map_or("none", payload_text);
            let r3 = s3.result.as_ref().map_or("none", payload_text);
            Ok(PromisePayload::text(format!("{r1}|{r2}|{r3}")))
        })
    }
}

/// Parent task for Scenario 8: executes taskless child `"step1"` (resurrecting an Existing Pending child).
struct ResurrectChildParentTask {
    step1_runs: Arc<AtomicUsize>,
}

impl DurableTask for ResurrectChildParentTask {
    fn action_name(&self) -> &'static str {
        "resurrect_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let step1_runs = self.step1_runs.clone();
        Box::pin(async move {
            let child = ctx
                .create(
                    CountingStepAction {
                        name: "step1",
                        version: "1.0.0",
                        runs: step1_runs,
                    },
                    payload,
                )
                .with_child_id("step1")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("resurrect failed: {err}")))?;
            let child_out = child.result.as_ref().map_or("none", payload_text);
            Ok(PromisePayload::text(format!("resurrected:{child_out}")))
        })
    }
}

/// Observations collected by Scenario 10's deadline expansion and ceiling rejection flow.
#[derive(Debug, Default)]
struct DeadlineExpansionState {
    initial_parent_deadline: Option<u64>,
    child_120s_deadline: Option<u64>,
    parent_deadline_after_120s: Option<u64>,
    excessive_child_error: Option<ErrorTrace<WorkerError>>,
    parent_deadline_after_600s_rejected: Option<u64>,
}

/// Parent task for Scenario 10: tests 120s deadline expansion and 600s ceiling rejection.
struct DeadlineExpansionParentTask {
    state: Arc<Mutex<DeadlineExpansionState>>,
}

impl DurableTask for DeadlineExpansionParentTask {
    fn action_name(&self) -> &'static str {
        "deadline_expansion_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        let state = self.state.clone();
        Box::pin(async move {
            let initial_deadline = ctx.deadline();

            let child_120s = ctx
                .create_remote("medium_job", "1.0.0", PromisePayload::text("120s"))
                .with_child_id("child120")
                .with_deadline_ms(120_000)
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("120s child failed: {err}")))?;
            let child_120s_deadline = child_120s.initial_promise().deadline;
            let parent_after_120s = ctx
                .get_promise()
                .await
                .map_err(|err| PromisePayload::text(format!("get_promise failed: {err}")))?;

            let err_600s = ctx
                .create_remote("too_long_job", "1.0.0", PromisePayload::text("600s"))
                .with_child_id("child600")
                .with_deadline_ms(600_000)
                .schedule()
                .await
                .expect_err("600s child exceeding max_deadline_duration_ms must fail");

            let parent_after_600s = ctx
                .get_promise()
                .await
                .map_err(|err| PromisePayload::text(format!("get_promise failed: {err}")))?;

            // Cancel the non-detached 120s child so this parent can settle cleanly.
            let _ = child_120s
                .cancel(Some(PromisePayload::text("cleanup")))
                .await
                .map_err(|err| PromisePayload::text(format!("cleanup cancel failed: {err}")))?;

            let mut guard = state.lock().expect("lock deadline state");
            guard.initial_parent_deadline = Some(initial_deadline);
            guard.child_120s_deadline = Some(child_120s_deadline);
            guard.parent_deadline_after_120s = Some(parent_after_120s.deadline);
            guard.excessive_child_error = Some(err_600s);
            guard.parent_deadline_after_600s_rejected = Some(parent_after_600s.deadline);
            Ok(PromisePayload::text("deadline-checks-done"))
        })
    }
}

/// Observations collected by Scenario 11's invalid child configuration checks.
#[derive(Debug, Default)]
struct InvalidChildConfigState {
    execute_bad_id: Option<ErrorTrace<WorkerError>>,
    schedule_bad_id: Option<ErrorTrace<WorkerError>>,
    execute_zero_deadline: Option<ErrorTrace<WorkerError>>,
    schedule_zero_deadline: Option<ErrorTrace<WorkerError>>,
}

/// Parent task for Scenario 11: exercises invalid child ID and zero relative deadline on both builders.
struct InvalidChildConfigParentTask {
    state: Arc<Mutex<InvalidChildConfigState>>,
}

impl DurableTask for InvalidChildConfigParentTask {
    fn action_name(&self) -> &'static str {
        "invalid_config_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        let state = self.state.clone();
        Box::pin(async move {
            let execute_bad_id_err = ctx
                .create(ReceiptAction, PromisePayload::text("x"))
                .with_child_id("bad.child")
                .execute()
                .await
                .expect_err("execute with bad.child must fail");

            let schedule_bad_id_err = ctx
                .create_remote("remote_job", "1.0.0", PromisePayload::text("x"))
                .with_child_id("bad.child")
                .schedule()
                .await
                .expect_err("schedule with bad.child must fail");

            let execute_zero_deadline_err = ctx
                .create(ReceiptAction, PromisePayload::text("x"))
                .with_child_id("valid_zero_exec")
                .with_deadline_ms(0)
                .execute()
                .await
                .expect_err("execute with deadline_ms(0) must fail");

            let schedule_zero_deadline_err = ctx
                .create_remote("remote_job", "1.0.0", PromisePayload::text("x"))
                .with_child_id("valid_zero_sched")
                .with_deadline_ms(0)
                .schedule()
                .await
                .expect_err("schedule with deadline_ms(0) must fail");

            let mut guard = state.lock().expect("lock invalid config state");
            guard.execute_bad_id = Some(execute_bad_id_err);
            guard.schedule_bad_id = Some(schedule_bad_id_err);
            guard.execute_zero_deadline = Some(execute_zero_deadline_err);
            guard.schedule_zero_deadline = Some(schedule_zero_deadline_err);
            Ok(PromisePayload::text("invalid-config-checked"))
        })
    }
}

/// Domain-specific language (DSL) for Story 5 child steps, handles, and replay scenarios.
struct PromiseChildrenDsl<'a> {
    env: &'a mut ChildrenTestDriver,
    registry: ActionRegistry,
    roots: BTreeMap<String, String>,
    handles: BTreeMap<String, TaskHandle<LocalStoreTransport<MemoryPromiseStore>>>,
    promises: BTreeMap<String, Promise>,
    errors: BTreeMap<String, ErrorTrace<WorkerError>>,
    runs_a: Arc<AtomicUsize>,
    runs_b: Arc<AtomicUsize>,
    flag_a: Arc<AtomicBool>,
    flag_b: Arc<AtomicBool>,
    child_id_slot: Arc<Mutex<Option<PromiseId>>>,
    names_slot: Arc<Mutex<Vec<String>>>,
    bools_slot: Arc<Mutex<Vec<bool>>>,
    status_slot: Arc<Mutex<Option<TaskStatus>>>,
    inspection_state: Arc<Mutex<HandleInspectionState>>,
    deadline_state: Arc<Mutex<DeadlineExpansionState>>,
    invalid_config_state: Arc<Mutex<InvalidChildConfigState>>,
    observed_blocked_parent: Option<Promise>,
    stale_ctx: Option<TaskContext>,
}

impl<'a> PromiseChildrenDsl<'a> {
    fn new(env: &'a mut ChildrenTestDriver) -> Self {
        Self {
            env,
            registry: ActionRegistry::new(),
            roots: BTreeMap::new(),
            handles: BTreeMap::new(),
            promises: BTreeMap::new(),
            errors: BTreeMap::new(),
            runs_a: Arc::new(AtomicUsize::new(0)),
            runs_b: Arc::new(AtomicUsize::new(0)),
            flag_a: Arc::new(AtomicBool::new(false)),
            flag_b: Arc::new(AtomicBool::new(false)),
            child_id_slot: Arc::new(Mutex::new(None)),
            names_slot: Arc::new(Mutex::new(Vec::new())),
            bools_slot: Arc::new(Mutex::new(Vec::new())),
            status_slot: Arc::new(Mutex::new(None)),
            inspection_state: Arc::new(Mutex::new(HandleInspectionState::default())),
            deadline_state: Arc::new(Mutex::new(DeadlineExpansionState::default())),
            invalid_config_state: Arc::new(Mutex::new(InvalidChildConfigState::default())),
            observed_blocked_parent: None,
            stale_ctx: None,
        }
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    async fn given_parent_task_for_local_child_step(&mut self) {
        self.registry
            .register_instance(LocalChildParentTask {
                runs: self.runs_a.clone(),
            })
            .expect("register LocalChildParentTask");
        let root = self.env.root_alias("order_42_local");
        let handle = self
            .env
            .client
            .create_remote(
                "local_child_parent",
                "1.0.0",
                PromisePayload::text("item-1"),
            )
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule local child parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_parent_for_scheduling_durable_action_remotely(&mut self) {
        self.registry
            .register::<charge_card>()
            .expect("register charge_card");
        self.registry
            .register_instance(ScheduleActionChildParentTask {
                local_runs: self.runs_a.clone(),
                is_created: self.flag_a.clone(),
                has_task_id: self.flag_b.clone(),
                child_id: self.child_id_slot.clone(),
            })
            .expect("register ScheduleActionChildParentTask");
        let root = self.env.root_alias("order_42_create_schedule");
        let handle = self
            .env
            .client
            .create_remote(
                "schedule_action_child_parent",
                "1.0.0",
                PromisePayload::text("card-1"),
            )
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule action child parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_parent_and_charge_card_handlers_registered(&mut self) {
        self.registry
            .register::<charge_card>()
            .expect("register charge_card");
        self.registry
            .register_instance(RemoteChildParentTask {
                is_created: self.flag_a.clone(),
                has_task_id: self.flag_b.clone(),
                child_id: self.child_id_slot.clone(),
            })
            .expect("register RemoteChildParentTask");
        let root = self.env.root_alias("order_42_remote");
        let handle = self
            .env
            .client
            .create_remote(
                "remote_child_parent",
                "1.0.0",
                PromisePayload::text("card-1"),
            )
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule remote child parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_root_task_that_schedules_charge_with_receipt(&mut self) {
        self.registry
            .register::<charge_with_receipt>()
            .expect("register charge_with_receipt");
        self.registry
            .register_instance(NestedLineageParentTask {
                observed_child_id: self.child_id_slot.clone(),
            })
            .expect("register NestedLineageParentTask");
        let root = self.env.root_alias("order_42_nested");
        let handle = self
            .env
            .client
            .create_remote(
                "nested_lineage_parent",
                "1.0.0",
                PromisePayload::text("tx-77"),
            )
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule nested lineage parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_parent_task_for_auto_derived_versions(&mut self) {
        self.registry
            .register_instance(AutoDerivedVersionParentTask {
                observed_names: self.names_slot.clone(),
            })
            .expect("register AutoDerivedVersionParentTask");
        let root = self.env.root_alias("order_42_versions");
        let handle = self
            .env
            .client
            .create_remote("auto_version_parent", "1.0.0", PromisePayload::text("same"))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule auto version parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_parent_task_for_handle_inspect_and_cancel(&mut self) {
        self.registry
            .register_instance(HandleInspectAndCancelParentTask {
                state: self.inspection_state.clone(),
            })
            .expect("register HandleInspectAndCancelParentTask");
        let root = self.env.root_alias("order_42_cancel");
        let handle = self
            .env
            .client
            .create_remote(
                "inspect_cancel_parent",
                "1.0.0",
                PromisePayload::text("slow-work"),
            )
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule inspect cancel parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_parent_task_for_detached_child(&mut self) {
        self.registry
            .register_instance(DetachedChildParentTask {
                observed_parent_status_after_spawn: self.status_slot.clone(),
            })
            .expect("register DetachedChildParentTask");
        let root = self.env.root_alias("order_42_detached");
        let handle = self
            .env
            .client
            .create_remote(
                "detached_child_parent",
                "1.0.0",
                PromisePayload::text("audit-entry"),
            )
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule detached child parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_worker_1_completed_step1_scheduled_step2_and_lost_lease(&mut self) {
        self.registry
            .register::<remote_step2>()
            .expect("register remote_step2");
        self.registry
            .register_instance(ReplayParentTask {
                step1_runs: self.runs_a.clone(),
                step3_runs: self.runs_b.clone(),
                step2_existing_flags: self.bools_slot.clone(),
                step2_child_id: self.child_id_slot.clone(),
            })
            .expect("register ReplayParentTask");
        let root = self.env.root_alias("order_42_replay");
        let handle = self
            .env
            .client
            .create_remote("replay_parent", "1.0.0", PromisePayload::text("job-1"))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule replay parent");

        let worker_1 = self.env.worker_a(self.registry.clone());
        let mut first_attempt = worker_1.dispatch_promise(handle.id());
        assert!(
            futures_lite::future::poll_once(&mut first_attempt)
                .await
                .is_none(),
            "Worker 1 must park while waiting for remote step 2"
        );
        drop(first_attempt);

        // Expire Worker 1's 30-second lease so Worker 2 can take over later.
        self.env.fixture.advance_ms(35_000);
        let _ = self
            .env
            .store
            .expire_lease(handle.id())
            .await
            .expect("expire Worker 1 lease");

        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn and_remote_step2_settled_resolved_on_another_worker(&mut self) {
        let step2_id = self
            .child_id_slot
            .lock()
            .expect("lock step2 id")
            .expect("step2 must have been scheduled by Worker 1");
        let worker_b = self.env.worker_b(self.registry.clone());
        let settled_step2 = worker_b
            .dispatch_promise(step2_id)
            .await
            .expect("step2 must settle Resolved");
        assert_eq!(settled_step2.status, PromiseStatus::Resolved);
    }

    async fn given_worker_1_left_unsettled_pending_taskless_child(&mut self) {
        self.registry
            .register_instance(ResurrectChildParentTask {
                step1_runs: self.runs_a.clone(),
            })
            .expect("register ResurrectChildParentTask");
        let root = self.env.root_alias("order_42_resurrect");
        let handle = self
            .env
            .client
            .create_remote("resurrect_parent", "1.0.0", PromisePayload::text("payload"))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule resurrect parent");

        // Worker 1 locks the parent with fence 1 and creates a Pending taskless child, then crashes.
        let locked = self
            .env
            .store
            .lock_task(self.env.sign_worker_a(LockTaskRequest {
                promise_id: handle.id(),
                lease_duration_ms: 30_000,
            }))
            .await
            .expect("Worker 1 locks parent");
        let fence = locked.task.as_ref().expect("task present").fence;
        assert_eq!(fence, 1);

        let child_name = format!("{root}.step1");
        let created = self
            .env
            .store
            .create_promise(self.env.sign_worker_a(CreatePromiseRequest {
                unique_name: child_name,
                root_scope: root.clone(),
                parent: Some(handle.id()),
                parent_fence: Some(fence),
                detached: false,
                action_name: "step1".to_owned(),
                version: Some("1.0.0".to_owned()),
                data: PromisePayload::text("payload"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(locked.deadline),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            }))
            .await
            .expect("Worker 1 creates pending taskless child");
        assert!(created.is_created());
        assert_eq!(created.status(), PromiseStatus::Pending);

        // Expire Worker 1's lease to simulate Worker 1 crash.
        self.env.fixture.advance_ms(35_000);
        let _ = self
            .env
            .store
            .expire_lease(handle.id())
            .await
            .expect("expire Worker 1 lease");

        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_worker_1_stale_context_after_worker_2_locked_parent(&mut self) {
        let root = self.env.root_alias("order_42_stale");
        let handle = self
            .env
            .client
            .create_remote("stale_parent", "1.0.0", PromisePayload::text("work"))
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule stale parent");

        let locked_v1 = self
            .env
            .store
            .lock_task(self.env.sign_worker_a(LockTaskRequest {
                promise_id: handle.id(),
                lease_duration_ms: 30_000,
            }))
            .await
            .expect("Worker 1 locks parent");
        assert_eq!(locked_v1.task.as_ref().expect("task").fence, 1);

        let limits = self.env.transport.name_limits();
        let segment = NameSegment::parse(&root, limits).expect("valid root segment");
        let promise_name = PromiseName::root(segment, limits).expect("valid root name");
        let stale_ctx = TaskContext::new(
            self.env.fixture.ctx.fork(),
            locked_v1.id,
            promise_name,
            locked_v1.root_scope,
            locked_v1.action_name,
            locked_v1.version,
            1,
            locked_v1.deadline,
            locked_v1.document_version,
            self.env.transport.clone(),
            Arc::new(self.env.fixture.worker_a.clone()),
        );

        // Expire Worker 1's lease (fence 1 -> 2) and let Worker 2 acquire fence 3.
        self.env.fixture.advance_ms(35_000);
        let _ = self
            .env
            .store
            .expire_lease(handle.id())
            .await
            .expect("expire Worker 1 lease");
        let locked_v2 = self
            .env
            .store
            .lock_task(self.env.sign_worker_b(LockTaskRequest {
                promise_id: handle.id(),
                lease_duration_ms: 30_000,
            }))
            .await
            .expect("Worker 2 locks parent with fence 3");
        assert_eq!(locked_v2.task.as_ref().expect("task").fence, 3);

        self.stale_ctx = Some(stale_ctx);
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_parent_with_60s_deadline_and_300s_max_deadline_ceiling(&mut self) {
        self.env
            .reconfigure(PromiseConfig::default().with_max_deadline_duration_ms(300_000));
        self.registry
            .register_instance(DeadlineExpansionParentTask {
                state: self.deadline_state.clone(),
            })
            .expect("register DeadlineExpansionParentTask");
        let root = self.env.root_alias("order_42_deadline");
        let handle = self
            .env
            .client
            .create_remote(
                "deadline_expansion_parent",
                "1.0.0",
                PromisePayload::empty(),
            )
            .with_root_id(&root)
            .with_deadline_ms(60_000)
            .schedule()
            .await
            .expect("schedule 60s parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    async fn given_running_parent_for_invalid_child_config(&mut self) {
        self.registry
            .register_instance(InvalidChildConfigParentTask {
                state: self.invalid_config_state.clone(),
            })
            .expect("register InvalidChildConfigParentTask");
        let root = self.env.root_alias("order_42_invalid");
        let handle = self
            .env
            .client
            .create_remote("invalid_config_parent", "1.0.0", PromisePayload::empty())
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule invalid config parent");
        self.roots.insert("main".to_owned(), root);
        self.handles.insert("main".to_owned(), handle);
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    async fn when_worker_dispatches_main_parent(&mut self) {
        let handle = self.handles.get("main").expect("main handle");
        let worker = self.env.worker_a(self.registry.clone());
        let settled = worker
            .dispatch_promise(handle.id())
            .await
            .expect("parent task must resolve");
        self.promises.insert("main".to_owned(), settled);
    }

    async fn when_worker_2_dispatches_main_parent(&mut self) {
        let handle = self.handles.get("main").expect("main handle");
        let worker_2 = self.env.worker_b(self.registry.clone());
        let settled = worker_2
            .dispatch_promise(handle.id())
            .await
            .expect("Worker 2 parent dispatch must resolve");
        self.promises.insert("main".to_owned(), settled);
    }

    async fn when_parent_schedules_child_blocks_and_worker_completes_child(&mut self) {
        let handle = self.handles.get("main").expect("main handle");
        let worker_a = self.env.worker_a(self.registry.clone());
        let mut parent_fut = worker_a.dispatch_promise(handle.id());

        // Poll once so the parent schedules the remote child and parks on ChildHandle::wait().
        assert!(
            futures_lite::future::poll_once(&mut parent_fut)
                .await
                .is_none(),
            "parent must wait while remote child is still pending"
        );

        let blocked_snapshot = self
            .env
            .store
            .get_by_id(handle.id())
            .await
            .expect("get parent snapshot")
            .expect("parent must exist");
        self.observed_blocked_parent = Some(blocked_snapshot);

        let child_id = self
            .child_id_slot
            .lock()
            .expect("lock child id")
            .expect("child must have been scheduled");
        let worker_b = self.env.worker_b(self.registry.clone());
        let settled_child = worker_b
            .dispatch_promise(child_id)
            .await
            .expect("child task must resolve");
        self.promises.insert("child".to_owned(), settled_child);

        let settled_parent = parent_fut.await.expect("parent must resolve after child");
        self.promises.insert("main".to_owned(), settled_parent);
    }

    async fn when_stale_worker_1_attempts_to_spawn_rogue_child(&mut self) {
        let stale_ctx = self.stale_ctx.as_ref().expect("stale TaskContext");
        let err = stale_ctx
            .create(ReceiptAction, PromisePayload::text("rogue-data"))
            .with_child_id("rogue")
            .execute()
            .await
            .expect_err("stale fence must fail child creation");
        self.errors.insert("stale".to_owned(), err);
    }

    // -------------------------------------------------------------------------
    // Then / And steps
    // -------------------------------------------------------------------------

    async fn then_store_records_taskless_validate_child_under_parent(&self) {
        let root = self.roots.get("main").expect("main root");
        let parent = self.handles.get("main").expect("main handle");
        let child_name = format!("{root}.validate");
        let child = self
            .env
            .store
            .get_by_name(&child_name)
            .await
            .expect("get child by name")
            .expect("taskless child must exist");
        assert_eq!(child.unique_name, child_name);
        assert_eq!(child.root_scope, *root);
        assert_eq!(child.root, Some(parent.id()));
        assert_eq!(child.parent, Some(parent.id()));
        assert!(!child.detached);
        assert!(child.task.is_none());
        assert_eq!(child.status, PromiseStatus::Resolved);
        assert_eq!(
            child.result,
            Some(PromisePayload::text("validated-1.0.0:item-1"))
        );
    }

    fn and_parent_settled_resolved_with_combined_local_child_output(&self) {
        let parent = self.promises.get("main").expect("main settled");
        assert_eq!(parent.status, PromiseStatus::Resolved);
        assert_eq!(
            parent.result,
            Some(PromisePayload::text("parent+validated-1.0.0:item-1"))
        );
        assert_eq!(self.runs_a.load(Ordering::SeqCst), 1);
    }

    fn then_parent_blocked_with_active_lock_and_child_handle_reported_created(&self) {
        let blocked = self
            .observed_blocked_parent
            .as_ref()
            .expect("blocked parent snapshot");
        let task = blocked.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Blocked);
        assert!(task.locked_by.is_some());
        assert!(self.flag_a.load(Ordering::SeqCst));
        assert!(self.flag_b.load(Ordering::SeqCst));
    }

    async fn and_scheduled_action_child_used_action_name_and_version_without_local_run(&self) {
        assert_eq!(
            self.runs_a.load(Ordering::SeqCst),
            0,
            "schedule() must not run the DurableAction locally"
        );
        let root = self.roots.get("main").expect("main root");
        let child_name = format!("{root}.charge_action");
        let stored = self
            .env
            .store
            .get_by_name(&child_name)
            .await
            .expect("get scheduled action child")
            .expect("scheduled action child must exist");
        assert_eq!(stored.action_name, "charge_card");
        assert_eq!(stored.version, "1.0.0");
        assert!(stored.task.is_some());
    }

    fn and_child_fulfilled_and_parent_unblocked_and_settled_resolved(&self) {
        let child = self.promises.get("child").expect("child settled");
        assert_eq!(child.status, PromiseStatus::Resolved);
        assert_eq!(child.result, Some(PromisePayload::text("charged:card-1")));
        assert_eq!(
            child.settled_by.as_ref(),
            Some(self.env.fixture.worker_b.public_key())
        );
        assert_eq!(
            child.task.as_ref().expect("child task").settled_by.as_ref(),
            Some(self.env.fixture.worker_b.public_key())
        );

        let parent = self.promises.get("main").expect("main settled");
        assert_eq!(parent.status, PromiseStatus::Resolved);
        assert_eq!(
            parent.result,
            Some(PromisePayload::text("order-complete:charged:card-1"))
        );
        assert_eq!(
            parent.settled_by.as_ref(),
            Some(self.env.fixture.worker_a.public_key())
        );
        assert_eq!(
            parent
                .task
                .as_ref()
                .expect("parent task")
                .settled_by
                .as_ref(),
            Some(self.env.fixture.worker_a.public_key())
        );
    }

    async fn then_sub_child_has_double_colon_name_and_root_and_parent_lineage(&self) {
        let root = self.roots.get("main").expect("main root");
        let root_handle = self.handles.get("main").expect("main handle");
        let charge_name = format!("{root}.charge");
        let receipt_name = format!("{root}.charge::receipt");

        let charge = self
            .env
            .store
            .get_by_name(&charge_name)
            .await
            .expect("get charge")
            .expect("charge child must exist");
        let receipt = self
            .env
            .store
            .get_by_name(&receipt_name)
            .await
            .expect("get receipt")
            .expect("nested sub-child must exist");

        assert_eq!(receipt.unique_name, receipt_name);
        assert_eq!(receipt.root_scope, *root);
        assert_eq!(receipt.root, Some(root_handle.id()));
        assert_eq!(receipt.parent, Some(charge.id));
        assert_eq!(receipt.status, PromiseStatus::Resolved);
        assert_eq!(receipt.result, Some(PromisePayload::text("receipt:tx-77")));
    }

    async fn then_v1_and_v2_derived_distinct_nested_names_and_both_succeeded(&self) {
        let root = self.roots.get("main").expect("main root");
        let names = self.names_slot.lock().expect("lock names").clone();
        assert_eq!(names.len(), 2);
        assert_ne!(names[0], names[1]);
        let prefix = format!("{root}.validate_order-");
        assert!(
            names[0].starts_with(&prefix),
            "expected {prefix} prefix, got {}",
            names[0]
        );
        assert!(
            names[1].starts_with(&prefix),
            "expected {prefix} prefix, got {}",
            names[1]
        );

        let p1 = self
            .env
            .store
            .get_by_name(&names[0])
            .await
            .expect("get p1")
            .expect("p1 must exist");
        let p2 = self
            .env
            .store
            .get_by_name(&names[1])
            .await
            .expect("get p2")
            .expect("p2 must exist");
        assert_ne!(p1.id, p2.id);
        assert_eq!(p1.version, "1.0.0");
        assert_eq!(p2.version, "2.0.0");
        assert_eq!(p1.status, PromiseStatus::Resolved);
        assert_eq!(p2.status, PromiseStatus::Resolved);
    }

    fn then_cancel_refresh_and_wait_reported_cancelled_and_parent_unblocked(&self) {
        let root = self.roots.get("main").expect("main root");
        let guard = self.inspection_state.lock().expect("lock inspection state");

        let summary = guard.summary.as_ref().expect("summary captured");
        assert_eq!(summary.unique_name, format!("{root}.slow"));
        assert_eq!(summary.action_name, "slow_job");
        assert_eq!(summary.version, "1.0.0");

        let cancelled = guard
            .cancelled_promise
            .as_ref()
            .expect("cancelled promise captured");
        assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);
        assert_eq!(
            cancelled.settled_by.as_ref(),
            Some(self.env.fixture.worker_a.public_key())
        );
        assert_eq!(
            cancelled
                .task
                .as_ref()
                .expect("cancelled task")
                .settled_by
                .as_ref(),
            Some(self.env.fixture.worker_a.public_key())
        );

        let refreshed = guard
            .refreshed_promise
            .as_ref()
            .expect("refreshed promise captured");
        assert_eq!(refreshed.status, PromiseStatus::RejectedCancelled);

        let wait_err = guard.wait_error.as_ref().expect("wait error captured");
        assert!(
            matches!(wait_err.current_context(), WorkerError::Cancelled(_)),
            "expected WorkerError::Cancelled, got {:?}",
            wait_err.current_context()
        );

        let parent = self.promises.get("main").expect("main settled");
        assert_eq!(parent.status, PromiseStatus::Resolved);
        assert_eq!(
            parent.result,
            Some(PromisePayload::text("parent-unblocked-cleanly"))
        );
    }

    async fn then_detached_child_is_pending_and_parent_settled_without_blocking(&self) {
        let root = self.roots.get("main").expect("main root");
        let audit_name = format!("{root}.audit");
        let audit = self
            .env
            .store
            .get_by_name(&audit_name)
            .await
            .expect("get audit child")
            .expect("detached child must exist");
        assert!(audit.detached);
        assert_eq!(audit.status, PromiseStatus::Pending);

        let observed_status = *self.status_slot.lock().expect("lock observed status");
        assert_eq!(observed_status, Some(TaskStatus::Locked));

        let parent = self.promises.get("main").expect("main settled");
        assert_eq!(parent.status, PromiseStatus::Resolved);
        assert_eq!(
            parent.result,
            Some(PromisePayload::text("parent-finished-independently"))
        );
    }

    fn then_replay_skipped_step1_observed_existing_step2_and_finished_step3(&self) {
        assert_eq!(
            self.runs_a.load(Ordering::SeqCst),
            1,
            "step1 must not re-run on Worker 2 replay"
        );
        assert_eq!(
            self.runs_b.load(Ordering::SeqCst),
            1,
            "step3 must run once on Worker 2"
        );

        let flags = self.bools_slot.lock().expect("lock step2 flags");
        assert_eq!(
            *flags,
            vec![false, true],
            "Worker 1 must see created (false) and Worker 2 must see existing (true)"
        );

        let parent = self.promises.get("main").expect("main settled");
        assert_eq!(parent.status, PromiseStatus::Resolved);
        assert_eq!(
            parent.result,
            Some(PromisePayload::text(
                "step1-done:job-1|step2-remote:job-1|step3-done:job-1"
            ))
        );
    }

    async fn then_worker_2_resurrected_and_settled_step1_and_parent(&self) {
        let root = self.roots.get("main").expect("main root");
        let child_name = format!("{root}.step1");
        let child = self
            .env
            .store
            .get_by_name(&child_name)
            .await
            .expect("get resurrected child")
            .expect("resurrected child must exist");
        assert_eq!(child.status, PromiseStatus::Resolved);
        assert_eq!(
            child.requester_identity,
            *self.env.fixture.worker_a.public_key()
        );
        assert_eq!(
            child.settled_by.as_ref(),
            Some(self.env.fixture.worker_b.public_key())
        );
        assert_eq!(
            child.result,
            Some(PromisePayload::text("step1-done:payload"))
        );
        assert_eq!(self.runs_a.load(Ordering::SeqCst), 1);

        let parent = self.promises.get("main").expect("main settled");
        assert_eq!(parent.status, PromiseStatus::Resolved);
        assert_eq!(
            parent.settled_by.as_ref(),
            Some(self.env.fixture.worker_b.public_key())
        );
        assert_eq!(
            parent
                .task
                .as_ref()
                .expect("parent task")
                .settled_by
                .as_ref(),
            Some(self.env.fixture.worker_b.public_key())
        );
        assert_eq!(
            parent.result,
            Some(PromisePayload::text("resurrected:step1-done:payload"))
        );
    }

    async fn then_stale_creation_failed_with_fence_mismatch_and_stored_no_rogue_child(&self) {
        let err = self.errors.get("stale").expect("stale error");
        assert!(
            matches!(
                err.current_context(),
                WorkerError::Store(PromiseStoreError::FenceMismatch | PromiseStoreError::NotOwner)
            ),
            "expected WorkerError::Store(FenceMismatch | NotOwner), got {:?}",
            err.current_context()
        );

        let root = self.roots.get("main").expect("main root");
        let rogue_name = format!("{root}.rogue");
        let rogue = self
            .env
            .store
            .get_by_name(&rogue_name)
            .await
            .expect("get rogue child");
        assert!(rogue.is_none(), "stale fence must not store a rogue child");
    }

    fn then_parent_deadline_expanded_to_120s_and_rejected_600s_with_invalid_deadline(&self) {
        let guard = self.deadline_state.lock().expect("lock deadline state");
        let initial = guard
            .initial_parent_deadline
            .expect("initial parent deadline");
        let child_120s = guard.child_120s_deadline.expect("child 120s deadline");
        let expanded = guard
            .parent_deadline_after_120s
            .expect("expanded parent deadline");
        let after_rejected = guard
            .parent_deadline_after_600s_rejected
            .expect("parent deadline after rejected child");

        assert!(child_120s > initial);
        assert_eq!(expanded, child_120s);
        assert_eq!(after_rejected, expanded);

        let err = guard
            .excessive_child_error
            .as_ref()
            .expect("600s child error");
        assert!(
            matches!(
                err.current_context(),
                WorkerError::Store(PromiseStoreError::InvalidDeadline)
            ),
            "expected WorkerError::Store(InvalidDeadline), got {:?}",
            err.current_context()
        );
    }

    async fn then_invalid_child_id_and_zero_deadline_failed_without_storing(&self) {
        {
            let guard = self
                .invalid_config_state
                .lock()
                .expect("lock invalid config state");

            assert!(
                matches!(
                    guard
                        .execute_bad_id
                        .as_ref()
                        .expect("execute bad id err")
                        .current_context(),
                    WorkerError::Store(PromiseStoreError::InvalidSegment)
                ),
                "execute with bad.child must return InvalidSegment"
            );
            assert!(
                matches!(
                    guard
                        .schedule_bad_id
                        .as_ref()
                        .expect("schedule bad id err")
                        .current_context(),
                    WorkerError::Store(PromiseStoreError::InvalidSegment)
                ),
                "schedule with bad.child must return InvalidSegment"
            );
            assert!(
                matches!(
                    guard
                        .execute_zero_deadline
                        .as_ref()
                        .expect("execute zero deadline err")
                        .current_context(),
                    WorkerError::InvalidConfig(_)
                ),
                "execute with deadline_ms(0) must return InvalidConfig"
            );
            assert!(
                matches!(
                    guard
                        .schedule_zero_deadline
                        .as_ref()
                        .expect("schedule zero deadline err")
                        .current_context(),
                    WorkerError::InvalidConfig(_)
                ),
                "schedule with deadline_ms(0) must return InvalidConfig"
            );
        }

        let root = self.roots.get("main").expect("main root");
        for suffix in ["valid_zero_exec", "valid_zero_sched"] {
            let name = format!("{root}.{suffix}");
            let found = self
                .env
                .store
                .get_by_name(&name)
                .await
                .expect("query store for rejected child");
            assert!(found.is_none(), "rejected child {name} must not be stored");
        }
    }

    async fn given_three_tasks_for_settled_by_audit(&mut self) {
        self.registry
            .register::<charge_card>()
            .expect("register charge_card");

        let settled_root = self.env.root_alias("audit_settled");
        let settled_handle = self
            .env
            .client
            .task::<charge_card>(PromisePayload::text("ok"))
            .with_root_id(&settled_root)
            .schedule()
            .await
            .expect("schedule settled audit task");
        assert!(settled_handle.initial_promise().settled_by.is_none());
        assert!(settled_handle
            .initial_promise()
            .task
            .as_ref()
            .expect("task present")
            .settled_by
            .is_none());

        let cancelled_root = self.env.root_alias("audit_cancelled");
        let cancelled_handle = self
            .env
            .client
            .task::<charge_card>(PromisePayload::text("cancel"))
            .with_root_id(&cancelled_root)
            .schedule()
            .await
            .expect("schedule cancelled audit task");

        let expired_root = self.env.root_alias("audit_expired");
        let expired_handle = self
            .env
            .client
            .task::<charge_card>(PromisePayload::text("expire"))
            .with_root_id(&expired_root)
            .with_deadline_ms(5_000)
            .schedule()
            .await
            .expect("schedule expired audit task");

        self.handles
            .insert("audit_settled".to_owned(), settled_handle);
        self.handles
            .insert("audit_cancelled".to_owned(), cancelled_handle);
        self.handles
            .insert("audit_expired".to_owned(), expired_handle);
    }

    async fn when_tasks_are_settled_cancelled_and_expired(&mut self) {
        let settled_id = self
            .handles
            .get("audit_settled")
            .expect("settled handle")
            .id();
        let worker_a = self.env.worker_a(self.registry.clone());
        let settled = worker_a
            .dispatch_promise(settled_id)
            .await
            .expect("settle audit task");
        self.promises.insert("audit_settled".to_owned(), settled);

        let cancelled = self
            .handles
            .get("audit_cancelled")
            .expect("cancelled handle")
            .cancel(Some(PromisePayload::text("stopped")))
            .await
            .expect("cancel audit task");
        self.promises
            .insert("audit_cancelled".to_owned(), cancelled);

        let expired_id = self
            .handles
            .get("audit_expired")
            .expect("expired handle")
            .id();
        self.env.fixture.advance_ms(6_000);
        let expired = self
            .env
            .store
            .expire_deadline(expired_id)
            .await
            .expect("expire audit task");
        self.promises.insert("audit_expired".to_owned(), expired);
    }

    fn then_settled_by_matches_signer_for_settle_and_cancel_and_is_none_for_expiry(&self) {
        let settled = self.promises.get("audit_settled").expect("audit_settled");
        assert_eq!(settled.status, PromiseStatus::Resolved);
        assert_eq!(
            settled.settled_by.as_ref(),
            Some(self.env.fixture.worker_a.public_key())
        );
        assert_eq!(
            settled
                .task
                .as_ref()
                .expect("settled task")
                .settled_by
                .as_ref(),
            Some(self.env.fixture.worker_a.public_key())
        );

        let cancelled = self
            .promises
            .get("audit_cancelled")
            .expect("audit_cancelled");
        assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);
        assert_eq!(
            cancelled.settled_by.as_ref(),
            Some(self.env.fixture.requester.public_key())
        );
        assert_eq!(
            cancelled
                .task
                .as_ref()
                .expect("cancelled task")
                .settled_by
                .as_ref(),
            Some(self.env.fixture.requester.public_key())
        );

        let expired = self.promises.get("audit_expired").expect("audit_expired");
        assert_eq!(expired.status, PromiseStatus::RejectedTimeout);
        assert_eq!(expired.settled_by, None);
        assert_eq!(
            expired.task.as_ref().expect("expired task").settled_by,
            None
        );
    }
}

/// Async fixture owning one child-steps driver instance.
struct ChildrenFixture {
    driver: ChildrenTestDriver,
}

impl AsyncFixture for ChildrenFixture {
    type ProtocolDriver = ChildrenTestDriver;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: ChildrenTestDriver::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut ChildrenTestDriver {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 5 Feature 01: Child steps, handles, and idempotent replay.
struct PromiseChildrenSpec<'a> {
    dsl: PromiseChildrenDsl<'a>,
}

impl<'a> Deref for PromiseChildrenSpec<'a> {
    type Target = PromiseChildrenDsl<'a>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl DerefMut for PromiseChildrenSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

// `ewe_specs::specification(..., async_fixture)` requires every `#[scenario]` to be `async fn`.
#[allow(clippy::unused_async)]
#[specification(tests = children_cases, async_fixture)]
impl<'a> PromiseChildrenSpec<'a> {
    pub(crate) fn new(fixture: &'a mut ChildrenFixture) -> Self {
        Self {
            dsl: PromiseChildrenDsl::new(&mut fixture.driver),
        }
    }

    // -------------------------------------------------------------------------
    // Rule 1: TaskContext spawns nested local child steps and remote child tasks
    // with automatic lineage and fencing (Scenarios 1..=5)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn parent_task_executes_local_child_step_and_settles_resolved(&mut self) {
        self.given_parent_task_for_local_child_step().await;
        self.when_worker_dispatches_main_parent().await;
        self.then_store_records_taskless_validate_child_under_parent()
            .await;
        self.and_parent_settled_resolved_with_combined_local_child_output();
    }

    #[scenario]
    #[valtron::test]
    pub async fn parent_task_schedules_remote_child_task_and_awaits_child_handle_wait(&mut self) {
        self.given_parent_and_charge_card_handlers_registered()
            .await;
        self.when_parent_schedules_child_blocks_and_worker_completes_child()
            .await;
        self.then_parent_blocked_with_active_lock_and_child_handle_reported_created();
        self.and_child_fulfilled_and_parent_unblocked_and_settled_resolved();
    }

    #[scenario]
    #[valtron::test]
    pub async fn parent_task_schedules_durable_action_via_create_schedule_and_awaits_remote_resolution(
        &mut self,
    ) {
        self.given_parent_for_scheduling_durable_action_remotely()
            .await;
        self.when_parent_schedules_child_blocks_and_worker_completes_child()
            .await;
        self.then_parent_blocked_with_active_lock_and_child_handle_reported_created();
        self.and_scheduled_action_child_used_action_name_and_version_without_local_run()
            .await;
        self.and_child_fulfilled_and_parent_unblocked_and_settled_resolved();
    }

    #[scenario]
    #[valtron::test]
    pub async fn nested_sub_child_inside_child_task_extends_lineage_with_double_colons(&mut self) {
        self.given_root_task_that_schedules_charge_with_receipt()
            .await;
        self.when_parent_schedules_child_blocks_and_worker_completes_child()
            .await;
        self.then_sub_child_has_double_colon_name_and_root_and_parent_lineage()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn auto_derived_child_segment_bakes_version_into_compact_id_without_colliding_across_versions(
        &mut self,
    ) {
        self.given_parent_task_for_auto_derived_versions().await;
        self.when_worker_dispatches_main_parent().await;
        self.then_v1_and_v2_derived_distinct_nested_names_and_both_succeeded()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn parent_task_inspects_child_handle_metadata_refreshes_and_cancels_scheduled_child(
        &mut self,
    ) {
        self.given_parent_task_for_handle_inspect_and_cancel().await;
        self.when_worker_dispatches_main_parent().await;
        self.then_cancel_refresh_and_wait_reported_cancelled_and_parent_unblocked();
    }

    // -------------------------------------------------------------------------
    // Rule 2: Detached children do not block parent settlement (Scenario 6)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn detached_child_keeps_parent_locked_and_allows_independent_settlement(&mut self) {
        self.given_parent_task_for_detached_child().await;
        self.when_worker_dispatches_main_parent().await;
        self.then_detached_child_is_pending_and_parent_settled_without_blocking()
            .await;
    }

    // -------------------------------------------------------------------------
    // Rule 3: Idempotent replay fast-forwards past settled children and
    // resurrects unsettled taskless children (Scenarios 7..=8)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn replaying_parent_task_on_second_worker_skips_already_settled_local_and_remote_children(
        &mut self,
    ) {
        self.given_worker_1_completed_step1_scheduled_step2_and_lost_lease()
            .await;
        self.and_remote_step2_settled_resolved_on_another_worker()
            .await;
        self.when_worker_2_dispatches_main_parent().await;
        self.then_replay_skipped_step1_observed_existing_step2_and_finished_step3();
    }

    #[scenario]
    #[valtron::test]
    pub async fn replaying_parent_task_resurrects_and_settles_existing_pending_taskless_child(
        &mut self,
    ) {
        self.given_worker_1_left_unsettled_pending_taskless_child()
            .await;
        self.when_worker_2_dispatches_main_parent().await;
        self.then_worker_2_resurrected_and_settled_step1_and_parent()
            .await;
    }

    // -------------------------------------------------------------------------
    // Rule 4: Stale parent fence and invalid child configurations fail cleanly
    // (Scenarios 9..=11)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn stale_worker_with_expired_parent_lease_cannot_spawn_child_from_task_context(
        &mut self,
    ) {
        self.given_worker_1_stale_context_after_worker_2_locked_parent()
            .await;
        self.when_stale_worker_1_attempts_to_spawn_rogue_child()
            .await;
        self.then_stale_creation_failed_with_fence_mismatch_and_stored_no_rogue_child()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn non_detached_child_with_longer_deadline_expands_parent_deadline_up_to_max_deadline_duration_ms(
        &mut self,
    ) {
        self.given_parent_with_60s_deadline_and_300s_max_deadline_ceiling()
            .await;
        self.when_worker_dispatches_main_parent().await;
        self.then_parent_deadline_expanded_to_120s_and_rejected_600s_with_invalid_deadline();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_child_id_or_zero_relative_deadline_fails_before_touching_store(&mut self) {
        self.given_running_parent_for_invalid_child_config().await;
        self.when_worker_dispatches_main_parent().await;
        self.then_invalid_child_id_and_zero_deadline_failed_without_storing()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn settled_by_audit_tracks_signer_on_settle_and_cancel_and_is_none_on_expiry(
        &mut self,
    ) {
        self.given_three_tasks_for_settled_by_audit().await;
        self.when_tasks_are_settled_cancelled_and_expired().await;
        self.then_settled_by_matches_signer_for_settle_and_cancel_and_is_none_for_expiry();
    }
}

children_cases!(memory, ChildrenFixture);
