# Concepts, Promises, and Durable Tasks

This guide explains the core durable promise and durable task concepts in `foundation_core::durable::promises` and `foundation_durables::promises`.

## Glossary

| Short Form | Full Term |
| --- | --- |
| API | Application Programming Interface |
| CAS | Content-Addressable Storage |
| DLQ | Dead-Letter Queue |
| IANA | Internet Assigned Numbers Authority |
| JSON | JavaScript Object Notation |
| MIME | Multipurpose Internet Mail Extensions |
| UTC | Coordinated Universal Time |
| UUID | Universally Unique Identifier |

## 1. Signers and Authenticated Requests

Every mutating promise or task request carries a cryptographic signature.
Actors sign canonical request payloads with `Ed25519ActorSigner`.
The server verifies every signature with `Ed25519SignatureVerifier` before it mutates state.

```rust
use std::sync::Arc;

use foundation_compact::crypto::{Ed25519ActorSigner, Ed25519SignatureVerifier};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    ClientConfig, DurableTaskClient, LocalStoreTransport, MemoryPromiseStore, PromiseConfig,
};

let ctx = Ctx::host();
let verifier = Arc::new(Ed25519SignatureVerifier::new());
let requester = Arc::new(Ed25519ActorSigner::from_name_with_secret(
    "billing-service",
    b"production-signing-secret-v1",
));

let store = Arc::new(MemoryPromiseStore::new(
    &ctx,
    verifier.clone(),
    PromiseConfig::default(),
));
let transport = Arc::new(LocalStoreTransport::new(store));
let client = DurableTaskClient::new(transport, requester, ctx.fork(), ClientConfig::default());
```

## 2. Promises Versus Durable Tasks

A **Promise** is a durable, idempotent record of an operation identified by a unique name and deterministic `PromiseId`.
A promise moves from `Pending` to one permanent terminal state: `Resolved`, `RejectedFailed`, `RejectedTimeout`, or `RejectedCancelled`.

A **Durable Task** pairs a promise with a one-to-one executable `Task` record (`TaskId`).
Workers claim tasks with leases, extend leases with heartbeats, and settle tasks with monotonically increasing fence tokens.

| Feature | Taskless Promise | Durable Task |
| --- | --- | --- |
| Creation API | `create_promise` or `.execute()` | `create_task` or `.schedule()` |
| Execution Owner | Caller process (memoized locally) | Remote `DurableWorker` with lease and fence |
| Retries and Quarantine | Quarantine tracking only | Full `RetryPolicy` and `QuarantinePolicy` |
| External Triggers | Not supported on `.execute()` | Supported via `.await_external_trigger()` |

```mermaid
flowchart LR
    Caller["DurableTaskClient"] -->|"create().execute()"| Local["Taskless Promise (Local Memoized Execution)"]
    Caller -->|"create().schedule() or task::<T>().schedule()"| Remote["Promise + Linked Task (Pending)"]
    Remote -->|"lock_task (fence + lease)"| Worker["DurableWorker"]
    Worker -->|"settle_task (Fulfilled or Failed)"| Terminal["Terminal Promise (Resolved / RejectedFailed)"]
```

*Lifecycle difference between a local taskless promise and a worker-dispatched durable task.*

## 3. Defining Tasks with `#[valtron::durable_task]`

Annotate an `async fn` with `#[valtron::durable_task]` to declare a durable task handler.
The macro keeps the function callable and emits a same-named struct that implements `DurableTask`.
You can attach default retry and quarantine policies directly in the macro attributes.

```rust
use foundation_core::durable::promises::shared::{
    ActionRegistry, PromisePayload, RetryableError, TaskContext,
};
use foundation_core::valtron;

#[valtron::durable_task(
    name = "charge_card",
    version = "1.0.0",
    max_attempts = 4,
    backoff_ms = 500,
    quarantine_after = 5,
    quarantine_probe_every = 10,
    quarantine_recovery_successes = 2
)]
async fn charge_card(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, RetryableError<PromisePayload>> {
    let amount = match &payload {
        PromisePayload::Json { value, .. } => value["amount_cents"].as_u64().unwrap_or(0),
        _ => 0,
    };
    if amount == 0 {
        return Err(RetryableError::Permanent(PromisePayload::text(
            "invalid amount",
        )));
    }
    Ok(PromisePayload::text(format!("charged:{amount}")))
}

let mut registry = ActionRegistry::new();
registry.register::<charge_card>()?;
```

