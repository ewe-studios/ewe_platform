//! Executable acceptance specifications for Story 16 Step 3:
//! action routing, `Promise.scope`, worker scope isolation, `ScopeAuthorizer` & `CedarAuthorizer`,
//! `"approval-requests"` durable stream, `decide_approval` / `get_approval`, fail-closed guard
//! audit door, and `AuthorizationDenied` probing audit.

use super::valtron;
use crate::infra::{TestActorSigner, TestSignatureVerifier};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use core::time::Duration;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::{
    ActionKind, Audience, AuthDecision, AuthPrincipal, CapabilityRule, PrincipalKind,
    ScopeAuthorizer,
};
use foundation_cedar::{CedarAuthorizer, CedarPolicyLimits};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::time::unix_millis;
use foundation_connectrpc::testing::{MemNetwork, MemTransport};
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionRoutingTable, AncestrySnapshot, ApprovalDecision, ApprovalRequest, ApprovalStatus,
    AuditDeleteFilter, AuditEventPage, AuditEventQuery, AuditStreamFilter, CancelPromiseRequest,
    ClearQuarantineRequest, ConsumeApprovalRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeadLetterPage,
    DeadLetterQuery, DeleteScheduleRequest, ExecutionTarget, GuardAuditEntry, GuardAuditStatus,
    LockTaskRequest, MemoryPromiseStore, NameLimits, OperationalMetrics, OperationalMetricsQuery,
    PauseScheduleRequest, Promise, PromiseConfig, PromiseDocument, PromiseFuture, PromiseId,
    PromisePage, PromisePayload, PromiseStore, PromiseStoreError, PromiseStreamFilter,
    PromiseTransport, QuarantineListQuery, QuarantinePage, QuarantineRecord, ReleaseLockRequest,
    RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId, ScheduleListQuery,
    SchedulePage, SettlePromiseRequest, SettleTaskRequest, SignedRequest, TickSchedulesReport,
    TriggerOutcome, TriggerPromiseRequest, UpdateDocumentRequest,
};
use foundation_core::durable::streams::shared::{
    DurableStreamVfs, MemoryVfs, NotifierRef, StreamName, StreamOffset, VfsEntry, VfsError,
    VfsFuture, VfsMeta, VfsOffset,
};
use foundation_core::valtron::SimulatedClock;
use foundation_durables::promises::{
    promise_router, HookError, HookSubscription, PromiseJsonRouter, PromiseServer,
    PromiseServerConfig, PromiseServerError, RemotePromiseTransport, RemotePromiseTransportConfig,
    ServerEvent, ServerHookContext, StreamEventHook,
};
use serde_json::{json, Value as JsonValue};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

const DEFAULT_DEADLINE_MS: u64 = 60_000;
const DEFAULT_LEASE_MS: i64 = 10_000;

/// Wrapper [`PromiseStore`] that injects deterministic failures into `record_guard_audit`
/// or `update_guard_audit_outcome` to verify fail-closed audit door behavior.
struct FaultInjectingPromiseStore {
    inner: MemoryPromiseStore,
    fail_record_audit: AtomicBool,
    fail_update_audit: AtomicBool,
}

impl FaultInjectingPromiseStore {
    fn new(ctx: &Ctx, verifier: Arc<dyn foundation_compact::crypto::SignatureVerifier>) -> Self {
        Self {
            inner: MemoryPromiseStore::new(ctx, verifier, PromiseConfig::default()),
            fail_record_audit: AtomicBool::new(false),
            fail_update_audit: AtomicBool::new(false),
        }
    }

    fn set_fail_record_audit(&self, fail: bool) {
        self.fail_record_audit.store(fail, Ordering::Release);
    }

    fn set_fail_update_audit(&self, fail: bool) {
        self.fail_update_audit.store(fail, Ordering::Release);
    }
}

