//! Native client binary for a remote Cloudflare Worker durable promise server.
//!
//! Run the default order workflow:
//! `cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml --bin client -- --url https://your-worker.workers.dev --order-id order-100`
//!
//! Run showcase subcommands for Stories 8 through 16:
//! - `schedule`: Create a holiday-aware cron schedule (`HolidayCalendar::us_federal()`).
//! - `ancestry`: Create chained `ancestry_group_id` promises and inspect `AncestrySnapshot`.
//! - `trigger`: Create an `await_external_trigger` task and wake it with `trigger_promise`.
//! - `metrics`: Query operational Dead-Letter Queue (DLQ) metrics and dead-letter records.
//! - `cas`: Attach a `PromiseDocument::Cas(CasDocumentRef)` document to a promise.

#![cfg(not(target_family = "wasm"))]

use std::collections::BTreeMap;

use clap::{Parser, Subcommand};
use foundation_compact::crypto::{Blake3Hasher, Ed25519ActorSigner};
use foundation_core::durable::promises::shared::{
    AuditEventQuery, CasDigest, CasDocumentRef, ClientError, CreateScheduleRequest,
    DeadLetterQuery, DurableTaskClient, HolidayCalendar, HolidayPolicy, MisfirePolicy,
    OperationalMetricsQuery, OverlapPolicy, PromiseDocument, PromisePayload, TriggerPromiseRequest,
    TriggerTarget,
};
use foundation_core::valtron::valtron;
use foundation_durables::promises::{
    PromiseClientBuilder, PromiseClientProtocol, RemotePromiseTransport,
};
use foundation_errstacks::ErrorTrace;

#[derive(Parser)]
#[command(about = "Native client for the Cloudflare Worker durable promise example")]
struct Args {
    /// Base URL of the deployed Cloudflare Worker promise server.
    #[arg(long, env = "CF_PROMISE_URL")]
    url: String,

    /// Order identifier used by the default order workflow.
    #[arg(long, default_value = "order-100")]
    order_id: String,

    /// Optional showcase subcommand for Stories 8 through 16 features.
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the multi-worker `process_order` workflow and print audit events.
    Order {
        /// Root order identifier.
        #[arg(long, default_value = "order-100")]
        order_id: String,
    },
    /// Create a recurring cron schedule that skips United States federal holidays.
    Schedule {
        /// Unique schedule name.
        #[arg(long, default_value = "daily-order-sync")]
        name: String,
        /// Five-field cron expression.
        #[arg(long, default_value = "0 9 * * *")]
        cron: String,
        /// Internet Assigned Numbers Authority (IANA) timezone name.
        #[arg(long, default_value = "UTC")]
        timezone: String,
        /// Optional ancestry group identifier for fired promises.
        #[arg(long, default_value = "orders-daily-ancestry")]
        ancestry_group: String,
    },
    /// Create two chained promises in one ancestry group and inspect `AncestrySnapshot`.
    Ancestry {
        /// Ancestry group identifier shared by both promises.
        #[arg(long, default_value = "order-ancestry-group")]
        group_id: String,
        /// Prefix for the two root promise identifiers.
        #[arg(long, default_value = "ancestry-order")]
        prefix: String,
    },
    /// Create an external-trigger task and wake it with `trigger_promise`.
    Trigger {
        /// Root identifier for the trigger-gated promise.
        #[arg(long, default_value = "order-trigger-100")]
        root_id: String,
        /// Trigger payload delivered by `trigger_promise`.
        #[arg(long, default_value = "webhook-approved")]
        trigger_payload: String,
        /// Idempotency key for the external trigger request.
        #[arg(long, default_value = "trigger-key-100")]
        idempotency_key: String,
    },
    /// Query operational Dead-Letter Queue (DLQ) metrics and list dead-letter entries.
    Metrics {
        /// Maximum number of dead-letter records to display.
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Attach a Content-Addressed Storage (CAS) document reference to a promise.
    Cas {
        /// Root identifier for the promise carrying the CAS attachment.
        #[arg(long, default_value = "order-cas-100")]
        root_id: String,
        /// Content type recorded in `CasDocumentRef`.
        #[arg(long, default_value = "application/pdf")]
        content_type: String,
    },
}

type Client = DurableTaskClient<RemotePromiseTransport>;

async fn run_order(client: &Client, order_id: &str) -> Result<(), ErrorTrace<ClientError>> {
    let settled = client
        .create_remote("process_order", "1.0.0", PromisePayload::text(order_id))
        .with_root_id(order_id)
        .schedule()
        .await?
        .wait()
        .await?;
    let audit = client
        .list_audit_events(AuditEventQuery::default().for_root_scope(order_id))
        .await?;

    println!(
        "settled: unique_name={} status={:?} requester_identity={} settled_by={} document_version={} result={:?}",
        settled.unique_name,
        settled.status,
        settled.requester_identity,
        settled
            .settled_by
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string),
        settled.document_version,
        settled.result,
    );
    for event in &audit.events {
        println!(
            "audit: seq={} event_type={} to_status={} actor_identity={}",
            event.seq,
            event.event_type.as_str(),
            event.to_status,
            event
                .actor_identity
                .as_ref()
                .map_or_else(|| String::from("system"), ToString::to_string),
        );
    }
    Ok(())
}

