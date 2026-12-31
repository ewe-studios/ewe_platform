//! `PromiseServer` authorization, event hooks, and streaming example in `foundation_durables`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_durables --features h3,testing --example promise_server_hooks_and_auth
//! ```
//!
//! This example shows:
//! - Starting `PromiseServer` with `ScopeAuthorizer` enforcing `Allow`, opaque `Deny`, and `RequireApproval`.
//! - Recording `AuthorizationDenied` guard audit entries without leaking target existence.
//! - Attaching `QuarantineAlertBridge` and `StreamEventHook` subscribers for `AuditStream`,
//!   `QuarantineStream`, `ApprovalRequestsStream`, and `PrefixStream("orders.*")`.
//! - Auto-approving a pending request from the approval hook as a `Human` principal.
//! - Enforcing single-use `Approved -> Consumed` approval resubmission.
//! - Streaming records via `PromiseServerHandle::stream_quarantines`, `stream_promises`, and
//!   `stream_audit_logs`, followed by clean `HookRuntimeHandle::shutdown()`.

use std::collections::BTreeMap;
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
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ApprovalDecision, AuditStreamFilter, CanonicalSigningPayload, CreatePromiseRequest,
    CreateTaskRequest, LockTaskRequest, MemoryPromiseStore, PromiseConfig, PromiseDocument,
    PromisePayload, PromiseStoreError, PromiseStreamFilter, QuarantineAlertSink,
    QuarantineListQuery, QuarantinePolicy, SettleTaskRequest, SignedRequest, TaskStatus,
};
use foundation_core::durable::streams::shared::{StreamName, StreamOffset};
use foundation_core::valtron::{valtron, SimulatedClock};
use foundation_durables::promises::{
    HookConfig, HookError, HookSubscription, PromiseServer, PromiseServerConfig,
    PromiseServerError, QuarantineAlertBridge, ServerEvent, ServerHookContext, StreamEventHook,
};
use futures::StreamExt;
use serde_json::json;

const DEFAULT_DEADLINE_MS: u64 = 60_000;
const DEFAULT_LEASE_MS: i64 = 10_000;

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

fn sign<P: CanonicalSigningPayload>(
    signer: &Ed25519ActorSigner,
    payload: P,
) -> Result<SignedRequest<P>, String> {
    SignedRequest::sign(signer, payload).map_err(|err| format!("sign failed: {err:?}"))
}

fn create_promise_req(
    unique_name: &str,
    action_name: &str,
    scope: Option<&str>,
    now_ms: u64,
) -> CreatePromiseRequest {
    CreatePromiseRequest {
        unique_name: unique_name.to_owned(),
        root_scope: unique_name.to_owned(),
        parent: None,
        parent_fence: None,
        detached: false,
        action_name: action_name.to_owned(),
        version: Some(String::from("1.0.0")),
        data: PromisePayload::json(json!({ "name": unique_name })),
        metadata: BTreeMap::new(),
        start_at: None,
        deadline: Some(now_ms + DEFAULT_DEADLINE_MS),
        document: PromiseDocument::None,
        quarantine_policy: None,
        ancestry_group_id: None,
        awaiting_trigger: false,
        scope: scope.map(ToOwned::to_owned),
    }
}

