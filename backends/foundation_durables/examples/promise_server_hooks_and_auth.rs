//! `PromiseServer` authorization, event hooks, and streaming example in `foundation_durables`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_durables --features h3 --example promise_server_hooks_and_auth
//! ```
//!
//! This example shows:
//! - Starting `PromiseServer` with `ScopeAuthorizer` enforcing `Allow`, opaque `Deny`, and `RequireApproval`.
//! - Running `#[valtron::durable_task]` handlers via `DurableWorker` and `DurableTaskClient` with `client.create(...)`.
//! - Recording `AuthorizationDenied` guard audit entries without leaking target existence.
//! - Attaching `QuarantineAlertBridge` and `StreamEventHook` subscribers for `AuditStream`,
//!   `QuarantineStream`, `ApprovalRequestsStream`, and `PrefixStream("orders.*")`.
//! - Auto-approving a pending request from the approval hook as a `Human` principal.
//! - Enforcing single-use `Approved -> Consumed` approval resubmission.
//! - Streaming records via `PromiseServerHandle::stream_quarantines`, `stream_promises`, and
//!   `stream_audit_logs`, followed by clean `HookRuntimeHandle::shutdown()`.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

use foundation_auth::{
    ActionKind, Audience, AuthDecision, AuthPrincipal, CapabilityRule, PrincipalKind,
    ScopeAuthorizer,
};
use foundation_compact::crypto::{Ed25519ActorSigner, Ed25519SignatureVerifier};
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    ActionRegistry, AncestrySnapshot, ApprovalDecision, ApprovalRequest, AuditEventPage,
    AuditEventQuery, AuditStreamFilter, CancelPromiseRequest, ClearQuarantineRequest, ClientConfig,
    ClientError, ConsumeApprovalRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeadLetterPage,
    DeadLetterQuery, DeleteScheduleRequest, DurableTaskClient, DurableWorker, ExecutionTarget,
    GuardAuditEntry, GuardAuditStatus, LockTaskRequest, MemoryPromiseStore, NameLimits,
    NamedAction, OperationalMetrics, OperationalMetricsQuery, PauseScheduleRequest, Promise,
    PromiseConfig, PromiseFuture, PromiseId, PromisePayload, PromiseStore, PromiseStoreError,
    PromiseStreamFilter, PromiseTransport, QuarantineAlertSink, QuarantineListQuery,
    QuarantinePage, QuarantinePolicy, QuarantineRecord, ReleaseLockRequest, RenewLeaseRequest,
    ResumeScheduleRequest, Schedule, ScheduleId, ScheduleListQuery, SchedulePage,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskContext, TaskFailure,
    TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest, UpdateDocumentRequest,
    WorkerConfig,
};
use foundation_core::durable::streams::shared::{StreamName, StreamOffset};
use foundation_core::valtron::{self, valtron};
use foundation_durables::promises::{
    HookConfig, HookError, HookSubscription, PromiseServer, PromiseServerConfig,
    PromiseServerError, QuarantineAlertBridge, ServerEvent, ServerHookContext, StreamEventHook,
};
use futures::StreamExt;
use serde_json::{json, Value as JsonValue};

/// Maps a [`PromiseServerError`] into [`PromiseStoreError`] for [`PromiseTransport`].
fn map_server_err(err: PromiseServerError) -> PromiseStoreError {
    match err {
        PromiseServerError::Store(store_err) => store_err,
        other => PromiseStoreError::Storage(other.to_string()),
    }
}

/// In-process [`PromiseTransport`] forwarding durable client and worker calls through [`PromiseServer`].
struct AuthorizedServerTransport {
    server: Arc<PromiseServer<MemoryPromiseStore>>,
    store: Arc<MemoryPromiseStore>,
    caller: Option<AuthPrincipal>,
    audience: Audience,
    approval_id: Mutex<Option<String>>,
}

