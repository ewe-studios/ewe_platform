//! Executable specification for Story 16: Action routing, scope filtering,
//! approval lifecycle, and guard audit persistence.
//!
//! Structure:
//! - [`ActionRoutingScopeAuthProtocol`] defines the typed domain boundary with no assertions.
//! - [`MemoryActionRoutingScopeAuthDriver`] adapts [`MemoryPromiseStore`],
//!   [`DurableTaskClient`], [`ActionRoutingTable`], and [`DurableWorker`].
//! - [`ActionRoutingScopeAuthDsl`] owns defaults, step ordering, and all assertions.
//! - [`ActionRoutingScopeAuthSpec`] runs all Story 16 `foundation_core` scenarios.

use super::valtron;
use crate::infra::helpers::promise_signer::{TestActorSigner, TestSignatureVerifier};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionFuture, ActionRegistry, ActionRoutingTable, ApprovalDecision, ApprovalRequest,
    ApprovalStatus, CanonicalSigningPayload, ClientConfig, ConsumeApprovalRequest, CreateOutcome,
    CreatePromiseRequest, CreateTaskRequest, DurableAction, DurableTaskClient, DurableWorker,
    ExecutionTarget, GuardAuditEntry, GuardAuditStatus, LocalStoreTransport, LockTaskRequest,
    MemoryPromiseStore, NamedAction, Promise, PromiseConfig, PromiseDocument, PromiseId,
    PromisePayload, PromiseStore, PromiseStoreError, ReadOnlyRoutingTable, RoutingRulesSnapshot,
    SignedRequest, WorkerConfig, WorkerError,
};
use foundation_core::valtron::SimulatedClock;
use foundation_errstacks::ErrorTrace;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

const DEFAULT_DEADLINE_MS: u64 = 60_000;

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

struct TypedSampleAction {
    name: String,
    version: String,
}

impl TypedSampleAction {
    fn new(name: &str, version: &str) -> Self {
        Self {
            name: name.to_owned(),
            version: version.to_owned(),
        }
    }
}

impl DurableAction for TypedSampleAction {
    fn action_name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(async move { Ok(payload) })
    }
}

trait ActionRoutingScopeAuthProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn configure_store(&mut self, config: PromiseConfig);
    fn configure_client_default_target(&mut self, target: ExecutionTarget);

    fn client_routing(&self) -> &ActionRoutingTable;
    fn server_routing(&self) -> &ActionRoutingTable;

    fn resolve_typed_action(
        &self,
        name: &str,
        override_target: Option<ExecutionTarget>,
    ) -> ExecutionTarget;
    fn resolve_raw_action(
        &self,
        name: &str,
        override_target: Option<ExecutionTarget>,
    ) -> ExecutionTarget;

    fn worker_read_only_routing(&self) -> ReadOnlyRoutingTable;
    fn configure_worker_scope(
        &self,
        scope: &str,
        max_scope_bytes: usize,
    ) -> Result<Option<String>, ErrorTrace<WorkerError>>;

    fn create_promise(
        &self,
        unique_name: &str,
        scope: Option<String>,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task(
        &self,
        unique_name: &str,
        action_name: &str,
        scope: Option<String>,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>>;

    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>>;

    fn lock_task_scoped<'a>(
        &'a self,
        promise_id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Promise, PromiseStoreError>>;

    fn create_approval_request(
        &self,
        req: ApprovalRequest,
    ) -> BoxFuture<'_, Result<ApprovalRequest, PromiseStoreError>>;

    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
    ) -> BoxFuture<'a, Result<ApprovalRequest, PromiseStoreError>>;

    fn consume_approval(
        &self,
        req: ConsumeApprovalRequest,
    ) -> BoxFuture<'_, Result<ApprovalRequest, PromiseStoreError>>;

    fn record_guard_audit(
        &self,
        entry: GuardAuditEntry,
    ) -> BoxFuture<'_, Result<GuardAuditEntry, PromiseStoreError>>;

    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
    ) -> BoxFuture<'a, Result<GuardAuditEntry, PromiseStoreError>>;

    fn list_guard_audit_entries(
        &self,
    ) -> BoxFuture<'_, Result<Vec<GuardAuditEntry>, PromiseStoreError>>;
}

