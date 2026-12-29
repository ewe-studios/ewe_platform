//! End-to-end durable promises workflow example.
//!
//! Run with:
//!
//! ```sh
//! cargo run -p foundation_core --features valtron --example durable_promises_workflow
//! ```
//!
//! Demonstrates:
//! - `#[valtron::durable_task]` handlers for local and remote tasks
//! - `Ed25519ActorSigner` and `Ed25519SignatureVerifier`
//! - `DurableWorker::start()` background execution on Valtron
//! - `DurableTaskClient` scheduling and awaiting settlement without calling workers directly

use std::collections::BTreeMap;
use std::result::Result;
use std::sync::Arc;

use derive_more::{Debug, Display, Error};
use foundation_compact::crypto::{ActorPublicKey, Ed25519ActorSigner, Ed25519SignatureVerifier};
use foundation_context::Ctx;
use foundation_core::durable;
use foundation_core::durable::promises::shared::{
    ActionRegistry, ClientConfig, DocumentMetadata, DurableTaskClient, DurableWorker,
    LocalStoreTransport, MemoryPromiseStore, PromiseConfig, PromiseDocument, PromisePayload,
    PromiseTransport, TaskContext, WorkerConfig,
};
use foundation_core::valtron::{self, valtron};
use foundation_errstacks::ErrorTrace;

#[derive(Debug, Display, Error)]
enum WorkflowError {
    #[display("worker failed")]
    Worker,
    #[display("client failed")]
    Client,
}

type WorkflowResult<T> = Result<T, ErrorTrace<WorkflowError>>;

fn format_key_prefix(key: &ActorPublicKey) -> String {
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(16);
    for byte in key.as_bytes().iter().take(8) {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    format!("{hex}...")
}

fn payload_text(payload: &PromisePayload) -> &str {
    match payload {
        PromisePayload::Text { value, .. } => value.as_str(),
        _ => "empty",
    }
}

/// Local memoized child task that validates an order before payment.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "validate_order", version = "1.0.0")]
async fn validate_order(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order = payload_text(&payload);
    Ok(PromisePayload::text(format!("validated({order})")))
}

/// Remote child task that charges payment for an order.
#[allow(clippy::unused_async)]
#[valtron::durable_task(name = "charge_payment", version = "1.0.0")]
async fn charge_payment(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order = payload_text(&payload);
    Ok(PromisePayload::text(format!("charged({order})")))
}

/// Parent workflow task that coordinates local, remote, and detached child steps.
#[valtron::durable_task(name = "process_order", version = "1.0.0")]
async fn process_order(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    // 1. Run a local memoized child step.
    let validation = ctx
        .task::<validate_order>(payload.clone())
        .with_child_id("validate")
        .execute()
        .await
        .map_err(|err| PromisePayload::text(format!("validate failed: {err}")))?;
    let validated_text = validation.result.as_ref().map_or("none", payload_text);

    // 2. Schedule a detached audit child that does not block parent settlement.
    let _audit = ctx
        .create_remote("record_audit", "1.0.0", payload.clone())
        .with_child_id("audit")
        .detached()
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("audit schedule failed: {err}")))?;

    // 3. Schedule a remote payment child task and wait for its result.
    let payment = ctx
        .task::<charge_payment>(payload)
        .with_child_id("payment")
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("payment schedule failed: {err}")))?
        .wait()
        .await
        .map_err(|err| PromisePayload::text(format!("payment wait failed: {err}")))?;
    let payment_text = payment.result.as_ref().map_or("none", payload_text);

    // 4. Attach a receipt document to the parent promise.
    let receipt_body =
        format!("{{\"validation\":\"{validated_text}\",\"payment\":\"{payment_text}\"}}")
            .into_bytes();
    let receipt_doc = PromiseDocument::Inline {
        metadata: DocumentMetadata {
            content_type: "application/json".to_owned(),
            byte_length: u64::try_from(receipt_body.len()).unwrap_or(u64::MAX),
            content_hash: None,
            storage_uri: None,
            attributes: BTreeMap::new(),
        },
        blob: receipt_body,
    };
    let _ = ctx
        .update_document(receipt_doc)
        .await
        .map_err(|err| PromisePayload::text(format!("document update failed: {err}")))?;

    Ok(PromisePayload::text(format!(
        "completed:{validated_text}+{payment_text}"
    )))
}

async fn run() -> WorkflowResult<()> {
    let ctx = Ctx::host();
    let requester = Arc::new(Ed25519ActorSigner::from_seed([1_u8; 32]));
    let order_worker_signer = Arc::new(Ed25519ActorSigner::from_seed([2_u8; 32]));
    let payment_worker_signer = Arc::new(Ed25519ActorSigner::from_seed([3_u8; 32]));
    let verifier = Arc::new(Ed25519SignatureVerifier::new());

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

    let mut order_registry = ActionRegistry::new();
    order_registry
        .register::<process_order>()
        .map_err(|err| err.change_context(WorkflowError::Worker))?;

    let mut payment_registry = ActionRegistry::new();
    payment_registry
        .register::<charge_payment>()
        .map_err(|err| err.change_context(WorkflowError::Worker))?;

    let worker_transport: Arc<dyn PromiseTransport> = transport;
    let order_worker = DurableWorker::builder(
        Arc::clone(&worker_transport),
        order_worker_signer,
        ctx.fork(),
        order_registry,
    )
    .with_config(WorkerConfig::default())
    .build()
    .start()
    .map_err(|err| err.change_context(WorkflowError::Worker))?;

    let payment_worker = DurableWorker::builder(
        worker_transport,
        payment_worker_signer,
        ctx.fork(),
        payment_registry,
    )
    .with_config(WorkerConfig::default())
    .build()
    .start()
    .map_err(|err| err.change_context(WorkflowError::Worker))?;

    let settled = client
        .task::<process_order>(PromisePayload::text("order-100"))
        .with_root_id("order-100")
        .schedule()
        .await
        .map_err(|err| err.change_context(WorkflowError::Client))?
        .wait()
        .await
        .map_err(|err| err.change_context(WorkflowError::Client))?;

    order_worker.stop();
    payment_worker.stop();

    let settled_by_display = settled
        .settled_by
        .as_ref()
        .map_or_else(|| String::from("none"), format_key_prefix);

    println!("=== Durable Promise Workflow Summary ===");
    println!("unique_name:        {}", settled.unique_name);
    println!("status:             {:?}", settled.status);
    println!(
        "requester_identity: {}",
        format_key_prefix(&settled.requester_identity)
    );
    println!("settled_by:         {settled_by_display}");
    println!("document_version:   {}", settled.document_version);
    println!("result:             {:?}", settled.result);
    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}