async fn run_schedule(
    client: &Client,
    name: String,
    cron: String,
    timezone: String,
    ancestry_group: String,
) -> Result<(), ErrorTrace<ClientError>> {
    let outcome = client
        .create_schedule(CreateScheduleRequest {
            unique_name: name,
            cron,
            timezone,
            action_name: String::from("validate_inventory"),
            version: String::from("1.0.0"),
            data: PromisePayload::text("scheduled-order"),
            metadata: BTreeMap::new(),
            promise_timeout_ms: 60_000,
            overlap_policy: OverlapPolicy::Skip,
            misfire_policy: MisfirePolicy::FireOnce,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: Some(ancestry_group),
            calendar: Some(HolidayCalendar::us_federal()),
            holiday_policy: HolidayPolicy::Skip,
        })
        .await?;
    let schedule = outcome.into_schedule();
    println!(
        "schedule: id={} unique_name={} cron='{}' timezone={} holiday_policy={:?} next_run_at={:?}",
        schedule.id,
        schedule.unique_name,
        schedule.cron,
        schedule.timezone,
        schedule.holiday_policy,
        schedule.next_run_at,
    );
    Ok(())
}

async fn run_ancestry(
    client: &Client,
    group_id: &str,
    prefix: &str,
) -> Result<(), ErrorTrace<ClientError>> {
    let first_root = format!("{prefix}-1");
    let second_root = format!("{prefix}-2");

    let first = client
        .create_remote(
            "validate_inventory",
            "1.0.0",
            PromisePayload::text(&first_root),
        )
        .with_root_id(&first_root)
        .with_ancestry_group_id(group_id)
        .schedule()
        .await?
        .wait()
        .await?;

    let second = client
        .create_remote(
            "validate_inventory",
            "1.0.0",
            PromisePayload::text(&second_root),
        )
        .with_root_id(&second_root)
        .with_ancestry_group_id(group_id)
        .schedule()
        .await?
        .wait()
        .await?;

    let snapshot = client.get_ancestry_latest(group_id).await?;
    let latest_diverged =
        snapshot.latest.as_ref().map(|p| p.id) != snapshot.latest_resolved.as_ref().map(|p| p.id);
    println!(
        "ancestry: group={} first={} second={} latest={:?} latest_resolved={:?} latest_diverged={}",
        group_id,
        first.unique_name,
        second.unique_name,
        snapshot.latest.as_ref().map(|p| p.unique_name.as_str()),
        snapshot
            .latest_resolved
            .as_ref()
            .map(|p| p.unique_name.as_str()),
        latest_diverged,
    );
    Ok(())
}

