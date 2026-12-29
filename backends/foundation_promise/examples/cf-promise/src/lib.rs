//! Thin Cloudflare Worker example for durable promises and tasks.
//!
//! This crate declares only the application's `#[valtron::durable_task]` handlers, registers them
//! in [`ActionRegistry`], and delegates Durable Object and edge routing logic to
//! `foundation_promise::worker`.

use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_core::durable::promises::shared::{
    ActionRegistry, DocumentMetadata, PromiseDocument, PromisePayload, TaskContext,
};
use foundation_core::valtron::{self as valtron_rt, initialize_pool, PoolGuard};
use foundation_promise::{
    PromiseEdgeRouter, PromiseServerDo as GenericPromiseServerDo,
    PromiseWorkerDo as GenericPromiseWorkerDo,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;
use worker::{durable_object, DurableObject, Env, Request, Response, State};

const DEFAULT_SIGNING_SECRET: &str = "cf-promise-example-secret-v1";

static POOL: OnceLock<PoolGuard> = OnceLock::new();

fn ensure_pool() {
    POOL.get_or_init(|| initialize_pool(42, None));
}

fn signing_secret(env: &Env) -> String {
    env.var("PROMISE_SIGNING_SECRET")
        .map(|val| val.to_string())
        .unwrap_or_else(|_| String::from(DEFAULT_SIGNING_SECRET))
}

struct ExampleSigner {
    public_key: ActorPublicKey,
    secret_key: [u8; 32],
}

impl ExampleSigner {
    fn new(shared_secret: &str, actor_id: &str) -> Self {
        let public_key = ActorPublicKey::new(actor_id.as_bytes().to_vec());
        let secret_key =
            Blake3Hasher::hash_bytes(format!("cf-promise:{shared_secret}:{actor_id}").as_bytes());
        Self {
            public_key,
            secret_key,
        }
    }

    fn mac(secret_key: &[u8; 32], message: &[u8]) -> [u8; 32] {
        let mut combined = Vec::with_capacity(32 + message.len());
        combined.extend_from_slice(secret_key);
        combined.extend_from_slice(message);
        Blake3Hasher::hash_bytes(&combined)
    }
}

impl ActorSigner for ExampleSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError> {
        Ok(RequestSignature::new(
            Self::mac(&self.secret_key, message).to_vec(),
        ))
    }
}

/// Verifies any actor signed with the deployment's shared secret and its actor identifier.
struct ExampleVerifier {
    shared_secret: String,
}

impl SignatureVerifier for ExampleVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        let actor_id = std::str::from_utf8(public_key.as_bytes())
            .map_err(|_| SigningError::InvalidSignature)?;
        let expected_signer = ExampleSigner::new(&self.shared_secret, actor_id);
        let expected = ExampleSigner::mac(&expected_signer.secret_key, message);
        if signature.as_bytes() == expected.as_slice() {
            Ok(())
        } else {
            Err(SigningError::InvalidSignature)
        }
    }
}

fn payload_text(payload: &PromisePayload) -> &str {
    match payload {
        PromisePayload::Text { value, .. } => value.as_str(),
        _ => "unknown",
    }
}

/// Local child step that checks inventory for an order.
#[valtron_rt::durable_task(name = "validate_inventory", version = "1.0.0")]
async fn validate_inventory(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order_id = payload_text(&payload);
    Ok(PromisePayload::text(format!("inventory_ok:{order_id}")))
}

/// Remote child task that charges payment for an order.
#[valtron_rt::durable_task(name = "charge_payment", version = "1.0.0")]
async fn charge_payment(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order_id = payload_text(&payload);
    Ok(PromisePayload::text(format!("charged:{order_id}")))
}

