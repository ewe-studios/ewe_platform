//! End-to-end walkthrough of durable promises features in `foundation_core`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_core --features valtron,test-clock --example durable_promises_full
//! ```
//!
//! This example shows seven capabilities:
//! - Recurring cron schedules with `HolidayCalendar::us_federal()` and `HolidayPolicy::Skip`.
//! - Retryable and permanent `TaskFailure` handling with adaptive quarantine inspection.
//! - Ancestry checkpoint progression with `ancestry_group_id` and `AncestrySnapshot`.
//! - External-trigger promises with `await_external_trigger()` and `trigger_promise`.
//! - Operational Dead-Letter Queue (DLQ) metrics and dead-letter listing.
//! - Unified `create()` routing with `NamedAction`, `ActionRoutingTable`, and scoped workers.
//! - Opt-in `PromiseDocument::Cas(CasDocumentRef)` Content-Addressed Storage (CAS) attachments.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::{Blake3Hasher, Ed25519ActorSigner, Ed25519SignatureVerifier};
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionRegistry, BackoffStrategy, CasDigest, CasDocumentRef, ClientConfig,
    CreateScheduleRequest, DeadLetterQuery, DurableTask, DurableTaskClient, DurableWorker,
    ExecutionTarget, HolidayCalendar, HolidayPolicy, LocalStoreTransport, MemoryPromiseStore,
    MisfirePolicy, NamedAction, OperationalMetricsQuery, OverlapPolicy, PromiseConfig,
    PromiseDocument, PromisePayload, PromiseTransport, QuarantineListQuery, QuarantinePolicy,
    RetryPolicy, TaskContext, TaskFailure, TaskFailureRunFuture, TaskRunFuture,
    TriggerPromiseRequest, TriggerTarget, WorkerConfig,
};
use foundation_core::valtron::{self, valtron, SimulatedClock};
use foundation_errstacks::ErrorTrace;
use serde_json::json;

#[derive(Debug, Display, Error)]
enum DemoError {
    #[display("worker setup failed")]
    Worker,
    #[display("client call failed")]
    Client,
}

type DemoResult<T> = Result<T, ErrorTrace<DemoError>>;

/// Returns Coordinated Universal Time (UTC) milliseconds for 2026-01-01T08:00:00Z.
///
/// January 1, 2026 is New Year's Day, which is a United States federal holiday.
const NEW_YEARS_2026_0800_UTC_MS: u64 = 1_767_254_400_000;
const ONE_DAY_MS: u64 = 86_400_000;
const ONE_HOUR_MS: u64 = 3_600_000;

/// Task handler that demonstrates retryable and permanent failures.
#[derive(Default)]
struct PaymentChargeTask {
    retry_attempts: AtomicU32,
}

impl DurableTask for PaymentChargeTask {
    fn action_name(&self) -> &'static str {
        "payments_charge"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, _ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(async move { Ok(payload) })
    }

    fn run_task(&self, _ctx: TaskContext, payload: PromisePayload) -> TaskFailureRunFuture<'_> {
        Box::pin(async move {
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
                let attempt = self.retry_attempts.fetch_add(1, Ordering::SeqCst) + 1;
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
        })
    }
}

/// Task handler that reads an external trigger payload when it resumes.
#[derive(Default)]
struct ApprovalGateTask;

impl DurableTask for ApprovalGateTask {
    fn action_name(&self) -> &'static str {
        "orders_await_payment"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(async move {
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
        })
    }
}

/// Task handler that records a ledger checkpoint in an ancestry group.
#[derive(Default)]
struct LedgerSyncTask;

impl DurableTask for LedgerSyncTask {
    fn action_name(&self) -> &'static str {
        "ledger_sync"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, _ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(async move { Ok(payload) })
    }
}

/// Task handler executed only by a worker whose scope matches the promise scope.
#[derive(Default)]
struct BillingInvoiceTask;

impl DurableTask for BillingInvoiceTask {
    fn action_name(&self) -> &'static str {
        "billing_invoice"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, _ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(async move { Ok(payload) })
    }
}

/// Builds a sample Content-Addressed Storage (CAS) document reference.
fn sample_cas_document() -> PromiseDocument {
    let mut attributes = BTreeMap::new();
    attributes.insert(String::from("codec"), String::from("fastcdc"));
    PromiseDocument::Cas(CasDocumentRef {
        manifest_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"invoice-manifest-v1")),
        content_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"invoice-pdf-bytes")),
        total_bytes: 131_072,
        chunk_count: 4,
        content_type: String::from("application/pdf"),
        namespace: Some(String::from("billing-eu")),
        attributes,
    })
}

