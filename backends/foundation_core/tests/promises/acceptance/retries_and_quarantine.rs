//! Executable specification for Story 9 Feature 01: Automatic task retries and scope quarantine.
//!
//! Structure:
//! - [`RetriesAndQuarantineProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryRetriesAndQuarantineDriver`] adapts [`MemoryPromiseStore`], [`DurableTaskClient`], and [`DurableWorker`].
//! - [`RetriesAndQuarantineDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`RetriesAndQuarantineSpec`] runs all 10 feature scenarios matching `01-retries-and-quarantine.md`.

use super::valtron;
use crate::infra::helpers::promise_signer::{TestActorSigner, TestSignatureVerifier};
use core::fmt;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionRegistry, AuditEventPage, AuditEventQuery, AuditEventType, BackoffStrategy,
    CancelPromiseRequest, CanonicalSigningPayload, ClearQuarantineRequest, ClientConfig,
    CreateOutcome, CreateTaskRequest, DurableTaskClient, DurableWorker, LocalStoreTransport,
    LockTaskRequest, MemoryPromiseStore, Promise, PromiseConfig, PromiseDocument, PromiseId,
    PromiseName, PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError, PromiseTransport,
    QuarantineAlert, QuarantineAlertKind, QuarantineAlertSink, QuarantineListQuery, QuarantinePage,
    QuarantinePolicy, QuarantineRecord, QuarantineStatus, RetryPolicy, SettleTaskRequest,
    SignedRequest, TaskContext, TaskFailure, TaskStatus, WorkerConfig,
};
use foundation_core::valtron as valtron_rt;
use foundation_core::valtron::SimulatedClock;
use foundation_errstacks::{ErrorTrace, ErrorTraceResultExt};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_LEASE_MS: i64 = 10_000;
const SCOPE_ROOT_LEASE_MS: i64 = 60_000;
const DEFAULT_DEADLINE_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "charge";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
type MacroFlowResult = Result<(Promise, Promise, Option<QuarantineRecord>), String>;

/// Domain error used to verify `ErrorTrace` retryability propagation.
#[derive(Debug)]
struct UpstreamRateLimitError;

impl fmt::Display for UpstreamRateLimitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("upstream 429 rate limit")
    }
}

impl core::error::Error for UpstreamRateLimitError {}

/// Outer application error used to verify `change_context` preserves `retryable`.
#[derive(Debug)]
struct PaymentServiceError;

impl fmt::Display for PaymentServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("payment service failed")
    }
}

impl core::error::Error for PaymentServiceError {}

static MACRO_TASK_CALLS: AtomicU32 = AtomicU32::new(0);

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(
    name = "macro_retry_quarantine_job",
    version = "1.0.0",
    max_attempts = 3,
    backoff_ms = 500,
    quarantine_after = 2,
    quarantine_probe_every = 3,
    quarantine_recovery_successes = 2
)]
async fn macro_retry_quarantine_job(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, ErrorTrace<PaymentServiceError>> {
    let call_num = MACRO_TASK_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let mode = match &payload {
        PromisePayload::Json { value, .. } => value
            .get("mode")
            .and_then(|v| v.as_str())
            .unwrap_or("retry_then_succeed"),
        _ => "retry_then_succeed",
    };

    if mode == "always_fail_permanent" {
        return Err(ErrorTrace::new(PaymentServiceError));
    }
    if call_num == 1 {
        return Err(ErrorTrace::new(UpstreamRateLimitError))
            .mark_retryable()
            .change_context(PaymentServiceError);
    }
    Ok(PromisePayload::json(
        json!({ "ok": true, "call": call_num }),
    ))
}

/// Recording alert sink used by acceptance tests to assert emitted quarantine alerts.
#[derive(Clone, Default)]
struct RecordingAlertSink {
    alerts: Arc<Mutex<Vec<QuarantineAlert>>>,
}

impl RecordingAlertSink {
    fn snapshot(&self) -> Vec<QuarantineAlert> {
        self.alerts
            .lock()
            .map_or_else(|_| Vec::new(), |guard| guard.clone())
    }
}

impl QuarantineAlertSink for RecordingAlertSink {
    fn on_alert(&self, alert: QuarantineAlert) {
        if let Ok(mut guard) = self.alerts.lock() {
            guard.push(alert);
        }
    }
}

/// Named actor roles available in retry and quarantine scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    WorkerA,
    WorkerB,
}

/// Protocol boundary for retry and quarantine operations.
trait RetriesAndQuarantineProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn configure(&mut self, config: PromiseConfig, seed: u64);
    fn alerts(&self) -> Vec<QuarantineAlert>;

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn get_by_id(&self, id: PromiseId)
        -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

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

    fn cancel(
        &self,
        actor: ActorRole,
        req: CancelPromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn expire_lease(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>>;

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseStoreError>>;

    fn list_quarantines(
        &self,
        query: QuarantineListQuery,
    ) -> BoxFuture<'_, Result<QuarantinePage, PromiseStoreError>>;

    fn clear_quarantine(
        &self,
        actor: ActorRole,
        req: ClearQuarantineRequest,
    ) -> BoxFuture<'_, Result<Option<QuarantineRecord>, PromiseStoreError>>;

    fn run_macro_client_worker_flow(
        &self,
        retry_root: String,
        quarantine_scope_prefix: String,
    ) -> BoxFuture<'_, MacroFlowResult>;
}

/// In-memory driver backed by [`MemoryPromiseStore`] with simulated clock and seeded RNG.
struct MemoryRetriesAndQuarantineDriver {
    clock: Arc<SimulatedClock>,
    ctx: Ctx,
    store: Arc<MemoryPromiseStore>,
    requester: TestActorSigner,
    worker_a: TestActorSigner,
    worker_b: TestActorSigner,
    alert_sink: RecordingAlertSink,
}

impl Default for MemoryRetriesAndQuarantineDriver {
    fn default() -> Self {
        Self::with_config_and_seed(PromiseConfig::default(), 42)
    }
}

impl MemoryRetriesAndQuarantineDriver {
    fn with_config_and_seed(config: PromiseConfig, seed: u64) -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::with_seed(clock_dyn, seed);

        let verifier = Arc::new(TestSignatureVerifier::new());
        let requester = TestActorSigner::from_name("requester");
        let worker_a = TestActorSigner::from_name("worker_a");
        let worker_b = TestActorSigner::from_name("worker_b");
        verifier.register(&requester);
        verifier.register(&worker_a);
        verifier.register(&worker_b);

        let alert_sink = RecordingAlertSink::default();
        let store = Arc::new(
            MemoryPromiseStore::new(&ctx, verifier.clone(), config)
                .with_quarantine_alert_sink(Arc::new(alert_sink.clone())),
        );

        Self {
            clock,
            ctx,
            store,
            requester,
            worker_a,
            worker_b,
            alert_sink,
        }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.requester,
            ActorRole::WorkerA => &self.worker_a,
            ActorRole::WorkerB => &self.worker_b,
        }
    }

    fn sign<T: CanonicalSigningPayload>(
        &self,
        role: ActorRole,
        payload: T,
    ) -> Result<SignedRequest<T>, PromiseStoreError> {
        SignedRequest::sign(self.signer(role), payload)
            .map_err(|_| PromiseStoreError::InvalidSignature)
    }
}

