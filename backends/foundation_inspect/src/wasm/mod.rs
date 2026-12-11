//! Evaluate snapshots through the Foundation WebAssembly memory arena.

use foundation_wasm::internal_api::with_global_allocations;
use serde::{Deserialize, Serialize};

use crate::shared::{evaluate, RuleSettings, Snapshot};

/// One request from the JavaScript host.
#[derive(Debug, Deserialize, Serialize)]
pub struct EvaluationRequest {
    pub rule: String,
    pub snapshot: Snapshot,
    #[serde(default)]
    pub settings: RuleSettings,
}

/// Evaluate one JSON request and write its result to the caller's response allocation.
///
/// The host owns both allocation identifiers and releases them after this call.
/// The status is zero for success, one for invalid memory, and two for invalid JSON.
#[no_mangle]
pub extern "C" fn foundation_inspect_evaluate(request: u64, response: u64) -> u32 {
    let Ok((request, response)) = with_global_allocations(|arena| {
        Ok::<_, foundation_wasm::MemoryAllocationError>((
            arena.get(request.into())?,
            arena.get(response.into())?,
        ))
    }) else {
        return 1;
    };

    let Some(request) =
        request.into_with(|bytes| serde_json::from_slice::<EvaluationRequest>(bytes))
    else {
        return 1;
    };
    let Ok(request) = request else {
        return 2;
    };

    let result = evaluate(&request.rule, &request.snapshot, &request.settings);
    match response.into_with(|bytes| {
        bytes.clear();
        serde_json::to_writer(bytes, &result)
    }) {
        Some(Ok(())) => 0,
        Some(Err(_)) => 2,
        None => 1,
    }
}