#[allow(clippy::too_many_lines)]
async fn run() -> DemoResult<()> {
    // 1. Set up a deterministic simulated clock, store, transport, and client.
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_millis(NEW_YEARS_2026_0800_UTC_MS));
    let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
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

    // 2. Register an unscoped worker and a scoped European Union (EU) worker.
    let mut general_registry = ActionRegistry::new();
    general_registry
        .register::<PaymentChargeTask>()
        .map_err(|err| err.change_context(DemoError::Worker))?;
    general_registry
        .register::<ApprovalGateTask>()
        .map_err(|err| err.change_context(DemoError::Worker))?;
    general_registry
        .register::<LedgerSyncTask>()
        .map_err(|err| err.change_context(DemoError::Worker))?;

    let mut eu_registry = ActionRegistry::new();
    eu_registry
        .register::<BillingInvoiceTask>()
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
    let schedule_outcome = client
        .create_schedule(CreateScheduleRequest {
            unique_name: String::from("daily-settlement"),
            cron: String::from("0 9 * * *"),
            timezone: String::from("UTC"),
            action_name: String::from("ledger_sync"),
            version: String::from("1.0.0"),
            data: PromisePayload::json(json!({ "source": "cron" })),
            metadata: BTreeMap::new(),
            promise_timeout_ms: 60_000,
            overlap_policy: OverlapPolicy::Skip,
            misfire_policy: MisfirePolicy::FireOnce,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: Some(String::from("ledger-sync-eu")),
            calendar: Some(HolidayCalendar::us_federal()),
            holiday_policy: HolidayPolicy::Skip,
        })
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let schedule = schedule_outcome.into_schedule();
    println!(
        "[1/7] Cron schedule '{}' next_run_at={:?} (skips 2026-01-01 holiday)",
        schedule.unique_name, schedule.next_run_at
    );

    // Advance the clock to 2026-01-02T09:00:00Z and tick the schedule.
    clock.advance_wall(Duration::from_millis(ONE_DAY_MS + ONE_HOUR_MS));
    let tick = client
        .tick_schedules()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[1/7] Schedule tick fired={} skipped={}",
        tick.fired_promise_ids.len(),
        tick.skipped_schedule_ids.len()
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
        .create_remote(
            "payments_charge",
            "1.0.0",
            PromisePayload::json(json!({ "mode": "retry_once" })),
        )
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
        .create_remote(
            "payments_charge",
            "1.0.0",
            PromisePayload::json(json!({ "mode": "permanent_error" })),
        )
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
        .create_remote(
            "ledger_sync",
            "1.0.0",
            PromisePayload::json(json!({ "cursor": 100 })),
        )
        .with_root_id("ledger-run-1")
        .with_ancestry_group_id("ledger-sync-eu")
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;

    let sync_2 = client
        .create_remote(
            "ledger_sync",
            "1.0.0",
            PromisePayload::json(json!({ "cursor": 200 })),
        )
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
        .create_remote(
            "orders_await_payment",
            "1.0.0",
            PromisePayload::json(json!({ "order_id": "ord-42" })),
        )
        .with_root_id("order-42-gate")
        .await_external_trigger()
        .schedule()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;

    let trigger_outcome = client
        .trigger_promise(TriggerPromiseRequest {
            target: TriggerTarget::ById(parked_handle.id()),
            trigger_payload: Some(PromisePayload::json(json!({ "receipt": "rcpt-999" }))),
            idempotency_key: Some(String::from("webhook-rcpt-999")),
        })
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let triggered_settled = parked_handle
        .wait()
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[4/7] External trigger outcome={:?} settled_result={:?}",
        trigger_outcome, triggered_settled.result
    );

    // 7. Read operational Dead-Letter Queue (DLQ) metrics and dead-letter records.
    let metrics = client
        .get_operational_metrics(OperationalMetricsQuery::default())
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    let dlq = client
        .list_dead_letters(DeadLetterQuery::default())
        .await
        .map_err(|err| err.change_context(DemoError::Client))?;
    println!(
        "[5/7] Operational metrics: rejected_failed={} dlq_items={}",
        metrics.rejected_failed,
        dlq.items.len()
    );

    // 8. Configure action routing, use unified create() with NamedAction, scope, and CAS doc.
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
        .with_document(sample_cas_document());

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

    let cas_attached = matches!(invoice_settled.document, PromiseDocument::Cas(_));
    println!(
        "[7/7] CAS document attached={} document_version={}",
        cas_attached, invoice_settled.document_version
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
