# Hooks, Authorization, and Approvals

This guide explains how to enforce authorization policies, record fail-closed guard audits, run zero-spin Valtron server hooks, stream server state, and execute human approval workflows in `foundation_durables`.

## Glossary

| Short Form | Full Term |
| --- | --- |
| API | Application Programming Interface |
| AST | Abstract Syntax Tree |
| HTTP | Hypertext Transfer Protocol |
| JSON | JavaScript Object Notation |
| UTC | Coordinated Universal Time |
| VFS | Virtual File System |
| Wasm | WebAssembly |

## 1. Attaching an `Authorizer` to Promise and Stream Servers

Every server surface accepts an `Arc<dyn Authorizer>` from `foundation_auth`.
Attach an authorizer at startup so every guarded operation evaluates policy before touching storage.

### `ScopeAuthorizer`

`ScopeAuthorizer` matches capability rules by action name, `ActionKind`, and optional dot-delimited scope prefix.
Unmatched requests fail closed with an opaque `Deny`.

```rust
use std::sync::Arc;

use foundation_auth::{ActionKind, AuthDecision, CapabilityRule, ScopeAuthorizer};

let authorizer = Arc::new(
    ScopeAuthorizer::default()
        .with_rule(
            CapabilityRule::new("orders.create", vec![ActionKind::Write], AuthDecision::Allow)
                .with_scope_prefix("org.eu"),
        )
        .with_rule(
            CapabilityRule::new(
                "payments.refund",
                vec![ActionKind::Write],
                AuthDecision::RequireApproval {
                    target_scope: String::from("org.eu"),
                    reason: String::from("human signoff required for refund"),
                    expires_at_ms: now_ms + 300_000,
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
```

### `CedarAuthorizer` (Native and WebAssembly)

`foundation_cedar::CedarAuthorizer` evaluates Cedar policy sets on both native servers and WebAssembly hosts.
It enforces `forbid > RequireApproval > permit` precedence and bounds policy byte size and AST nesting depth through `CedarPolicyLimits`.

```rust
use std::sync::Arc;

use foundation_auth::Authorizer;
use foundation_cedar::{CedarAuthorizer, CedarPolicyLimits};

let policy_text = r#"
    permit(
        principal == Agent::"agent-billing",
        action == Action::"orders.create",
        resource
    ) when {
        context.action_kind == "write" &&
        (context.resource_scope == "org.eu" || context.resource_scope like "org.eu.*")
    };
"#;

let cedar = CedarAuthorizer::from_policy_str(
    policy_text,
    CedarPolicyLimits::default()
        .with_max_policy_bytes(65_536)
        .with_max_ast_depth(32),
)?;
let authorizer: Arc<dyn Authorizer> = Arc::new(cedar);
```

### Wiring Authorization onto Servers

Attach the same `Arc<dyn Authorizer>` to `PromiseServer`, `NativeStreamServer`, or `StreamWorkerHost`:

```rust
// PromiseServer
let server = PromiseServer::new(store, ctx.fork(), verifier, PromiseServerConfig::default())
    .with_authorizer(Arc::clone(&authorizer));

// NativeStreamServer
let stream_handle = NativeStreamServer::builder()
    .with_bind_addr(bind_addr)
    .with_authorizer(Arc::clone(&authorizer))
    .start()?;

// Cloudflare StreamWorkerHost (wasm32)
// let worker_host = StreamWorkerHost::new(service, ctx, config, limits)
//     .with_authorizer(Arc::clone(&authorizer));
```

## 2. Fail-Closed Guard Audit Doors and Probing Alerts

Guarded mutations execute inside a two-phase fail-closed audit door:

1. Before the mutation runs, the server persists a `GuardAuditEntry` with `GuardAuditStatus::Pending`.
2. If writing the `Pending` record fails, the server aborts the request before mutating state.
3. After the mutation finishes, the server updates the entry to `GuardAuditStatus::Succeeded` or `GuardAuditStatus::Failed`.

When an authorizer returns `Deny`, the server records an `AuthorizationDenied` probing audit entry and returns an opaque error.
The opaque response never reveals whether a target promise, scope, or stream exists.