impl RetriesAndQuarantineProtocol for MemoryRetriesAndQuarantineDriver {
    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.ctx.clock().wall_now())).unwrap_or(0)
    }

    fn advance_ms(&self, delta_ms: u64) {
        let delta = Duration::from_millis(delta_ms);
        self.clock.advance(delta);
        self.clock.advance_wall(delta);
    }

    fn configure(&mut self, config: PromiseConfig, seed: u64) {
        *self = Self::with_config_and_seed(config, seed);
    }

    fn alerts(&self) -> Vec<QuarantineAlert> {
        self.alert_sink.snapshot()
    }

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        Box::pin(async move {
            let signed = self.sign(actor, req)?;
            self.store.create_task(signed).await
        })
    }

    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_id(id).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move {
            let signed = self.sign(actor, req)?;
            self.store.lock_task(signed).await
        })
    }

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move {
            let signed = self.sign(actor, req)?;
            self.store.settle_task(signed).await
        })
    }

    fn cancel(
        &self,
        actor: ActorRole,
        req: CancelPromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move {
            let signed = self.sign(actor, req)?;
            self.store.cancel(signed).await
        })
    }

    fn expire_lease(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.store.expire_lease(id).await })
    }

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.store.expire_deadline(id).await })
    }

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_audit_events(query).await })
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

    fn list_quarantines(
        &self,
        query: QuarantineListQuery,
    ) -> BoxFuture<'_, Result<QuarantinePage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_quarantines(query).await })
    }

    fn clear_quarantine(
        &self,
        actor: ActorRole,
        req: ClearQuarantineRequest,
    ) -> BoxFuture<'_, Result<Option<QuarantineRecord>, PromiseStoreError>> {
        Box::pin(async move {
            let signed = self.sign(actor, req)?;
            self.store.clear_quarantine(signed).await
        })
    }

    fn run_macro_client_worker_flow(
        &self,
        retry_root: String,
        quarantine_scope_prefix: String,
    ) -> BoxFuture<'_, MacroFlowResult> {
        Box::pin(async move {
            MACRO_TASK_CALLS.store(0, Ordering::SeqCst);
            let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
            let requester: Arc<dyn ActorSigner> = Arc::new(self.requester.clone());
            let worker_signer: Arc<dyn ActorSigner> = Arc::new(self.worker_a.clone());

            let client = DurableTaskClient::new(
                Arc::clone(&transport),
                requester,
                self.ctx.fork(),
                ClientConfig::default(),
            );

            let mut registry = ActionRegistry::new();
            registry
                .register::<macro_retry_quarantine_job>()
                .map_err(|err| format!("register macro task failed: {err}"))?;

            let worker_transport: Arc<dyn PromiseTransport> = transport.clone();
            let worker =
                DurableWorker::builder(worker_transport, worker_signer, self.ctx.fork(), registry)
                    .with_config(WorkerConfig::default())
                    .build();

            let retry_handle = client
                .task::<macro_retry_quarantine_job>(PromisePayload::json(
                    json!({ "mode": "retry_then_succeed" }),
                ))
                .with_root_id(&retry_root)
                .with_deadline_ms(DEFAULT_DEADLINE_MS)
                .schedule()
                .await
                .map_err(|err| format!("schedule retry macro task failed: {err}"))?;

            let first_dispatch = worker
                .execute(retry_handle.id())
                .await
                .map_err(|err| format!("first macro dispatch failed: {err}"))?;

            self.advance_ms(500);

            let second_dispatch = worker
                .execute(retry_handle.id())
                .await
                .map_err(|err| format!("second macro dispatch failed: {err}"))?;

            // Create and lock one root parent task so child macro tasks share the root scope.
            let scope_root_handle = client
                .create_remote("scope_root", DEFAULT_VERSION, PromisePayload::empty())
                .with_root_id(&quarantine_scope_prefix)
                .with_deadline_ms(DEFAULT_DEADLINE_MS)
                .schedule()
                .await
                .map_err(|err| format!("schedule scope root failed: {err}"))?;
            let locked_root = self
                .lock_task(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: scope_root_handle.id(),
                        lease_duration_ms: SCOPE_ROOT_LEASE_MS,
                    },
                )
                .await
                .map_err(|err| format!("lock scope root failed: {err}"))?;
            let root_fence = locked_root
                .task
                .as_ref()
                .ok_or_else(|| String::from("locked scope root missing task"))?
                .fence;
            let parsed_root_name =
                PromiseName::parse(&locked_root.unique_name, transport.name_limits())
                    .map_err(|err| format!("parse scope root name failed: {err}"))?;
            let parent_ctx = TaskContext::new(
                self.ctx.fork(),
                locked_root.id,
                parsed_root_name,
                locked_root.root_scope,
                locked_root.action_name,
                locked_root.version,
                root_fence,
                locked_root.deadline,
                locked_root.document_version,
                transport,
                Arc::new(self.worker_a.clone()),
            );

            // Trigger 2 permanent failures under one root scope to verify macro quarantine wiring.
            for idx in 1..=2u32 {
                let fail_handle = parent_ctx
                    .task::<macro_retry_quarantine_job>(PromisePayload::json(
                        json!({ "mode": "always_fail_permanent", "idx": idx }),
                    ))
                    .with_child_id(format!("fail_{idx}"))
                    .with_deadline_ms(DEFAULT_DEADLINE_MS)
                    .detached()
                    .schedule()
                    .await
                    .map_err(|err| format!("schedule permanent fail #{idx} failed: {err}"))?;

                let _ = worker.execute(fail_handle.id()).await;
            }

            let record = client
                .get_quarantine(
                    macro_retry_quarantine_job::ACTION_NAME,
                    macro_retry_quarantine_job::VERSION,
                    &quarantine_scope_prefix,
                )
                .await
                .map_err(|err| format!("get_quarantine failed: {err}"))?;

            Ok((first_dispatch, second_dispatch, record))
        })
    }
}

/// DSL owning aliases, recorded outcomes, and all scenario assertions.
struct RetriesAndQuarantineDsl<'a, P: RetriesAndQuarantineProtocol> {
    protocol: &'a mut P,
    aliases: CachedAlias<SysRng>,
    promises_by_alias: BTreeMap<String, Promise>,
    scope_roots: BTreeMap<String, (PromiseId, u64)>,
    last_lock_error: Option<PromiseStoreError>,
    last_settle_outcome: Option<Result<Promise, PromiseStoreError>>,
    observed_delays: Vec<u64>,
    observed_quarantine_record: Option<QuarantineRecord>,
    observed_quarantine_page: Option<QuarantinePage>,
    quarantine_cursor_pages: Vec<QuarantinePage>,
    quarantine_invalid_cursor_err: Option<PromiseStoreError>,
    observed_cleared_record: Option<QuarantineRecord>,
    macro_flow_result: Option<(Promise, Promise, Option<QuarantineRecord>)>,
    probe_rejections: Vec<PromiseStoreError>,
    probe_promise_ids: Vec<PromiseId>,
    recovery_effective_steps: Vec<u32>,
}

impl<'a, P: RetriesAndQuarantineProtocol> RetriesAndQuarantineDsl<'a, P> {
    fn new(protocol: &'a mut P) -> Self {
        Self {
            protocol,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            promises_by_alias: BTreeMap::new(),
            scope_roots: BTreeMap::new(),
            last_lock_error: None,
            last_settle_outcome: None,
            observed_delays: Vec::new(),
            observed_quarantine_record: None,
            observed_quarantine_page: None,
            quarantine_cursor_pages: Vec::new(),
            quarantine_invalid_cursor_err: None,
            observed_cleared_record: None,
            macro_flow_result: None,
            probe_rejections: Vec::new(),
            probe_promise_ids: Vec::new(),
            recovery_effective_steps: Vec::new(),
        }
    }