## 4. `DurableTaskClient`, Unified Execution, and `ActionRoutingTable`

`DurableTaskClient::create(action, payload)` starts a unified `ExecutionBuilder` for any `ActionDescriptor` (a typed `DurableAction` or a raw `NamedAction`).
Every client and every `PromiseServer` owns an independent, thread-safe `ActionRoutingTable` accessed through `routing()`.

Routing resolution follows a strict precedence order:

1. Per-call override via `.with_execution(ExecutionTarget::Local | ExecutionTarget::Remote)`.
2. Exact action name rule in `ActionRoutingTable`.
3. Longest matching dot-delimited category prefix rule ending in `.` (for example `"payments."`).
4. Table default execution target (`ExecutionTarget::Local` by default).

```rust
use foundation_core::durable::promises::shared::{
    ExecutionTarget, NamedAction, PromisePayload,
};
use serde_json::json;

// Configure routing rules at runtime on the client routing table.
client.routing().set_default_target(ExecutionTarget::Local);
client
    .routing()
    .set_route("payments.", ExecutionTarget::Remote)?;
client
    .routing()
    .set_route("payments.preview", ExecutionTarget::Local)?;

// Schedule a raw named action with a per-call execution target override.
let builder = client
    .create(
        NamedAction::new("payments.capture", "1.0.0").with_scope("org.eu.payments"),
        PromisePayload::json(json!({ "order_id": "ord-42", "amount_cents": 2500 })),
    )
    .with_root_id("order-42-capture")
    .with_deadline_ms(60_000)
    .with_execution(ExecutionTarget::Remote);

assert_eq!(builder.resolved_execution_target(), ExecutionTarget::Remote);
let handle = builder.schedule().await?;
let settled = handle.wait().await?;
```

Inside a running task, `TaskContext::routing_view()` exposes a read-only `ReadOnlyRoutingTable` view so child tasks follow the same routing rules without mutating host policy.

## 5. Scopes and Scoped Workers

Actions carry an optional dot-delimited `scope` such as `"org.eu.payments"`.
Workers filter task visibility by configuring a matching scope on `DurableWorkerBuilder` or `WorkerConfig`.

- An unscoped worker (`scope == None`) sees only unscoped tasks.
- A scoped worker with `"org.eu"` sees tasks scoped to `"org.eu"` or narrower sub-scopes such as `"org.eu.payments"`.
- A scoped worker never sees tasks from sibling scopes such as `"org.us.payments"`.

```rust
use std::sync::Arc;

use foundation_compact::crypto::Ed25519ActorSigner;
use foundation_core::durable::promises::shared::{DurableWorker, WorkerConfig};

let worker_signer = Arc::new(Ed25519ActorSigner::from_name_with_secret(
    "eu-payments-worker-1",
    b"production-signing-secret-v1",
));

let worker_config = WorkerConfig::new(30_000)?
    .with_poll_interval_ms(25)
    .with_max_concurrent_tasks(16)
    .with_scope("org.eu")?;

let worker = DurableWorker::builder(transport, worker_signer, ctx.fork(), registry)
    .with_config(worker_config)
    .build();
```

## 6. Checkpoints with `ancestry_group_id`

An `ancestry_group_id` links related promise runs across time into one flat checkpoint group.
Use `.with_ancestry_group_id("tenant-42-sync")` when you create or schedule a task.
Inside a task, call `ctx.ancestry_latest().await?` to read the `AncestrySnapshot` of prior runs in the same group (excluding the current promise).