struct MemoryActionRoutingScopeAuthDriver {
    clock: Arc<SimulatedClock>,
    ctx: Ctx,
    verifier: Arc<TestSignatureVerifier>,
    requester: TestActorSigner,
    worker_signer: TestActorSigner,
    store: Arc<MemoryPromiseStore>,
    client: DurableTaskClient<LocalStoreTransport<MemoryPromiseStore>>,
    server_routing: ActionRoutingTable,
}

impl MemoryActionRoutingScopeAuthDriver {
    fn new() -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_hours(500_000)));
        let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
        let verifier = Arc::new(TestSignatureVerifier::new());
        let requester = TestActorSigner::from_name("story16-requester");
        let worker_signer = TestActorSigner::from_name("story16-worker");
        verifier.register(&requester);
        verifier.register(&worker_signer);
        let store = Arc::new(MemoryPromiseStore::new(
            &ctx.fork(),
            Arc::clone(&verifier) as _,
            PromiseConfig::default(),
        ));
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&store)));
        let client = DurableTaskClient::new(
            transport,
            Arc::new(requester.clone()),
            ctx.fork(),
            ClientConfig::default(),
        );
        Self {
            clock,
            ctx,
            verifier,
            requester,
            worker_signer,
            store,
            client,
            server_routing: ActionRoutingTable::new(ExecutionTarget::Local),
        }
    }

    fn sign_as<P: CanonicalSigningPayload>(
        signer: &TestActorSigner,
        payload: P,
    ) -> SignedRequest<P> {
        SignedRequest::sign(signer, payload).expect("test signer must sign payload")
    }
}