impl PromiseStore for FaultInjectingPromiseStore {
    fn name_limits(&self) -> NameLimits {
        self.inner.name_limits()
    }
    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        self.inner.create_promise(req)
    }
    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        self.inner.create_task(req)
    }
    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.inner.wait_settled(id)
    }
    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        self.inner.get_by_name(unique_name)
    }
    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        self.inner.get_by_id(id)
    }
    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        self.inner.lock_task(req)
    }
    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        self.inner.renew_lease(req)
    }
    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        self.inner.release_lock(req)
    }
    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.inner.expire_lease(id)
    }
    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        self.inner.settle_promise(req)
    }
    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        self.inner.settle_task(req)
    }
    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        self.inner.cancel(req)
    }
    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.inner.expire_deadline(id)
    }
    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        self.inner.update_document(req)
    }
    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        self.inner.list_audit_events(query)
    }
    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>> {
        self.inner.poll_pending_task(capabilities)
    }
    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        self.inner.create_schedule(req)
    }
    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        self.inner.get_schedule_by_id(id)
    }
    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        self.inner.get_schedule_by_name(unique_name)
    }
    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.inner.pause_schedule(req)
    }
    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.inner.resume_schedule(req)
    }
    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.inner.delete_schedule(req)
    }
    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        self.inner.list_schedules(query)
    }
    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        self.inner.tick_schedules()
    }
    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        self.inner.get_quarantine(action_name, version, scope_key)
    }
    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        self.inner.list_quarantines(query)
    }
    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>> {
        self.inner.clear_quarantine(req)
    }
    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> PromiseFuture<'a, AncestrySnapshot> {
        self.inner
            .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
    }
    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome> {
        self.inner.trigger_promise(req)
    }
    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics> {
        self.inner.get_operational_metrics(query)
    }
    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage> {
        self.inner.list_dead_letters(query)
    }
    fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> PromiseFuture<'_, PromisePage> {
        self.inner.list_promises_page(filter, cursor)
    }
    fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> PromiseFuture<'_, AuditEventPage> {
        self.inner.list_audit_page(filter, after_seq)
    }
    fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> PromiseFuture<'_, u64> {
        self.inner.delete_audit_logs(filter)
    }
    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.inner
            .poll_pending_task_scoped(capabilities, worker_scope)
    }
    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.inner.get_by_id_scoped(id, worker_scope)
    }
    fn get_by_name_scoped<'a>(
        &'a self,
        unique_name: &'a str,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.inner.get_by_name_scoped(unique_name, worker_scope)
    }
    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise> {
        self.inner.lock_task_scoped(req, worker_scope)
    }
    fn create_approval_request(&self, req: ApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        self.inner.create_approval_request(req)
    }
    fn delete_pending_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, bool> {
        self.inner.delete_pending_approval_request(approval_id)
    }
    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<ApprovalRequest>> {
        self.inner.get_approval_request(approval_id)
    }
    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
        now_ms: u64,
    ) -> PromiseFuture<'a, ApprovalRequest> {
        self.inner
            .decide_approval(approval_id, decider_subject, decision, now_ms)
    }
    fn consume_approval(&self, req: ConsumeApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        self.inner.consume_approval(req)
    }
    fn record_guard_audit(&self, entry: GuardAuditEntry) -> PromiseFuture<'_, GuardAuditEntry> {
        if self.fail_record_audit.load(Ordering::Acquire) {
            return Box::pin(async {
                Err(PromiseStoreError::AuditFailure(String::from(
                    "injected audit record failure",
                )))
            });
        }
        self.inner.record_guard_audit(entry)
    }
    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> PromiseFuture<'a, GuardAuditEntry> {
        if self.fail_update_audit.load(Ordering::Acquire) {
            return Box::pin(async {
                Err(PromiseStoreError::AuditFailure(String::from(
                    "injected audit outcome update failure",
                )))
            });
        }
        self.inner
            .update_guard_audit_outcome(audit_id, status, reason, updated_at_ms, details)
    }
    fn list_guard_audit_entries(&self) -> PromiseFuture<'_, Vec<GuardAuditEntry>> {
        self.inner.list_guard_audit_entries()
    }
}

/// Fault-injecting [`DurableStreamVfs`] that fails `append` on demand to verify orphan-free rollback.
struct FaultInjectingVfs {
    inner: MemoryVfs,
    fail_append: AtomicBool,
}

impl FaultInjectingVfs {
    fn new() -> Self {
        Self {
            inner: MemoryVfs::new(),
            fail_append: AtomicBool::new(false),
        }
    }

    fn set_fail_append(&self, fail: bool) {
        self.fail_append.store(fail, Ordering::Release);
    }
}

impl DurableStreamVfs for FaultInjectingVfs {
    fn create(&self, name: &StreamName, meta: VfsMeta) -> VfsFuture<'_, bool> {
        self.inner.create(name, meta)
    }

    fn append(&self, name: &StreamName, bytes: &[u8]) -> VfsFuture<'_, VfsOffset> {
        if self.fail_append.load(Ordering::Acquire) {
            return Box::pin(async {
                Err(VfsError::Io(
                    String::from("injected vfs append error").into(),
                ))
            });
        }
        self.inner.append(name, bytes)
    }

    fn append_with_meta(
        &self,
        name: &StreamName,
        bytes: &[u8],
        meta: VfsMeta,
        expected_version: u64,
    ) -> VfsFuture<'_, VfsOffset> {
        if self.fail_append.load(Ordering::Acquire) {
            return Box::pin(async {
                Err(VfsError::Io(
                    String::from("injected vfs append error").into(),
                ))
            });
        }
        self.inner
            .append_with_meta(name, bytes, meta, expected_version)
    }

    fn read_at(&self, name: &StreamName, at: &VfsOffset, limit: usize) -> VfsFuture<'_, Vec<u8>> {
        self.inner.read_at(name, at, limit)
    }

    fn meta(&self, name: &StreamName) -> VfsFuture<'_, VfsMeta> {
        self.inner.meta(name)
    }

    fn touch(&self, name: &StreamName, now_ms: i64) -> VfsFuture<'_, ()> {
        self.inner.touch(name, now_ms)
    }

    fn trim(&self, name: &StreamName, at: VfsOffset) -> VfsFuture<'_, ()> {
        self.inner.trim(name, at)
    }

    fn close(&self, name: &StreamName) -> VfsFuture<'_, ()> {
        self.inner.close(name)
    }

    fn remove(&self, name: &StreamName) -> VfsFuture<'_, bool> {
        self.inner.remove(name)
    }

    fn list(&self, prefix: &StreamName) -> VfsFuture<'_, Vec<VfsEntry>> {
        self.inner.list(prefix)
    }

    fn notifier(&self, name: &StreamName) -> Option<NotifierRef> {
        self.inner.notifier(name)
    }
}

