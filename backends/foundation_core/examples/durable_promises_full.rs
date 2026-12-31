//! End-to-end walkthrough of durable promises features in `foundation_core`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_core --features valtron --example durable_promises_full
//! ```
//!
//! This example shows seven capabilities:
//! - Recurring cron schedules with `HolidayCalendar::us_federal()` and `HolidayPolicy::Skip`.
//! - Retryable and permanent `TaskFailure` handling with adaptive quarantine inspection.
//! - Ancestry checkpoint progression with `ancestry_group_id` and `AncestrySnapshot`.
//! - External-trigger promises with `await_external_trigger()` and `TriggerPromiseRequest::by_name`.
//! - Operational Dead-Letter Queue (DLQ) metrics and dead-letter listing.
//! - Unified `create()` routing with `#[valtron::durable_task]`, `NamedAction`, and scoped workers.
//! - Real Content-Addressed Storage (CAS) document storage and verification via `CasEngine`.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::{Ed25519ActorSigner, Ed25519SignatureVerifier};
use foundation_context::Ctx;
use foundation_core::durable;
use foundation_core::durable::promises::shared::{
    ActionRegistry, BackoffStrategy, ClientConfig, CreateScheduleRequest, DeadLetterQuery,
    DurableTaskClient, DurableWorker, ExecutionTarget, HolidayCalendar, HolidayPolicy,
    LocalStoreTransport, MemoryPromiseStore, NamedAction, OperationalMetricsQuery, PromiseConfig,
    PromiseDocument, PromisePayload, PromiseTransport, QuarantineListQuery, QuarantinePolicy,
    RetryPolicy, TaskContext, TaskFailure, TriggerPromiseRequest, WorkerConfig,
};
use foundation_core::valtron::{self, valtron};
use foundation_errstacks::ErrorTrace;
use foundation_storage_cas::{CasConfig, CasEngine, CasStore, MemoryCasBackend, MemoryCasPinStore};
use serde_json::json;

#[derive(Debug, Display, Error)]
enum DemoError {
    #[display("worker setup failed")]
    Worker,
    #[display("client call failed")]
    Client,
    #[display("content-addressed storage call failed")]
    Cas,
}

type DemoResult<T> = Result<T, ErrorTrace<DemoError>>;

static PAYMENT_RETRY_ATTEMPTS: AtomicU32 = AtomicU32::new(0);