impl AuthorizedServerTransport {
    fn new(
        server: Arc<PromiseServer<MemoryPromiseStore>>,
        store: Arc<MemoryPromiseStore>,
        caller: Option<AuthPrincipal>,
        audience: Audience,
    ) -> Self {
        Self {
            server,
            store,
            caller,
            audience,
            approval_id: Mutex::new(None),
        }
    }

    fn set_approval_id(&self, approval_id: Option<String>) {
        *self
            .approval_id
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = approval_id;
    }

    fn current_approval_id(&self) -> Option<String> {
        self.approval_id
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl PromiseTransport for AuthorizedServerTransport {
    fn name_limits(&self) -> NameLimits {
        self.store.name_limits()
    }

    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(async move {
            let approval_id = self.current_approval_id();
            let result = if let Some(caller) = self.caller.as_ref() {
                self.server
                    .create_promise_authorized(
                        Some(caller),
                        self.audience,
                        approval_id.as_deref(),
                        req,
                    )
                    .await
            } else {
                self.server.create_promise(req).await
            };
            result.map_err(map_server_err)
        })
    }

    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(async move {
            let approval_id = self.current_approval_id();
            let result = if let Some(caller) = self.caller.as_ref() {
                self.server
                    .create_task_authorized(
                        Some(caller),
                        self.audience,
                        approval_id.as_deref(),
                        req,
                    )
                    .await
            } else {
                self.server.create_task(req).await
            };
            result.map_err(map_server_err)
        })
    }

    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        self.store.get_by_name(unique_name)
    }

    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        self.store.get_by_id(id)
    }

    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.server.lock_task(req).await.map_err(map_server_err) })
    }

    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        self.store.renew_lease(req)
    }

    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        self.store.release_lock(req)
    }

    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.store.expire_lease(id)
    }

    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move {
            self.server
                .settle_promise(req)
                .await
                .map_err(map_server_err)
        })
    }

    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.server.settle_task(req).await.map_err(map_server_err) })
    }

    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.server.cancel(req).await.map_err(map_server_err) })
    }

    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.store.expire_deadline(id)
    }

    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move {
            self.server
                .update_document(req)
                .await
                .map_err(map_server_err)
        })
    }

    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        self.store.wait_settled(id)
    }

    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        self.store.list_audit_events(query)
    }

    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>> {
        self.store.poll_pending_task(capabilities)
    }

    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        self.store.create_schedule(req)
    }

    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        self.store.get_schedule_by_id(id)
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        self.store.get_schedule_by_name(unique_name)
    }

    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.store.pause_schedule(req)
    }

    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.store.resume_schedule(req)
    }

    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        self.store.delete_schedule(req)
    }

    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        self.store.list_schedules(query)
    }

    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        self.store.tick_schedules()
    }

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        self.store.get_quarantine(action_name, version, scope_key)
    }

    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        self.store.list_quarantines(query)
    }

    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>> {
        self.store.clear_quarantine(req)
    }

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> PromiseFuture<'a, AncestrySnapshot> {
        self.store
            .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
    }

    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome> {
        self.store.trigger_promise(req)
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics> {
        self.store.get_operational_metrics(query)
    }

    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage> {
        self.store.list_dead_letters(query)
    }

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.store
            .poll_pending_task_scoped(capabilities, worker_scope)
    }

    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.store.get_by_id_scoped(id, worker_scope)
    }

    fn get_by_name_scoped<'a>(
        &'a self,
        unique_name: &'a str,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        self.store.get_by_name_scoped(unique_name, worker_scope)
    }

    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise> {
        Box::pin(async move {
            self.server
                .lock_task_scoped(req, worker_scope)
                .await
                .map_err(map_server_err)
        })
    }

    fn create_approval_request(&self, req: ApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        self.store.create_approval_request(req)
    }

    fn delete_pending_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, bool> {
        self.store.delete_pending_approval_request(approval_id)
    }

    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<ApprovalRequest>> {
        self.store.get_approval_request(approval_id)
    }

    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
        now_ms: u64,
    ) -> PromiseFuture<'a, ApprovalRequest> {
        self.store
            .decide_approval(approval_id, decider_subject, decision, now_ms)
    }

    fn consume_approval(&self, req: ConsumeApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        self.store.consume_approval(req)
    }

    fn record_guard_audit(&self, entry: GuardAuditEntry) -> PromiseFuture<'_, GuardAuditEntry> {
        self.store.record_guard_audit(entry)
    }

    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> PromiseFuture<'a, GuardAuditEntry> {
        self.store
            .update_guard_audit_outcome(audit_id, status, reason, updated_at_ms, details)
    }

    fn list_guard_audit_entries(&self) -> PromiseFuture<'_, Vec<GuardAuditEntry>> {
        self.store.list_guard_audit_entries()
    }
}

