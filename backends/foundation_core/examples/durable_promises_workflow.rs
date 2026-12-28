//! End-to-end durable promises workflow example.
//!
//! Run with:
//!
//! ```sh
//! cargo run -p foundation_core --features valtron --example durable_promises_workflow
//! ```
//!
//! Demonstrates:
//! - `#[valtron::durable_task]` handlers for a parent workflow and a remote child task
//! - `DurableTaskClient`, `LocalStoreTransport`, and `MemoryPromiseStore`
//! - `DurableWorker::builder(...).with_valtron_executor().build()`
//! - A local memoized child step (`ctx.create(...).execute()`)
//! - A remote child task (`ctx.task::<T>(...).schedule()` and `ChildHandle::wait()`)
//! - A detached audit child (`.detached()`)
//! - An attached `PromiseDocument` (`ctx.update_document(...)`)

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_context::Ctx;
use foundation_core::durable;
use foundation_core::durable::promises::shared::{
    ActionFuture, ActionRegistry, ClientConfig, DocumentMetadata, DurableAction, DurableTaskClient,
    DurableWorker, LocalStoreTransport, MemoryPromiseStore, PromiseConfig, PromiseDocument,
    PromisePayload, PromiseTransport, TaskContext, WorkerConfig,
};
use foundation_core::valtron::{self, execute, valtron, StreamIteratorExt};

// -----------------------------------------------------------------------------
// Example cryptographic signer and verifier (BLAKE3 keyed MAC for local demo)
// -----------------------------------------------------------------------------

#[derive(Clone)]
struct DemoSigner {
    public_key: ActorPublicKey,
    secret_key: [u8; 32],
}

impl DemoSigner {
    fn from_name(name: &str) -> Self {
        let secret_key = Blake3Hasher::hash_bytes(format!("demo-secret::{name}").as_bytes());
        let public_bytes = Blake3Hasher::hash_bytes(format!("demo-public::{name}").as_bytes());
        Self {
            public_key: ActorPublicKey::new(public_bytes.to_vec()),
            secret_key,
        }
    }

    fn mac(secret_key: [u8; 32], message: &[u8]) -> [u8; 32] {
        let mut combined = Vec::with_capacity(32 + message.len());
        combined.extend_from_slice(&secret_key);
        combined.extend_from_slice(message);
        Blake3Hasher::hash_bytes(&combined)
    }
}

impl ActorSigner for DemoSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError> {
        let mac = Self::mac(self.secret_key, message);
        Ok(RequestSignature::new(mac.to_vec()))
    }
}

#[derive(Default)]
struct DemoVerifier {
    keys: Mutex<BTreeMap<Vec<u8>, [u8; 32]>>,
}

impl DemoVerifier {
    fn register(&self, signer: &DemoSigner) {
        let mut guard = self.keys.lock().expect("verifier lock poisoned");
        guard.insert(signer.public_key().as_bytes().to_vec(), signer.secret_key);
    }
}

impl SignatureVerifier for DemoVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        let secret_key = {
            let guard = self.keys.lock().expect("verifier lock poisoned");
            *guard
                .get(public_key.as_bytes())
                .ok_or(SigningError::InvalidKey)?
        };
        let expected = DemoSigner::mac(secret_key, message);
        if signature.as_bytes() == expected {
            Ok(())
        } else {
            Err(SigningError::InvalidSignature)
        }
    }
}

/// Yields once to let scheduled Valtron tasks advance on the current executor.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn format_key_prefix(key: &ActorPublicKey) -> String {
    let bytes = key.as_bytes();
    let mut hex = String::with_capacity(16);
    for byte in bytes.iter().take(8) {
        use std::fmt::Write as _;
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

// -----------------------------------------------------------------------------
// Local memoized child action and durable tasks
// -----------------------------------------------------------------------------

/// Local memoized action that validates an order before payment.
struct ValidateOrder;

impl DurableAction for ValidateOrder {
    fn action_name(&self) -> &'static str {
        "validate_order"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(async move {
            let order = payload_text(&payload);
            Ok(PromisePayload::text(format!("validated({order})")))
        })
    }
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
        .create(ValidateOrder, payload.clone())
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
    let payment_handle = ctx
        .task::<charge_payment>(payload)
        .with_child_id("payment")
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("payment schedule failed: {err}")))?;
    let payment = payment_handle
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

#[valtron]
async fn main() {
    let ctx = Ctx::host();
    let requester = DemoSigner::from_name("checkout-client");
    let parent_worker_signer = DemoSigner::from_name("order-worker-1");
    let child_worker_signer = DemoSigner::from_name("payment-worker-2");

    let verifier = Arc::new(DemoVerifier::default());
    verifier.register(&requester);
    verifier.register(&parent_worker_signer);
    verifier.register(&child_worker_signer);

    let store = Arc::new(MemoryPromiseStore::new(
        &ctx,
        verifier,
        PromiseConfig::default(),
    ));
    let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&store)));

    let client = DurableTaskClient::new(
        Arc::clone(&transport),
        Arc::new(requester),
        ctx.fork(),
        ClientConfig::default(),
    );

    let mut registry = ActionRegistry::new();
    registry
        .register::<process_order>()
        .expect("register process_order");
    registry
        .register::<charge_payment>()
        .expect("register charge_payment");

    let worker_transport: Arc<dyn PromiseTransport> = transport;
    let parent_worker = DurableWorker::builder(
        Arc::clone(&worker_transport),
        Arc::new(parent_worker_signer),
        ctx.fork(),
        registry.clone(),
    )
    .with_config(WorkerConfig::default())
    .with_valtron_executor()
    .build();

    let child_worker = DurableWorker::builder(
        worker_transport,
        Arc::new(child_worker_signer),
        ctx.fork(),
        registry,
    )
    .with_config(WorkerConfig::default())
    .with_valtron_executor()
    .build();

    // Schedule the root order workflow.
    let root_handle = client
        .task::<process_order>(PromisePayload::text("order-100"))
        .with_root_id("order-100")
        .schedule()
        .await
        .expect("schedule order-100");

    // Start the parent worker task on the Valtron executor.
    let parent_stream = execute(parent_worker.task_for(root_handle.id()), None)
        .expect("schedule parent worker on Valtron");
    let parent_ready = parent_stream.into_ready_future();

    // Wait for the parent to schedule its remote payment child, then execute it on worker 2.
    let payment_child = loop {
        if let Some(found) = client
            .get_by_name("order-100.payment")
            .await
            .expect("lookup payment child")
        {
            break found;
        }
        YieldOnce(false).await;
    };
    let settled_payment = child_worker
        .execute(payment_child.id)
        .await
        .expect("execute remote payment child");
    assert_eq!(settled_payment.unique_name, "order-100.payment");

    // Await final parent settlement.
    let (settled_parent, _rest) = parent_ready
        .await
        .expect("parent Valtron stream produced a result");
    let settled_parent = settled_parent.expect("parent workflow settled cleanly");

    let settled_by_display = settled_parent
        .settled_by
        .as_ref()
        .map_or_else(|| String::from("none"), format_key_prefix);

    println!("=== Durable Promise Workflow Summary ===");
    println!("unique_name:        {}", settled_parent.unique_name);
    println!("status:             {:?}", settled_parent.status);
    println!(
        "requester_identity: {}",
        format_key_prefix(&settled_parent.requester_identity)
    );
    println!("settled_by:         {settled_by_display}");
    println!("document_version:   {}", settled_parent.document_version);
    println!("result:             {:?}", settled_parent.result);
}
