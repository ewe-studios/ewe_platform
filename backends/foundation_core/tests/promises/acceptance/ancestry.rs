//! Executable specification for Story 10 Feature 01: Flat ancestry group identifiers and ancestry snapshots.
//!
//! Structure:
//! - [`AncestryProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryAncestryDriver`] adapts [`MemoryPromiseStore`], [`DurableTaskClient`], and [`DurableWorker`].
//! - [`AncestryDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`AncestrySpec`] runs all 10 feature scenarios matching `01-ancestry-group-id.md`.

use super::valtron;
use crate::infra::helpers::promise_signer::{TestActorSigner, TestSignatureVerifier};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    normalize_ancestry_group_id, ActionRegistry, AncestrySnapshot, CanonicalSigningPayload,
    ClientConfig, CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome,
    CreateScheduleRequest, CreateTaskRequest, DurableTask, DurableTaskClient, DurableWorker,
    LocalStoreTransport, LockTaskRequest, MemoryPromiseStore, MisfirePolicy, OverlapPolicy,
    Promise, PromiseConfig, PromiseDocument, PromiseHandle, PromiseId, PromisePayload,
    PromiseStatus, PromiseStore, PromiseStoreError, PromiseTransport, QuarantinePolicy,
    QuarantineRecord, Schedule, SettlePromiseRequest, SettleTaskRequest, SignedRequest,
    TaskContext, TaskRunFuture, TaskStatus, TickSchedulesReport, WorkerConfig,
};
use foundation_core::valtron::SimulatedClock;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_DEADLINE_MS: u64 = 60_000;
const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_ACTION: &str = "sync_batch";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Summary of the end-to-end client and worker ancestry roundtrip.
#[derive(Clone, Debug)]
struct ClientWorkerFlowSummary {
    sync1_handle_ancestry: Option<AncestrySnapshot>,
    sync1_ctx_group_id: Option<String>,
    sync1_ctx_ancestry: Option<AncestrySnapshot>,
    child_handle_ancestry: Option<AncestrySnapshot>,
    sync2_handle_ancestry: Option<AncestrySnapshot>,
    sync2_ctx_group_id: Option<String>,
    sync2_ctx_ancestry: Option<AncestrySnapshot>,
    client_latest_all: AncestrySnapshot,
    client_latest_excluding_sync2: AncestrySnapshot,
    sync1_id: PromiseId,
    sync2_id: PromiseId,
}

/// Named actor roles available in ancestry scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    WorkerA,
}

/// Protocol boundary for flat ancestry group operations.
trait AncestryProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn configure(&mut self, config: PromiseConfig);

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn get_by_id(&self, id: PromiseId)
        -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseStoreError>>;

    fn create_schedule(
        &self,
        actor: ActorRole,
        req: CreateScheduleRequest,
    ) -> BoxFuture<'_, Result<CreateScheduleOutcome, PromiseStoreError>>;

    fn tick_schedules(&self) -> BoxFuture<'_, Result<TickSchedulesReport, PromiseStoreError>>;

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseStoreError>>;

    fn run_client_and_worker_flow(
        &self,
        group_id: String,
        child_group_id: String,
        sync1_root: String,
        sync2_root: String,
    ) -> BoxFuture<'_, Result<ClientWorkerFlowSummary, String>>;
}

/// Recorded observations captured by the worker handler during the client/worker scenario.
#[derive(Clone, Debug, Default)]
struct RecordedWorkerRun {
    group_id: Option<String>,
    ancestry: Option<AncestrySnapshot>,
    child_ancestry: Option<AncestrySnapshot>,
}

/// Durable task handler that reads `ctx.ancestry_latest()` and schedules a grouped child.
struct AncestrySyncTask {
    child_group_id: String,
    runs: Arc<Mutex<Vec<RecordedWorkerRun>>>,
}

impl DurableTask for AncestrySyncTask {
    fn action_name(&self) -> &'static str {
        "ledger_sync"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let child_group_id = self.child_group_id.clone();
        let runs = Arc::clone(&self.runs);
        Box::pin(async move {
            let group_id = ctx.ancestry_group_id().map(str::to_owned);
            let ancestry = ctx
                .ancestry_latest()
                .await
                .map_err(|err| PromisePayload::text(err.to_string()))?;

            let spawn_child = match &payload {
                PromisePayload::Json { value, .. } => value
                    .get("spawn_child")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
                _ => false,
            };

            let mut child_ancestry = None;
            if spawn_child {
                let child_handle = ctx
                    .create_remote("child_noop", "1.0.0", PromisePayload::empty())
                    .with_child_id("step1")
                    .with_ancestry_group_id(child_group_id)
                    .detached()
                    .schedule()
                    .await
                    .map_err(|err| PromisePayload::text(err.to_string()))?;
                child_ancestry = child_handle.ancestry().cloned();
            }

            if let Ok(mut guard) = runs.lock() {
                guard.push(RecordedWorkerRun {
                    group_id,
                    ancestry,
                    child_ancestry,
                });
            }

            let offset = match &payload {
                PromisePayload::Json { value, .. } => value
                    .get("offset")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0),
                _ => 0,
            };
            Ok(PromisePayload::json(json!({ "offset": offset })))
        })
    }
}

/// In-memory driver backed by [`MemoryPromiseStore`], [`DurableTaskClient`], and [`DurableWorker`].
struct MemoryAncestryDriver {
    clock: Arc<SimulatedClock>,
    ctx: Ctx,
    store: Arc<MemoryPromiseStore>,
    requester: TestActorSigner,
    worker_a: TestActorSigner,
}