    fn alias(&self, key: &str) -> String {
        self.aliases
            .identity(key)
            .name()
            .to_lowercase()
            .replace(['.', ':', ' '], "_")
    }

    fn promise_id(&self, alias: &str) -> PromiseId {
        self.promises_by_alias
            .get(alias)
            .unwrap_or_else(|| panic!("missing promise alias '{alias}'"))
            .id
    }

    fn build_task_request(
        unique_name: String,
        root_scope: String,
        action_name: &str,
        deadline: u64,
        retry_policy: Option<RetryPolicy>,
        quarantine_policy: Option<QuarantinePolicy>,
    ) -> CreateTaskRequest {
        CreateTaskRequest {
            unique_name,
            root_scope,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: action_name.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::json(json!({ "op": action_name })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy,
            quarantine_policy,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        }
    }

    fn given_default_store(&mut self) {
        self.scope_roots.clear();
        self.protocol.configure(PromiseConfig::default(), 42);
    }

    fn given_store_with_config_and_seed(&mut self, config: PromiseConfig, seed: u64) {
        self.scope_roots.clear();
        self.protocol.configure(config, seed);
    }

    async fn ensure_scope_root(&mut self, scope: &str) -> (PromiseId, u64) {
        if let Some(&cached) = self.scope_roots.get(scope) {
            return cached;
        }
        let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
        let req = Self::build_task_request(
            scope.to_owned(),
            scope.to_owned(),
            "scope_root",
            deadline,
            None,
            None,
        );
        let created = self
            .protocol
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create scope root task")
            .into_promise();
        let locked = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: created.id,
                    lease_duration_ms: SCOPE_ROOT_LEASE_MS,
                },
            )
            .await
            .expect("lock scope root task");
        let fence = locked.task.as_ref().expect("scope root task").fence;
        let entry = (locked.id, fence);
        self.scope_roots.insert(scope.to_owned(), entry);
        entry
    }

    async fn create_scoped_child_task(
        &mut self,
        scope: &str,
        child_segment: &str,
        deadline: u64,
        retry_policy: Option<RetryPolicy>,
        quarantine_policy: Option<QuarantinePolicy>,
    ) -> Result<CreateOutcome, PromiseStoreError> {
        let (root_id, root_fence) = self.ensure_scope_root(scope).await;
        let req = CreateTaskRequest {
            unique_name: format!("{scope}.{child_segment}"),
            root_scope: scope.to_owned(),
            parent: Some(root_id),
            parent_fence: Some(root_fence),
            detached: true,
            action_name: DEFAULT_ACTION.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::json(json!({ "op": DEFAULT_ACTION })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy,
            quarantine_policy,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        self.protocol.create_task(ActorRole::WorkerA, req).await
    }

    async fn given_task_with_retry_policy(
        &mut self,
        alias: &str,
        retry_policy: RetryPolicy,
        deadline_ms: u64,
    ) {
        let root = self.alias(alias);
        let deadline = self.protocol.now_ms().saturating_add(deadline_ms);
        let req = Self::build_task_request(
            root.clone(),
            root,
            DEFAULT_ACTION,
            deadline,
            Some(retry_policy),
            None,
        );
        let outcome = self
            .protocol
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create_task should succeed");
        self.promises_by_alias
            .insert(alias.to_owned(), outcome.into_promise());
    }

    async fn given_parent_and_retrying_child(
        &mut self,
        parent_alias: &str,
        child_alias: &str,
        child_retry: RetryPolicy,
    ) {
        let parent_name = self.alias(parent_alias);
        let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
        let parent_req = Self::build_task_request(
            parent_name.clone(),
            parent_name.clone(),
            "parent_action",
            deadline,
            None,
            None,
        );
        let parent_created = self
            .protocol
            .create_task(ActorRole::Requester, parent_req)
            .await
            .expect("create parent task")
            .into_promise();

        let locked_parent = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: parent_created.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock parent task");
        let parent_fence = locked_parent.task.as_ref().expect("parent task").fence;
        self.promises_by_alias
            .insert(parent_alias.to_owned(), locked_parent.clone());

        let child_seg = self.alias(child_alias);
        let child_req = CreateTaskRequest {
            unique_name: format!("{parent_name}.{child_seg}"),
            root_scope: parent_name,
            parent: Some(locked_parent.id),
            parent_fence: Some(parent_fence),
            detached: false,
            action_name: "child_action".to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::json(json!({ "step": "child" })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: Some(child_retry),
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let child_created = self
            .protocol
            .create_task(ActorRole::WorkerA, child_req)
            .await
            .expect("create child task")
            .into_promise();
        self.promises_by_alias
            .insert(child_alias.to_owned(), child_created);
    }

    async fn given_quarantined_scope(
        &mut self,
        scope_alias: &str,
        policy: QuarantinePolicy,
        failures_to_trigger: u32,
    ) {
        let scope = self.alias(scope_alias);
        for idx in 1..=failures_to_trigger {
            let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
            let created = self
                .create_scoped_child_task(
                    &scope,
                    &format!("fail_{idx}"),
                    deadline,
                    None,
                    Some(policy),
                )
                .await
                .expect("create failing task")
                .into_promise();
            let locked = self
                .protocol
                .lock_task(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: created.id,
                        lease_duration_ms: DEFAULT_LEASE_MS,
                    },
                )
                .await
                .expect("lock failing task");
            let fence = locked.task.as_ref().expect("task").fence;
            self.protocol
                .settle_task(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: created.id,
                        fence,
                        version: DEFAULT_VERSION.to_owned(),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text(format!("terminal failure {idx}"))),
                        retryable: false,
                    },
                )
                .await
                .expect("settle terminal failure");
        }
    }

    async fn when_worker_fails_with_retryable_error_trace_then_succeeds_after_backoff(
        &mut self,
        alias: &str,
        expected_backoff_ms: u64,
    ) {
        let id = self.promise_id(alias);
        let locked = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock attempt 1");
        let fence = locked.task.as_ref().expect("task").fence;

        let trace = ErrorTrace::new(UpstreamRateLimitError)
            .mark_retryable()
            .change_context(PaymentServiceError);
        assert!(trace.is_retryable());
        let failure = TaskFailure::from_error_trace(&trace);
        assert!(failure.is_retryable());

        let retried = self
            .protocol
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: id,
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(failure.into_payload()),
                    retryable: true,
                },
            )
            .await
            .expect("retryable settle_task");
        self.promises_by_alias
            .insert(format!("{alias}_after_retry"), retried);

        // Attempt to lock before backoff elapses must fail with NotReadyYet.
        let early_err = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect_err("lock before start_at should fail");
        self.last_lock_error = Some(early_err);

        // Advance clock to start_at and succeed on attempt 2.
        self.protocol.advance_ms(expected_backoff_ms);
        let locked_2 = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock attempt 2");
        let fence_2 = locked_2.task.as_ref().expect("task").fence;
        let settled = self
            .protocol
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: id,
                    fence: fence_2,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::json(json!({ "recovered": true }))),
                    retryable: false,
                },
            )
            .await
            .expect("settle attempt 2");
        self.promises_by_alias
            .insert(format!("{alias}_final"), settled);
    }

    async fn when_worker_settles_with_permanent_failure(&mut self, alias: &str) {
        let id = self.promise_id(alias);
        let locked = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock attempt 1");
        let fence = locked.task.as_ref().expect("task").fence;
        let settled = self
            .protocol
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: id,
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("permanent bug")),
                    retryable: false,
                },
            )
            .await
            .expect("permanent failure settle");
        self.promises_by_alias.insert(alias.to_owned(), settled);
    }

    async fn when_exercising_exponential_backoff_exhaustion_and_deadline_overflow(
        &mut self,
        exp_alias: &str,
        overflow_alias: &str,
    ) {
        self.observed_delays.clear();
        let exp_id = self.promise_id(exp_alias);

        for attempt_idx in 1..=3u32 {
            let locked = self
                .protocol
                .lock_task(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: exp_id,
                        lease_duration_ms: DEFAULT_LEASE_MS,
                    },
                )
                .await
                .expect("lock exp task");
            let task = locked.task.as_ref().expect("task");
            assert_eq!(task.attempt, attempt_idx);
            let before_ms = self.protocol.now_ms();
            let updated = self
                .protocol
                .settle_task(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: exp_id,
                        fence: task.fence,
                        version: DEFAULT_VERSION.to_owned(),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text(format!(
                            "attempt {attempt_idx} failed"
                        ))),
                        retryable: true,
                    },
                )
                .await
                .expect("settle exp task");
            if updated.status == PromiseStatus::Pending {
                if let Some(start_at) = updated.start_at {
                    let delay = start_at.saturating_sub(before_ms);
                    self.observed_delays.push(delay);
                    self.protocol.advance_ms(delay);
                }
            }
            self.promises_by_alias
                .insert(format!("{exp_alias}_final"), updated);
        }

        // Now test deadline overflow on attempt 1.
        let overflow_id = self.promise_id(overflow_alias);
        let locked_overflow = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: overflow_id,
                    lease_duration_ms: 1_000,
                },
            )
            .await
            .expect("lock overflow task");
        let fence_overflow = locked_overflow.task.as_ref().expect("task").fence;
        let overflow_settled = self
            .protocol
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: overflow_id,
                    fence: fence_overflow,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("too close to deadline")),
                    retryable: true,
                },
            )
            .await
            .expect("settle overflow task");
        self.promises_by_alias
            .insert(format!("{overflow_alias}_final"), overflow_settled);
    }

    async fn when_lease_expires_and_worker_relocks(&mut self, alias: &str) {
        let id = self.promise_id(alias);
        let _locked = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock attempt 1");
        self.protocol
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(10_000));
        let expired = self
            .protocol
            .expire_lease(id)
            .await
            .expect("expire_lease should succeed");
        self.promises_by_alias
            .insert(format!("{alias}_after_expire"), expired);

        let relocked = self
            .protocol
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("worker_b relock");
        self.promises_by_alias
            .insert(format!("{alias}_relocked"), relocked);
    }

    async fn when_child_retries_then_settles_while_parent_attempts_early_settle(
        &mut self,
        parent_alias: &str,
        child_alias: &str,
        backoff_ms: u64,
    ) {
        let parent_id = self.promise_id(parent_alias);
        let child_id = self.promise_id(child_alias);
        let parent_fence = self
            .promises_by_alias
            .get(parent_alias)
            .expect("parent")
            .task
            .as_ref()
            .expect("parent task")
            .fence;

        let child_locked = self
            .protocol
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: child_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock child attempt 1");
        let child_fence = child_locked.task.as_ref().expect("child task").fence;

        let child_retried = self
            .protocol
            .settle_task(
                ActorRole::WorkerB,
                SettleTaskRequest {
                    promise_id: child_id,
                    fence: child_fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("transient child error")),
                    retryable: true,
                },
            )
            .await
            .expect("retry child");
        self.promises_by_alias
            .insert(format!("{child_alias}_retried"), child_retried);

        // Parent must still be Blocked while child is Pending in retry backoff.
        let parent_during_retry = self
            .protocol
            .get_by_id(parent_id)
            .await
            .expect("get parent")
            .expect("parent exists");
        self.promises_by_alias
            .insert(format!("{parent_alias}_mid"), parent_during_retry);

        let early_parent_settle = self
            .protocol
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: parent_id,
                    fence: parent_fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::empty()),
                    retryable: false,
                },
            )
            .await;
        self.last_settle_outcome = Some(early_parent_settle);

        // Advance clock, finish child attempt 2, then parent unblocks and settles.
        self.protocol.advance_ms(backoff_ms);
        let child_locked_2 = self
            .protocol
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: child_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock child attempt 2");
        let child_fence_2 = child_locked_2.task.as_ref().expect("child task").fence;
        self.protocol
            .settle_task(
                ActorRole::WorkerB,
                SettleTaskRequest {
                    promise_id: child_id,
                    fence: child_fence_2,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::json(json!({ "child_ok": true }))),
                    retryable: false,
                },
            )
            .await
            .expect("resolve child");

        let parent_after_child = self
            .protocol
            .get_by_id(parent_id)
            .await
            .expect("get parent after child")
            .expect("parent exists");
        self.promises_by_alias
            .insert(format!("{parent_alias}_unblocked"), parent_after_child);
    }

    async fn lock_and_settle_task(
        &self,
        promise_id: PromiseId,
        status: TaskStatus,
        result: Option<PromisePayload>,
        retryable: bool,
    ) -> Promise {
        let locked = self
            .protocol
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock task");
        let fence = locked.task.as_ref().expect("task").fence;
        self.protocol
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id,
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status,
                    result,
                    retryable,
                },
            )
            .await
            .expect("settle task")
    }

    async fn when_retries_succeed_then_terminal_failures_trigger_quarantine_for_one_scope(
        &mut self,
        failing_scope_alias: &str,
        healthy_scope_alias: &str,
        policy: QuarantinePolicy,
    ) {
        let failing_scope = self.alias(failing_scope_alias);
        let healthy_scope = self.alias(healthy_scope_alias);
        let retry_policy = RetryPolicy {
            max_attempts: 3,
            backoff: BackoffStrategy::Fixed { delay_ms: 100 },
            jitter_bps: 0,
        };

        for idx in 1..=2u32 {
            let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
            let created = self
                .create_scoped_child_task(
                    &failing_scope,
                    &format!("retry_ok_{idx}"),
                    deadline,
                    Some(retry_policy),
                    Some(policy),
                )
                .await
                .expect("create retrying task")
                .into_promise();

            for retry_step in 1..=2u32 {
                self.lock_and_settle_task(
                    created.id,
                    TaskStatus::Failed,
                    Some(PromisePayload::text(format!("retry {retry_step}"))),
                    true,
                )
                .await;
                self.protocol.advance_ms(100);
            }

            self.lock_and_settle_task(
                created.id,
                TaskStatus::Fulfilled,
                Some(PromisePayload::empty()),
                false,
            )
            .await;
        }

        let mid_record = self
            .protocol
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &failing_scope)
            .await
            .expect("get_quarantine after retries");
        if let Some(rec) = mid_record {
            assert_eq!(rec.status, QuarantineStatus::Active);
            assert_eq!(rec.consecutive_failures, 0);
        }

        self.given_quarantined_scope(failing_scope_alias, policy, policy.failure_threshold)
            .await;

        self.observed_quarantine_record = self
            .protocol
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &failing_scope)
            .await
            .expect("get_quarantine after threshold");

        let deadline_b = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
        let outcome_b = self
            .create_scoped_child_task(&healthy_scope, "ok_1", deadline_b, None, Some(policy))
            .await
            .expect("healthy_scope must not be quarantined");
        self.promises_by_alias
            .insert(healthy_scope_alias.to_owned(), outcome_b.into_promise());
    }

    async fn when_sending_five_requests_and_failing_then_timing_out_probes(
        &mut self,
        scope_alias: &str,
        policy: QuarantinePolicy,
    ) {
        let scope = self.alias(scope_alias);
        self.probe_rejections.clear();
        self.probe_promise_ids.clear();

        for idx in 1..=4u32 {
            let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
            let err = self
                .create_scoped_child_task(
                    &scope,
                    &format!("gated_{idx}"),
                    deadline,
                    None,
                    Some(policy),
                )
                .await
                .expect_err("non-probe request must be rejected");
            self.probe_rejections.push(err);
        }

        let probe1_deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
        let probe1 = self
            .create_scoped_child_task(&scope, "probe_fail", probe1_deadline, None, Some(policy))
            .await
            .expect("5th request should be admitted as probe")
            .into_promise();
        self.probe_promise_ids.push(probe1.id);

        self.lock_and_settle_task(
            probe1.id,
            TaskStatus::Failed,
            Some(PromisePayload::text("probe failed")),
            false,
        )
        .await;

        for idx in 5..=8u32 {
            let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
            let _ = self
                .create_scoped_child_task(
                    &scope,
                    &format!("gated_{idx}"),
                    deadline,
                    None,
                    Some(policy),
                )
                .await
                .expect_err("non-probe after relapse must be rejected");
        }

        let probe2_deadline = self.protocol.now_ms().saturating_add(5_000);
        let probe2 = self
            .create_scoped_child_task(&scope, "probe_timeout", probe2_deadline, None, Some(policy))
            .await
            .expect("probe 2 should be admitted")
            .into_promise();
        self.probe_promise_ids.push(probe2.id);

        self.protocol.advance_ms(5_000);
        self.protocol
            .expire_deadline(probe2.id)
            .await
            .expect("expire probe 2 deadline");

        self.observed_quarantine_record = self
            .protocol
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &scope)
            .await
            .expect("get_quarantine after relapses");
    }

    async fn when_cancelling_one_probe_then_resolving_probes_to_full_recovery(
        &mut self,
        scope_alias: &str,
        policy: QuarantinePolicy,
    ) {
        let scope = self.alias(scope_alias);
        self.recovery_effective_steps.clear();

        let mut req_counter = 0u32;
        let cancelled_probe = loop {
            req_counter += 1;
            let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
            if let Ok(outcome) = self
                .create_scoped_child_task(
                    &scope,
                    &format!("cancel_probe_{req_counter}"),
                    deadline,
                    None,
                    Some(policy),
                )
                .await
            {
                break outcome.into_promise();
            }
        };
        self.protocol
            .cancel(
                ActorRole::Requester,
                CancelPromiseRequest {
                    promise_id: cancelled_probe.id,
                    fence: None,
                    result: Some(PromisePayload::text("cancelled probe")),
                },
            )
            .await
            .expect("cancel probe");

        let after_cancel = self
            .protocol
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &scope)
            .await
            .expect("get_quarantine after cancel")
            .expect("record exists");
        assert!(!after_cancel.probe_in_flight);
        assert_eq!(after_cancel.quarantine_level, policy.recovery_successes);

        for step in 0..policy.recovery_successes {
            let mut attempts_until_probe = 0u32;
            let probe = loop {
                attempts_until_probe += 1;
                req_counter += 1;
                let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
                if let Ok(outcome) = self
                    .create_scoped_child_task(
                        &scope,
                        &format!("recover_{step}_{req_counter}"),
                        deadline,
                        None,
                        Some(policy),
                    )
                    .await
                {
                    break outcome.into_promise();
                }
            };
            self.recovery_effective_steps.push(attempts_until_probe);
            self.lock_and_settle_task(
                probe.id,
                TaskStatus::Fulfilled,
                Some(PromisePayload::json(json!({ "step": step }))),
                false,
            )
            .await;
        }

        self.observed_quarantine_record = self
            .protocol
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &scope)
            .await
            .expect("get_quarantine after full recovery");

        let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
        let outcome = self
            .create_scoped_child_task(&scope, "post_recovery", deadline, None, Some(policy))
            .await
            .expect("post-recovery task must succeed immediately");
        self.promises_by_alias.insert(
            format!("{scope_alias}_post_recovery"),
            outcome.into_promise(),
        );
    }

    async fn when_inspecting_and_clearing_quarantine(&mut self, scope_alias: &str) {
        let scope = self.alias(scope_alias);
        self.observed_quarantine_record = self
            .protocol
            .get_quarantine(DEFAULT_ACTION, DEFAULT_VERSION, &scope)
            .await
            .expect("get_quarantine");

        self.observed_quarantine_page = Some(
            self.protocol
                .list_quarantines(
                    QuarantineListQuery::default()
                        .with_status(QuarantineStatus::Quarantined)
                        .with_action_name(DEFAULT_ACTION)
                        .with_scope_key(&scope),
                )
                .await
                .expect("list_quarantines"),
        );

        self.observed_cleared_record = self
            .protocol
            .clear_quarantine(
                ActorRole::Requester,
                ClearQuarantineRequest {
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    scope_key: scope,
                },
            )
            .await
            .expect("clear_quarantine");
    }

    async fn when_running_macro_wired_task_through_client_and_worker(
        &mut self,
        retry_alias: &str,
        quarantine_scope_alias: &str,
    ) {
        let retry_root = self.alias(retry_alias);
        let quarantine_scope = self.alias(quarantine_scope_alias);
        let result = self
            .protocol
            .run_macro_client_worker_flow(retry_root, quarantine_scope)
            .await
            .expect("macro client worker flow should succeed");
        self.macro_flow_result = Some(result);
    }

    async fn then_retry_scheduled_with_backoff_and_resolved_on_attempt_two(
        &self,
        alias: &str,
        expected_backoff_ms: u64,
    ) {
        let after_retry = self
            .promises_by_alias
            .get(&format!("{alias}_after_retry"))
            .expect("after_retry snapshot");
        assert_eq!(after_retry.status, PromiseStatus::Pending);
        assert!(after_retry.start_at.is_some());
        let task_after_retry = after_retry.task.as_ref().expect("task");
        assert_eq!(task_after_retry.status, TaskStatus::Unlocked);
        assert_eq!(task_after_retry.attempt, 2);
        assert!(task_after_retry.last_error.is_some());

        assert!(matches!(
            self.last_lock_error,
            Some(PromiseStoreError::NotReadyYet { start_at }) if start_at >= expected_backoff_ms
        ));

        let final_promise = self
            .promises_by_alias
            .get(&format!("{alias}_final"))
            .expect("final snapshot");
        assert_eq!(final_promise.status, PromiseStatus::Resolved);

        let audit = self
            .protocol
            .list_audit_events(AuditEventQuery::default().for_promise(after_retry.id))
            .await
            .expect("list_audit_events");
        assert!(
            audit
                .events
                .iter()
                .any(|e| e.event_type == AuditEventType::RetryScheduled),
            "expected AuditEventType::RetryScheduled in audit log"
        );
    }

    async fn then_permanent_failure_settled_on_attempt_one_without_retries(&self, alias: &str) {
        let promise = self.promises_by_alias.get(alias).expect("promise");
        assert_eq!(promise.status, PromiseStatus::RejectedFailed);
        let task = promise.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Failed);
        assert_eq!(task.attempt, 1);

        let audit = self
            .protocol
            .list_audit_events(AuditEventQuery::default().for_promise(promise.id))
            .await
            .expect("list_audit_events");
        assert!(
            !audit
                .events
                .iter()
                .any(|e| e.event_type == AuditEventType::RetryScheduled),
            "permanent failure must emit zero RetryScheduled events"
        );
    }

    fn then_exponential_delays_clamped_and_exhaustion_or_overflow_settled_failed(
        &self,
        exp_alias: &str,
        overflow_alias: &str,
        max_delay_ms: u64,
    ) {
        assert_eq!(self.observed_delays.len(), 2);
        assert!(self.observed_delays[0] >= 1_000);
        assert!(self.observed_delays[0] <= max_delay_ms);
        assert!(self.observed_delays[1] >= 1_500);
        assert!(self.observed_delays[1] <= max_delay_ms);

        let exp_final = self
            .promises_by_alias
            .get(&format!("{exp_alias}_final"))
            .expect("exp_final");
        assert_eq!(exp_final.status, PromiseStatus::RejectedFailed);
        assert_eq!(exp_final.task.as_ref().expect("task").attempt, 3);

        let overflow_final = self
            .promises_by_alias
            .get(&format!("{overflow_alias}_final"))
            .expect("overflow_final");
        assert_eq!(overflow_final.status, PromiseStatus::RejectedFailed);
        assert_eq!(overflow_final.task.as_ref().expect("task").attempt, 1);
    }

    fn then_lease_expiry_kept_attempt_at_one(&self, alias: &str) {
        let after_expire = self
            .promises_by_alias
            .get(&format!("{alias}_after_expire"))
            .expect("after_expire");
        let task_expired = after_expire.task.as_ref().expect("task");
        assert_eq!(task_expired.status, TaskStatus::Unlocked);
        assert_eq!(task_expired.attempt, 1);

        let relocked = self
            .promises_by_alias
            .get(&format!("{alias}_relocked"))
            .expect("relocked");
        let task_relocked = relocked.task.as_ref().expect("task");
        assert_eq!(task_relocked.status, TaskStatus::Locked);
        assert_eq!(task_relocked.attempt, 1);
    }

    fn then_parent_stayed_blocked_during_child_retry_and_unblocked_after_resolve(
        &self,
        parent_alias: &str,
    ) {
        let parent_mid = self
            .promises_by_alias
            .get(&format!("{parent_alias}_mid"))
            .expect("parent_mid");
        assert_eq!(
            parent_mid.task.as_ref().expect("task").status,
            TaskStatus::Blocked
        );
        assert!(matches!(
            self.last_settle_outcome,
            Some(Err(PromiseStoreError::BlockedByPendingChildren))
        ));

        let parent_unblocked = self
            .promises_by_alias
            .get(&format!("{parent_alias}_unblocked"))
            .expect("parent_unblocked");
        assert_eq!(
            parent_unblocked.task.as_ref().expect("task").status,
            TaskStatus::Locked
        );
    }

    async fn then_scope_a_quarantined_with_alert_and_scope_b_unaffected(
        &self,
        scope_b_alias: &str,
        expected_level: u32,
    ) {
        let record = self
            .observed_quarantine_record
            .as_ref()
            .expect("quarantine record");
        assert_eq!(record.status, QuarantineStatus::Quarantined);
        assert_eq!(record.quarantine_level, expected_level);

        let alerts = self.protocol.alerts();
        assert!(
            alerts
                .iter()
                .any(|a| a.kind == QuarantineAlertKind::Entered),
            "expected QuarantineAlertKind::Entered"
        );

        let audit = self
            .protocol
            .list_audit_events(AuditEventQuery::default())
            .await
            .expect("list_audit_events");
        assert!(
            audit
                .events
                .iter()
                .any(|e| e.event_type == AuditEventType::QuarantineEntered),
            "expected AuditEventType::QuarantineEntered"
        );

        let scope_b_promise = self
            .promises_by_alias
            .get(scope_b_alias)
            .expect("scope_b promise");
        assert_eq!(scope_b_promise.status, PromiseStatus::Pending);
    }

    async fn then_four_rejected_and_probe_relapsed_on_fail_and_timeout(
        &self,
        expected_full_level: u32,
    ) {
        assert_eq!(self.probe_rejections.len(), 4);
        for err in &self.probe_rejections {
            assert!(matches!(err, PromiseStoreError::Quarantined { .. }));
        }
        assert_eq!(self.probe_promise_ids.len(), 2);

        let record = self
            .observed_quarantine_record
            .as_ref()
            .expect("quarantine record after relapse");
        assert_eq!(record.status, QuarantineStatus::Quarantined);
        assert_eq!(record.quarantine_level, expected_full_level);
        assert!(!record.probe_in_flight);

        let alerts = self.protocol.alerts();
        let rejected_count = alerts
            .iter()
            .filter(|a| a.kind == QuarantineAlertKind::Rejected)
            .count();
        assert!(rejected_count >= 4);
        let relapsed_count = alerts
            .iter()
            .filter(|a| a.kind == QuarantineAlertKind::Relapsed)
            .count();
        assert!(relapsed_count >= 2);

        let audit = self
            .protocol
            .list_audit_events(AuditEventQuery::default())
            .await
            .expect("list_audit_events");
        let audit_relapses = audit
            .events
            .iter()
            .filter(|e| e.event_type == AuditEventType::QuarantineRelapsed)
            .count();
        assert!(audit_relapses >= 2);
    }

    async fn then_quarantine_recovered_gradually_to_active_with_cleared_alert(
        &self,
        scope_alias: &str,
    ) {
        assert_eq!(self.recovery_effective_steps, vec![5, 4, 2]);

        let record = self
            .observed_quarantine_record
            .as_ref()
            .expect("recovered quarantine record");
        assert_eq!(record.status, QuarantineStatus::Active);
        assert_eq!(record.quarantine_level, 0);
        assert!(!record.probe_in_flight);

        let post = self
            .promises_by_alias
            .get(&format!("{scope_alias}_post_recovery"))
            .expect("post recovery promise");
        assert_eq!(post.status, PromiseStatus::Pending);

        let alerts = self.protocol.alerts();
        assert!(
            alerts
                .iter()
                .any(|a| a.kind == QuarantineAlertKind::Cleared),
            "expected QuarantineAlertKind::Cleared"
        );

        let audit = self
            .protocol
            .list_audit_events(AuditEventQuery::default())
            .await
            .expect("list_audit_events");
        assert!(
            audit
                .events
                .iter()
                .any(|e| e.event_type == AuditEventType::QuarantineCleared),
            "expected AuditEventType::QuarantineCleared"
        );
    }

    fn then_quarantine_listed_and_manually_cleared_with_alert(&self) {
        let before = self
            .observed_quarantine_record
            .as_ref()
            .expect("record before clear");
        assert_eq!(before.status, QuarantineStatus::Quarantined);

        let page = self
            .observed_quarantine_page
            .as_ref()
            .expect("quarantine page");
        assert_eq!(page.records.len(), 1);
        assert_eq!(page.records[0].status, QuarantineStatus::Quarantined);

        let cleared = self
            .observed_cleared_record
            .as_ref()
            .expect("cleared record");
        assert_eq!(cleared.status, QuarantineStatus::Active);
        assert_eq!(cleared.quarantine_level, 0);
        assert!(!cleared.probe_in_flight);

        let alerts = self.protocol.alerts();
        assert!(
            alerts
                .iter()
                .any(|a| a.kind == QuarantineAlertKind::Cleared),
            "manual clear_quarantine must emit QuarantineAlertKind::Cleared"
        );
    }

    fn then_macro_retry_and_quarantine_policies_wired_automatically(&self) {
        let (first_dispatch, second_dispatch, record) =
            self.macro_flow_result.as_ref().expect("macro flow result");
        assert_eq!(first_dispatch.status, PromiseStatus::Pending);
        let first_task = first_dispatch.task.as_ref().expect("first task");
        assert_eq!(first_task.attempt, 2);
        assert_eq!(first_task.max_attempts, 3);
        assert_eq!(second_dispatch.status, PromiseStatus::Resolved);

        let q_record = record.as_ref().expect("macro quarantine record");
        assert_eq!(q_record.status, QuarantineStatus::Quarantined);
        assert_eq!(q_record.policy.failure_threshold, 2);
        assert_eq!(q_record.policy.probe_every_n, 3);
        assert_eq!(q_record.policy.recovery_successes, 2);
    }

    async fn given_multiple_quarantined_actions_and_versions(&mut self) {
        let policy = QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 5,
            recovery_successes: 1,
            window_ms: None,
        };
        let entries = [
            ("alpha_act", "1.0.0", "q_scope_1"),
            ("alpha_act", "1.0.0", "q_scope_2"),
            ("alpha_act", "2.0.0", "q_scope_1"),
            ("beta_act", "1.0.0", "q_scope_1"),
            ("gamma_act", "1.0.0", "q_scope_1"),
        ];
        for (idx, (action_name, version, scope)) in entries.into_iter().enumerate() {
            let (root_id, root_fence) = self.ensure_scope_root(scope).await;
            let deadline = self.protocol.now_ms().saturating_add(DEFAULT_DEADLINE_MS);
            let created = self
                .protocol
                .create_task(
                    ActorRole::WorkerA,
                    CreateTaskRequest {
                        unique_name: format!("{scope}.q_{idx}"),
                        root_scope: scope.to_owned(),
                        parent: Some(root_id),
                        parent_fence: Some(root_fence),
                        detached: true,
                        action_name: action_name.to_owned(),
                        version: version.to_owned(),
                        data: PromisePayload::json(json!({})),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: Some(policy),
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .await
                .expect("create quarantined task")
                .into_promise();
            let locked = self
                .protocol
                .lock_task(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: created.id,
                        lease_duration_ms: DEFAULT_LEASE_MS,
                    },
                )
                .await
                .expect("lock quarantined task");
            self.protocol
                .settle_task(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: created.id,
                        fence: locked.task.as_ref().expect("task").fence,
                        version: version.to_owned(),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text("boom")),
                        retryable: false,
                    },
                )
                .await
                .expect("settle quarantined task");
        }
    }

    async fn when_paginating_quarantines_with_cursor(&mut self) {
        self.quarantine_cursor_pages.clear();
        let mut cursor = None;
        loop {
            let mut query = QuarantineListQuery::default()
                .with_status(QuarantineStatus::Quarantined)
                .with_limit(2);
            if let Some(c) = cursor.take() {
                query = query.with_cursor(c);
            }
            let page = self
                .protocol
                .list_quarantines(query)
                .await
                .expect("list_quarantines page");
            cursor.clone_from(&page.next_cursor);
            self.quarantine_cursor_pages.push(page);
            if cursor.is_none() {
                break;
            }
        }
        let zero_page = self
            .protocol
            .list_quarantines(QuarantineListQuery::default().with_limit(0))
            .await
            .expect("zero limit page");
        assert_eq!(zero_page.records.len(), 0);
        assert!(zero_page.next_cursor.is_none());

        self.quarantine_invalid_cursor_err = self
            .protocol
            .list_quarantines(
                QuarantineListQuery::default()
                    .with_limit(0)
                    .with_cursor("malformed-cursor"),
            )
            .await
            .err();
    }

    fn then_quarantines_paginated_deterministically_and_invalid_cursor_rejected(&self) {
        assert_eq!(self.quarantine_cursor_pages.len(), 3);
        assert_eq!(self.quarantine_cursor_pages[0].records.len(), 2);
        assert!(self.quarantine_cursor_pages[0].next_cursor.is_some());
        assert_eq!(self.quarantine_cursor_pages[1].records.len(), 2);
        assert!(self.quarantine_cursor_pages[1].next_cursor.is_some());
        assert_eq!(self.quarantine_cursor_pages[2].records.len(), 1);
        assert!(self.quarantine_cursor_pages[2].next_cursor.is_none());

        let keys: Vec<(String, String, String)> = self
            .quarantine_cursor_pages
            .iter()
            .flat_map(|p| p.records.iter())
            .map(|r| {
                (
                    r.action_name.clone(),
                    r.version.clone(),
                    r.scope_key.clone(),
                )
            })
            .collect();
        assert_eq!(
            keys,
            vec![
                (
                    String::from("alpha_act"),
                    String::from("1.0.0"),
                    String::from("q_scope_1")
                ),
                (
                    String::from("alpha_act"),
                    String::from("1.0.0"),
                    String::from("q_scope_2")
                ),
                (
                    String::from("alpha_act"),
                    String::from("2.0.0"),
                    String::from("q_scope_1")
                ),
                (
                    String::from("beta_act"),
                    String::from("1.0.0"),
                    String::from("q_scope_1")
                ),
                (
                    String::from("gamma_act"),
                    String::from("1.0.0"),
                    String::from("q_scope_1")
                ),
            ]
        );
        assert!(matches!(
            self.quarantine_invalid_cursor_err,
            Some(PromiseStoreError::InvalidQuery { .. })
        ));
    }
}