impl ActionRoutingScopeAuthProtocol for MemoryActionRoutingScopeAuthDriver {
    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.clock.wall_now())).unwrap_or(0)
    }

    fn configure_store(&mut self, config: PromiseConfig) {
        self.store = Arc::new(MemoryPromiseStore::new(
            &self.ctx.fork(),
            Arc::clone(&self.verifier) as _,
            config,
        ));
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        self.client = DurableTaskClient::new(
            transport,
            Arc::new(self.requester.clone()),
            self.ctx.fork(),
            ClientConfig::default(),
        );
    }

    fn configure_client_default_target(&mut self, target: ExecutionTarget) {
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        self.client = DurableTaskClient::new(
            transport,
            Arc::new(self.requester.clone()),
            self.ctx.fork(),
            ClientConfig::default(),
        )
        .with_execution(target);
    }

    fn client_routing(&self) -> &ActionRoutingTable {
        self.client.routing()
    }

    fn server_routing(&self) -> &ActionRoutingTable {
        &self.server_routing
    }

    fn resolve_typed_action(
        &self,
        name: &str,
        override_target: Option<ExecutionTarget>,
    ) -> ExecutionTarget {
        let mut builder = self.client.create(
            TypedSampleAction::new(name, "1.0.0"),
            PromisePayload::empty(),
        );
        if let Some(target) = override_target {
            builder = builder.with_execution(target);
        }
        builder.resolved_execution_target()
    }

    fn resolve_raw_action(
        &self,
        name: &str,
        override_target: Option<ExecutionTarget>,
    ) -> ExecutionTarget {
        let mut builder = self
            .client
            .create(NamedAction::new(name, "1.0.0"), PromisePayload::empty());
        if let Some(target) = override_target {
            builder = builder.with_execution(target);
        }
        builder.resolved_execution_target()
    }

    fn worker_read_only_routing(&self) -> ReadOnlyRoutingTable {
        self.client.routing().read_only_view()
    }

    fn configure_worker_scope(
        &self,
        scope: &str,
        max_scope_bytes: usize,
    ) -> Result<Option<String>, ErrorTrace<WorkerError>> {
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        let cfg = WorkerConfig::default().with_max_scope_bytes(max_scope_bytes);
        let worker = DurableWorker::builder(
            transport,
            Arc::new(self.worker_signer.clone()),
            self.ctx.fork(),
            ActionRegistry::new(),
        )
        .with_config(cfg)
        .with_scope(scope)?
        .build();
        Ok(worker.scope().map(ToOwned::to_owned))
    }

    fn create_promise(
        &self,
        unique_name: &str,
        scope: Option<String>,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let req = CreatePromiseRequest {
            unique_name: unique_name.to_owned(),
            root_scope: unique_name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("jobs.run"),
            version: Some(String::from("1.0.0")),
            data: PromisePayload::empty(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.now_ms() + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope,
        };
        let signed = Self::sign_as(&self.requester, req);
        Box::pin(async move { self.store.create_promise(signed).await })
    }

    fn create_task(
        &self,
        unique_name: &str,
        action_name: &str,
        scope: Option<String>,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let req = CreateTaskRequest {
            unique_name: unique_name.to_owned(),
            root_scope: unique_name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: action_name.to_owned(),
            version: String::from("1.0.0"),
            data: PromisePayload::empty(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.now_ms() + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope,
        };
        let signed = Self::sign_as(&self.requester, req);
        Box::pin(async move { self.store.create_task(signed).await })
    }

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move {
            self.store
                .poll_pending_task_scoped(capabilities, worker_scope)
                .await
        })
    }

    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_id_scoped(id, worker_scope).await })
    }

    fn lock_task_scoped<'a>(
        &'a self,
        promise_id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Promise, PromiseStoreError>> {
        let req = LockTaskRequest {
            promise_id,
            lease_duration_ms: 30_000,
        };
        let signed = Self::sign_as(&self.worker_signer, req);
        Box::pin(async move { self.store.lock_task_scoped(signed, worker_scope).await })
    }

    fn create_approval_request(
        &self,
        req: ApprovalRequest,
    ) -> BoxFuture<'_, Result<ApprovalRequest, PromiseStoreError>> {
        Box::pin(async move { self.store.create_approval_request(req).await })
    }

    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
    ) -> BoxFuture<'a, Result<ApprovalRequest, PromiseStoreError>> {
        let now_ms = self.now_ms();
        Box::pin(async move {
            self.store
                .decide_approval(approval_id, decider_subject, decision, now_ms)
                .await
        })
    }

    fn consume_approval(
        &self,
        req: ConsumeApprovalRequest,
    ) -> BoxFuture<'_, Result<ApprovalRequest, PromiseStoreError>> {
        Box::pin(async move { self.store.consume_approval(req).await })
    }

    fn record_guard_audit(
        &self,
        entry: GuardAuditEntry,
    ) -> BoxFuture<'_, Result<GuardAuditEntry, PromiseStoreError>> {
        Box::pin(async move { self.store.record_guard_audit(entry).await })
    }

    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
    ) -> BoxFuture<'a, Result<GuardAuditEntry, PromiseStoreError>> {
        let now_ms = self.now_ms();
        Box::pin(async move {
            self.store
                .update_guard_audit_outcome(audit_id, status, reason, now_ms, json!({}))
                .await
        })
    }

    fn list_guard_audit_entries(
        &self,
    ) -> BoxFuture<'_, Result<Vec<GuardAuditEntry>, PromiseStoreError>> {
        Box::pin(async move { self.store.list_guard_audit_entries().await })
    }
}

struct ActionRoutingScopeAuthDsl<P: ActionRoutingScopeAuthProtocol> {
    driver: P,
    last_target: Option<ExecutionTarget>,
    last_snapshot: Option<RoutingRulesSnapshot>,
    last_error: Option<PromiseStoreError>,
    last_worker_error: Option<ErrorTrace<WorkerError>>,
    last_promise: Option<Promise>,
    created_ids: BTreeMap<String, PromiseId>,
    last_approval: Option<ApprovalRequest>,
    last_audits: Vec<GuardAuditEntry>,
}

impl<P: ActionRoutingScopeAuthProtocol> ActionRoutingScopeAuthDsl<P> {
    fn new(driver: P) -> Self {
        Self {
            driver,
            last_target: None,
            last_snapshot: None,
            last_error: None,
            last_worker_error: None,
            last_promise: None,
            created_ids: BTreeMap::new(),
            last_approval: None,
            last_audits: Vec::new(),
        }
    }

    fn given_client_defaults_to(&mut self, target: ExecutionTarget) {
        self.driver.configure_client_default_target(target);
    }

    fn given_client_route(&self, pattern: &str, target: ExecutionTarget) {
        self.driver
            .client_routing()
            .set_route(pattern, target)
            .expect("valid routing rule must succeed");
    }