/// Task handler that demonstrates retryable and permanent failures.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "payments_charge", version = "1.0.0")]
async fn payments_charge(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, TaskFailure> {
    let mode = match &payload {
        PromisePayload::Json { value, .. } => value
            .get("mode")
            .and_then(|v| v.as_str())
            .unwrap_or("succeed"),
        _ => "succeed",
    };

    if mode == "permanent_error" {
        return Err(TaskFailure::Permanent(PromisePayload::text(
            "card declined permanently",
        )));
    }

    if mode == "retry_once" {
        let attempt = PAYMENT_RETRY_ATTEMPTS.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt == 1 {
            return Err(TaskFailure::Retryable(PromisePayload::text(
                "upstream gateway timeout",
            )));
        }
        return Ok(PromisePayload::json(json!({
            "charged": true,
            "attempt": attempt,
        })));
    }

    Ok(PromisePayload::json(json!({ "charged": true })))
}

/// Task handler that reads an external trigger payload when it resumes.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "orders_await_payment", version = "1.0.0")]
async fn orders_await_payment(
    ctx: TaskContext,
    _payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let trigger_note = match ctx.trigger_payload() {
        Some(PromisePayload::Json { value, .. }) => value
            .get("receipt")
            .and_then(|v| v.as_str())
            .unwrap_or("missing")
            .to_owned(),
        _ => String::from("none"),
    };
    Ok(PromisePayload::json(json!({
        "triggered": true,
        "receipt": trigger_note,
    })))
}

/// Task handler that records a ledger checkpoint in an ancestry group.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "ledger_sync", version = "1.0.0")]
async fn ledger_sync(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Ok(payload)
}

/// Task handler executed only by a worker whose scope matches the promise scope.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "billing_invoice", version = "1.0.0")]
async fn billing_invoice(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    Ok(payload)
}

#[allow(clippy::too_many_lines)]
async fn run() -> DemoResult<()> {
    // 1. Set up the real host context, store, transport, CAS engine, and client.
    let ctx = Ctx::host();
    let verifier = Arc::new(Ed25519SignatureVerifier::new());
    let requester = Arc::new(Ed25519ActorSigner::from_name("demo-requester"));

    let store = Arc::new(MemoryPromiseStore::new(
        &ctx,
        verifier,
        PromiseConfig::default(),
    ));
    let transport = Arc::new(LocalStoreTransport::new(store));
    let client = DurableTaskClient::new(
        Arc::clone(&transport),
        requester,
        ctx.fork(),
        ClientConfig::default(),
    );
    let cas = CasEngine::new(
        MemoryCasBackend::new(),
        MemoryCasPinStore::new(),
        CasConfig::default(),
    );

    // 2. Register an unscoped worker and a scoped European Union (EU) worker.
    let mut general_registry = ActionRegistry::new();
    general_registry
        .register::<payments_charge>()
        .map_err(|err| err.change_context(DemoError::Worker))?;
    general_registry
        .register::<orders_await_payment>()
        .map_err(|err| err.change_context(DemoError::Worker))?;
    general_registry
        .register::<ledger_sync>()
        .map_err(|err| err.change_context(DemoError::Worker))?;

    let mut eu_registry = ActionRegistry::new();
    eu_registry
        .register::<billing_invoice>()
        .map_err(|err| err.change_context(DemoError::Worker))?;

    let worker_transport: Arc<dyn PromiseTransport> = transport;
    let general_worker = DurableWorker::builder(
        Arc::clone(&worker_transport),
        Arc::new(Ed25519ActorSigner::from_name("general-worker")),
        ctx.fork(),
        general_registry,
    )
    .with_config(WorkerConfig::default())
    .build()
    .start()
    .map_err(|err| err.change_context(DemoError::Worker))?;

    let eu_worker = DurableWorker::builder(
        worker_transport,
        Arc::new(Ed25519ActorSigner::from_name("eu-billing-worker")),
        ctx.fork(),
        eu_registry,
    )
    .with_config(WorkerConfig::default())
    .with_scope("org.eu")
    .map_err(|err| err.change_context(DemoError::Worker))?
    .build()
    .start()
    .map_err(|err| err.change_context(DemoError::Worker))?;

    // 3. Create a daily cron schedule that skips United States federal holidays.
    let schedule_req = CreateScheduleRequest::builder(
        "daily-settlement",
        "0 9 * * *",
        ledger_sync::new(),
        PromisePayload::json(json!({ "source": "cron" })),
    )
    .with_ancestry_group_id("ledger-sync-eu")
    .with_calendar(HolidayCalendar::us_federal())
    .with_holiday_policy(HolidayPolicy::Skip)
    .build();
    let schedule = client
        .create_schedule(schedule_req)
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .into_schedule();
    let tick = client
        .tick_schedules()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[1/7] Cron schedule '{}' next_run_at={:?} next_wake_at={:?}",
        schedule.unique_name, schedule.next_run_at, tick.next_wake_at
    );

    // 4. Run a retryable failure followed by a permanent failure that opens quarantine.
    let retry_policy = RetryPolicy {
        max_attempts: 3,
        backoff: BackoffStrategy::Fixed { delay_ms: 0 },
        jitter_bps: 0,
    };
    let quarantine_policy = QuarantinePolicy {
        failure_threshold: 1,
        probe_every_n: 2,
        recovery_successes: 1,
        window_ms: None,
    };

    let retried = client
        .create(
            payments_charge::new(),
            PromisePayload::json(json!({ "mode": "retry_once" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("charge-retry-1")
        .with_retry_policy(retry_policy)
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[2/7] Retryable task '{}' settled as {:?} with result {:?}",
        retried.unique_name, retried.status, retried.result
    );

    let failed_handle = client
        .create(
            payments_charge::new(),
            PromisePayload::json(json!({ "mode": "permanent_error" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("charge-permanent-fail")
        .with_quarantine_policy(quarantine_policy)
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let failed_wait = failed_handle.wait().await;
    let failed_status = client
        .get_by_id(failed_handle.id())
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .map(|p| p.status);
    let quarantine = client
        .get_quarantine("payments_charge", "1.0.0", "charge-permanent-fail")
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let quarantine_page = client
        .list_quarantines(QuarantineListQuery::default())
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[2/7] Permanent failure wait_err={} status={:?}, quarantine={:?}, total_quarantined={}",
        failed_wait.is_err(),
        failed_status,
        quarantine.map(|q| q.status),
        quarantine_page.records.len()
    );

    // 5. Track ancestry checkpoint progression across two runs in one group.
    let sync_1 = client
        .create(
            ledger_sync::new(),
            PromisePayload::json(json!({ "cursor": 100 })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("ledger-run-1")
        .with_ancestry_group_id("ledger-sync-eu")
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;

    let sync_2 = client
        .create(
            ledger_sync::new(),
            PromisePayload::json(json!({ "cursor": 200 })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("ledger-run-2")
        .with_ancestry_group_id("ledger-sync-eu")
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;

    let ancestry = client
        .get_ancestry_latest("ledger-sync-eu")
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[3/7] Ancestry 'ledger-sync-eu': run1={} run2={} latest={:?} latest_resolved={:?}",
        sync_1.unique_name,
        sync_2.unique_name,
        ancestry.latest.as_ref().map(|p| p.unique_name.as_str()),
        ancestry
            .latest_resolved
            .as_ref()
            .map(|p| p.unique_name.as_str())
    );

    // 6. Park a task until an external trigger wakes it with a payload.
    let parked_handle = client
        .create(
            orders_await_payment::new(),
            PromisePayload::json(json!({ "order_id": "ord-42" })),
        )
        .with_execution(ExecutionTarget::Remote)
        .with_root_id("order-42-gate")
        .await_external_trigger()
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;

    let trigger_req = TriggerPromiseRequest::by_name("order-42-gate")
        .with_payload(PromisePayload::json(json!({ "receipt": "rcpt-999" })))
        .with_idempotency_key("webhook-rcpt-999");
    let trigger_outcome = client
        .trigger_promise(trigger_req)
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let triggered_settled = parked_handle
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[4/7] External trigger triggered={} settled_result={:?}",
        trigger_outcome.is_triggered(),
        triggered_settled.result
    );

    // 7. Read operational Dead-Letter Queue (DLQ) metrics and dead-letter records.
    let metrics = client
        .get_operational_metrics(OperationalMetricsQuery::all())
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let dlq = client
        .list_dead_letters(DeadLetterQuery::new())
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[5/7] Operational metrics: rejected_failed={} dlq_items={}",
        metrics.rejected_failed,
        dlq.items.len()
    );

    // 8. Store a real document in CasEngine, attach PromiseDocument::Cas, and verify read-back.
    let invoice_bytes = b"%PDF-1.7\nInvoice INV-2026-01\nAmount: 199.00 EUR\n%%EOF\n";
    let mut attributes = BTreeMap::new();
    attributes.insert(String::from("region"), String::from("eu"));
    let cas_ref = cas
        .put_bytes("application/pdf", invoice_bytes, attributes)
        .await
        .map_err(|err| ErrorTrace::new(err).change_context(DemoError::Cas))?;

    client
        .routing()
        .set_route("billing_invoice", ExecutionTarget::Remote)
        .map_err(|err| ErrorTrace::new(err).change_context(DemoError::Client))?;

    let invoice_action = NamedAction::new("billing_invoice", "1.0.0");
    let invoice_builder = client
        .create(
            invoice_action,
            PromisePayload::json(json!({ "invoice_id": "inv-2026-01" })),
        )
        .with_root_id("eu-invoice-1")
        .with_scope("org.eu.billing")
        .with_document(PromiseDocument::Cas(cas_ref));

    let resolved_target = invoice_builder.resolved_execution_target();
    let invoice_settled = invoice_builder
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[6/7] Unified create() target={:?} scope={:?} status={:?}",
        resolved_target, invoice_settled.scope, invoice_settled.status
    );

    let PromiseDocument::Cas(attached_ref) = &invoice_settled.document else {
        return Err(ErrorTrace::new(DemoError::Cas).attach("expected PromiseDocument::Cas"));
    };
    let fetched_bytes = cas
        .get_bytes(attached_ref.manifest_digest)
        .await
        .map_err(|err| ErrorTrace::new(err).change_context(DemoError::Cas))?;
    assert_eq!(fetched_bytes.as_slice(), invoice_bytes);
    println!(
        "[7/7] CAS document verified: manifest={} bytes={} chunks={} version={}",
        attached_ref.manifest_digest,
        fetched_bytes.len(),
        attached_ref.chunk_count,
        invoice_settled.document_version
    );

    general_worker.stop();
    eu_worker.stop();
    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = Box::pin(run()).await {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}
