//! Use the same typed messages in the client and the dedicated worker.

use crate::DataValue;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Request {
    Open,
    Execute(String, Vec<DataValue>),
    Batch(String),
    Transaction(Vec<(String, Vec<DataValue>)>),
    Query(String, Vec<DataValue>),
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Options {
    pub name: Option<String>,
    pub capacity: usize,
    pub max_batch_len: usize,
    pub idle_ms: u32,
    pub lock_ms: u32,
    pub startup_ms: u32,
}

// Preserve all signed integers across the browser message channel.
pub(super) fn encode(value: &impl Serialize) -> Result<JsValue, serde_wasm_bindgen::Error> {
    value.serialize(
        &serde_wasm_bindgen::Serializer::new().serialize_large_number_types_as_bigints(true),
    )
}