```rust
use foundation_core::durable::promises::shared::{PromisePayload, TaskContext};
use foundation_core::valtron;

#[valtron::durable_task(name = "incremental_sync", version = "1.0.0")]
async fn incremental_sync(
    ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let checkpoint = ctx
        .ancestry_latest()
        .await
        .map_err(|err| PromisePayload::text(format!("ancestry read failed: {err}")))?;

    let cursor = checkpoint
        .and_then(|snap| snap.latest_resolved)
        .and_then(|prev| prev.result)
        .unwrap_or_else(|| PromisePayload::text("cursor:0"));

    Ok(cursor)
}
```

## 7. Cron Schedules and Holiday Calendars

Use `DurableTaskClient::create_schedule` to register recurring cron schedules with timezone awareness (`"UTC"`, `±HH:MM`, or IANA timezone names).
Attach a `HolidayCalendar` and `HolidayPolicy` to skip or shift runs on non-working days.

- `OverlapPolicy`: Controls what happens when the previous scheduled run is still `Pending`.
- `MisfirePolicy`: Controls catch-up behavior when multiple cron slots pass before `tick_schedules()`.
- `HolidayPolicy`: Controls how the scheduler handles non-working dates (`Skip`, `ShiftForward`, `ShiftBackward`, or `RunAnyway`).

```rust
use std::collections::BTreeMap;

use foundation_core::durable::promises::shared::{
    CreateScheduleRequest, HolidayCalendar, HolidayPolicy, HolidayRule, MisfirePolicy,
    ObservedRule, OverlapPolicy, PromisePayload, Weekday,
};
use serde_json::json;

let calendar = HolidayCalendar::new("us-settlement")
    .with_weekend(Weekday::Sat)
    .with_weekend(Weekday::Sun)
    .with_rule(HolidayRule::Fixed {
        month: 1,
        day: 1,
        observed: ObservedRule::NearestWeekday,
    });

let req = CreateScheduleRequest {
    unique_name: String::from("daily-settlement"),
    cron: String::from("0 9 * * 1-5"),
    timezone: String::from("America/New_York"),
    action_name: String::from("run_settlement"),
    version: String::from("1.0.0"),
    data: PromisePayload::json(json!({ "ledger": "usd" })),
    metadata: BTreeMap::new(),
    promise_timeout_ms: 300_000,
    overlap_policy: OverlapPolicy::Skip,
    misfire_policy: MisfirePolicy::RunLatest,
    retry_policy: None,
    quarantine_policy: None,
    ancestry_group_id: Some(String::from("daily-settlement-ledger")),
    calendar: Some(calendar),
    holiday_policy: HolidayPolicy::ShiftForward,
};

let created = client.create_schedule(req).await?;
let tick_report = client.tick_schedules().await?;
```

## 8. Retryable Errors and Adaptive Quarantine

Tasks distinguish transient errors from permanent errors using `RetryableError<E>` or `TaskFailure`.

- `RetryableError::Retryable(err)` schedules a retry when `attempt < max_attempts` using `RetryPolicy` (`BackoffStrategy::Fixed` or `BackoffStrategy::Exponential` with deterministic jitter from `Ctx`).
- `RetryableError::Permanent(err)` settles the promise immediately as `RejectedFailed`.

Adaptive quarantine protects downstream dependencies per `(action_name, version, root_scope)` key:

1. Consecutive terminal failures increment `consecutive_failures` within `QuarantinePolicy::window_ms`.
2. When failures reach `failure_threshold`, the key enters `QuarantineStatus::Quarantined` at depth `recovery_successes`.
3. While quarantined, the store rejects most new requests and allows 1 probe request every `effective_probe_every` requests.
4. Each resolved probe reduces `quarantine_level` by 1 until the key returns to `QuarantineStatus::Active`.
5. A failed probe resets `quarantine_level` back to `recovery_successes`.
6. Operators can clear a quarantine manually with `client.clear_quarantine(action_name, version, scope_key)`.

```mermaid
stateDiagram-v2
    [*] --> Active
    Active --> Quarantined: "consecutive_failures >= failure_threshold"
    Quarantined --> Quarantined: "Reject non-probe or probe relapses"
    Quarantined --> Active: "recovery_successes probes resolve or clear_quarantine"
```

*State transitions for adaptive quarantine per `(action_name, version, root_scope)` key.*

## 9. External Triggers