impl Default for MemoryAncestryDriver {
    fn default() -> Self {
        Self::with_config(PromiseConfig::default())
    }
}

impl MemoryAncestryDriver {
    fn with_config(config: PromiseConfig) -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::with_seed(clock_dyn, 101);

        let verifier = Arc::new(TestSignatureVerifier::new());
        let requester = TestActorSigner::from_name("ancestry_requester");
        let worker_a = TestActorSigner::from_name("ancestry_worker_a");
        verifier.register(&requester);
        verifier.register(&worker_a);

        let store = Arc::new(MemoryPromiseStore::new(&ctx, verifier, config));

        Self {
            clock,
            ctx,
            store,
            requester,
            worker_a,
        }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.requester,
            ActorRole::WorkerA => &self.worker_a,
        }
    }

    fn sign<T: CanonicalSigningPayload>(&self, role: ActorRole, payload: T) -> SignedRequest<T> {
        SignedRequest::sign(self.signer(role), payload).expect("test signer must sign")
    }
}

impl AncestryProtocol for MemoryAncestryDriver {
    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.ctx.clock().wall_now())).unwrap_or(0)
    }

    fn advance_ms(&self, delta_ms: u64) {
        let delta = Duration::from_millis(delta_ms);
        self.clock.advance(delta);
        self.clock.advance_wall(delta);
    }

    fn configure(&mut self, config: PromiseConfig) {
        *self = Self::with_config(config);
    }

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_promise(signed).await })
    }

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_task(signed).await })
    }

    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_id(id).await })
    }

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.settle_promise(signed).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.lock_task(signed).await })
    }

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.settle_task(signed).await })
    }

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseStoreError>> {
        Box::pin(async move {
            self.store
                .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
                .await
        })
    }

    fn create_schedule(
        &self,
        actor: ActorRole,
        req: CreateScheduleRequest,
    ) -> BoxFuture<'_, Result<CreateScheduleOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_schedule(signed).await })
    }

    fn tick_schedules(&self) -> BoxFuture<'_, Result<TickSchedulesReport, PromiseStoreError>> {
        Box::pin(async move { self.store.tick_schedules().await })
    }

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseStoreError>> {
        Box::pin(async move {
            self.store
                .get_quarantine(action_name, version, scope_key)
                .await
        })
    }

    fn run_client_and_worker_flow(
        &self,
        group_id: String,
        child_group_id: String,
        sync1_root: String,
        sync2_root: String,
    ) -> BoxFuture<'_, Result<ClientWorkerFlowSummary, String>> {
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        let transport_dyn: Arc<dyn PromiseTransport> = transport.clone();
        let req_signer: Arc<dyn ActorSigner> = Arc::new(self.requester.clone());
        let worker_signer: Arc<dyn ActorSigner> = Arc::new(self.worker_a.clone());
        let client_ctx = self.ctx.fork();
        let worker_ctx = self.ctx.fork();
        let clock = Arc::clone(&self.clock);

        Box::pin(async move {
            let client =
                DurableTaskClient::new(transport, req_signer, client_ctx, ClientConfig::default());

            let runs = Arc::new(Mutex::new(Vec::<RecordedWorkerRun>::new()));
            let mut registry = ActionRegistry::new();
            registry
                .register_instance(AncestrySyncTask {
                    child_group_id,
                    runs: Arc::clone(&runs),
                })
                .map_err(|err| format!("register task failed: {err}"))?;

            let worker = DurableWorker::new(
                transport_dyn,
                worker_signer,
                worker_ctx,
                registry,
                WorkerConfig::default(),
            );

            let handle1 = client
                .create_remote(
                    "ledger_sync",
                    "1.0.0",
                    PromisePayload::json(json!({ "offset": 42, "spawn_child": true })),
                )
                .with_root_id(&sync1_root)
                .with_ancestry_group_id(&group_id)
                .schedule()
                .await
                .map_err(|err| format!("schedule sync1 failed: {err}"))?;
            let sync1_handle_ancestry = handle1.ancestry().cloned();
            let sync1_id = handle1.id();

            clock.advance(Duration::from_millis(10));
            clock.advance_wall(Duration::from_millis(10));
            worker
                .dispatch_promise(sync1_id)
                .await
                .map_err(|err| format!("dispatch sync1 failed: {err}"))?;

            clock.advance(Duration::from_millis(10));
            clock.advance_wall(Duration::from_millis(10));
            let handle2 = client
                .create_remote(
                    "ledger_sync",
                    "1.0.0",
                    PromisePayload::json(json!({ "offset": 84, "spawn_child": false })),
                )
                .with_root_id(&sync2_root)
                .with_ancestry_group_id(&group_id)
                .schedule()
                .await
                .map_err(|err| format!("schedule sync2 failed: {err}"))?;
            let sync2_handle_ancestry = handle2.ancestry().cloned();
            let sync2_id = handle2.id();

            clock.advance(Duration::from_millis(10));
            clock.advance_wall(Duration::from_millis(10));
            worker
                .dispatch_promise(sync2_id)
                .await
                .map_err(|err| format!("dispatch sync2 failed: {err}"))?;

            let client_latest_all = client
                .get_ancestry_latest(&group_id)
                .await
                .map_err(|err| format!("client get_ancestry_latest failed: {err}"))?;
            let client_latest_excluding_sync2 = client
                .get_ancestry_latest_excluding(&group_id, sync2_id)
                .await
                .map_err(|err| format!("client get_ancestry_latest_excluding failed: {err}"))?;

            let recorded = runs
                .lock()
                .map_err(|_| String::from("runs mutex poisoned"))?
                .clone();
            if recorded.len() != 2 {
                return Err(format!("expected 2 worker runs, got {}", recorded.len()));
            }

            Ok(ClientWorkerFlowSummary {
                sync1_handle_ancestry,
                sync1_ctx_group_id: recorded[0].group_id.clone(),
                sync1_ctx_ancestry: recorded[0].ancestry.clone(),
                child_handle_ancestry: recorded[0].child_ancestry.clone(),
                sync2_handle_ancestry,
                sync2_ctx_group_id: recorded[1].group_id.clone(),
                sync2_ctx_ancestry: recorded[1].ancestry.clone(),
                client_latest_all,
                client_latest_excluding_sync2,
                sync1_id,
                sync2_id,
            })
        })
    }
}