/// Stream hook capturing events delivered on the `"approval-requests"` stream.
struct ApprovalStreamCaptureHook {
    events: Arc<Mutex<Vec<ServerEvent>>>,
}

impl ApprovalStreamCaptureHook {
    fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn events(&self) -> Vec<ServerEvent> {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl StreamEventHook for ApprovalStreamCaptureHook {
    fn name(&self) -> &'static str {
        "approval-stream-capture"
    }

    fn subscription(&self) -> HookSubscription {
        HookSubscription::ApprovalRequestsStream
    }

    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>> {
        Box::pin(async { Ok(None) })
    }

    fn on_batch<'a>(
        &'a self,
        _ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        _next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>> {
        Box::pin(async move {
            self.events
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(batch);
            Ok(())
        })
    }
}

fn build_ctx() -> (Arc<SimulatedClock>, Ctx) {
    let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
    let clock_dyn: Arc<dyn Clock> = clock.clone();
    let ctx = Ctx::fixed(clock_dyn);
    (clock, ctx)
}

fn now_ms_of(ctx: &Ctx) -> u64 {
    u64::try_from(unix_millis(ctx.clock().wall_now())).expect("positive wall time")
}

fn sign_create_task(
    signer: &dyn ActorSigner,
    unique_name: &str,
    action_name: &str,
    scope: Option<&str>,
    now_ms: u64,
) -> SignedRequest<CreateTaskRequest> {
    SignedRequest::sign(
        signer,
        CreateTaskRequest {
            unique_name: unique_name.to_owned(),
            root_scope: unique_name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: action_name.to_owned(),
            version: String::from("1.0.0"),
            data: PromisePayload::json(json!({ "k": "v" })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now_ms + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: scope.map(str::to_owned),
        },
    )
    .expect("sign create_task")
}

fn sign_create_promise(
    signer: &dyn ActorSigner,
    unique_name: &str,
    action_name: &str,
    scope: Option<&str>,
    now_ms: u64,
) -> SignedRequest<CreatePromiseRequest> {
    SignedRequest::sign(
        signer,
        CreatePromiseRequest {
            unique_name: unique_name.to_owned(),
            root_scope: unique_name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: action_name.to_owned(),
            version: Some(String::from("1.0.0")),
            data: PromisePayload::json(json!({ "k": "v" })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now_ms + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: scope.map(str::to_owned),
        },
    )
    .expect("sign create_promise")
}

/// DSL fixture for Story 16 Step 3 promise server acceptance scenarios.
#[derive(Default)]
pub struct Story16Dsl {
    passed_assertions: usize,
}

/// Async fixture wrapper for [`Story16Dsl`].
pub struct Story16Fixture {
    dsl: Story16Dsl,
}

impl AsyncFixture for Story16Fixture {
    type ProtocolDriver = Story16Dsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: Story16Dsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 16 Step 3.
pub struct Story16Spec<'a> {
    dsl: &'a mut Story16Dsl,
}

impl Deref for Story16Spec<'_> {
    type Target = Story16Dsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for Story16Spec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl Story16Dsl {
    fn mark_verified(&mut self) {
        self.passed_assertions += 1;
    }

    fn then_all_checks_succeeded(&self) {
        assert!(self.passed_assertions > 0);
    }

    fn when_verifying_server_routing_table_independence_and_read_only_guards(&mut self) {
        let (_clock, ctx) = build_ctx();
        let verifier = Arc::new(TestSignatureVerifier::new());
        let store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            verifier.clone(),
            PromiseConfig::default(),
        ));
        let server_routing = ActionRoutingTable::new(ExecutionTarget::Local);
        let server = PromiseServer::new(store, ctx, verifier, PromiseServerConfig::default())
            .with_routing_table(server_routing);

        // Single getter `routing()` exposes runtime inspection and mutation.
        server
            .routing()
            .set_route("payments.", ExecutionTarget::Remote)
            .expect("set prefix route");
        server
            .routing()
            .set_route("payments.eu.", ExecutionTarget::Local)
            .expect("set longer prefix route");
        server
            .routing()
            .set_route("payments.eu.refund", ExecutionTarget::Remote)
            .expect("set exact route");

        assert_eq!(
            server.routing().target_for("payments.us.charge"),
            ExecutionTarget::Remote
        );
        assert_eq!(
            server.routing().target_for("payments.eu.charge"),
            ExecutionTarget::Local
        );
        assert_eq!(
            server.routing().target_for("payments.eu.refund"),
            ExecutionTarget::Remote
        );
        assert_eq!(
            server.routing().target_for("payments2.charge"),
            ExecutionTarget::Local
        );
        assert_eq!(
            server
                .routing()
                .resolve("payments.eu.refund", Some(ExecutionTarget::Local)),
            ExecutionTarget::Local
        );

        // Read-only view rejects every mutation attempt.
        let ro = server.routing().read_only_view();
        assert_eq!(
            ro.set_route("orders.", ExecutionTarget::Remote),
            Err(PromiseStoreError::RoutingMutationForbidden)
        );
        assert_eq!(
            ro.remove_route("payments."),
            Err(PromiseStoreError::RoutingMutationForbidden)
        );
        assert_eq!(
            ro.set_default_target(ExecutionTarget::Remote),
            Err(PromiseStoreError::RoutingMutationForbidden)
        );

        self.mark_verified();
    }

    #[allow(clippy::too_many_lines)]
    async fn when_verifying_scoped_and_unscoped_worker_isolation_over_connectrpc(&mut self) {
        let (_clock, ctx) = build_ctx();
        let requester = TestActorSigner::from_name("req-scope");
        let worker = TestActorSigner::from_name("worker-scope");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);
        verifier.register(&worker);

        let store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            verifier.clone(),
            PromiseConfig::default(),
        ));
        let server = Arc::new(PromiseServer::new(
            store,
            ctx.fork(),
            verifier,
            PromiseServerConfig::default(),
        ));

        let net = Arc::new(MemNetwork::new(
            promise_router(Arc::clone(&server)),
            ctx.fork(),
        ));
        let transport = RemotePromiseTransport::new(
            Arc::new(MemTransport::new(net)),
            RemotePromiseTransportConfig::default(),
        );

        let now = now_ms_of(&ctx);
        let unscoped = transport
            .create_task(sign_create_task(
                &requester,
                "root-unscoped",
                "orders.run",
                None,
                now,
            ))
            .await
            .expect("create unscoped task")
            .into_promise();
        assert_eq!(unscoped.scope, None);

        let eu_task = transport
            .create_task(sign_create_task(
                &requester,
                "root-eu",
                "orders.run",
                Some("org.eu.orders"),
                now,
            ))
            .await
            .expect("create eu scoped task")
            .into_promise();
        assert_eq!(eu_task.scope.as_deref(), Some("org.eu.orders"));

        let us_task = transport
            .create_task(sign_create_task(
                &requester,
                "root-us",
                "orders.run",
                Some("org.us.orders"),
                now,
            ))
            .await
            .expect("create us scoped task")
            .into_promise();
        assert_eq!(us_task.scope.as_deref(), Some("org.us.orders"));

        let caps = vec![(String::from("orders.run"), String::from("1.0.0"))];

        // Unscoped worker sees only unscoped tasks.
        let polled_unscoped = transport
            .poll_pending_task_scoped(&caps, None)
            .await
            .expect("poll unscoped");
        assert_eq!(polled_unscoped.map(|p| p.id), Some(unscoped.id));
        assert_eq!(
            transport.get_by_id_scoped(eu_task.id, None).await,
            Err(PromiseStoreError::ScopeMismatch)
        );
        assert_eq!(
            transport.get_by_name_scoped("root-eu", None).await,
            Err(PromiseStoreError::ScopeMismatch)
        );

        // Scoped worker "org.eu" sees dotted child "org.eu.orders", never "org.us.orders" or unscoped.
        let polled_eu = transport
            .poll_pending_task_scoped(&caps, Some("org.eu"))
            .await
            .expect("poll scoped eu");
        assert_eq!(polled_eu.map(|p| p.id), Some(eu_task.id));
        assert_eq!(
            transport.get_by_id_scoped(us_task.id, Some("org.eu")).await,
            Err(PromiseStoreError::ScopeMismatch)
        );
        assert_eq!(
            transport
                .get_by_id_scoped(unscoped.id, Some("org.eu"))
                .await,
            Err(PromiseStoreError::ScopeMismatch)
        );

        // Scoped lock rejects out-of-scope task and accepts in-scope task.
        let bad_lock = SignedRequest::sign(
            &worker,
            LockTaskRequest {
                promise_id: us_task.id,
                lease_duration_ms: DEFAULT_LEASE_MS,
            },
        )
        .expect("sign lock");
        assert_eq!(
            transport.lock_task_scoped(bad_lock, Some("org.eu")).await,
            Err(PromiseStoreError::ScopeMismatch)
        );

        let good_lock = SignedRequest::sign(
            &worker,
            LockTaskRequest {
                promise_id: eu_task.id,
                lease_duration_ms: DEFAULT_LEASE_MS,
            },
        )
        .expect("sign lock");
        let locked = transport
            .lock_task_scoped(good_lock, Some("org.eu"))
            .await
            .expect("lock in-scope task");
        assert_eq!(locked.id, eu_task.id);

        self.mark_verified();
    }

    #[allow(clippy::too_many_lines)]
    async fn when_verifying_scope_and_cedar_authorizers_opaque_deny_and_audit(&mut self) {
        let (_clock, ctx) = build_ctx();
        let requester = TestActorSigner::from_name("req-authz");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);
        let store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            verifier.clone(),
            PromiseConfig::default(),
        ));

        // Cedar policy with forbid > RequireApproval > permit.
        let policy = r#"
            permit(
                principal == Agent::"agent-1",
                action == Action::"orders.read",
                resource == Scope::"org.eu"
            );
            @require_approval("target_scope=org.eu.payments;reason=high value transfer;ttl_ms=30000")
            permit(
                principal == Agent::"agent-1",
                action == Action::"payments.transfer",
                resource == Scope::"org.eu.payments"
            );
            forbid(
                principal == Agent::"agent-1",
                action == Action::"payments.transfer",
                resource == Scope::"org.eu.payments"
            ) when { context.action_kind == "destructive" };
        "#;
        let cedar = Arc::new(
            CedarAuthorizer::from_policy_str(policy, CedarPolicyLimits::default())
                .expect("valid cedar policy"),
        );

        let server =
            PromiseServer::new(store, ctx.fork(), verifier, PromiseServerConfig::default())
                .with_authorizer(cedar);
        let now = now_ms_of(&ctx);
        let existing = server
            .create_promise(sign_create_promise(
                &requester,
                "root-existing",
                "orders.read",
                Some("org.eu"),
                now,
            ))
            .await
            .expect("seed existing promise")
            .into_promise();

        let missing_id = PromiseId::from_unique_name("root-does-not-exist");
        let agent = AuthPrincipal::new(PrincipalKind::Agent, "agent-1");
        let human = AuthPrincipal::new(PrincipalKind::Human, "alice");

        // Opaque Deny: identical error for existing and missing targets!
        let deny_existing = server
            .get_by_id_authorized(
                Some(&human),
                Audience::Any,
                existing.id,
                "orders.read",
                Some("org.eu"),
            )
            .await
            .expect_err("unauthorized human denied on existing");
        let deny_missing = server
            .get_by_id_authorized(
                Some(&human),
                Audience::Any,
                missing_id,
                "orders.read",
                Some("org.eu"),
            )
            .await
            .expect_err("unauthorized human denied on missing");
        assert_eq!(deny_existing, deny_missing);
        assert!(matches!(
            deny_existing,
            PromiseServerError::Store(PromiseStoreError::AuthorizationDenied { .. })
        ));

        // Audience mismatch denies Agent even when Cedar permits!
        let audience_deny = server
            .get_by_id_authorized(
                Some(&agent),
                Audience::Human,
                existing.id,
                "orders.read",
                Some("org.eu"),
            )
            .await
            .expect_err("audience denies agent");
        assert!(matches!(
            audience_deny,
            PromiseServerError::Store(PromiseStoreError::AuthorizationDenied { .. })
        ));

        // Cedar forbid overrides RequireApproval when action_kind == "destructive".
        let cancel_req = SignedRequest::sign(
            &requester,
            CancelPromiseRequest {
                promise_id: existing.id,
                fence: None,
                result: None,
            },
        )
        .expect("sign cancel");
        let forbid_err = server
            .cancel_authorized(
                Some(&agent),
                Audience::Agent,
                None,
                "payments.transfer",
                Some("org.eu.payments"),
                cancel_req,
            )
            .await
            .expect_err("forbid overrides RequireApproval");
        assert!(matches!(
            forbid_err,
            PromiseServerError::Store(PromiseStoreError::AuthorizationDenied { .. })
        ));

        // Authorized Read succeeds and records ZERO mutation audit entries.
        let read_res = server
            .get_by_id_authorized(
                Some(&agent),
                Audience::Agent,
                existing.id,
                "orders.read",
                Some("org.eu"),
            )
            .await
            .expect("agent read permitted");
        assert_eq!(read_res.map(|p| p.id), Some(existing.id));

        // Verify AuthorizationDenied entries contain zero target existence details.
        let audits = server
            .list_guard_audit_entries()
            .await
            .expect("list guard audits");
        assert_eq!(audits.len(), 4);
        assert!(audits
            .iter()
            .all(|e| e.event_type == "authorization_denied" && e.details == json!({})));

        self.mark_verified();
    }

    #[allow(clippy::too_many_lines)]
    async fn when_verifying_approval_stream_human_decision_consumption_and_rollback(&mut self) {
        let (clock, ctx) = build_ctx();
        let requester = TestActorSigner::from_name("req-approval");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);

        let now = now_ms_of(&ctx);
        let authorizer = Arc::new(
            ScopeAuthorizer::default()
                .with_rule(
                    CapabilityRule::new(
                        "payments.refund",
                        vec![ActionKind::Write],
                        AuthDecision::RequireApproval {
                            target_scope: String::from("org.eu"),
                            reason: String::from("human signoff required"),
                            expires_at_ms: now + 30_000,
                        },
                    )
                    .with_scope_prefix("org.eu"),
                )
                .with_rule(CapabilityRule::new(
                    "approvals.decide",
                    vec![ActionKind::Write],
                    AuthDecision::Allow,
                ))
                .with_rule(CapabilityRule::new(
                    "approvals.get",
                    vec![ActionKind::Read],
                    AuthDecision::Allow,
                )),
        );

        let store = Arc::new(FaultInjectingPromiseStore::new(&ctx, verifier.clone()));
        let approval_vfs = Arc::new(FaultInjectingVfs::new());
        let capture_hook = Arc::new(ApprovalStreamCaptureHook::new());

        let server = Arc::new(
            PromiseServer::new(
                Arc::clone(&store),
                ctx.fork(),
                verifier,
                PromiseServerConfig::default(),
            )
            .with_authorizer(authorizer)
            .with_approval_stream_vfs(approval_vfs.clone())
            .with_stream_hook(capture_hook.clone()),
        );
        let hook_handle = server.attach_hooks().await.expect("attach approval hook");

        let agent = AuthPrincipal::new(PrincipalKind::Agent, "agent-billing");
        let human = AuthPrincipal::new(PrincipalKind::Human, "approver-jane");

        // 1. Rollback when audit write fails -> zero orphaned Pending approval!
        store.set_fail_record_audit(true);
        let err_audit = server
            .create_promise_authorized(
                Some(&agent),
                Audience::Agent,
                None,
                sign_create_promise(
                    &requester,
                    "root-refund-1",
                    "payments.refund",
                    Some("org.eu.de"),
                    now,
                ),
            )
            .await
            .expect_err("fails closed when audit fails");
        assert!(matches!(
            err_audit,
            PromiseServerError::Store(PromiseStoreError::AuditFailure(_))
        ));
        store.set_fail_record_audit(false);

        // 2. Rollback when approval-requests stream append fails -> zero orphaned Pending approval!
        approval_vfs.set_fail_append(true);
        let err_stream = server
            .create_promise_authorized(
                Some(&agent),
                Audience::Agent,
                None,
                sign_create_promise(
                    &requester,
                    "root-refund-1",
                    "payments.refund",
                    Some("org.eu.de"),
                    now,
                ),
            )
            .await
            .expect_err("fails closed when stream publish fails");
        assert!(matches!(
            err_stream,
            PromiseServerError::Store(PromiseStoreError::Storage(_))
        ));
        approval_vfs.set_fail_append(false);

        // 3. Normal RequireApproval -> creates Pending, audits, publishes to approval-requests stream.
        let req_err = server
            .create_promise_authorized(
                Some(&agent),
                Audience::Agent,
                None,
                sign_create_promise(
                    &requester,
                    "root-refund-1",
                    "payments.refund",
                    Some("org.eu.de"),
                    now,
                ),
            )
            .await
            .expect_err("requires approval");
        let approval_id = match req_err {
            PromiseServerError::Store(PromiseStoreError::ApprovalRequired {
                approval_id,
                target_scope,
                reason,
                expires_at_ms,
            }) => {
                assert_eq!(target_scope, "org.eu");
                assert_eq!(reason, "human signoff required");
                assert_eq!(expires_at_ms, now + 30_000);
                approval_id
            }
            other => panic!("expected ApprovalRequired, got {other:?}"),
        };

        // Wait briefly for the StreamEventHookDriver to receive the event on "approval-requests".
        let mut received = Vec::new();
        for _ in 0..50 {
            received = capture_hook.events();
            if !received.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(received.len(), 1);
        match &received[0] {
            ServerEvent::ApprovalRequested(req) => {
                assert_eq!(req.approval_id, approval_id);
                assert_eq!(req.status, ApprovalStatus::Pending);
            }
            other => panic!("expected ApprovalRequested event, got {other:?}"),
        }

        // 4. Agent cannot decide approval; self-approval is rejected; Human approves via HTTP/JSON.
        let agent_decide_err = server
            .decide_approval(
                &agent,
                &approval_id,
                ApprovalDecision::Approved {
                    granted_scope: String::from("org.eu.de"),
                    granted_expires_at_ms: now + 20_000,
                    reason: None,
                },
            )
            .await
            .expect_err("agent cannot decide approval");
        assert!(matches!(
            agent_decide_err,
            PromiseServerError::Store(PromiseStoreError::AuthorizationDenied { .. })
        ));

        let self_human = AuthPrincipal::new(PrincipalKind::Human, "agent-billing");
        let self_err = server
            .decide_approval(
                &self_human,
                &approval_id,
                ApprovalDecision::Approved {
                    granted_scope: String::from("org.eu.de"),
                    granted_expires_at_ms: now + 20_000,
                    reason: None,
                },
            )
            .await
            .expect_err("self-approval forbidden");
        assert_eq!(
            self_err,
            PromiseServerError::Store(PromiseStoreError::SelfApprovalForbidden)
        );

        let router = PromiseJsonRouter::new(Arc::clone(&server));
        let get_resp = router
            .handle_request(
                "GET",
                &format!("/v1/approvals/{approval_id}"),
                Some("caller_kind=human&caller_subject=approver-jane"),
                &[],
            )
            .await;
        assert_eq!(get_resp.status, 200);

        let decide_body = serde_json::to_vec(&json!({
            "caller": human,
            "decision": {
                "decision": "approved",
                "granted_scope": "org.eu.de",
                "granted_expires_at_ms": now + 20_000,
                "reason": "verified ticket"
            }
        }))
        .expect("encode decide json");
        let decide_resp = router
            .handle_request(
                "POST",
                &format!("/v1/approvals/{approval_id}/decide"),
                None,
                &decide_body,
            )
            .await;
        assert_eq!(decide_resp.status, 200);

        // 5. Resubmission with wider scope is rejected; matching narrower scope succeeds once!
        let wider_err = server
            .create_promise_authorized(
                Some(&agent),
                Audience::Agent,
                Some(&approval_id),
                sign_create_promise(
                    &requester,
                    "root-refund-1",
                    "payments.refund",
                    Some("org.eu"),
                    now,
                ),
            )
            .await
            .expect_err("wider scope rejected");
        assert!(matches!(
            wider_err,
            PromiseServerError::Store(PromiseStoreError::ApprovalInvalid { .. })
        ));

        let created = server
            .create_promise_authorized(
                Some(&agent),
                Audience::Agent,
                Some(&approval_id),
                sign_create_promise(
                    &requester,
                    "root-refund-1",
                    "payments.refund",
                    Some("org.eu.de"),
                    now,
                ),
            )
            .await
            .expect("approved resubmission executes once");
        assert!(created.is_created());

        // 6. Replay of consumed approval_id is rejected!
        let replay_err = server
            .create_promise_authorized(
                Some(&agent),
                Audience::Agent,
                Some(&approval_id),
                sign_create_promise(
                    &requester,
                    "root-refund-2",
                    "payments.refund",
                    Some("org.eu.de"),
                    now,
                ),
            )
            .await
            .expect_err("replay rejected");
        assert_eq!(
            replay_err,
            PromiseServerError::Store(PromiseStoreError::ApprovalConsumed(approval_id))
        );

        let _ = clock;
        hook_handle.stop();
        self.mark_verified();
    }

    #[allow(clippy::too_many_lines)]
    async fn when_verifying_fail_closed_mutation_audit_door_and_no_authz_human_guard(&mut self) {
        let (_clock, ctx) = build_ctx();
        let requester = TestActorSigner::from_name("req-audit-door");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);

        let authorizer = Arc::new(ScopeAuthorizer::default().with_rule(CapabilityRule::new(
            "*",
            vec![ActionKind::Read, ActionKind::Write, ActionKind::Destructive],
            AuthDecision::Allow,
        )));

        let store = Arc::new(FaultInjectingPromiseStore::new(&ctx, verifier.clone()));
        let server = PromiseServer::new(
            Arc::clone(&store),
            ctx.fork(),
            verifier.clone(),
            PromiseServerConfig::default(),
        )
        .with_authorizer(authorizer);

        let human = AuthPrincipal::new(PrincipalKind::Human, "op-1");
        let now = now_ms_of(&ctx);

        // 1. Failing pending audit aborts Write without mutating state.
        store.set_fail_record_audit(true);
        let write_abort = server
            .create_promise_authorized(
                Some(&human),
                Audience::Human,
                None,
                sign_create_promise(&requester, "root-aborted", "orders.create", None, now),
            )
            .await
            .expect_err("aborts when pending audit fails");
        assert!(matches!(
            write_abort,
            PromiseServerError::Store(PromiseStoreError::AuditFailure(_))
        ));
        assert!(server
            .get_by_name("root-aborted")
            .await
            .expect("query")
            .is_none());
        store.set_fail_record_audit(false);

        // 2. Existing-target Destructive on missing target returns NotFound without pending audit.
        let missing_id = PromiseId::from_unique_name("root-missing-target");
        let cancel_missing = SignedRequest::sign(
            &requester,
            CancelPromiseRequest {
                promise_id: missing_id,
                fence: None,
                result: None,
            },
        )
        .expect("sign cancel");
        let not_found_err = server
            .cancel_authorized(
                Some(&human),
                Audience::Human,
                None,
                "orders.cancel",
                None,
                cancel_missing,
            )
            .await
            .expect_err("missing target returns NotFound");
        assert_eq!(
            not_found_err,
            PromiseServerError::Store(PromiseStoreError::NotFound)
        );
        assert_eq!(
            server.list_guard_audit_entries().await.expect("list").len(),
            0
        );

        // 3. Successful creation Write transitions pending -> succeeded; failed post-update keeps pending!
        let created = server
            .create_promise_authorized(
                Some(&human),
                Audience::Human,
                None,
                sign_create_promise(&requester, "root-ok", "orders.create", None, now),
            )
            .await
            .expect("write succeeds")
            .into_promise();

        store.set_fail_update_audit(true);
        let cancel_existing = SignedRequest::sign(
            &requester,
            CancelPromiseRequest {
                promise_id: created.id,
                fence: None,
                result: None,
            },
        )
        .expect("sign cancel");
        let update_fail = server
            .cancel_authorized(
                Some(&human),
                Audience::Human,
                None,
                "orders.cancel",
                None,
                cancel_existing,
            )
            .await
            .expect_err("reports AuditFailure on post-mutation update failure");
        assert!(matches!(
            update_fail,
            PromiseServerError::Store(PromiseStoreError::AuditFailure(_))
        ));
        store.set_fail_update_audit(false);

        let audits = server.list_guard_audit_entries().await.expect("list");
        assert_eq!(audits.len(), 2);
        assert_eq!(audits[0].status, GuardAuditStatus::Succeeded);
        assert_eq!(audits[1].status, GuardAuditStatus::Pending);

        // 4. PromiseServer without authorizer allows general requests,
        //    but decide_approval STILL rejects Agent and Worker principals!
        let open_store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            verifier.clone(),
            PromiseConfig::default(),
        ));
        let open_server = PromiseServer::new(
            open_store,
            ctx.fork(),
            verifier,
            PromiseServerConfig::default(),
        );
        let open_created = open_server
            .create_promise_authorized(
                None,
                Audience::Any,
                None,
                sign_create_promise(&requester, "root-open", "orders.create", None, now),
            )
            .await
            .expect("open server allows requests");
        assert!(open_created.is_created());

        let worker_principal = AuthPrincipal::new(PrincipalKind::Worker, "worker-1");
        let worker_decide_err = open_server
            .decide_approval(
                &worker_principal,
                "apr-nonexistent",
                ApprovalDecision::Denied {
                    reason: String::from("no"),
                },
            )
            .await
            .expect_err("worker cannot decide even without authorizer");
        assert!(matches!(
            worker_decide_err,
            PromiseServerError::Store(PromiseStoreError::AuthorizationDenied { .. })
        ));

        self.mark_verified();
    }
}

