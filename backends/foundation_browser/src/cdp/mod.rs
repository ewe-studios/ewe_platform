//! # CDP client (spec-43 phase-1 §3)
//!
//! WHY: A thin typed layer over the JSON-RPC engine that speaks the slice of CDP
//! the driver needs — attach a page session, navigate, screenshot, and (added in
//! `locator`) query/inspect/input.
//!
//! WHAT: [`launch`] (flags), [`context`] (`BrowserContext` RAII & scoped helpers),
//! [`pool`] (single-occupancy Chromium pool), [`fetch`] (CDP `Fetch.enable`
//! interception), and the session attach helpers used by [`crate::browser`].
//!
//! HOW: Connect the engine to the browser endpoint, `Target.createTarget` +
//! `Target.attachToTarget {flatten:true}` to get a `sessionId`, then enable the
//! `Page`/`Runtime`/`DOM`/`CSS` domains on that session. All page commands carry
//! the `sessionId` (flatten mode multiplexes every session over the one socket).

pub(crate) mod backend;
pub mod context;
pub mod fetch;
pub mod launch;
pub mod pool;
#[cfg(target_os = "macos")]
pub mod supervised;

use serde_json::{json, Value};

use crate::cdp::context::BrowserContextId;
use crate::error::{BrowserError, Result};
use crate::jsonrpc::WireProtocol;

/// A newly created CDP target and its attached flattened session.
#[derive(Clone, Debug)]
pub(crate) struct AttachedTarget {
    pub(crate) target_id: String,
    pub(crate) session_id: String,
}

/// Create a fresh page target and attach a flattened session to it.
///
/// # Errors
/// Protocol errors from `Target.createTarget`/`attachToTarget`, or a malformed
/// response.
pub(crate) fn attach_page<P: WireProtocol>(proto: &P) -> Result<AttachedTarget> {
    attach_target(proto, json!({ "url": "about:blank" }))
}

/// Create a fresh page target inside an isolated `BrowserContext` and attach a flattened session.
///
/// # Errors
/// Protocol errors from `Target.createTarget`/`attachToTarget`, or a malformed
/// response.
pub(crate) fn attach_page_in_context<P: WireProtocol>(
    proto: &P,
    context_id: &BrowserContextId,
) -> Result<AttachedTarget> {
    attach_target(
        proto,
        json!({
            "url": "about:blank",
            "browserContextId": context_id.as_str(),
        }),
    )
}

pub(crate) fn attach_target<P: WireProtocol>(
    proto: &P,
    parameters: Value,
) -> Result<AttachedTarget> {
    let created = proto.call("Target.createTarget", parameters, None)?;
    let target_id = created
        .get("targetId")
        .and_then(Value::as_str)
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "Target.createTarget returned no targetId".into(),
        })?
        .to_string();

    let attached = proto.call(
        "Target.attachToTarget",
        json!({ "targetId": target_id, "flatten": true }),
        None,
    )?;
    let session_id = attached
        .get("sessionId")
        .and_then(Value::as_str)
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "Target.attachToTarget returned no sessionId".into(),
        })?
        .to_string();

    for domain in ["Page", "Runtime", "DOM", "CSS"] {
        proto.call(&format!("{domain}.enable"), json!({}), Some(&session_id))?;
    }
    Ok(AttachedTarget {
        target_id,
        session_id,
    })
}