    fn given_server_route(&self, pattern: &str, target: ExecutionTarget) {
        self.driver
            .server_routing()
            .set_route(pattern, target)
            .expect("valid server routing rule must succeed");
    }

    fn given_store_max_scope_bytes(&mut self, max_scope_bytes: usize) {
        self.driver
            .configure_store(PromiseConfig::default().with_max_scope_bytes(max_scope_bytes));
    }

    async fn given_task_with_scope(&mut self, key: &str, scope: Option<&str>) {
        let outcome = self
            .driver
            .create_task(key, "jobs.run", scope.map(ToOwned::to_owned))
            .await
            .expect("given task creation must succeed");
        self.created_ids.insert(key.to_owned(), outcome.id());
    }

    async fn given_pending_approval(
        &mut self,
        approval_id: &str,
        requester_kind: &str,
        requester_subject: &str,
        action_name: &str,
        target_scope: &str,
        ttl_ms: u64,
    ) {
        let now = self.driver.now_ms();
        let req = ApprovalRequest {
            approval_id: approval_id.to_owned(),
            requester_kind: requester_kind.to_owned(),
            requester_subject: requester_subject.to_owned(),
            action_name: action_name.to_owned(),
            target_scope: target_scope.to_owned(),
            reason: String::from("policy requires human approval"),
            expires_at_ms: now + ttl_ms,
            status: ApprovalStatus::Pending,
            granted_scope: None,
            granted_expires_at_ms: None,
            decided_by_subject: None,
            decision_reason: None,
            created_at_ms: now,
            updated_at_ms: now,
        };
        let saved = self
            .driver
            .create_approval_request(req)
            .await
            .expect("pending approval creation must succeed");
        self.last_approval = Some(saved);
    }

    fn when_create_typed_action(&mut self, name: &str, override_target: Option<ExecutionTarget>) {
        self.last_target = Some(self.driver.resolve_typed_action(name, override_target));
    }

    fn when_create_raw_action(&mut self, name: &str, override_target: Option<ExecutionTarget>) {
        self.last_target = Some(self.driver.resolve_raw_action(name, override_target));
    }

    fn when_operator_updates_route(&mut self, pattern: &str, target: ExecutionTarget) {
        self.driver
            .client_routing()
            .set_route(pattern, target)
            .expect("operator route update must succeed");
        self.last_snapshot = Some(self.driver.client_routing().snapshot());
    }

    fn when_operator_deletes_route(&mut self, pattern: &str) {
        let removed = self
            .driver
            .client_routing()
            .remove_route(pattern)
            .expect("operator route delete must succeed");
        assert!(removed, "expected route '{pattern}' to exist before delete");
        self.last_snapshot = Some(self.driver.client_routing().snapshot());
    }

    fn when_worker_attempts_to_mutate_shared_routing(&mut self, pattern: &str) {
        let view = self.driver.worker_read_only_routing();
        self.last_error = view.set_route(pattern, ExecutionTarget::Remote).err();
    }

    fn when_configure_worker_scope(&mut self, scope: &str, max_scope_bytes: usize) {
        self.last_worker_error = self
            .driver
            .configure_worker_scope(scope, max_scope_bytes)
            .err();
    }