- On `PromiseServer`, inspect guard audit entries with `server.list_guard_audit_entries().await?`.
- On stream servers, attach a custom `StreamGuardAuditRecorder` via `.with_guard_audit_recorder(...)` to persist stream guard audits.

```mermaid
sequenceDiagram
    participant Caller as "Agent Principal"
    participant Server as "PromiseServer"
    participant Authz as "Authorizer"
    participant Audit as "GuardAudit Door"
    participant Store as "PromiseStore"

    Caller->>Server: "create_promise_authorized"
    Server->>Authz: "authorize(AuthRequest)"
    alt "Deny"
        Authz-->>Server: "AuthDecision::Deny"
        Server->>Audit: "record AuthorizationDenied"
        Server-->>Caller: "Opaque error (no existence leak)"
    else "Allow"
        Authz-->>Server: "AuthDecision::Allow"
        Server->>Audit: "record Pending"
        Server->>Store: "create_promise"
        Store-->>Server: "CreateOutcome"
        Server->>Audit: "update Succeeded / Failed"
        Server-->>Caller: "CreateOutcome"
    end
```

*Fail-closed authorization and two-phase `Pending` to `Succeeded` or `Failed` guard audit flow.*

## 3. Server Hooks and Zero-Spin Valtron Wakeups

`PromiseServer` publishes durable events into internal Durable Streams and wakes attached hooks with Valtron's `EventQueue`.
Hooks never spin in busy loops.
Each hook receives a `HookSignal` whose `.readiness()` handle integrates with `TaskStatus::Depends` so the Valtron executor parks the task until new events arrive or shutdown closes the queue.

### Standard Event Streams and Prefix Streams

Select one explicit `HookSubscription` for each hook:

| Subscription | Durable Stream Name | Contents |
| --- | --- | --- |
| `HookSubscription::AuditStream` | `"audit"` | `ServerEvent::Audit(PromiseAuditEvent)` |
| `HookSubscription::QuarantineStream` | `"quarantine"` | `ServerEvent::Quarantine(QuarantineAlert)` |
| `HookSubscription::ApprovalRequestsStream` | `"approval-requests"` | `ServerEvent::ApprovalRequested(ApprovalRequest)` |
| `HookSubscription::PrefixStream { stream_name, prefix }` | Custom `StreamName` | `ServerEvent::PromiseLifecycle(PromiseLifecycleEvent)` matching dot-delimited `prefix` (for example `"orders.*"`) |
| `HookSubscription::BackgroundOnly` | None | Periodic maintenance hooks (`ServerHook` only) |

### Writing a Production `StreamEventHook`

Implement `StreamEventHook` for stream-driven consumers.
The framework drives your hook with `StreamEventHookDriver`, loads your saved cursor from `load_offset()`, reads bounded batches, and calls `on_batch()`.
Persist `next_offset` atomically with your side effects inside `on_batch()`.

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use foundation_core::durable::streams::shared::{ReadLimit, StreamName, StreamOffset};
use foundation_durables::promises::{
    HookError, HookSubscription, ServerEvent, ServerHookContext, StreamEventHook,
};

struct OrdersProjectionHook {
    stream_name: StreamName,
    last_offset: Arc<Mutex<Option<StreamOffset>>>,
}

impl StreamEventHook for OrdersProjectionHook {
    fn name(&self) -> &str {
        "orders-projection"
    }

    fn subscription(&self) -> HookSubscription {
        HookSubscription::PrefixStream {
            stream_name: self.stream_name.clone(),
            prefix: String::from("orders.*"),
        }
    }

    fn read_limit(&self) -> ReadLimit {
        ReadLimit::new(Some(512 * 1024), Some(64))
    }

    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>> {
        Box::pin(async move {
            Ok(self
                .last_offset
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
            for event in batch {
                if let ServerEvent::PromiseLifecycle(ev) = event {
                    tracing::info!(
                        promise = %ev.unique_name,
                        status = ?ev.status,
                        "order lifecycle transition"
                    );
                }
            }
            *self
                .last_offset
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(next_offset.clone());
            Ok(())
        })
    }
}
```

### Writing a Low-Level `ServerHook`

Implement `ServerHook` when you own a custom Valtron `TaskIterator` loop (such as periodic audit log pruning or custom coalescing).
Call `signal.readiness()` to park on `TaskStatus::Depends` when `signal.drain() == 0`.

```rust
use std::sync::Arc;

use foundation_durables::promises::{
    HookError, HookSignal, HookSubscription, ServerHook, ServerHookContext,
};

struct AuditPrunerHook;

impl ServerHook for AuditPrunerHook {
    fn name(&self) -> &str {
        "audit-pruner"
    }