Park a scheduled task until an external webhook, operator, or event stream unblocks it.
Call `.await_external_trigger()` when scheduling the task.
Unblock the task later with `client.trigger_by_id(id, payload)` or `client.trigger_by_name(unique_name, payload)`.
Inside the task, read the delivered payload with `ctx.trigger_payload()` and timestamp with `ctx.triggered_at()`.

```rust
use foundation_core::durable::promises::shared::{NamedAction, PromisePayload};
use serde_json::json;

let handle = client
    .create(
        NamedAction::new("fulfill_order", "1.0.0"),
        PromisePayload::json(json!({ "order_id": "ord-99" })),
    )
    .with_root_id("order-99-fulfillment")
    .await_external_trigger()
    .schedule()
    .await?;

// Later, when the warehouse webhook arrives:
let outcome = client
    .trigger_by_name(
        "order-99-fulfillment",
        Some(PromisePayload::json(json!({ "tracking": "TRK-12345" }))),
    )
    .await?;
```

For high-throughput durable trigger delivery, configure `TriggerStreamReader` with `TriggerInboxConfig` to consume signed `TriggerStreamMessage` entries from a Durable Stream.

## 10. Operational Dead-Letter Queue (DLQ) Metrics

Query live promise counts, failure breakdowns, and dead-letter promises directly through `DurableTaskClient` or `PromiseServerHandle`.

- `get_operational_metrics(OperationalMetricsQuery)` returns `pending`, `awaiting_trigger`, `locked`, `resolved`, `rejected_failed`, `rejected_timeout`, `rejected_cancelled`, `active_quarantines`, `total_dead_letters`, and per-action `by_action` counts.
- `list_dead_letters(DeadLetterQuery)` returns paginated failed and timed-out promises in `(settled_at DESC, id DESC)` order using opaque keyset cursors.

```rust
use foundation_core::durable::promises::shared::{
    DeadLetterQuery, MetricsTimeFilter, OperationalMetricsQuery,
};

let metrics = client
    .get_operational_metrics(OperationalMetricsQuery {
        time_filter: MetricsTimeFilter::All,
        action_name: Some(String::from("charge_card")),
        root_scope: None,
        ancestry_group_id: None,
    })
    .await?;

let dlq_page = client
    .list_dead_letters(DeadLetterQuery {
        action_name: Some(String::from("charge_card")),
        limit: 50,
        ..DeadLetterQuery::default()
    })
    .await?;
```

## 11. Opt-In Content-Addressable Storage (CAS) Attachments

Large documents do not belong inline in the promise database.
Store large artifacts in `foundation_storage_cas::CasEngine` and attach only the compact `CasDocumentRef` using `PromiseDocument::Cas`.
The promise store validates the digest metadata without copying blob bytes into SQL rows.

```rust
use std::collections::BTreeMap;

use foundation_core::durable::promises::shared::{NamedAction, PromiseDocument, PromisePayload};
use foundation_storage_cas::{
    CasConfig, CasEngine, CasStore, MemoryCasBackend, MemoryCasPinStore,
};
use serde_json::json;

// In production, supply NativeFsCasBackend (native) or R2CasBackend (Cloudflare Workers).
let cas = CasEngine::new(
    MemoryCasBackend::new(),
    MemoryCasPinStore::new(),
    CasConfig::default(),
);

let pdf_bytes = b"%PDF-1.7 invoice payload".as_slice();
let cas_ref = cas
    .put_bytes("application/pdf", pdf_bytes, BTreeMap::new())
    .await?;

// Pin the manifest so garbage collection retains the chunks while the promise is active.
let now_ms = u64::try_from(foundation_compact::time::unix_millis(
    ctx.clock().wall_now(),
))
.unwrap_or(0);
cas.pin("invoice-42", cas_ref.manifest_digest, now_ms, BTreeMap::new())
    .await?;

let handle = client
    .create(
        NamedAction::new("archive_invoice", "1.0.0"),
        PromisePayload::json(json!({ "invoice_id": "inv-42" })),
    )
    .with_document(PromiseDocument::Cas(cas_ref))
    .schedule()
    .await?;
```