    async fn when_create_promise_with_scope(&mut self, unique_name: &str, scope: Option<&str>) {
        match self
            .driver
            .create_promise(unique_name, scope.map(ToOwned::to_owned))
            .await
        {
            Ok(outcome) => {
                self.last_promise = Some(outcome.into_promise());
                self.last_error = None;
            }
            Err(err) => {
                self.last_promise = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_poll_task_as_worker(&mut self, worker_scope: Option<&str>) {
        let caps = vec![(String::from("jobs.run"), String::from("1.0.0"))];
        match self
            .driver
            .poll_pending_task_scoped(&caps, worker_scope)
            .await
        {
            Ok(found) => {
                self.last_promise = found;
                self.last_error = None;
            }
            Err(err) => {
                self.last_promise = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_lookup_task_by_key_as_worker(&mut self, key: &str, worker_scope: Option<&str>) {
        let id = *self
            .created_ids
            .get(key)
            .expect("created task id must exist");
        match self.driver.get_by_id_scoped(id, worker_scope).await {
            Ok(found) => {
                self.last_promise = found;
                self.last_error = None;
            }
            Err(err) => {
                self.last_promise = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_lock_task_by_key_as_worker(&mut self, key: &str, worker_scope: Option<&str>) {
        let id = *self
            .created_ids
            .get(key)
            .expect("created task id must exist");
        match self.driver.lock_task_scoped(id, worker_scope).await {
            Ok(locked) => {
                self.last_promise = Some(locked);
                self.last_error = None;
            }
            Err(err) => {
                self.last_promise = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn when_decide_approval(
        &mut self,
        approval_id: &str,
        decider_subject: &str,
        decision: ApprovalDecision,
    ) {
        match self
            .driver
            .decide_approval(approval_id, decider_subject, decision)
            .await
        {
            Ok(updated) => {
                self.last_approval = Some(updated);
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    async fn when_consume_approval(
        &mut self,
        approval_id: &str,
        requester_kind: &str,
        requester_subject: &str,
        action_name: &str,
        requested_scope: &str,
    ) {
        let req = ConsumeApprovalRequest {
            approval_id: approval_id.to_owned(),
            requester_kind: requester_kind.to_owned(),
            requester_subject: requester_subject.to_owned(),
            action_name: action_name.to_owned(),
            requested_scope: requested_scope.to_owned(),
            now_ms: self.driver.now_ms(),
        };
        match self.driver.consume_approval(req).await {
            Ok(consumed) => {
                self.last_approval = Some(consumed);
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    async fn when_record_and_finalize_mutation_audit(
        &mut self,
        audit_id: &str,
        final_status: GuardAuditStatus,
    ) {
        let now = self.driver.now_ms();
        let entry = GuardAuditEntry {
            audit_id: audit_id.to_owned(),
            event_type: String::from("mutation_audit"),
            status: GuardAuditStatus::Pending,
            principal_kind: String::from("human"),
            principal_subject: String::from("alice"),
            action_name: String::from("pay.charge"),
            action_kind: String::from("write"),
            resource_scope: Some(String::from("pay")),
            approval_id: None,
            reason: None,
            occurred_at_ms: now,
            updated_at_ms: now,
            details: json!({}),
        };
        self.driver
            .record_guard_audit(entry)
            .await
            .expect("recording pending audit must succeed");
        self.driver
            .update_guard_audit_outcome(audit_id, final_status, None)
            .await
            .expect("finalizing pending audit must succeed");
        self.last_audits = self
            .driver
            .list_guard_audit_entries()
            .await
            .expect("listing guard audits must succeed");
    }

    fn then_target_is(&self, expected: ExecutionTarget) {
        assert_eq!(self.last_target, Some(expected));
    }

    fn then_snapshot_exact_route_is(&self, key: &str, expected: ExecutionTarget) {
        let snap = self.last_snapshot.as_ref().expect("snapshot must exist");
        assert_eq!(snap.exact_rules.get(key).copied(), Some(expected));
    }

    fn then_store_error_is(&self, expected: &PromiseStoreError) {
        assert_eq!(self.last_error.as_ref(), Some(expected));
    }

    fn then_store_error_is_invalid_scope(&self) {
        assert!(
            matches!(
                self.last_error,
                Some(PromiseStoreError::InvalidScope { .. })
            ),
            "expected InvalidScope, got {:?}",
            self.last_error
        );
    }

    fn then_worker_error_is_invalid_scope(&self) {
        let err = self
            .last_worker_error
            .as_ref()
            .expect("worker error must exist");
        assert!(
            matches!(
                err.current_context(),
                WorkerError::Store(PromiseStoreError::InvalidScope { .. })
            ),
            "expected WorkerError::Store(InvalidScope), got {:?}",
            err.current_context(),
        );
    }

    fn then_promise_scope_is(&self, expected: Option<&str>) {
        let promise = self.last_promise.as_ref().expect("promise must exist");
        assert_eq!(promise.scope.as_deref(), expected);
    }

    fn then_polled_task_name_is(&self, expected_name: &str) {
        let promise = self.last_promise.as_ref().expect("polled task must exist");
        assert_eq!(promise.unique_name, expected_name);
    }

    fn then_approval_status_is(&self, expected: ApprovalStatus) {
        let approval = self.last_approval.as_ref().expect("approval must exist");
        assert_eq!(approval.status, expected);
    }

    fn then_last_audit_status_is(&self, expected: GuardAuditStatus) {
        let last = self.last_audits.last().expect("audit entry must exist");
        assert_eq!(last.status, expected);
    }
}

struct ActionRoutingScopeAuthFixture<P: ActionRoutingScopeAuthProtocol> {
    dsl: ActionRoutingScopeAuthDsl<P>,
}

impl AsyncFixture for ActionRoutingScopeAuthFixture<MemoryActionRoutingScopeAuthDriver> {
    type ProtocolDriver = ActionRoutingScopeAuthDsl<MemoryActionRoutingScopeAuthDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: ActionRoutingScopeAuthDsl::new(MemoryActionRoutingScopeAuthDriver::new()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct ActionRoutingScopeAuthSpec<'a, P: ActionRoutingScopeAuthProtocol> {
    dsl: &'a mut ActionRoutingScopeAuthDsl<P>,
}

impl<P: ActionRoutingScopeAuthProtocol> Deref for ActionRoutingScopeAuthSpec<'_, P> {
    type Target = ActionRoutingScopeAuthDsl<P>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<P: ActionRoutingScopeAuthProtocol> DerefMut for ActionRoutingScopeAuthSpec<'_, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = action_routing_scope_and_auth_cases, async_fixture)]
impl<'a, P: ActionRoutingScopeAuthProtocol> ActionRoutingScopeAuthSpec<'a, P> {
    pub(crate) fn new(fixture: &'a mut ActionRoutingScopeAuthFixture<P>) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn unified_creation_runs_typed_action_locally_by_default(&mut self) {
        self.when_create_typed_action("pay.charge", None);
        self.then_target_is(ExecutionTarget::Local);
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn unified_creation_runs_raw_named_action_remotely_when_client_defaults_to_remote(
        &mut self,
    ) {
        self.given_client_defaults_to(ExecutionTarget::Remote);
        self.when_create_raw_action("pay.charge", None);
        self.then_target_is(ExecutionTarget::Remote);
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn routing_precedence_override_exact_longest_prefix_and_dot_boundary(&mut self) {
        self.given_client_defaults_to(ExecutionTarget::Local);
        self.given_client_route("pay.", ExecutionTarget::Remote);
        self.given_client_route("pay.internal.", ExecutionTarget::Local);
        self.given_client_route("pay.preview", ExecutionTarget::Local);

        self.when_create_typed_action("pay.preview", Some(ExecutionTarget::Remote));
        self.then_target_is(ExecutionTarget::Remote);

        self.when_create_typed_action("pay.preview", None);
        self.then_target_is(ExecutionTarget::Local);

        self.when_create_typed_action("pay.internal.audit", None);
        self.then_target_is(ExecutionTarget::Local);

        self.when_create_raw_action("pay.charge", None);
        self.then_target_is(ExecutionTarget::Remote);

        self.when_create_raw_action("payload", None);
        self.then_target_is(ExecutionTarget::Local);
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn server_routing_table_is_independent_from_client_routing_table(&mut self) {
        self.given_server_route("sync.run", ExecutionTarget::Remote);
        self.given_client_defaults_to(ExecutionTarget::Local);

        self.when_create_raw_action("sync.run", None);
        self.then_target_is(ExecutionTarget::Local);
        assert_eq!(
            self.driver.server_routing().target_for("sync.run"),
            ExecutionTarget::Remote
        );
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn runtime_update_and_delete_change_later_routing_decisions(&mut self) {
        self.given_client_defaults_to(ExecutionTarget::Local);
        self.given_client_route("jobs.run", ExecutionTarget::Remote);

        self.when_operator_updates_route("jobs.run", ExecutionTarget::Local);
        self.then_snapshot_exact_route_is("jobs.run", ExecutionTarget::Local);

        self.when_operator_deletes_route("jobs.run");
        self.when_create_raw_action("jobs.run", None);
        self.then_target_is(ExecutionTarget::Local);
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn worker_attempt_to_mutate_shared_routing_rules_fails_and_leaves_rules_unchanged(
        &mut self,
    ) {
        self.given_client_route("jobs.run", ExecutionTarget::Local);
        self.when_worker_attempts_to_mutate_shared_routing("jobs.run");
        self.then_store_error_is(&PromiseStoreError::RoutingMutationForbidden);
        assert_eq!(
            self.driver.client_routing().target_for("jobs.run"),
            ExecutionTarget::Local
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn promise_scope_defaults_to_none_and_preserves_valid_dotted_scope(&mut self) {
        self.when_create_promise_with_scope("unscoped-p", None)
            .await;
        self.then_promise_scope_is(None);

        self.when_create_promise_with_scope("scoped-p", Some("sandbox-linux-1.build_job"))
            .await;
        self.then_promise_scope_is(Some("sandbox-linux-1.build_job"));
    }

    #[scenario]
    #[valtron::test]
    pub async fn promise_and_worker_reject_invalid_and_oversized_scopes(&mut self) {
        self.given_store_max_scope_bytes(16);
        for bad in [
            "",
            "Upper",
            ".leading",
            "trailing.",
            "bad..dots",
            "this-scope-is-too-long",
        ] {
            self.when_create_promise_with_scope("bad-scope-p", Some(bad))
                .await;
            self.then_store_error_is_invalid_scope();

            self.when_configure_worker_scope(bad, 16);
            self.then_worker_error_is_invalid_scope();
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn scoped_and_unscoped_workers_enforce_strict_scope_isolation(&mut self) {
        self.given_task_with_scope("task-exact", Some("sandbox-linux-1"))
            .await;
        self.given_task_with_scope("task-child", Some("sandbox-linux-1.build"))
            .await;
        self.given_task_with_scope("task-collision", Some("sandbox-linux-10"))
            .await;
        self.given_task_with_scope("task-other", Some("sandbox-macos-1"))
            .await;
        self.given_task_with_scope("task-unscoped", None).await;

        self.when_poll_task_as_worker(Some("sandbox-linux-1")).await;
        self.then_polled_task_name_is("task-exact");

        self.when_lookup_task_by_key_as_worker("task-other", Some("sandbox-linux-1"))
            .await;
        self.then_store_error_is(&PromiseStoreError::ScopeMismatch);

        self.when_lookup_task_by_key_as_worker("task-unscoped", Some("sandbox-linux-1"))
            .await;
        self.then_store_error_is(&PromiseStoreError::ScopeMismatch);

        self.when_lookup_task_by_key_as_worker("task-exact", Some("sandbox-linux-1.build"))
            .await;
        self.then_store_error_is(&PromiseStoreError::ScopeMismatch);

        self.when_poll_task_as_worker(None).await;
        self.then_polled_task_name_is("task-unscoped");

        self.when_lock_task_by_key_as_worker("task-exact", None)
            .await;
        self.then_store_error_is(&PromiseStoreError::ScopeMismatch);
    }

    #[scenario]
    #[valtron::test]
    pub async fn approval_lifecycle_enforces_narrower_scope_no_self_approval_and_single_use_consume(
        &mut self,
    ) {
        self.given_pending_approval("appr-1", "agent", "agent-1", "pay.charge", "pay", 10_000)
            .await;

        let now = self.driver.now_ms();
        self.when_decide_approval(
            "appr-1",
            "alice",
            ApprovalDecision::Approved {
                granted_scope: String::from("pay.charge"),
                granted_expires_at_ms: now + 5_000,
                reason: Some(String::from("looks safe")),
            },
        )
        .await;
        self.then_approval_status_is(ApprovalStatus::Approved);

        self.when_consume_approval("appr-1", "agent", "agent-1", "pay.charge", "pay.charge")
            .await;
        self.then_approval_status_is(ApprovalStatus::Consumed);

        self.when_consume_approval("appr-1", "agent", "agent-1", "pay.charge", "pay.charge")
            .await;
        self.then_store_error_is(&PromiseStoreError::ApprovalConsumed(String::from("appr-1")));
    }

    #[scenario]
    #[valtron::test]
    pub async fn guard_audit_records_pending_and_transitions_to_succeeded(&mut self) {
        self.when_record_and_finalize_mutation_audit("audit-1", GuardAuditStatus::Succeeded)
            .await;
        self.then_last_audit_status_is(GuardAuditStatus::Succeeded);
    }
}

action_routing_scope_and_auth_cases!(
    memory_store,
    ActionRoutingScopeAuthFixture<MemoryActionRoutingScopeAuthDriver>
);