    fn subscriptions(&self) -> Vec<HookSubscription> {
        vec![HookSubscription::BackgroundOnly]
    }

    fn on_attach(
        self: Arc<Self>,
        _ctx: ServerHookContext,
        signal: HookSignal,
    ) -> Result<(), HookError> {
        // Schedule a Valtron TaskIterator that parks via signal.readiness()
        // and exits when signal.is_closed() returns true.
        let _readiness = signal.readiness();
        Ok(())
    }
}
```

### Per-Stream `DurableStreamVfs` Overrides and `QuarantineAlertBridge`

By default, event streams use an in-memory VFS.
In production, attach durable storage overrides for each stream and wire one shared `QuarantineAlertBridge` to both the `PromiseStore` and `PromiseServer`.

```rust
use std::sync::Arc;
use std::time::Duration;

use foundation_core::durable::promises::shared::{
    MemoryPromiseStore, PromiseConfig, QuarantineAlertSink,
};
use foundation_core::durable::streams::shared::{DurableStreamVfs, StreamName};
use foundation_durables::promises::{
    HookConfig, PromiseServer, PromiseServerConfig, QuarantineAlertBridge, StreamEventHook,
};

let hook_config = HookConfig::default()
    .with_notification_queue_capacity(512)
    .with_max_prefix_streams(64)
    .with_default_batch_chunks(64)
    .with_default_batch_bytes(1_048_576)
    .with_error_backoff(Duration::from_millis(500));

let bridge = Arc::new(QuarantineAlertBridge::new(&hook_config));

let store = Arc::new(
    MemoryPromiseStore::new(&ctx, verifier.clone(), PromiseConfig::default())
        .with_quarantine_alert_sink(Arc::clone(&bridge) as Arc<dyn QuarantineAlertSink>),
);

let orders_stream = StreamName::parse("orders-events")?;

let server = Arc::new(
    PromiseServer::new(store, ctx.fork(), verifier, PromiseServerConfig::default())
        .with_authorizer(authorizer)
        .with_hook_config(hook_config)
        .with_quarantine_alert_bridge(Arc::clone(&bridge))
        // Supply durable FileVfs, SqlVfs, S3Vfs, or R2Vfs per stream in production:
        .with_default_event_stream_vfs(Arc::clone(&default_vfs) as Arc<dyn DurableStreamVfs>)
        .with_audit_stream_vfs(Arc::clone(&audit_vfs) as Arc<dyn DurableStreamVfs>)
        .with_quarantine_stream_vfs(Arc::clone(&quarantine_vfs) as Arc<dyn DurableStreamVfs>)
        .with_approval_stream_vfs(Arc::clone(&approval_vfs) as Arc<dyn DurableStreamVfs>)
        .with_prefix_stream_vfs(orders_stream, Arc::clone(&orders_vfs) as Arc<dyn DurableStreamVfs>)
        .with_stream_hook(Arc::clone(&orders_hook) as Arc<dyn StreamEventHook>),
);

let hook_handle = server.attach_hooks().await?;
// On graceful shutdown:
hook_handle.shutdown();
```

## 4. Streaming Records Through `PromiseServerHandle`

`server.handle()` returns a type-erased `PromiseServerHandle`.
It exposes lazy, bounded `futures::Stream` iterators that fetch one page at a time without buffering entire tables in memory:

- `handle.stream_promises(PromiseStreamFilter::default())` yields `Result<Promise, PromiseServerError>`.
- `handle.stream_audit_logs(AuditStreamFilter::default())` yields `Result<PromiseAuditEvent, PromiseServerError>`.
- `handle.stream_quarantines(QuarantineListQuery::default())` yields `Result<QuarantineRecord, PromiseServerError>`.
- `handle.delete_audit_logs(AuditDeleteFilter)` prunes old audit records and returns the deleted row count.

```rust
use foundation_core::durable::promises::shared::{
    AuditStreamFilter, PromiseStreamFilter, QuarantineListQuery,
};
use futures::StreamExt;

let handle = server.handle();

let mut promises = handle.stream_promises(PromiseStreamFilter::default());
while let Some(item) = promises.next().await {
    let promise = item?;
    tracing::info!(id = %promise.id, status = ?promise.status, "promise record");
}

let mut audits = handle.stream_audit_logs(AuditStreamFilter::default());
while let Some(item) = audits.next().await {
    let event = item?;
    tracing::info!(seq = event.seq, kind = ?event.event_type, "audit record");
}

let mut quarantines = handle.stream_quarantines(QuarantineListQuery::default());
while let Some(item) = quarantines.next().await {
    let record = item?;
    tracing::warn!(action = %record.action_name, status = ?record.status, "quarantine record");
}
```

## 5. Human-Only Approval Workflow (`RequireApproval` to `Consumed`)

When an authorizer returns `AuthDecision::RequireApproval`, the server blocks the mutation and drives a strict single-use approval workflow:

1. The server persists a `Pending` `ApprovalRequest`, appends `ServerEvent::ApprovalRequested` to `"approval-requests"`, and returns `PromiseStoreError::ApprovalRequired { approval_id, .. }`.
2. A hook subscribed to `HookSubscription::ApprovalRequestsStream` (or a review UI) notifies a human reviewer.
3. Only a principal with `PrincipalKind::Human` can call `server.decide_approval(&human, &approval_id, decision)`.
   Non-human principals (`Agent`, `Service`, `System`) are rejected.
4. Once `Approved`, the caller resubmits the exact matching request with `Some(&approval_id)`.
5. The server atomically transitions the approval from `Approved` to `Consumed` and executes the mutation.
6. Any replay of a `Consumed` approval fails immediately.

```mermaid
stateDiagram-v2
    [*] --> Pending: "Authorizer returns RequireApproval"
    Pending --> Approved: "Human calls decide_approval(Approved)"
    Pending --> Denied: "Human calls decide_approval(Denied)"
    Pending --> Expired: "expires_at_ms elapses"
    Approved --> Consumed: "Caller resubmits exact request once"
```

*Single-use approval lifecycle from `RequireApproval` to `Consumed`.*

```rust
use foundation_auth::{Audience, AuthPrincipal, PrincipalKind};
use foundation_core::durable::promises::shared::{ApprovalDecision, PromiseStoreError};
use foundation_durables::promises::PromiseServerError;

let agent = AuthPrincipal::new(PrincipalKind::Agent, "agent-billing");
let human = AuthPrincipal::new(PrincipalKind::Human, "reviewer-alice");

// 1. Initial call triggers RequireApproval and emits to "approval-requests".
let err = server
    .create_promise_authorized(Some(&agent), Audience::Agent, None, signed_refund.clone())
    .await
    .unwrap_err();

let approval_id = match err {
    PromiseServerError::Store(PromiseStoreError::ApprovalRequired { approval_id, .. }) => {
        approval_id
    }
    other => return Err(other),
};

// 2. Human reviewer approves the pending request.
let decision = ApprovalDecision::Approved {
    granted_scope: String::from("org.eu"),
    granted_expires_at_ms: now_ms + 300_000,
    reason: Some(String::from("verified refund ticket")),
};
let _approved = server
    .decide_approval(&human, &approval_id, decision)
    .await?;

// 3. Agent resubmits with approval_id; server transitions Approved -> Consumed.
let created = server
    .create_promise_authorized(
        Some(&agent),
        Audience::Agent,
        Some(&approval_id),
        signed_refund,
    )
    .await?;
```

## Related Guides

- See [Production Signers and Deployment](04-production-signers-and-deployment.md) for key storage, rotation, and scope-segregated worker deployments.
- See [Authorization Policies and Capabilities](05-authorization-policies-and-capabilities.md) for complete Cedar policy examples, `forbid` guardrails, and sub-agent capability narrowing.