/// Domain-specific language owning aliases, request defaults, and assertions for Story 10.
struct AncestryDsl<'a, D: AncestryProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    promise_ids: BTreeMap<String, PromiseId>,
    last_outcome: Option<CreateOutcome>,
    last_error: Option<PromiseStoreError>,
    last_snapshot: Option<AncestrySnapshot>,
    invalid_results: Vec<(String, Result<CreateOutcome, PromiseStoreError>)>,
    invalid_query_results: Vec<(String, Result<AncestrySnapshot, PromiseStoreError>)>,
    mismatch_errors: Vec<PromiseStoreError>,
    quarantine_before: Option<QuarantineRecord>,
    quarantine_after: Option<QuarantineRecord>,
    expired_pending_id: Option<PromiseId>,
    expired_pending_after_query: Option<Promise>,
    tie_ids: Vec<PromiseId>,
    tie_snapshot_all: Option<AncestrySnapshot>,
    tie_snapshot_excl_max: Option<AncestrySnapshot>,
    tie_resolved_all: Option<AncestrySnapshot>,
    tie_resolved_excl_max: Option<AncestrySnapshot>,
    client_worker_summary: Option<ClientWorkerFlowSummary>,
    schedule_record: Option<Schedule>,
    schedule_run1: Option<Promise>,
    schedule_run2: Option<Promise>,
    schedule_run2_prior_snapshot: Option<AncestrySnapshot>,
}

