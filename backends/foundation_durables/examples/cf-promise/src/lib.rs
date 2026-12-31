//! Thin Cloudflare Worker example for durable promises and tasks.
//!
//! This crate declares the application `#[valtron::durable_task]` handlers, registers them
//! in [`ActionRegistry`], and delegates Durable Object and edge routing logic to
//! `foundation_durables`.

#![cfg(target_family = "wasm")]

mod durable;

pub use durable::{PromiseServerDo, PromiseWorkerDo};

use foundation_core::durable::promises::shared::{
    ActionRegistry, DocumentMetadata, PromiseDocument, PromisePayload, TaskContext,
};
use foundation_core::valtron::{self, initialize_pool, PoolGuard};
use foundation_durables::promises::PromiseEdgeRouter;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use wasm_bindgen::prelude::*;
use worker::{Env, Request};

static POOL: OnceLock<PoolGuard> = OnceLock::new();

pub(crate) fn ensure_pool() {
    POOL.get_or_init(|| initialize_pool(42, None));
}

fn payload_text(payload: &PromisePayload) -> &str {
    match payload {
        PromisePayload::Text { value, .. } => value.as_str(),
        _ => "unknown",
    }
}

/// Local child step that checks inventory for an order.
#[valtron::durable_task(name = "validate_inventory", version = "1.0.0")]
async fn validate_inventory(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order_id = payload_text(&payload);
    Ok(PromisePayload::text(format!("inventory_ok:{order_id}")))
}

/// Remote child task that charges payment for an order.
#[valtron::durable_task(name = "charge_payment", version = "1.0.0")]
async fn charge_payment(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let order_id = payload_text(&payload);
    Ok(PromisePayload::text(format!("charged:{order_id}")))
}

/// Parent workflow that runs inventory validation, charges payment, and attaches a receipt.
#[valtron::durable_task(name = "process_order", version = "1.0.0")]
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

pub(crate) fn action_registry() -> ActionRegistry {
    let mut registry = ActionRegistry::new();
    let _ = registry.register::<process_order>();
    let _ = registry.register::<validate_inventory>();
    let _ = registry.register::<charge_payment>();
    registry
}

/// Public Cloudflare Worker entry point that delegates to [`PromiseEdgeRouter`].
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
        .with_workers(3)
        .fetch(&env, Request::from(req))
        .await
        .map_err(|err| JsValue::from_str(&format!("{err:?}")))?;
    Ok(web_sys::Response::from(response))
}