#[specification(tests = story16_cases, async_fixture)]
impl<'a> Story16Spec<'a> {
    pub(crate) fn new(fixture: &'a mut Story16Fixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn server_routing_table_and_read_only_guards(&mut self) {
        self.when_verifying_server_routing_table_independence_and_read_only_guards();
        self.then_all_checks_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn scoped_and_unscoped_worker_isolation_over_connectrpc(&mut self) {
        Box::pin(self.when_verifying_scoped_and_unscoped_worker_isolation_over_connectrpc()).await;
        self.then_all_checks_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn scope_and_cedar_authorizers_opaque_deny_and_audit(&mut self) {
        Box::pin(self.when_verifying_scope_and_cedar_authorizers_opaque_deny_and_audit()).await;
        self.then_all_checks_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn approval_stream_human_decision_consumption_and_rollback(&mut self) {
        Box::pin(self.when_verifying_approval_stream_human_decision_consumption_and_rollback())
            .await;
        self.then_all_checks_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn fail_closed_mutation_audit_door_and_no_authz_human_guard(&mut self) {
        Box::pin(self.when_verifying_fail_closed_mutation_audit_door_and_no_authz_human_guard())
            .await;
        self.then_all_checks_succeeded();
    }
}

story16_cases!(story16_action_routing_scope_and_auth, Story16Fixture);