/// Parent workflow that runs inventory validation, charges payment, and attaches a receipt.
#[valtron_rt::durable_task(name = "process_order", version = "1.0.0")]
async fn process_order(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order_id = payload_text(&payload).to_owned();

    let inv_handle = ctx
        .task::<validate_inventory>(PromisePayload::text(order_id.clone()))
        .with_child_id("validate_inventory")
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("inventory_schedule_err:{err}")))?;
    let inv_settled = inv_handle
        .wait()
        .await
        .map_err(|err| PromisePayload::text(format!("inventory_wait_err:{err}")))?;
    let inv_result = inv_settled
        .result
        .as_ref()
        .map_or("missing", payload_text)
        .to_owned();

    let pay_handle = ctx
        .task::<charge_payment>(PromisePayload::text(order_id.clone()))
        .with_child_id("charge_payment")
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("payment_schedule_err:{err}")))?;
    let pay_settled = pay_handle
        .wait()
        .await
        .map_err(|err| PromisePayload::text(format!("payment_wait_err:{err}")))?;
    let pay_result = pay_settled
        .result
        .as_ref()
        .map_or("missing", payload_text)
        .to_owned();

    let receipt = json!({
        "order_id": order_id,
        "inventory": inv_result,
        "payment": pay_result,
        "status": "completed",
    });
    let blob = serde_json::to_vec(&receipt).unwrap_or_default();
    let mut attributes = BTreeMap::new();
    attributes.insert(String::from("order_id"), order_id.clone());
    let doc = PromiseDocument::Inline {
        metadata: DocumentMetadata {
            content_type: String::from("application/json"),
            byte_length: u64::try_from(blob.len()).unwrap_or(0),
            content_hash: None,
            storage_uri: None,
            attributes,
        },
        blob,
    };
    ctx.update_document(doc)
        .await
        .map_err(|err| PromisePayload::text(format!("document_err:{err}")))?;

    Ok(PromisePayload::text(format!(
        "order_settled:{order_id}({inv_result},{pay_result})"
    )))
}

fn action_registry() -> ActionRegistry {
    let mut registry = ActionRegistry::new();
    let _ = registry.register::<process_order>();
    let _ = registry.register::<validate_inventory>();
    let _ = registry.register::<charge_payment>();
    registry
}

/// Authoritative promise server Durable Object delegating to [`GenericPromiseServerDo`].
#[durable_object]
pub struct PromiseServerDo {
    inner: GenericPromiseServerDo,
}

impl DurableObject for PromiseServerDo {
    fn new(state: State, env: Env) -> Self {
        ensure_pool();
        let verifier = Arc::new(ExampleVerifier {
            shared_secret: signing_secret(&env),
        });
        let ctx = foundation_core::env::host();
        Self {
            inner: GenericPromiseServerDo::new(state, env, ctx, verifier),
        }
    }

    async fn fetch(&self, req: Request) -> worker::Result<Response> {
        self.inner.fetch(req).await
    }
}

/// Worker pool Durable Object delegating to [`GenericPromiseWorkerDo`].
#[durable_object]
pub struct PromiseWorkerDo {
    inner: GenericPromiseWorkerDo,
}

impl DurableObject for PromiseWorkerDo {
    fn new(state: State, env: Env) -> Self {
        ensure_pool();
        let worker_id = state
            .id()
            .name()
            .unwrap_or_else(|| String::from("worker-default"));
        let signer = Arc::new(ExampleSigner::new(&signing_secret(&env), &worker_id));
        let ctx = foundation_core::env::host();
        Self {
            inner: GenericPromiseWorkerDo::new(
                state,
                env,
                ctx,
                worker_id,
                signer,
                action_registry(),
            ),
        }
    }

    async fn fetch(&self, req: Request) -> worker::Result<Response> {
        self.inner.fetch(req).await
    }

    async fn alarm(&self) -> worker::Result<Response> {
        self.inner.alarm().await
    }
}

/// Public Cloudflare Worker entry point delegating to [`PromiseEdgeRouter`].
///
/// # Errors
///
/// Returns a JavaScript error value when Durable Object dispatch fails.
#[wasm_bindgen]
pub async fn fetch(req: web_sys::Request, env: JsValue) -> Result<web_sys::Response, JsValue> {
    console_error_panic_hook::set_once();
    ensure_pool();
    let env = env.unchecked_ref::<Env>().clone();
    let response = PromiseEdgeRouter::new()
        .fetch(&env, Request::from(req))
        .await
        .map_err(|err| JsValue::from_str(&format!("{err:?}")))?;
    Ok(web_sys::Response::from(response))
}