impl<'a, D: AncestryProtocol> AncestryDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            promise_ids: BTreeMap::new(),
            last_outcome: None,
            last_error: None,
            last_snapshot: None,
            invalid_results: Vec::new(),
            invalid_query_results: Vec::new(),
            mismatch_errors: Vec::new(),
            quarantine_before: None,
            quarantine_after: None,
            expired_pending_id: None,
            expired_pending_after_query: None,
            tie_ids: Vec::new(),
            tie_snapshot_all: None,
            tie_snapshot_excl_max: None,
            tie_resolved_all: None,
            tie_resolved_excl_max: None,
            client_worker_summary: None,
            schedule_record: None,
            schedule_run1: None,
            schedule_run2: None,
            schedule_run2_prior_snapshot: None,
        }
    }

    fn driver(&self) -> &D {
        self.driver
    }

    fn driver_mut(&mut self) -> &mut D {
        self.driver
    }

    fn alias(&self, logical_name: &str) -> String {
        self.aliases
            .identity(logical_name)
            .name()
            .replace(['.', ':', ' '], "_")
            .to_ascii_lowercase()
    }

    fn build_promise_req(
        &mut self,
        logical_name: &str,
        ancestry_group_id: Option<String>,
        deadline_offset_ms: u64,
    ) -> CreatePromiseRequest {
        let unique = self.alias(logical_name);
        let now = self.driver().now_ms();
        CreatePromiseRequest {
            unique_name: unique.clone(),
            root_scope: unique,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: Some(DEFAULT_VERSION.to_owned()),
            data: PromisePayload::json(json!({ "name": logical_name })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now + deadline_offset_ms),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id,
            awaiting_trigger: false,
            scope: None,
        }
    }

    fn build_task_req(
        &mut self,
        logical_name: &str,
        root_scope: &str,
        ancestry_group_id: Option<String>,
        quarantine_policy: Option<QuarantinePolicy>,
        deadline_offset_ms: u64,
    ) -> CreateTaskRequest {
        let unique = self.alias(logical_name);
        let now = self.driver().now_ms();
        CreateTaskRequest {
            unique_name: unique,
            root_scope: root_scope.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::json(json!({ "name": logical_name })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now + deadline_offset_ms),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy,
            ancestry_group_id,
            awaiting_trigger: false,
            scope: None,
        }
    }

    // ---- GIVEN steps ----

    fn given_default_store(&mut self) {
        self.driver_mut().configure(PromiseConfig::default());
    }

    fn given_store_with_max_ancestry_bytes(&mut self, max_bytes: usize) {
        self.driver_mut()
            .configure(PromiseConfig::default().with_max_ancestry_group_id_bytes(max_bytes));
    }

    async fn given_existing_grouped_promise(&mut self, logical_name: &str, group_id: &str) {
        let req =
            self.build_promise_req(logical_name, Some(group_id.to_owned()), DEFAULT_DEADLINE_MS);
        let outcome = self
            .driver()
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("given grouped promise must succeed");
        self.promise_ids
            .insert(logical_name.to_owned(), outcome.id());
    }

    async fn given_resolved_grouped_promise(
        &mut self,
        logical_name: &str,
        group_id: &str,
        offset: u64,
    ) {
        self.driver().advance_ms(10);
        let req =
            self.build_promise_req(logical_name, Some(group_id.to_owned()), DEFAULT_DEADLINE_MS);
        let outcome = self
            .driver()
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("create grouped promise must succeed");
        let id = outcome.id();
        self.promise_ids.insert(logical_name.to_owned(), id);

        self.driver().advance_ms(10);
        self.driver()
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: id,
                    version: DEFAULT_VERSION.to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::json(json!({ "offset": offset }))),
                },
            )
            .await
            .expect("resolve grouped promise must succeed");
    }

    async fn given_failed_grouped_promise(&mut self, logical_name: &str, group_id: &str) {
        self.driver().advance_ms(10);
        let req =
            self.build_promise_req(logical_name, Some(group_id.to_owned()), DEFAULT_DEADLINE_MS);
        let outcome = self
            .driver()
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("create grouped promise must succeed");
        let id = outcome.id();
        self.promise_ids.insert(logical_name.to_owned(), id);

        self.driver().advance_ms(10);
        self.driver()
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: id,
                    version: DEFAULT_VERSION.to_owned(),
                    status: PromiseStatus::RejectedFailed,
                    result: Some(PromisePayload::text("batch failed")),
                },
            )
            .await
            .expect("fail grouped promise must succeed");
    }

    async fn given_active_quarantine_and_expired_pending_promise(&mut self, group_id: &str) {
        let q_policy = QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 5,
            recovery_successes: 2,
            window_ms: None,
        };
        let q_scope = self.alias("qscope");
        let req = CreateTaskRequest {
            unique_name: q_scope.clone(),
            root_scope: q_scope.clone(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::empty(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.driver().now_ms() + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: Some(q_policy),
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let created = self
            .driver()
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create task to trigger quarantine");
        let locked = self
            .driver()
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: created.id(),
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock task to trigger quarantine");
        let fence = locked.task.as_ref().expect("task").fence;
        self.driver()
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: created.id(),
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("boom")),
                    retryable: false,
                },
            )
            .await
            .expect("fail task to enter quarantine");

        self.quarantine_before = self
            .driver()
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &q_scope)
            .await
            .expect("read quarantine before");

        // Create a pending promise with a short deadline and advance past it without expiring.
        let exp_req = self.build_promise_req("exp_pending", Some(group_id.to_owned()), 1_000);
        let exp_outcome = self
            .driver()
            .create_promise(ActorRole::Requester, exp_req)
            .await
            .expect("create soon-to-expire grouped promise");
        self.expired_pending_id = Some(exp_outcome.id());
        self.driver().advance_ms(5_000);
    }

    async fn given_two_same_timestamp_promises(&mut self, group_id: &str) {
        let req_a = self.build_promise_req("tie_a", Some(group_id.to_owned()), DEFAULT_DEADLINE_MS);
        let req_b = self.build_promise_req("tie_b", Some(group_id.to_owned()), DEFAULT_DEADLINE_MS);
        let out_a = self
            .driver()
            .create_promise(ActorRole::Requester, req_a)
            .await
            .expect("create tie_a");
        let out_b = self
            .driver()
            .create_promise(ActorRole::Requester, req_b)
            .await
            .expect("create tie_b");
        self.tie_ids = vec![out_a.id(), out_b.id()];
    }

    async fn given_active_schedule_with_ancestry(
        &mut self,
        logical_name: &str,
        raw_group_id: &str,
    ) {
        let sched_name = self.alias(logical_name);
        let req = CreateScheduleRequest {
            unique_name: sched_name,
            cron: "* * * * *".to_owned(),
            timezone: "UTC".to_owned(),
            action_name: DEFAULT_ACTION.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::json(json!({ "kind": "rollup" })),
            metadata: BTreeMap::new(),
            promise_timeout_ms: DEFAULT_DEADLINE_MS,
            overlap_policy: OverlapPolicy::Allow,
            misfire_policy: MisfirePolicy::FireOnce,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: Some(raw_group_id.to_owned()),
            calendar: None,
            holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
        };
        let outcome = self
            .driver()
            .create_schedule(ActorRole::Requester, req)
            .await
            .expect("create schedule with ancestry_group_id");
        self.schedule_record = Some(outcome.into_schedule());
    }

    // ---- WHEN steps ----

    async fn when_creating_grouped_promise(
        &mut self,
        logical_name: &str,
        raw_group_id: Option<&str>,
    ) {
        self.driver().advance_ms(10);
        let req = self.build_promise_req(
            logical_name,
            raw_group_id.map(str::to_owned),
            DEFAULT_DEADLINE_MS,
        );
        match self
            .driver()
            .create_promise(ActorRole::Requester, req)
            .await
        {
            Ok(outcome) => {
                self.promise_ids
                    .insert(logical_name.to_owned(), outcome.id());
                self.last_outcome = Some(outcome);
                self.last_error = None;
            }
            Err(err) => {
                self.last_outcome = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_replaying_existing_promise(
        &mut self,
        logical_name: &str,
        group_id: Option<&str>,
    ) {
        let unique = self.alias(logical_name);
        let existing = self
            .driver()
            .get_by_id(*self.promise_ids.get(logical_name).expect("existing id"))
            .await
            .expect("get existing")
            .expect("existing promise");
        let req = CreatePromiseRequest {
            unique_name: unique.clone(),
            root_scope: unique,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: Some(DEFAULT_VERSION.to_owned()),
            data: PromisePayload::json(json!({ "name": logical_name })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(existing.deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: group_id.map(str::to_owned),
            awaiting_trigger: false,
            scope: None,
        };
        match self
            .driver()
            .create_promise(ActorRole::Requester, req)
            .await
        {
            Ok(outcome) => {
                self.last_outcome = Some(outcome);
                self.last_error = None;
            }
            Err(err) => {
                self.last_outcome = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_querying_ancestry_latest(
        &mut self,
        raw_group_id: &str,
        exclude_logical_name: Option<&str>,
    ) {
        let exclude_id = exclude_logical_name
            .map(|name| *self.promise_ids.get(name).expect("known logical name"));
        match self
            .driver()
            .get_ancestry_latest(raw_group_id, exclude_id)
            .await
        {
            Ok(snapshot) => {
                self.last_snapshot = Some(snapshot);
                self.last_error = None;
            }
            Err(err) => {
                self.last_snapshot = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_submitting_invalid_ancestry_group_ids(&mut self) {
        let too_long = "a".repeat(65);
        let samples = [
            String::new(),
            "   ".to_owned(),
            "a/b".to_owned(),
            "a.b".to_owned(),
            "a:b".to_owned(),
            "a\\b".to_owned(),
            "a b".to_owned(),
            too_long,
        ];
        self.invalid_results.clear();
        self.invalid_query_results.clear();
        for (idx, bad) in samples.into_iter().enumerate() {
            let name = format!("bad_group_{idx}");
            let req = self.build_promise_req(&name, Some(bad.clone()), DEFAULT_DEADLINE_MS);
            let res = self
                .driver()
                .create_promise(ActorRole::Requester, req)
                .await;
            self.invalid_results.push((bad.clone(), res));

            let q_res = self.driver().get_ancestry_latest(&bad, None).await;
            self.invalid_query_results.push((bad, q_res));
        }
    }

    async fn when_replaying_with_mismatched_ancestry_groups(&mut self, logical_name: &str) {
        self.mismatch_errors.clear();
        for wrong in [Some("stream-b"), None] {
            self.when_replaying_existing_promise(logical_name, wrong)
                .await;
            if let Some(err) = self.last_error.take() {
                self.mismatch_errors.push(err);
            }
        }
    }

    async fn when_sending_invalid_group_under_quarantine_and_reading_expired(
        &mut self,
        group_id: &str,
    ) {
        let q_scope = self.alias("qscope");
        let bad_req = self.build_task_req(
            "bad_under_q",
            &q_scope,
            Some("bad/group".to_owned()),
            None,
            DEFAULT_DEADLINE_MS,
        );
        self.last_error = self
            .driver()
            .create_task(ActorRole::Requester, bad_req)
            .await
            .err();
        self.quarantine_after = self
            .driver()
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &q_scope)
            .await
            .expect("read quarantine after");

        self.last_snapshot = Some(
            self.driver()
                .get_ancestry_latest(group_id, None)
                .await
                .expect("read-only ancestry snapshot must succeed"),
        );
        let exp_id = self.expired_pending_id.expect("expired pending id");
        self.expired_pending_after_query = self
            .driver()
            .get_by_id(exp_id)
            .await
            .expect("get expired pending after query");
    }

    async fn when_querying_and_resolving_same_timestamp_promises(&mut self, group_id: &str) {
        let max_id = *self.tie_ids.iter().max().expect("max tie id");
        self.tie_snapshot_all = Some(
            self.driver()
                .get_ancestry_latest(group_id, None)
                .await
                .expect("tie snapshot all"),
        );
        self.tie_snapshot_excl_max = Some(
            self.driver()
                .get_ancestry_latest(group_id, Some(max_id))
                .await
                .expect("tie snapshot excl max"),
        );

        // Advance once and resolve both at the exact same settled_at timestamp.
        self.driver().advance_ms(25);
        for id in self.tie_ids.clone() {
            self.driver()
                .settle_promise(
                    ActorRole::Requester,
                    SettlePromiseRequest {
                        promise_id: id,
                        version: DEFAULT_VERSION.to_owned(),
                        status: PromiseStatus::Resolved,
                        result: Some(PromisePayload::json(json!({ "id": id.to_string() }))),
                    },
                )
                .await
                .expect("resolve tie promise");
        }

        self.tie_resolved_all = Some(
            self.driver()
                .get_ancestry_latest(group_id, None)
                .await
                .expect("tie resolved all"),
        );
        self.tie_resolved_excl_max = Some(
            self.driver()
                .get_ancestry_latest(group_id, Some(max_id))
                .await
                .expect("tie resolved excl max"),
        );
    }

    async fn when_running_client_and_worker_ancestry_flow(&mut self) {
        let group_id = format!("ledger_sync_{}", self.alias("grp"));
        let child_group_id = format!("child_grp_{}", self.alias("cgrp"));
        let sync1_root = self.alias("sync1");
        let sync2_root = self.alias("sync2");
        let summary = self
            .driver()
            .run_client_and_worker_flow(group_id, child_group_id, sync1_root, sync2_root)
            .await
            .expect("client and worker ancestry flow must succeed");
        self.client_worker_summary = Some(summary);
    }

    async fn when_schedule_fires_two_consecutive_runs(&mut self, expected_group: &str) {
        let sched = self.schedule_record.clone().expect("schedule record");
        let first_fire = sched.next_run_at.expect("first next_run_at");
        let now = self.driver().now_ms();
        if first_fire > now {
            self.driver().advance_ms(first_fire - now);
        }

        let report1 = self
            .driver()
            .tick_schedules()
            .await
            .expect("first tick_schedules");
        assert_eq!(report1.fired_promise_ids.len(), 1);
        let run1_id = report1.fired_promise_ids[0];
        let run1_locked = self
            .driver()
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: run1_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock schedule run 1");
        let fence1 = run1_locked.task.as_ref().expect("run1 task").fence;
        let run1_settled = self
            .driver()
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: run1_id,
                    fence: fence1,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::json(json!({ "checkpoint": 1 }))),
                    retryable: false,
                },
            )
            .await
            .expect("settle schedule run 1");
        self.schedule_run1 = Some(run1_settled);

        // Advance one minute to fire the second scheduled run.
        self.driver().advance_ms(60_000);
        let report2 = self
            .driver()
            .tick_schedules()
            .await
            .expect("second tick_schedules");
        assert_eq!(report2.fired_promise_ids.len(), 1);
        let run2_id = report2.fired_promise_ids[0];
        self.schedule_run2 = self
            .driver()
            .get_by_id(run2_id)
            .await
            .expect("get schedule run 2");
        self.schedule_run2_prior_snapshot = Some(
            self.driver()
                .get_ancestry_latest(expected_group, Some(run2_id))
                .await
                .expect("ancestry snapshot for run 2"),
        );
    }

    // ---- THEN steps ----

    fn then_stored_promise_and_query_use_normalized_group(&self, expected_normalized: &str) {
        let outcome = self.last_outcome.as_ref().expect("create outcome");
        assert!(outcome.is_created());
        assert_eq!(
            outcome.promise().ancestry_group_id.as_deref(),
            Some(expected_normalized)
        );
        let handle: PromiseHandle = outcome.handle();
        assert_eq!(
            handle.ancestry_group_id.as_deref(),
            Some(expected_normalized)
        );

        let snap = self.last_snapshot.as_ref().expect("ancestry snapshot");
        assert_eq!(
            snap.latest().map(|p| p.id),
            Some(outcome.id()),
            "normalized query must find the stored promise as latest"
        );
        assert!(snap.latest_resolved().is_none());

        // Verify helper and CanonicalSigningPayload sensitivity.
        assert_eq!(
            normalize_ancestry_group_id("  Stream-Orders_01  ", 256).expect("normalize helper"),
            expected_normalized
        );
        let mut req_a = CreatePromiseRequest {
            unique_name: "sig_check".to_owned(),
            root_scope: "sig_check".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: Some(DEFAULT_VERSION.to_owned()),
            data: PromisePayload::empty(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(1_700_000_060_000),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: Some("group_a".to_owned()),
            awaiting_trigger: false,
            scope: None,
        };
        let bytes_a = req_a.signing_bytes();
        req_a.ancestry_group_id = Some("group_b".to_owned());
        assert_ne!(bytes_a, req_a.signing_bytes());
    }

    fn then_all_invalid_ancestry_group_ids_were_rejected(&self) {
        assert_eq!(self.invalid_results.len(), 8);
        for (raw, res) in &self.invalid_results {
            assert!(
                matches!(res, Err(PromiseStoreError::InvalidAncestryGroupId { .. })),
                "expected InvalidAncestryGroupId on create for {raw:?}, got {res:?}"
            );
        }
        for (raw, res) in &self.invalid_query_results {
            assert!(
                matches!(res, Err(PromiseStoreError::InvalidAncestryGroupId { .. })),
                "expected InvalidAncestryGroupId on get_ancestry_latest for {raw:?}, got {res:?}"
            );
        }
    }

    fn then_mismatched_replays_returned_parameter_conflict(&self) {
        assert_eq!(self.mismatch_errors.len(), 2);
        for err in &self.mismatch_errors {
            assert_eq!(*err, PromiseStoreError::ParameterConflict);
        }
    }

    fn then_created_outcome_has_empty_ancestry_snapshot(&self) {
        let outcome = self.last_outcome.as_ref().expect("create outcome");
        assert!(outcome.is_created());
        let snap = outcome
            .ancestry()
            .expect("grouped create must return Some(AncestrySnapshot)");
        assert!(snap.is_empty());
        assert!(snap.latest().is_none());
        assert!(snap.latest_resolved().is_none());
    }

    fn then_ungrouped_outcome_has_no_ancestry_snapshot(&self) {
        let outcome = self.last_outcome.as_ref().expect("create outcome");
        assert!(outcome.is_created());
        assert!(outcome.ancestry().is_none());
    }

    fn then_created_snapshot_tracks_latest_and_last_resolved(
        &self,
        expected_latest: &str,
        expected_resolved: &str,
        expected_offset: u64,
        excluded_self: &str,
    ) {
        let outcome = self.last_outcome.as_ref().expect("create outcome");
        assert!(outcome.is_created());
        let snap = outcome.ancestry().expect("Some(AncestrySnapshot)");
        let latest_id = *self.promise_ids.get(expected_latest).expect("latest id");
        let resolved_id = *self
            .promise_ids
            .get(expected_resolved)
            .expect("resolved id");
        let self_id = *self.promise_ids.get(excluded_self).expect("self id");

        assert_eq!(snap.latest().map(|p| p.id), Some(latest_id));
        assert_eq!(snap.latest_resolved().map(|p| p.id), Some(resolved_id));
        assert_eq!(
            snap.latest_resolved_result(),
            Some(&PromisePayload::json(json!({ "offset": expected_offset })))
        );
        assert_ne!(snap.latest().map(|p| p.id), Some(self_id));
        assert_ne!(snap.latest_resolved().map(|p| p.id), Some(self_id));
    }

    fn then_existing_replay_returns_current_head_excluding_self(
        &self,
        expected_head: &str,
        replayed_self: &str,
    ) {
        let outcome = self.last_outcome.as_ref().expect("replay outcome");
        assert!(outcome.is_existing());
        let snap = outcome.ancestry().expect("Some(AncestrySnapshot)");
        let head_id = *self.promise_ids.get(expected_head).expect("head id");
        let self_id = *self.promise_ids.get(replayed_self).expect("self id");

        assert_eq!(outcome.id(), self_id);
        assert_eq!(snap.latest().map(|p| p.id), Some(head_id));
        assert_eq!(snap.latest_resolved().map(|p| p.id), Some(head_id));
        assert_ne!(snap.latest().map(|p| p.id), Some(self_id));
    }

    fn then_invalid_group_did_not_increment_quarantine_and_snapshot_stayed_read_only(&self) {
        assert!(matches!(
            self.last_error,
            Some(PromiseStoreError::InvalidAncestryGroupId { .. })
        ));
        let before = self.quarantine_before.as_ref().expect("quarantine before");
        let after = self.quarantine_after.as_ref().expect("quarantine after");
        assert_eq!(
            after.requests_rejected, before.requests_rejected,
            "invalid ancestry_group_id must fail before quarantine rejection"
        );

        let exp_id = self.expired_pending_id.expect("expired pending id");
        let snap = self.last_snapshot.as_ref().expect("read-only snapshot");
        assert_eq!(snap.latest().map(|p| p.id), Some(exp_id));
        assert_eq!(
            snap.latest().map(|p| p.status),
            Some(PromiseStatus::Pending)
        );
        let stored_after = self
            .expired_pending_after_query
            .as_ref()
            .expect("stored promise after query");
        assert_eq!(
            stored_after.status,
            PromiseStatus::Pending,
            "get_ancestry_latest must not mutate expired Pending promises"
        );
    }

    fn then_deterministic_uuid_tie_breaking_and_exclusion_held(&self) {
        let min_id = *self.tie_ids.iter().min().expect("min tie id");
        let max_id = *self.tie_ids.iter().max().expect("max tie id");
        assert_ne!(min_id, max_id);

        let snap_all = self.tie_snapshot_all.as_ref().expect("tie snapshot all");
        assert_eq!(snap_all.latest().map(|p| p.id), Some(max_id));

        let snap_excl = self
            .tie_snapshot_excl_max
            .as_ref()
            .expect("tie snapshot excl max");
        assert_eq!(snap_excl.latest().map(|p| p.id), Some(min_id));

        let res_all = self.tie_resolved_all.as_ref().expect("tie resolved all");
        assert_eq!(res_all.latest_resolved().map(|p| p.id), Some(max_id));

        let res_excl = self
            .tie_resolved_excl_max
            .as_ref()
            .expect("tie resolved excl max");
        assert_eq!(res_excl.latest_resolved().map(|p| p.id), Some(min_id));
    }

    fn then_client_and_worker_observed_exact_ancestry_progression(&self) {
        let s = self
            .client_worker_summary
            .as_ref()
            .expect("client worker summary");
        assert!(s
            .sync1_handle_ancestry
            .as_ref()
            .is_some_and(AncestrySnapshot::is_empty));
        assert!(s.sync1_ctx_group_id.is_some());
        assert!(s
            .sync1_ctx_ancestry
            .as_ref()
            .is_some_and(AncestrySnapshot::is_empty));
        assert!(s
            .child_handle_ancestry
            .as_ref()
            .is_some_and(AncestrySnapshot::is_empty));

        let sync2_handle_snap = s
            .sync2_handle_ancestry
            .as_ref()
            .expect("sync2 handle ancestry");
        assert_eq!(sync2_handle_snap.latest().map(|p| p.id), Some(s.sync1_id));
        assert_eq!(
            sync2_handle_snap.latest_resolved().map(|p| p.id),
            Some(s.sync1_id)
        );

        let sync2_ctx_snap = s.sync2_ctx_ancestry.as_ref().expect("sync2 ctx ancestry");
        assert_eq!(s.sync2_ctx_group_id, s.sync1_ctx_group_id);
        assert_eq!(sync2_ctx_snap.latest().map(|p| p.id), Some(s.sync1_id));
        assert_eq!(
            sync2_ctx_snap.latest_resolved().map(|p| p.id),
            Some(s.sync1_id)
        );
        assert_eq!(
            sync2_ctx_snap.latest_resolved_result(),
            Some(&PromisePayload::json(json!({ "offset": 42 })))
        );

        assert_eq!(s.client_latest_all.latest().map(|p| p.id), Some(s.sync2_id));
        assert_eq!(
            s.client_latest_all.latest_resolved().map(|p| p.id),
            Some(s.sync2_id)
        );
        assert_eq!(
            s.client_latest_excluding_sync2.latest().map(|p| p.id),
            Some(s.sync1_id)
        );
        assert_eq!(
            s.client_latest_excluding_sync2
                .latest_resolved()
                .map(|p| p.id),
            Some(s.sync1_id)
        );
    }

    fn then_schedule_propagated_ancestry_to_consecutive_runs(&self, expected_group: &str) {
        let sched = self.schedule_record.as_ref().expect("schedule record");
        assert_eq!(sched.ancestry_group_id.as_deref(), Some(expected_group));

        let run1 = self.schedule_run1.as_ref().expect("schedule run 1");
        let run2 = self.schedule_run2.as_ref().expect("schedule run 2");
        assert_eq!(run1.ancestry_group_id.as_deref(), Some(expected_group));
        assert_eq!(run2.ancestry_group_id.as_deref(), Some(expected_group));

        let snap = self
            .schedule_run2_prior_snapshot
            .as_ref()
            .expect("prior snapshot for run 2");
        assert_eq!(snap.latest().map(|p| p.id), Some(run1.id));
        assert_eq!(snap.latest_resolved().map(|p| p.id), Some(run1.id));
        assert_eq!(
            snap.latest_resolved_result(),
            Some(&PromisePayload::json(json!({ "checkpoint": 1 })))
        );
    }
}

struct AncestryFixture<D: AncestryProtocol> {
    driver: D,
}

impl<D: Default + AncestryProtocol> AsyncFixture for AncestryFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: D::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct AncestrySpec<'a, D: AncestryProtocol> {
    dsl: AncestryDsl<'a, D>,
}

impl<'a, D: AncestryProtocol> Deref for AncestrySpec<'a, D> {
    type Target = AncestryDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: AncestryProtocol> DerefMut for AncestrySpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = ancestry_cases, async_fixture)]
impl<'a, D> AncestrySpec<'a, D>
where
    D: AncestryProtocol,
{
    pub(crate) fn new(fixture: &'a mut AncestryFixture<D>) -> Self {
        Self {
            dsl: AncestryDsl::new(&mut fixture.driver),
        }
    }
    #[scenario]
    #[valtron::test]
    pub async fn ancestry_group_id_trims_and_normalizes_to_lowercase(&mut self) {
        self.given_default_store();
        self.when_creating_grouped_promise("norm_p1", Some("  Stream-Orders_01  "))
            .await;
        self.when_querying_ancestry_latest("STREAM-ORDERS_01", None)
            .await;
        self.then_stored_promise_and_query_use_normalized_group("stream-orders_01");
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_or_nested_ancestry_group_ids_fail_with_invalid_ancestry_group_id(
        &mut self,
    ) {
        self.given_store_with_max_ancestry_bytes(64);
        self.when_submitting_invalid_ancestry_group_ids().await;
        self.then_all_invalid_ancestry_group_ids_were_rejected();
    }

    #[scenario]
    #[valtron::test]
    pub async fn idempotent_create_rejects_mismatched_ancestry_group_id(&mut self) {
        self.given_default_store();
        self.given_existing_grouped_promise("commit_001", "stream-a")
            .await;
        self.when_replaying_with_mismatched_ancestry_groups("commit_001")
            .await;
        self.then_mismatched_replays_returned_parameter_conflict();
    }

    #[scenario]
    #[valtron::test]
    pub async fn first_grouped_promise_receives_empty_snapshot_and_ungrouped_gets_none(&mut self) {
        self.given_default_store();
        self.when_creating_grouped_promise("offset_1", Some("orders-p0"))
            .await;
        self.then_created_outcome_has_empty_ancestry_snapshot();
        self.when_creating_grouped_promise("ungrouped_1", None)
            .await;
        self.then_ungrouped_outcome_has_no_ancestry_snapshot();
    }

    #[scenario]
    #[valtron::test]
    pub async fn subsequent_promises_see_latest_and_last_resolved_checkpoint(&mut self) {
        self.given_default_store();
        self.given_resolved_grouped_promise("offset_1", "orders-p0", 100)
            .await;
        self.given_failed_grouped_promise("offset_2", "orders-p0")
            .await;
        self.when_creating_grouped_promise("offset_3", Some("orders-p0"))
            .await;
        self.then_created_snapshot_tracks_latest_and_last_resolved(
            "offset_2", "offset_1", 100, "offset_3",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn idempotent_replay_returns_current_group_head_excluding_self(&mut self) {
        self.given_default_store();
        self.given_resolved_grouped_promise("replay_1", "orders-p0", 10)
            .await;
        self.given_existing_grouped_promise("replay_2", "orders-p0")
            .await;
        self.given_resolved_grouped_promise("replay_3", "orders-p0", 30)
            .await;
        self.when_replaying_existing_promise("replay_2", Some("orders-p0"))
            .await;
        self.then_existing_replay_returns_current_head_excluding_self("replay_3", "replay_2");
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_group_fails_before_quarantine_and_snapshots_stay_read_only(&mut self) {
        self.given_default_store();
        self.given_active_quarantine_and_expired_pending_promise("orders-p0")
            .await;
        self.when_sending_invalid_group_under_quarantine_and_reading_expired("orders-p0")
            .await;
        self.then_invalid_group_did_not_increment_quarantine_and_snapshot_stayed_read_only();
    }

    #[scenario]
    #[valtron::test]
    pub async fn deterministic_tie_breaking_orders_same_millisecond_promises(&mut self) {
        self.given_default_store();
        self.given_two_same_timestamp_promises("orders-p0").await;
        self.when_querying_and_resolving_same_timestamp_promises("orders-p0")
            .await;
        self.then_deterministic_uuid_tie_breaking_and_exclusion_held();
    }

    #[scenario]
    #[valtron::test]
    pub async fn client_and_worker_expose_ancestry_snapshots_end_to_end(&mut self) {
        self.given_default_store();
        self.when_running_client_and_worker_ancestry_flow().await;
        self.then_client_and_worker_observed_exact_ancestry_progression();
    }

    #[scenario]
    #[valtron::test]
    pub async fn recurring_schedule_propagates_ancestry_group_id_to_spawned_tasks(&mut self) {
        self.given_default_store();
        self.given_active_schedule_with_ancestry("nightly_sched", "  Nightly-Rollup  ")
            .await;
        self.when_schedule_fires_two_consecutive_runs("nightly-rollup")
            .await;
        self.then_schedule_propagated_ancestry_to_consecutive_runs("nightly-rollup");
    }
}

type MemoryAncestryFixture = AncestryFixture<MemoryAncestryDriver>;
ancestry_cases!(memory, MemoryAncestryFixture);
