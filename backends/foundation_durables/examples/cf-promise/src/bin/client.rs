//! Native client binary for a remote Cloudflare Worker durable promise server.
//!
//! Run with:
//! `cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml --bin client -- --url https://your-worker.workers.dev --order-id order-100`

#![cfg(not(target_family = "wasm"))]

use clap::Parser;
use foundation_compact::crypto::Ed25519ActorSigner;
use foundation_core::durable::promises::shared::{AuditEventQuery, ClientError, PromisePayload};
use foundation_core::valtron::valtron;
use foundation_durables::promises::{PromiseClientBuilder, PromiseClientProtocol};
use foundation_errstacks::ErrorTrace;

#[derive(Parser)]
struct Args {
    #[arg(long, env = "CF_PROMISE_URL")]
    url: String,
    #[arg(long, default_value = "order-100")]
    order_id: String,
}

async fn run(args: Args) -> Result<(), ErrorTrace<ClientError>> {
    let client =
        PromiseClientBuilder::new(args.url, Ed25519ActorSigner::from_name("cf-promise-client"))
            .with_protocol(PromiseClientProtocol::Http1)
            .build();
    let settled = client
        .create_remote(
            "process_order",
            "1.0.0",
            PromisePayload::text(&args.order_id),
        )
        .with_root_id(&args.order_id)
        .schedule()
        .await?
        .wait()
        .await?;
    let audit = client
        .list_audit_events(AuditEventQuery::default().for_root_scope(&args.order_id))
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

#[valtron]
async fn main() {
    let args = Args::parse();
    if let Err(err) = run(args).await {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}