#[allow(clippy::too_many_lines)]
async fn run() -> Result<(), String> {
    // 1. Create a simulated clock, signers, and a quarantine alert bridge.
    let clock = Arc::new(SimulatedClock::new(Duration::from_hours(500_000)));
    let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
    let now_ms = u64::try_from(unix_millis(clock.wall_now())).unwrap_or(0);

    let requester = Ed25519ActorSigner::from_name("agent-requester");
    let worker = Ed25519ActorSigner::from_name("worker-1");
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
        PromiseServer::new(store, ctx.fork(), verifier, PromiseServerConfig::default())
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

    let agent = AuthPrincipal::new(PrincipalKind::Agent, "agent-billing");

    // 4. Exercise Allow on an order root task and a dot-delimited child promise matching "orders.*".
    let orders_root_created = server
        .create_task(sign(
            &requester,
            CreateTaskRequest {
                unique_name: String::from("orders"),
                root_scope: String::from("orders"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("orders_root"),
                version: String::from("1.0.0"),
                data: PromisePayload::json(json!({ "root": "orders" })),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now_ms + DEFAULT_DEADLINE_MS),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        )?)
        .await
        .map_err(|err| format!("create orders root failed: {err:?}"))?;
    let orders_root = server
        .lock_task(sign(
            &worker,
            LockTaskRequest {
                promise_id: orders_root_created.id(),
                lease_duration_ms: DEFAULT_LEASE_MS,
            },
        )?)
        .await
        .map_err(|err| format!("lock orders root failed: {err:?}"))?;
    let orders_root_fence = orders_root
        .task
        .as_ref()
        .ok_or_else(|| String::from("missing orders root task metadata"))?
        .fence;

    let mut order_child_req =
        create_promise_req("orders.101", "orders.create", Some("org.eu.orders"), now_ms);
    order_child_req.root_scope = String::from("orders");
    order_child_req.parent = Some(orders_root.id);
    order_child_req.parent_fence = Some(orders_root_fence);
    order_child_req.detached = true;

    let order_outcome = server
        .create_promise_authorized(
            Some(&agent),
            Audience::Agent,
            None,
            sign(&worker, order_child_req)?,
        )
        .await
        .map_err(|err| format!("allowed create failed: {err:?}"))?;
    println!(
        "[1/6] Allowed promise created: {}",
        order_outcome.into_promise().unique_name
    );

    // 5. Exercise opaque Deny and verify AuthorizationDenied probing audit.
    let deny_err = server
        .create_promise_authorized(
            Some(&agent),
            Audience::Agent,
            None,
            sign(
                &requester,
                create_promise_req("secret-delete", "admin.purge", Some("org.us"), now_ms),
            )?,
        )
        .await
        .err()
        .ok_or_else(|| String::from("expected opaque deny"))?;
    let guard_audits = server
        .list_guard_audit_entries()
        .await
        .map_err(|err| format!("list guard audits: {err:?}"))?;
    println!(
        "[2/6] Opaque deny returned {:?}; guard_audit_entries={}",
        deny_err,
        guard_audits.len()
    );

    // 6. Trigger RequireApproval, wait for AutoApproverHook, then verify single-use consumption.
    let approval_err = server
        .create_promise_authorized(
            Some(&agent),
            Audience::Agent,
            None,
            sign(
                &requester,
                create_promise_req(
                    "refund-eu-55",
                    "payments.refund",
                    Some("org.eu.payments"),
                    now_ms,
                ),
            )?,
        )
        .await
        .err()
        .ok_or_else(|| String::from("expected ApprovalRequired"))?;

    let approval_id = match approval_err {
        PromiseServerError::Store(PromiseStoreError::ApprovalRequired { approval_id, .. }) => {
            approval_id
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

    let approved_outcome = server
        .create_promise_authorized(
            Some(&agent),
            Audience::Agent,
            Some(&approval_id),
            sign(
                &requester,
                create_promise_req(
                    "refund-eu-55",
                    "payments.refund",
                    Some("org.eu.payments"),
                    now_ms,
                ),
            )?,
        )
        .await
        .map_err(|err| format!("resubmit with approval failed: {err:?}"))?;
    println!(
        "[3/6] Approval '{}' consumed; created promise '{}'",
        approval_id,
        approved_outcome.into_promise().unique_name
    );

    let replay_err = server
        .create_promise_authorized(
            Some(&agent),
            Audience::Agent,
            Some(&approval_id),
            sign(
                &requester,
                create_promise_req(
                    "refund-eu-56",
                    "payments.refund",
                    Some("org.eu.payments"),
                    now_ms,
                ),
            )?,
        )
        .await
        .err()
        .ok_or_else(|| String::from("expected single-use approval replay error"))?;
    println!("[3/6] Replay of consumed approval rejected: {replay_err:?}");

    // 7. Fail a task permanently so QuarantineAlertBridge emits an alert to QuarantineStream.
    let failing_task = server
        .create_task(sign(
            &requester,
            CreateTaskRequest {
                unique_name: String::from("orders-fail-1"),
                root_scope: String::from("orders-fail-1"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("orders_charge"),
                version: String::from("1.0.0"),
                data: PromisePayload::json(json!({ "order": 1 })),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now_ms + DEFAULT_DEADLINE_MS),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: Some(QuarantinePolicy {
                    failure_threshold: 1,
                    probe_every_n: 2,
                    recovery_successes: 1,
                    window_ms: None,
                }),
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        )?)
        .await
        .map_err(|err| format!("create failing task: {err:?}"))?;
    let locked = server
        .lock_task(sign(
            &worker,
            LockTaskRequest {
                promise_id: failing_task.id(),
                lease_duration_ms: DEFAULT_LEASE_MS,
            },
        )?)
        .await
        .map_err(|err| format!("lock failing task: {err:?}"))?;
    let fence = locked
        .task
        .as_ref()
        .ok_or_else(|| String::from("missing task metadata"))?
        .fence;
    let _ = server
        .settle_task(sign(
            &worker,
            SettleTaskRequest {
                promise_id: locked.id,
                fence,
                version: String::from("1.0.0"),
                status: TaskStatus::Failed,
                result: Some(PromisePayload::text("permanent gateway rejection")),
                retryable: false,
            },
        )?)
        .await
        .map_err(|err| format!("settle failing task: {err:?}"))?;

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

    // 8. Stream quarantines, promises, and audit logs through PromiseServerHandle.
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

    // 9. Shut down all hook drivers cleanly.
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