async fn run_trigger(
    client: &Client,
    root_id: &str,
    trigger_payload: &str,
    idempotency_key: String,
) -> Result<(), ErrorTrace<ClientError>> {
    let handle = client
        .create_remote("validate_inventory", "1.0.0", PromisePayload::text(root_id))
        .with_root_id(root_id)
        .await_external_trigger()
        .schedule()
        .await?;
    println!("awaiting_trigger: promise_id={}", handle.id());

    let trigger_outcome = client
        .trigger_promise(TriggerPromiseRequest {
            target: TriggerTarget::ById(handle.id()),
            trigger_payload: Some(PromisePayload::text(trigger_payload)),
            idempotency_key: Some(idempotency_key),
        })
        .await?;
    let settled = handle.wait().await?;
    println!(
        "triggered: outcome={:?} unique_name={} status={:?} result={:?}",
        trigger_outcome, settled.unique_name, settled.status, settled.result,
    );
    Ok(())
}

async fn run_metrics(client: &Client, limit: usize) -> Result<(), ErrorTrace<ClientError>> {
    let metrics = client
        .get_operational_metrics(OperationalMetricsQuery::default())
        .await?;
    let dlq = client
        .list_dead_letters(DeadLetterQuery {
            limit,
            ..DeadLetterQuery::default()
        })
        .await?;

    println!(
        "metrics: pending={} resolved={} rejected_failed={} rejected_cancelled={} rejected_timeout={} dlq_count={}",
        metrics.pending,
        metrics.resolved,
        metrics.rejected_failed,
        metrics.rejected_cancelled,
        metrics.rejected_timeout,
        dlq.items.len(),
    );
    for item in &dlq.items {
        println!(
            "dead_letter: promise_id={} unique_name={} action={} status={:?}",
            item.id, item.unique_name, item.action_name, item.status,
        );
    }
    Ok(())
}

async fn run_cas(
    client: &Client,
    root_id: &str,
    content_type: String,
) -> Result<(), ErrorTrace<ClientError>> {
    let mut attributes = BTreeMap::new();
    attributes.insert(String::from("codec"), String::from("fastcdc"));
    let cas_ref = CasDocumentRef {
        manifest_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(
            format!("manifest:{root_id}").as_bytes(),
        )),
        content_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(
            format!("payload:{root_id}").as_bytes(),
        )),
        total_bytes: 65_536,
        chunk_count: 2,
        content_type,
        namespace: Some(String::from("cf-promise-demo")),
        attributes,
    };

    let settled = client
        .create_remote("validate_inventory", "1.0.0", PromisePayload::text(root_id))
        .with_root_id(root_id)
        .with_document(PromiseDocument::Cas(cas_ref))
        .schedule()
        .await?
        .wait()
        .await?;

    match &settled.document {
        PromiseDocument::Cas(attached) => {
            println!(
                "cas: unique_name={} status={:?} document_version={} content_digest={} total_bytes={} chunks={}",
                settled.unique_name,
                settled.status,
                settled.document_version,
                attached.content_digest.to_hex(),
                attached.total_bytes,
                attached.chunk_count,
            );
        }
        other => {
            println!(
                "cas: unique_name={} status={:?} unexpected_document={:?}",
                settled.unique_name, settled.status, other,
            );
        }
    }
    Ok(())
}

async fn run(args: Args) -> Result<(), ErrorTrace<ClientError>> {
    let client =
        PromiseClientBuilder::new(args.url, Ed25519ActorSigner::from_name("cf-promise-client"))
            .with_protocol(PromiseClientProtocol::Http1)
            .build();

    match args.command {
        None => run_order(&client, &args.order_id).await,
        Some(Command::Order { order_id }) => run_order(&client, &order_id).await,
        Some(Command::Schedule {
            name,
            cron,
            timezone,
            ancestry_group,
        }) => run_schedule(&client, name, cron, timezone, ancestry_group).await,
        Some(Command::Ancestry { group_id, prefix }) => {
            run_ancestry(&client, &group_id, &prefix).await
        }
        Some(Command::Trigger {
            root_id,
            trigger_payload,
            idempotency_key,
        }) => run_trigger(&client, &root_id, &trigger_payload, idempotency_key).await,
        Some(Command::Metrics { limit }) => run_metrics(&client, limit).await,
        Some(Command::Cas {
            root_id,
            content_type,
        }) => run_cas(&client, &root_id, content_type).await,
    }
}

#[valtron]
async fn main() {
    let args = Args::parse();
    if let Err(err) = Box::pin(run(args)).await {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}