/// Root order task that creates a dot-delimited child promise matching `PrefixStream("orders.*")`.
#[valtron::durable_task(name = "orders_root", version = "1.0.0")]
async fn orders_root(
    ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let child = ctx
        .create(
            NamedAction::new("orders.create", "1.0.0"),
            PromisePayload::json(json!({ "order": 101 })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_child_id("101")
        .with_scope("org.eu.orders")
        .detached()
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("child schedule failed: {err}")))?;
    Ok(PromisePayload::json(json!({
        "child": child.id().to_string(),
    })))
}

/// Charge task that fails permanently so `QuarantineAlertBridge` emits a quarantine alert.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "orders_charge", version = "1.0.0")]
async fn orders_charge(
    _ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, TaskFailure> {
    Err(TaskFailure::Permanent(PromisePayload::text(
        "permanent gateway rejection",
    )))
}

/// Stream hook that counts delivered events and stores its resume offset.
struct CountingStreamHook {
    hook_name: String,
    subscription: HookSubscription,
    events: Arc<Mutex<Vec<ServerEvent>>>,
    offset: Arc<Mutex<Option<StreamOffset>>>,
}

impl CountingStreamHook {
    fn new(hook_name: impl Into<String>, subscription: HookSubscription) -> Self {
        Self {
            hook_name: hook_name.into(),
            subscription,
            events: Arc::new(Mutex::new(Vec::new())),
            offset: Arc::new(Mutex::new(None)),
        }
    }

    fn count(&self) -> usize {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}

impl StreamEventHook for CountingStreamHook {
    fn name(&self) -> &str {
        &self.hook_name
    }

    fn subscription(&self) -> HookSubscription {
        self.subscription.clone()
    }

    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>> {
        Box::pin(async move {
            Ok(self
                .offset
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone())
        })
    }

    fn on_batch<'a>(
        &'a self,
        _ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>> {
        Box::pin(async move {
            self.events
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(batch);
            *self.offset.lock().unwrap_or_else(PoisonError::into_inner) = Some(next_offset.clone());
            Ok(())
        })
    }
}

/// Stream hook that listens to `ApprovalRequestsStream` and approves requests as a human reviewer.
struct AutoApproverHook {
    approver: AuthPrincipal,
    server: OnceLock<Weak<PromiseServer<MemoryPromiseStore>>>,
    approved_ids: Arc<Mutex<Vec<String>>>,
    offset: Arc<Mutex<Option<StreamOffset>>>,
}

impl AutoApproverHook {
    fn new(approver: AuthPrincipal) -> Self {
        Self {
            approver,
            server: OnceLock::new(),
            approved_ids: Arc::new(Mutex::new(Vec::new())),
            offset: Arc::new(Mutex::new(None)),
        }
    }

    fn bind_server(&self, server: &Arc<PromiseServer<MemoryPromiseStore>>) {
        let _ = self.server.set(Arc::downgrade(server));
    }

    fn approved_ids(&self) -> Vec<String> {
        self.approved_ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl StreamEventHook for AutoApproverHook {
    fn name(&self) -> &'static str {
        "human-auto-approver"
    }

    fn subscription(&self) -> HookSubscription {
        HookSubscription::ApprovalRequestsStream
    }

    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>> {
        Box::pin(async move {
            Ok(self
                .offset
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone())
        })
    }

    fn on_batch<'a>(
        &'a self,
        _ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>> {
        Box::pin(async move {
            let server = self
                .server
                .get()
                .and_then(Weak::upgrade)
                .ok_or_else(|| HookError::Runtime(String::from("server not bound")))?;
            for event in batch {
                if let ServerEvent::ApprovalRequested(req) = event {
                    let decision = ApprovalDecision::Approved {
                        granted_scope: req.target_scope.clone(),
                        granted_expires_at_ms: req.expires_at_ms,
                        reason: Some(String::from("approved by human reviewer hook")),
                    };
                    let _ = server
                        .decide_approval(&self.approver, &req.approval_id, decision)
                        .await
                        .map_err(|err| HookError::Runtime(format!("decide_approval: {err:?}")))?;
                    self.approved_ids
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(req.approval_id.clone());
                }
            }
            *self.offset.lock().unwrap_or_else(PoisonError::into_inner) = Some(next_offset.clone());
            Ok(())
        })
    }
}

#[allow(clippy::too_many_lines)]
async fn run() -> Result<(), String> {
    // 1. Create the real host context, signers, and quarantine alert bridge.
    let ctx = Ctx::host();
    let now_ms = u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0);

    let requester = Arc::new(Ed25519ActorSigner::from_name("agent-requester"));
    let worker_signer = Arc::new(Ed25519ActorSigner::from_name("worker-1"));
    let verifier = Arc::new(Ed25519SignatureVerifier::new());

    let hook_config = HookConfig::default();
    let bridge = Arc::new(QuarantineAlertBridge::new(&hook_config));

    let store = Arc::new(
        MemoryPromiseStore::new(&ctx, verifier.clone(), PromiseConfig::default())
            .with_quarantine_alert_sink(Arc::clone(&bridge) as Arc<dyn QuarantineAlertSink>),
    );

    // 2. Configure ScopeAuthorizer with Allow, opaque Deny (default), and RequireApproval.
    let authorizer = Arc::new(
        ScopeAuthorizer::default()
            .with_rule(CapabilityRule::new(
                "orders_root",
                vec![ActionKind::Write],
                AuthDecision::Allow,
            ))
            .with_rule(CapabilityRule::new(
                "orders_charge",
                vec![ActionKind::Write],
                AuthDecision::Allow,
            ))
            .with_rule(
                CapabilityRule::new(
                    "orders.create",
                    vec![ActionKind::Write],
                    AuthDecision::Allow,
                )
                .with_scope_prefix("org.eu"),
            )
            .with_rule(
                CapabilityRule::new(
                    "payments.refund",
                    vec![ActionKind::Write],
                    AuthDecision::RequireApproval {
                        target_scope: String::from("org.eu"),
                        reason: String::from("human signoff required for refund"),
                        expires_at_ms: now_ms + 30_000,
                    },
                )
                .with_scope_prefix("org.eu"),
            )
            .with_rule(CapabilityRule::new(
                "approvals.decide",
                vec![ActionKind::Write],
                AuthDecision::Allow,
            )),
    );

    // 3. Attach hooks for AuditStream, QuarantineStream, ApprovalRequestsStream, and PrefixStream.
    let audit_hook = Arc::new(CountingStreamHook::new(
        "audit-counter",
        HookSubscription::AuditStream,
    ));
    let quarantine_hook = Arc::new(CountingStreamHook::new(
        "quarantine-counter",
        HookSubscription::QuarantineStream,
    ));
    let orders_stream =
        StreamName::parse("orders-events").map_err(|err| format!("parse stream name: {err:?}"))?;
    let orders_hook = Arc::new(CountingStreamHook::new(
        "orders-prefix-counter",
        HookSubscription::PrefixStream {
            stream_name: orders_stream,
            prefix: String::from("orders.*"),
        },
    ));
    let human_approver = AuthPrincipal::new(PrincipalKind::Human, "approver-jane");
    let approval_hook = Arc::new(AutoApproverHook::new(human_approver));

    let server = Arc::new(
        PromiseServer::new(
            Arc::clone(&store),
            ctx.fork(),
            verifier,
            PromiseServerConfig::default(),
        )
        .with_authorizer(authorizer)
        .with_hook_config(hook_config)
        .with_quarantine_alert_bridge(Arc::clone(&bridge))
        .with_stream_hook(Arc::clone(&audit_hook) as Arc<dyn StreamEventHook>)
        .with_stream_hook(Arc::clone(&quarantine_hook) as Arc<dyn StreamEventHook>)
        .with_stream_hook(Arc::clone(&orders_hook) as Arc<dyn StreamEventHook>)
        .with_stream_hook(Arc::clone(&approval_hook) as Arc<dyn StreamEventHook>),
    );
    approval_hook.bind_server(&server);
    let hook_handle = server
        .attach_hooks()
        .await
        .map_err(|err| format!("attach_hooks failed: {err:?}"))?;

    // 4. Start a DurableWorker and DurableTaskClient routed through PromiseServer.
    let agent = AuthPrincipal::new(PrincipalKind::Agent, "agent-billing");
    let authorized_transport = Arc::new(AuthorizedServerTransport::new(
        Arc::clone(&server),
        Arc::clone(&store),
        Some(agent),
        Audience::Agent,
    ));
    let client = DurableTaskClient::new(
        Arc::clone(&authorized_transport),
        requester,
        ctx.fork(),
        ClientConfig::default(),
    );

    let mut registry = ActionRegistry::new();
    registry
        .register::<orders_root>()
        .map_err(|err| format!("register orders_root failed: {err:?}"))?;
    registry
        .register::<orders_charge>()
        .map_err(|err| format!("register orders_charge failed: {err:?}"))?;

    let worker_transport: Arc<dyn PromiseTransport> = authorized_transport.clone();
    let worker = DurableWorker::builder(worker_transport, worker_signer, ctx.fork(), registry)
        .with_config(WorkerConfig::default())
        .build()
        .start()
        .map_err(|err| format!("start worker failed: {err:?}"))?;

    // 5. Exercise Allow on orders_root and its detached dot-delimited child "orders.101".
    let order_settled = client
        .create(
            orders_root::new(),
            PromisePayload::json(json!({ "root": "orders" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("orders")
        .schedule()
        .await
        .map_err(|err| format!("schedule orders_root failed: {err:?}"))?
        .wait()
        .await
        .map_err(|err| format!("wait orders_root failed: {err:?}"))?;
    println!(
        "[1/6] Allowed root '{}' settled with result {:?}",
        order_settled.unique_name, order_settled.result
    );

    // 6. Exercise opaque Deny and verify AuthorizationDenied probing audit.
    let deny_err = client
        .create(
            NamedAction::new("admin.purge", "1.0.0"),
            PromisePayload::json(json!({ "target": "secret-delete" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("secret-delete")
        .with_scope("org.us")
        .schedule()
        .await
        .err()
        .ok_or_else(|| String::from("expected opaque deny"))?;
    let guard_audits = server
        .list_guard_audit_entries()
        .await
        .map_err(|err| format!("list guard audits: {err:?}"))?;
    println!(
        "[2/6] Opaque deny returned {}; guard_audit_entries={}",
        deny_err.current_context(),
        guard_audits.len()
    );

    // 7. Trigger RequireApproval, wait for AutoApproverHook, then verify single-use consumption.
    let approval_err = client
        .create(
            NamedAction::new("payments.refund", "1.0.0"),
            PromisePayload::json(json!({ "name": "refund-eu-55" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("refund-eu-55")
        .with_scope("org.eu.payments")
        .schedule()
        .await
        .err()
        .ok_or_else(|| String::from("expected ApprovalRequired"))?;

    let approval_id = match approval_err.current_context() {
        ClientError::Store(PromiseStoreError::ApprovalRequired { approval_id, .. }) => {
            approval_id.clone()
        }
        other => return Err(format!("expected ApprovalRequired, got {other:?}")),
    };

    for _ in 0..50 {
        if approval_hook.approved_ids().contains(&approval_id) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !approval_hook.approved_ids().contains(&approval_id) {
        return Err(String::from("auto-approver hook did not approve request"));
    }

    authorized_transport.set_approval_id(Some(approval_id.clone()));
    let approved_handle = client
        .create(
            NamedAction::new("payments.refund", "1.0.0"),
            PromisePayload::json(json!({ "name": "refund-eu-55" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("refund-eu-55")
        .with_scope("org.eu.payments")
        .schedule()
        .await
        .map_err(|err| format!("resubmit with approval failed: {err:?}"))?;
    println!(
        "[3/6] Approval '{}' consumed; created promise id '{}'",
        approval_id,
        approved_handle.id()
    );

    let replay_err = client
        .create(
            NamedAction::new("payments.refund", "1.0.0"),
            PromisePayload::json(json!({ "name": "refund-eu-56" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("refund-eu-56")
        .with_scope("org.eu.payments")
        .schedule()
        .await
        .err()
        .ok_or_else(|| String::from("expected single-use approval replay error"))?;
    authorized_transport.set_approval_id(None);
    println!(
        "[3/6] Replay of consumed approval rejected: {}",
        replay_err.current_context()
    );

    // 8. Run a permanently failing durable task so QuarantineAlertBridge emits to QuarantineStream.
    let failing_handle = client
        .create(
            orders_charge::new(),
            PromisePayload::json(json!({ "order": 1 })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("orders-fail-1")
        .with_quarantine_policy(QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 2,
            recovery_successes: 1,
            window_ms: None,
        })
        .schedule()
        .await
        .map_err(|err| format!("schedule orders_charge failed: {err:?}"))?;
    let _ = failing_handle.wait().await;

    for _ in 0..50 {
        if quarantine_hook.count() > 0 && audit_hook.count() > 0 && orders_hook.count() > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    println!(
        "[4/6] Hook counts: audit={} quarantine={} orders_prefix={} approvals={}",
        audit_hook.count(),
        quarantine_hook.count(),
        orders_hook.count(),
        approval_hook.approved_ids().len()
    );

    // 9. Stream quarantines, promises, and audit logs through PromiseServerHandle.
    let handle = server.handle();
    let mut quarantine_count = 0_usize;
    let mut q_stream = handle.stream_quarantines(QuarantineListQuery::default());
    while let Some(item) = q_stream.next().await {
        let _ = item.map_err(|err| format!("stream_quarantines: {err:?}"))?;
        quarantine_count += 1;
    }

    let mut promise_count = 0_usize;
    let mut p_stream = handle.stream_promises(PromiseStreamFilter::default());
    while let Some(item) = p_stream.next().await {
        let _ = item.map_err(|err| format!("stream_promises: {err:?}"))?;
        promise_count += 1;
    }

    let mut audit_count = 0_usize;
    let mut a_stream = handle.stream_audit_logs(AuditStreamFilter::default());
    while let Some(item) = a_stream.next().await {
        let _ = item.map_err(|err| format!("stream_audit_logs: {err:?}"))?;
        audit_count += 1;
    }
    println!(
        "[5/6] PromiseServerHandle streams: quarantines={quarantine_count} promises={promise_count} audits={audit_count}"
    );

    // 10. Stop the worker and shut down all hook drivers cleanly.
    worker.stop();
    hook_handle.shutdown();
    println!(
        "[6/6] HookRuntimeHandle shutdown complete (stopped={})",
        hook_handle.is_stopped()
    );
    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = Box::pin(run()).await {
        eprintln!("promise_server_hooks_and_auth failed: {err}");
        std::process::exit(1);
    }
}