/// Async fixture wrapping a [`RetriesAndQuarantineProtocol`] driver for `ewe_specs`.
struct RetriesAndQuarantineFixture<P: RetriesAndQuarantineProtocol> {
    driver: P,
}

impl<P: Default + RetriesAndQuarantineProtocol> AsyncFixture for RetriesAndQuarantineFixture<P> {
    type ProtocolDriver = P;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: P::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut P {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct RetriesAndQuarantineSpec<'a, P: RetriesAndQuarantineProtocol> {
    dsl: RetriesAndQuarantineDsl<'a, P>,
}

impl<'a, P: RetriesAndQuarantineProtocol> Deref for RetriesAndQuarantineSpec<'a, P> {
    type Target = RetriesAndQuarantineDsl<'a, P>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<P: RetriesAndQuarantineProtocol> DerefMut for RetriesAndQuarantineSpec<'_, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = retries_and_quarantine_cases, async_fixture)]
impl<'a, P> RetriesAndQuarantineSpec<'a, P>
where
    P: RetriesAndQuarantineProtocol,
{
    pub(crate) fn new(fixture: &'a mut RetriesAndQuarantineFixture<P>) -> Self {
        Self {
            dsl: RetriesAndQuarantineDsl::new(&mut fixture.driver),
        }
    }
    #[scenario]
    #[valtron::test]
    pub async fn retryable_error_trace_preserves_flag_across_change_context_and_retries_through_start_at(
        &mut self,
    ) {
        self.given_default_store();
        self.given_task_with_retry_policy(
            "retry_trace",
            RetryPolicy {
                max_attempts: 3,
                backoff: BackoffStrategy::Fixed { delay_ms: 1_500 },
                jitter_bps: 0,
            },
            DEFAULT_DEADLINE_MS,
        )
        .await;
        self.when_worker_fails_with_retryable_error_trace_then_succeeds_after_backoff(
            "retry_trace",
            1_500,
        )
        .await;
        self.then_retry_scheduled_with_backoff_and_resolved_on_attempt_two("retry_trace", 1_500)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn permanent_error_settles_immediately_as_rejected_failed_on_attempt_one(&mut self) {
        self.given_default_store();
        self.given_task_with_retry_policy(
            "perm_fail",
            RetryPolicy {
                max_attempts: 3,
                backoff: BackoffStrategy::Fixed { delay_ms: 1_000 },
                jitter_bps: 0,
            },
            DEFAULT_DEADLINE_MS,
        )
        .await;
        self.when_worker_settles_with_permanent_failure("perm_fail")
            .await;
        self.then_permanent_failure_settled_on_attempt_one_without_retries("perm_fail")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn exponential_backoff_with_deterministic_jitter_and_exhaustion_or_deadline_overflow(
        &mut self,
    ) {
        self.given_store_with_config_and_seed(PromiseConfig::default(), 777);
        self.given_task_with_retry_policy(
            "exp_retry",
            RetryPolicy {
                max_attempts: 3,
                backoff: BackoffStrategy::Exponential {
                    initial_delay_ms: 1_000,
                    multiplier_bps: 15_000,
                    max_delay_ms: 2_000,
                },
                jitter_bps: 2_000,
            },
            DEFAULT_DEADLINE_MS,
        )
        .await;
        self.given_task_with_retry_policy(
            "deadline_overflow",
            RetryPolicy {
                max_attempts: 3,
                backoff: BackoffStrategy::Exponential {
                    initial_delay_ms: 5_000,
                    multiplier_bps: 20_000,
                    max_delay_ms: 20_000,
                },
                jitter_bps: 0,
            },
            4_000,
        )
        .await;
        self.when_exercising_exponential_backoff_exhaustion_and_deadline_overflow(
            "exp_retry",
            "deadline_overflow",
        )
        .await;
        self.then_exponential_delays_clamped_and_exhaustion_or_overflow_settled_failed(
            "exp_retry",
            "deadline_overflow",
            2_000,
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_lease_expiry_does_not_increment_attempt(&mut self) {
        self.given_default_store();
        self.given_task_with_retry_policy(
            "lease_task",
            RetryPolicy {
                max_attempts: 2,
                backoff: BackoffStrategy::Fixed { delay_ms: 1_000 },
                jitter_bps: 0,
            },
            DEFAULT_DEADLINE_MS,
        )
        .await;
        self.when_lease_expires_and_worker_relocks("lease_task")
            .await;
        self.then_lease_expiry_kept_attempt_at_one("lease_task");
    }

    #[scenario]
    #[valtron::test]
    pub async fn non_detached_child_retrying_keeps_parent_blocked_until_terminal(&mut self) {
        self.given_default_store();
        self.given_parent_and_retrying_child(
            "parent_task",
            "child_task",
            RetryPolicy {
                max_attempts: 2,
                backoff: BackoffStrategy::Fixed { delay_ms: 500 },
                jitter_bps: 0,
            },
        )
        .await;
        self.when_child_retries_then_settles_while_parent_attempts_early_settle(
            "parent_task",
            "child_task",
            500,
        )
        .await;
        self.then_parent_stayed_blocked_during_child_retry_and_unblocked_after_resolve(
            "parent_task",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn quarantine_enters_after_threshold_terminal_failures_ignoring_retries_and_isolating_scopes(
        &mut self,
    ) {
        self.given_default_store();
        self.when_retries_succeed_then_terminal_failures_trigger_quarantine_for_one_scope(
            "tenant_a",
            "tenant_b",
            QuarantinePolicy {
                failure_threshold: 3,
                probe_every_n: 5,
                recovery_successes: 3,
                window_ms: None,
            },
        )
        .await;
        self.then_scope_a_quarantined_with_alert_and_scope_b_unaffected("tenant_b", 3)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn quarantined_key_enforces_probe_gating_and_relapses_on_probe_failure_or_timeout(
        &mut self,
    ) {
        self.given_default_store();
        self.given_quarantined_scope(
            "probe_scope",
            QuarantinePolicy {
                failure_threshold: 2,
                probe_every_n: 5,
                recovery_successes: 3,
                window_ms: None,
            },
            2,
        )
        .await;
        self.when_sending_five_requests_and_failing_then_timing_out_probes(
            "probe_scope",
            QuarantinePolicy {
                failure_threshold: 2,
                probe_every_n: 5,
                recovery_successes: 3,
                window_ms: None,
            },
        )
        .await;
        self.then_four_rejected_and_probe_relapsed_on_fail_and_timeout(3)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn quarantine_recovers_gradually_on_probe_success_and_releases_probe_on_cancel(
        &mut self,
    ) {
        self.given_default_store();
        self.given_quarantined_scope(
            "recover_scope",
            QuarantinePolicy {
                failure_threshold: 2,
                probe_every_n: 5,
                recovery_successes: 3,
                window_ms: None,
            },
            2,
        )
        .await;
        self.when_cancelling_one_probe_then_resolving_probes_to_full_recovery(
            "recover_scope",
            QuarantinePolicy {
                failure_threshold: 2,
                probe_every_n: 5,
                recovery_successes: 3,
                window_ms: None,
            },
        )
        .await;
        self.then_quarantine_recovered_gradually_to_active_with_cleared_alert("recover_scope")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn quarantine_inspection_and_signed_clear_reset_state_and_emit_alert(&mut self) {
        self.given_default_store();
        self.given_quarantined_scope(
            "inspect_scope",
            QuarantinePolicy {
                failure_threshold: 2,
                probe_every_n: 5,
                recovery_successes: 3,
                window_ms: None,
            },
            2,
        )
        .await;
        self.when_inspecting_and_clearing_quarantine("inspect_scope")
            .await;
        self.then_quarantine_listed_and_manually_cleared_with_alert();
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_task_macro_wires_retry_and_quarantine_policies_through_client_and_worker(
        &mut self,
    ) {
        self.given_default_store();
        self.when_running_macro_wired_task_through_client_and_worker(
            "macro_retry_root",
            "macro_q_scope",
        )
        .await;
        self.then_macro_retry_and_quarantine_policies_wired_automatically();
    }

    #[scenario]
    #[valtron::test]
    pub async fn quarantine_list_paginates_deterministically_with_keyset_cursor(&mut self) {
        self.given_store_with_config_and_seed(
            PromiseConfig::default().with_max_quarantine_page_size(2),
            7,
        );
        self.given_multiple_quarantined_actions_and_versions().await;
        self.when_paginating_quarantines_with_cursor().await;
        self.then_quarantines_paginated_deterministically_and_invalid_cursor_rejected();
    }
}

type MemoryRetriesAndQuarantineFixture =
    RetriesAndQuarantineFixture<MemoryRetriesAndQuarantineDriver>;
retries_and_quarantine_cases!(memory, MemoryRetriesAndQuarantineFixture);
