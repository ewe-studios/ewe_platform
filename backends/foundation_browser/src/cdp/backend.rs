//! CDP implementation of [`Backend`] (Chromium).
//!
//! Maps the operation set to `Page.*` / `Runtime.*` / `Input.*` over a flattened
//! target session (`sessionId` threaded through every call).

use std::{
    io,
    path::{Component, PathBuf},
    sync::Mutex,
    time::Duration,
};

use base64::Engine as _;
use foundation_context::Ctx;
use serde_json::{json, Value};

use crate::accessibility::{
    extract_dom_metadata, parse_cdp_ax_tree, parse_partial_ax_node,
    verify_dom_node_identity_stable, AccessibilityLimits, AccessibilityTree, AxStabilityConfig,
    PartialAxNode,
};
use crate::backend::Backend;
use crate::browser::{
    BrowserConsoleError, BrowserDialogEvent, BrowserRequest, BrowserScriptError, RequestRecording,
};
use crate::cdp::context::{grant_permissions_in_context, BrowserContextId};
use crate::cdp::fetch::{FetchConfig, NetworkInterceptor};
use crate::cdp::{attach_page, attach_page_in_context};
use crate::error::{BrowserError, Result};
use crate::geometry::Rect;
use crate::jsonrpc::{classify_timeout_or_hung_renderer, RpcEngine, WireProtocol};
use crate::overlay_scan::{OverlayConfig, OverlayFindingMarker, OverlayState, OVERLAY_JS};
use crate::pause::{pause, WaitConfig};
use crate::screenshots::{
    capture_with_stability_bracket, check_password_overlap, decode_png_dimensions, normalize_clip,
    LayoutSnapshot, PasswordFieldOverlap, ScreenshotCapture, ScreenshotLimits, ScreenshotMode,
};
use crate::snapshot_dom::{
    parse_snapshot_dom, ProbeHitTestResult, ProbeStylesheetResult, ProbeWordRectsResult,
    SnapshotDom, SnapshotDomLimits, NATIVES_STASH_JS, SNAPSHOT_PROBE_JS,
};

/// Configuration for automatic retry of `Runtime.evaluate` when page navigation
/// destroys the active JavaScript execution context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvalRetryConfig {
    /// Maximum number of retries on transient execution-context destruction. Default: 1.
    pub max_retries: u32,
    /// Clock wait interval between retries. Default: 50 ms.
    pub retry_delay: Duration,
}

impl Default for EvalRetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 1,
            retry_delay: Duration::from_millis(50),
        }
    }
}

impl EvalRetryConfig {
    /// Set the maximum retry count on transient context-destruction errors.
    #[must_use]
    pub const fn with_max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// Set the wait interval between retries.
    #[must_use]
    pub const fn with_retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }

    /// Return whether `err` represents a transient navigation context destruction.
    #[must_use]
    pub fn is_transient_context_error(err: &BrowserError) -> bool {
        let BrowserError::Protocol { message, .. } = err else {
            return false;
        };
        message.contains("Cannot find context with specified id")
            || message.contains("Execution context was destroyed")
            || message.contains("Inspected target navigated or closed")
    }

    /// Execute `op`, retrying up to `self.max_retries` on transient context destruction.
    ///
    /// # Errors
    /// Returns the first non-transient error or the final error after retries exhaust.
    pub fn run<T>(&self, ctx: &Ctx, mut op: impl FnMut() -> Result<T>) -> Result<T> {
        let wait = WaitConfig::default();
        let mut attempt: u32 = 0;
        loop {
            match op() {
                Ok(value) => return Ok(value),
                Err(err)
                    if attempt < self.max_retries && Self::is_transient_context_error(&err) =>
                {
                    attempt = attempt.saturating_add(1);
                    if !self.retry_delay.is_zero() {
                        pause(ctx, self.retry_delay, &wait);
                    }
                }
                Err(err) => return Err(err),
            }
        }
    }
}

/// A CDP page backend: a borrowed engine + the attached `targetId` and `sessionId`.
pub(crate) struct CdpBackend<'e> {
    engine: &'e RpcEngine,
    target_id: String,
    session: String,
    browser_context_id: Option<BrowserContextId>,
    ctx: &'e Ctx,
    navigate_timeout: Duration,
    eval_retry: EvalRetryConfig,
    drain_script_errors: Box<dyn Fn() -> Vec<BrowserScriptError> + 'e>,
    script_errors: Mutex<Vec<BrowserScriptError>>,
    drain_console_errors: Box<dyn Fn() -> Vec<BrowserConsoleError> + 'e>,
    console_errors: Mutex<Vec<BrowserConsoleError>>,
    drain_dialogs: Box<dyn Fn() -> Vec<BrowserDialogEvent> + 'e>,
    dialogs: Mutex<Vec<BrowserDialogEvent>>,
}

impl Drop for CdpBackend<'_> {
    fn drop(&mut self) {
        if self.engine.closed_reason().is_some() {
            return;
        }
        if let Err(error) = self.engine.call(
            "Target.closeTarget",
            json!({ "targetId": self.target_id }),
            None,
        ) {
            tracing::debug!(%error, target = %self.target_id, "Failed to close CDP target on CdpBackend drop");
        }
    }
}

impl<'e> CdpBackend<'e> {
    /// Create a fresh page target and attach a flattened session to it.
    ///
    /// `navigate_timeout` bounds the wait for the load event of each navigation.
    pub(crate) fn attach(
        engine: &'e RpcEngine,
        ctx: &'e Ctx,
        navigate_timeout: Duration,
    ) -> Result<Self> {
        let target = attach_page(engine)?;
        Self::for_session(
            engine,
            ctx,
            navigate_timeout,
            target.target_id,
            target.session_id,
            None,
        )
    }

    /// Create a fresh page target inside an isolated `BrowserContext` and attach a flattened session.
    pub(crate) fn attach_in_context(
        engine: &'e RpcEngine,
        ctx: &'e Ctx,
        navigate_timeout: Duration,
        context_id: BrowserContextId,
    ) -> Result<Self> {
        let target = attach_page_in_context(engine, &context_id)?;
        Self::for_session(
            engine,
            ctx,
            navigate_timeout,
            target.target_id,
            target.session_id,
            Some(context_id),
        )
    }

    pub(crate) fn for_session(
        engine: &'e RpcEngine,
        ctx: &'e Ctx,
        navigate_timeout: Duration,
        target_id: String,
        session: String,
        browser_context_id: Option<BrowserContextId>,
    ) -> Result<Self> {
        engine.call(
            "Page.setLifecycleEventsEnabled",
            json!({ "enabled": true }),
            Some(&session),
        )?;
        // Stash native browser built-ins before any page script runs.
        engine.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": NATIVES_STASH_JS }),
            Some(&session),
        )?;
        // Subscribe to runtime exceptions, console errors, and JS dialogs before navigation.
        let exception_sub = engine.subscribe_session("Runtime.exceptionThrown", &session);
        let log_sub = engine.subscribe_session("Log.entryAdded", &session);
        let console_sub = engine.subscribe_session("Runtime.consoleAPICalled", &session);
        let console_exc_sub = engine.subscribe_session("Runtime.exceptionThrown", &session);
        let dialog_sub = engine.subscribe_session("Page.javascriptDialogOpening", &session);
        let _ = engine.call("Log.enable", json!({}), Some(&session));
        let drain_script_errors: Box<dyn Fn() -> Vec<BrowserScriptError> + 'e> =
            Box::new(move || {
                let mut collected = Vec::new();
                for event in exception_sub.receiver.try_iter() {
                    if let Some(error) = parse_runtime_exception(&event) {
                        collected.push(error);
                    }
                }
                for event in log_sub.receiver.try_iter() {
                    if let Some(error) = parse_log_entry_error(&event) {
                        collected.push(error);
                    }
                }
                collected
            });
        let drain_console_errors: Box<dyn Fn() -> Vec<BrowserConsoleError> + 'e> =
            Box::new(move || {
                let mut collected = Vec::new();
                for event in console_sub.receiver.try_iter() {
                    if let Some(error) = parse_console_api_error(&event) {
                        collected.push(error);
                    }
                }
                for event in console_exc_sub.receiver.try_iter() {
                    if let Some(exc) = parse_runtime_exception(&event) {
                        collected.push(BrowserConsoleError {
                            level: "exception".to_owned(),
                            text: exc.message,
                            source_url: exc.source_url,
                            line: exc.line,
                        });
                    }
                }
                collected
            });
        let dialog_session = session.clone();
        let drain_dialogs: Box<dyn Fn() -> Vec<BrowserDialogEvent> + 'e> = Box::new(move || {
            let mut collected = Vec::new();
            for event in dialog_sub.receiver.try_iter() {
                if let Ok(dialog) =
                    handle_javascript_dialog_opening(engine, Some(&dialog_session), &event, true)
                {
                    collected.push(dialog);
                }
            }
            collected
        });
        Ok(Self {
            engine,
            target_id,
            session,
            browser_context_id,
            ctx,
            navigate_timeout,
            eval_retry: EvalRetryConfig::default(),
            drain_script_errors,
            script_errors: Mutex::new(Vec::new()),
            drain_console_errors,
            console_errors: Mutex::new(Vec::new()),
            drain_dialogs,
            dialogs: Mutex::new(Vec::new()),
        })
    }

    fn read_layout_snapshot(&self) -> Result<LayoutSnapshot> {
        let value = self.evaluate(
            r"(() => {
                const de = document.documentElement;
                const rev = (globalThis.__primalFrames && Number(globalThis.__primalFrames.count)) || 0;
                return {
                    scroll_x: window.scrollX || 0,
                    scroll_y: window.scrollY || 0,
                    doc_width: (de && de.scrollWidth) || window.innerWidth || 0,
                    doc_height: (de && de.scrollHeight) || window.innerHeight || 0,
                    viewport_width: window.innerWidth || 0,
                    viewport_height: window.innerHeight || 0,
                    frame_revision: rev
                };
            })()",
        )?;
        Ok(serde_json::from_value(value)?)
    }

    fn query_visible_password_fields(&self) -> Result<Vec<PasswordFieldOverlap>> {
        let val = self.evaluate(
            r"(() => {
                const out = [];
                for (const el of document.querySelectorAll('input[type=password]')) {
                    const r = el.getBoundingClientRect();
                    const s = getComputedStyle(el);
                    if (r.width <= 0 || r.height <= 0 || s.display === 'none' || s.visibility === 'hidden' || s.opacity === '0') continue;
                    let sel = 'input[type=password]';
                    if (el.id) sel = 'input#' + el.id;
                    else if (el.name) sel = 'input[name=' + el.name + ']';
                    out.push({ selector: sel, bounds: { x: r.x, y: r.y, width: r.width, height: r.height } });
                }
                return out;
            })()",
        )?;
        Ok(serde_json::from_value(val)?)
    }

    fn evaluate_once(&self, expression: &str) -> Result<Value> {
        let incoming_dialogs = (self.drain_dialogs)();
        if !incoming_dialogs.is_empty() {
            self.dialogs
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .extend(incoming_dialogs);
        }
        let res = match self.call(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
        ) {
            Ok(value) => value,
            Err(BrowserError::Timeout { after_ms, .. }) => {
                let silent_after = self.engine.page_silent_after();
                let probe = self.engine.call_with_timeout(
                    "Runtime.evaluate",
                    &json!({ "expression": "1", "returnByValue": true }),
                    Some(&self.session),
                    silent_after,
                );
                return Err(classify_timeout_or_hung_renderer(
                    "Runtime.evaluate",
                    &probe,
                    silent_after,
                    Duration::from_millis(after_ms),
                ));
            }
            Err(err) => return Err(err),
        };
        if let Some(details) = res.get("exceptionDetails") {
            return Err(BrowserError::Protocol {
                code: 0,
                message: details
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or("evaluate threw")
                    .to_string(),
            });
        }
        Ok(res
            .get("result")
            .and_then(|r| r.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    fn ensure_snapshot_probe(&self) -> Result<()> {
        self.evaluate(NATIVES_STASH_JS)?;
        self.evaluate(SNAPSHOT_PROBE_JS)?;
        Ok(())
    }

    fn ensure_overlay(&self) -> Result<()> {
        self.evaluate(NATIVES_STASH_JS)?;
        self.evaluate(OVERLAY_JS)?;
        Ok(())
    }

    fn call(&self, method: &str, params: Value) -> Result<Value> {
        self.engine.call(method, params, Some(&self.session))
    }

    fn device_scale_factor(&self) -> Result<f64> {
        let value = self.evaluate("window.devicePixelRatio || 1")?;
        let scale = value.as_f64().unwrap_or(1.0);
        if scale.is_finite() && scale > 0.0 {
            Ok(scale)
        } else {
            Ok(1.0)
        }
    }

    fn capture_cdp_png(
        &self,
        params: Value,
        limits: &ScreenshotLimits,
    ) -> Result<(Vec<u8>, u32, u32)> {
        let res = self.call("Page.captureScreenshot", params)?;
        let data =
            res.get("data")
                .and_then(Value::as_str)
                .ok_or_else(|| BrowserError::Protocol {
                    code: 0,
                    message: "Page.captureScreenshot returned no data".into(),
                })?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| BrowserError::Protocol {
                code: 0,
                message: format!("bad base64: {e}"),
            })?;
        let (width, height) = decode_png_dimensions(&bytes)?;
        limits.check_png(&bytes, width, height)?;
        Ok((bytes, width, height))
    }

    fn full_page_clip(&self, limits: &ScreenshotLimits) -> Result<Rect> {
        let metrics = self.call("Page.getLayoutMetrics", json!({}))?;
        let content = metrics
            .get("cssContentSize")
            .or_else(|| metrics.get("contentSize"));
        let viewport = metrics
            .get("cssLayoutViewport")
            .or_else(|| metrics.get("layoutViewport"));
        let content_w = content
            .and_then(|v| v.get("width"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let content_h = content
            .and_then(|v| v.get("height"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let viewport_w = viewport
            .and_then(|v| v.get("clientWidth"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let viewport_h = viewport
            .and_then(|v| v.get("clientHeight"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let width = content_w
            .max(viewport_w)
            .min(f64::from(limits.max_width))
            .ceil()
            .max(1.0);
        let height = content_h
            .max(viewport_h)
            .min(f64::from(limits.max_height))
            .ceil()
            .max(1.0);
        Ok(Rect {
            x: 0.0,
            y: 0.0,
            width,
            height,
        })
    }

    fn resolve_backend_node_id(&self, selector: &str) -> Result<Option<i64>> {
        if selector.trim().is_empty() {
            return Ok(None);
        }
        let doc = self.call("DOM.getDocument", json!({ "depth": 1, "pierce": true }))?;
        let Some(root_id) = doc
            .get("root")
            .and_then(|r| r.get("nodeId"))
            .and_then(Value::as_i64)
        else {
            return Ok(None);
        };
        let query = self.call(
            "DOM.querySelector",
            json!({ "nodeId": root_id, "selector": selector }),
        )?;
        let Some(node_id) = query
            .get("nodeId")
            .and_then(Value::as_i64)
            .filter(|id| *id > 0)
        else {
            return Ok(None);
        };
        let described = self.call(
            "DOM.describeNode",
            json!({ "nodeId": node_id, "depth": 0, "pierce": false }),
        )?;
        Ok(described
            .get("node")
            .and_then(|n| n.get("backendNodeId"))
            .and_then(Value::as_i64))
    }

    fn resolve_element_clip(&self, selector: &str) -> Result<Rect> {
        if selector.trim().is_empty() {
            return Err(BrowserError::SelectorNotFound(selector.to_owned()));
        }
        let doc = self.call("DOM.getDocument", json!({ "depth": 1, "pierce": true }))?;
        let root_id = doc
            .get("root")
            .and_then(|r| r.get("nodeId"))
            .and_then(Value::as_i64)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: "DOM.getDocument returned no root nodeId".into(),
            })?;
        let query = self.call(
            "DOM.querySelector",
            json!({ "nodeId": root_id, "selector": selector }),
        )?;
        let node_id = query
            .get("nodeId")
            .and_then(Value::as_i64)
            .filter(|id| *id > 0)
            .ok_or_else(|| BrowserError::SelectorNotFound(selector.to_owned()))?;
        let _ = self.call("DOM.scrollIntoViewIfNeeded", json!({ "nodeId": node_id }));
        let box_model = self.call("DOM.getBoxModel", json!({ "nodeId": node_id }))?;
        let rect = box_model
            .get("model")
            .and_then(|m| m.get("border").or_else(|| m.get("content")))
            .and_then(Rect::from_quad)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: format!("DOM.getBoxModel returned no valid quad for '{selector}'"),
            })?;
        normalize_clip(rect)
    }

    fn capture_clipped_screenshot(
        &self,
        mode: &ScreenshotMode,
        clip: Rect,
        limits: &ScreenshotLimits,
        device_scale_factor: f64,
    ) -> Result<ScreenshotCapture> {
        if clip.width > f64::from(limits.max_width) || clip.height > f64::from(limits.max_height) {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "clip {}x{} exceeds screenshot limits {}x{}",
                    clip.width, clip.height, limits.max_width, limits.max_height
                ),
            });
        }
        let (png_bytes, width, height) = self.capture_cdp_png(
            json!({
                "format": "png",
                "captureBeyondViewport": true,
                "clip": {
                    "x": clip.x,
                    "y": clip.y,
                    "width": clip.width,
                    "height": clip.height,
                    "scale": 1
                }
            }),
            limits,
        )?;
        Ok(ScreenshotCapture {
            mode: mode.clone(),
            png_bytes,
            width,
            height,
            device_scale_factor,
            clip: Some(clip),
            tile_count: 1,
        })
    }

    fn capture_stitched(
        &self,
        limits: &ScreenshotLimits,
        device_scale_factor: f64,
    ) -> Result<ScreenshotCapture> {
        let geom = self.evaluate(
            "[window.innerWidth || 1, window.innerHeight || 1, \
             document.documentElement.scrollWidth || window.innerWidth || 1, \
             document.documentElement.scrollHeight || window.innerHeight || 1, \
             window.scrollX || 0, window.scrollY || 0]",
        )?;
        let arr = geom.as_array().ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "failed to read page scroll geometry".into(),
        })?;
        let num = |idx: usize, fallback: f64| -> f64 {
            arr.get(idx)
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite())
                .unwrap_or(fallback)
        };
        let vw = num(0, 1.0).max(1.0);
        let vh = num(1, 1.0).max(1.0);
        let sw = num(2, vw).max(vw);
        let sh = num(3, vh).max(vh);
        let orig_x = num(4, 0.0);
        let orig_y = num(5, 0.0);

        let cap_w = sw.min(f64::from(limits.max_width)).ceil().max(1.0);
        let cap_h = sh.min(f64::from(limits.max_height)).ceil().max(1.0);

        let tile_result = (|| -> Result<u32> {
            let mut tile_count: u32 = 0;
            let mut y = 0.0;
            while y < cap_h && tile_count < limits.max_tile_count {
                let mut x = 0.0;
                while x < cap_w && tile_count < limits.max_tile_count {
                    let landed = self.evaluate(&format!(
                        "(() => {{ window.scrollTo({{ left: {x}, top: {y}, behavior: 'instant' }}); \
                         return [window.scrollX || 0, window.scrollY || 0]; }})()"
                    ))?;
                    let _ = self.capture_cdp_png(
                        json!({
                            "format": "png",
                            "captureBeyondViewport": false,
                            "optimizeForSpeed": true
                        }),
                        limits,
                    )?;
                    tile_count = tile_count.saturating_add(1);
                    let landed_x = landed
                        .as_array()
                        .and_then(|a| a.first())
                        .and_then(Value::as_f64)
                        .unwrap_or(x);
                    let next_x = x + vw;
                    if next_x >= cap_w || (x > 0.0 && landed_x <= x - vw + 1.0) {
                        break;
                    }
                    x = next_x;
                }
                let landed_y = self.evaluate("window.scrollY || 0")?.as_f64().unwrap_or(y);
                let next_y = y + vh;
                if next_y >= cap_h || (y > 0.0 && landed_y <= y - vh + 1.0) {
                    break;
                }
                y = next_y;
            }
            Ok(tile_count.max(1))
        })();

        let restore_result = self.evaluate(&format!(
            "window.scrollTo({{ left: {orig_x}, top: {orig_y}, behavior: 'instant' }})"
        ));
        let tile_count = tile_result?;
        restore_result?;

        let clip = Rect {
            x: 0.0,
            y: 0.0,
            width: cap_w,
            height: cap_h,
        };
        let (png_bytes, width, height) = self.capture_cdp_png(
            json!({
                "format": "png",
                "captureBeyondViewport": true,
                "clip": {
                    "x": clip.x,
                    "y": clip.y,
                    "width": clip.width,
                    "height": clip.height,
                    "scale": 1
                }
            }),
            limits,
        )?;
        Ok(ScreenshotCapture {
            mode: ScreenshotMode::Stitched,
            png_bytes,
            width,
            height,
            device_scale_factor,
            clip: Some(clip),
            tile_count,
        })
    }
}

impl Backend for CdpBackend<'_> {
    fn set_viewport(&self, width: u32, height: u32) -> Result<()> {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false }),
        )?;
        Ok(())
    }

    fn observe_accessibility(&self, limits: &AccessibilityLimits) -> Result<AccessibilityTree> {
        self.call("Accessibility.enable", json!({}))?;
        let depth = i32::try_from(limits.max_depth.saturating_add(1)).unwrap_or(i32::MAX);
        let ax_response = self.call("Accessibility.getFullAXTree", json!({ "depth": depth }))?;
        let dom_metadata = self
            .call("DOM.getDocument", json!({ "depth": -1, "pierce": true }))
            .map_or_default(|doc| extract_dom_metadata(&doc));
        let mut tree = parse_cdp_ax_tree(&ax_response, &dom_metadata, limits)?;
        for node in &mut tree.nodes {
            if node.state.hidden || node.bounds.is_some() {
                continue;
            }
            let Some(backend_id) = node.backend_dom_node_id else {
                continue;
            };
            if !dom_metadata.contains_key(&backend_id) {
                continue;
            }
            if let Ok(box_res) =
                self.call("DOM.getBoxModel", json!({ "backendNodeId": backend_id }))
            {
                node.bounds = box_res
                    .get("model")
                    .and_then(|m| m.get("border").or_else(|| m.get("content")))
                    .and_then(Rect::from_quad);
            }
        }
        Ok(tree)
    }

    fn observe_partial_ax_node(
        &self,
        selector: &str,
        config: AxStabilityConfig,
    ) -> Result<PartialAxNode> {
        self.call("Accessibility.enable", json!({}))?;
        let max_attempts = config.max_stability_retries.saturating_add(1);
        let mut last_err: Option<BrowserError> = None;

        for _ in 0..max_attempts {
            let before_id = self
                .resolve_backend_node_id(selector)?
                .ok_or_else(|| BrowserError::SelectorNotFound(selector.to_owned()))?;
            let response = self.call(
                "Accessibility.getPartialAXTree",
                json!({ "backendNodeId": before_id, "fetchRelatives": false }),
            )?;
            let is_connected = self
                .evaluate(&format!(
                    "(() => {{ const el = document.querySelector({sel}); return Boolean(el && el.isConnected); }})()",
                    sel = json!(selector)
                ))?
                .as_bool()
                .unwrap_or(false);
            let after_id = self.resolve_backend_node_id(selector)?;
            match verify_dom_node_identity_stable(before_id, after_id, is_connected) {
                Ok(()) => return parse_partial_ax_node(&response, before_id),
                Err(err) => last_err = Some(err),
            }
        }

        Err(last_err.unwrap_or_else(|| BrowserError::SelectorNotFound(selector.to_owned())))
    }

    fn check_renderer_alive(&self, op: &str) -> Result<()> {
        let silent_after = self.engine.page_silent_after();
        let probe = self.engine.call_with_timeout(
            "Runtime.evaluate",
            &json!({ "expression": "1", "returnByValue": true }),
            Some(&self.session),
            silent_after,
        );
        match probe {
            Ok(_) => Ok(()),
            Err(BrowserError::Timeout { .. }) => Err(BrowserError::HungRenderer {
                op: op.to_owned(),
                silent_for_ms: u64::try_from(silent_after.as_millis()).unwrap_or(u64::MAX),
            }),
            Err(err) => Err(err),
        }
    }

    fn capture_snapshot_dom(&self, limits: &SnapshotDomLimits) -> Result<SnapshotDom> {
        limits.validate()?;
        self.ensure_snapshot_probe()?;
        let options = json!({
            "maxElements": limits.max_elements,
            "maxBytes": limits.max_bytes,
            "maxShadowDepth": limits.max_shadow_depth,
        });
        let raw_value = self.evaluate(&format!("window.__eweSnapshot.captureJson({options})"))?;
        let raw_json = raw_value.as_str().ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "window.__eweSnapshot.captureJson did not return a JSON string".into(),
        })?;
        parse_snapshot_dom(raw_json, limits)
    }

    fn probe_hit_test(&self, x: f64, y: f64) -> Result<ProbeHitTestResult> {
        if !x.is_finite() || !y.is_finite() {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "probe_hit_test coordinates must be finite numbers".into(),
            });
        }
        self.ensure_snapshot_probe()?;
        let value = self.evaluate(&format!("window.__eweProbe.hitTest({x}, {y})"))?;
        Ok(serde_json::from_value(value)?)
    }

    fn probe_linked_stylesheets(&self) -> Result<ProbeStylesheetResult> {
        self.ensure_snapshot_probe()?;
        let value = self.evaluate("window.__eweProbe.linkedStylesheetText()")?;
        Ok(serde_json::from_value(value)?)
    }

    fn probe_last_word_rects(&self, element_id: u32) -> Result<ProbeWordRectsResult> {
        self.ensure_snapshot_probe()?;
        let value = self.evaluate(&format!("window.__eweProbe.lastWordRects({element_id})"))?;
        Ok(serde_json::from_value(value)?)
    }

    fn set_overlay(
        &self,
        markers: &[OverlayFindingMarker],
        config: &OverlayConfig,
    ) -> Result<OverlayState> {
        config.validate()?;
        self.ensure_overlay()?;
        let markers_json = serde_json::to_string(markers)?;
        let config_json = serde_json::to_string(config)?;
        let value = self.evaluate(&format!(
            "window.__eweOverlay.render({markers_json}, {config_json})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    fn clear_overlay(&self) -> Result<OverlayState> {
        self.ensure_overlay()?;
        let value = self.evaluate("window.__eweOverlay.remove()")?;
        Ok(serde_json::from_value(value)?)
    }

    fn add_init_script(&self, script: &str) -> Result<()> {
        self.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": script }),
        )?;
        Ok(())
    }

    fn record_requests(&self) -> Result<RequestRecording<'_>> {
        #[derive(serde::Deserialize)]
        struct RequestEvent {
            request: BrowserRequest,
        }

        let events = self
            .engine
            .subscribe_session("Network.requestWillBeSent", &self.session);
        self.call("Network.enable", json!({}))?;
        Ok(RequestRecording::new(move || {
            self.evaluate("void 0")?;
            events
                .receiver
                .try_iter()
                .map(|event| {
                    let event: RequestEvent = serde_json::from_value(event)?;
                    Ok(event.request)
                })
                .collect()
        }))
    }

    fn script_errors(&self) -> Result<Vec<BrowserScriptError>> {
        // Round-trip through the page runtime so pending CDP events arrive first.
        let _ = self.evaluate("void 0");
        let incoming = (self.drain_script_errors)();
        let mut stored = self
            .script_errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        stored.extend(incoming);
        Ok(stored.clone())
    }

    fn console_errors(&self) -> Result<Vec<BrowserConsoleError>> {
        let _ = self.evaluate("void 0");
        let incoming = (self.drain_console_errors)();
        let mut stored = self
            .console_errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        stored.extend(incoming);
        Ok(stored.clone())
    }

    fn clear_console_errors(&self) -> Result<()> {
        let _ = (self.drain_console_errors)();
        self.console_errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        Ok(())
    }

    fn dialogs(&self) -> Result<Vec<BrowserDialogEvent>> {
        let incoming = (self.drain_dialogs)();
        let mut stored = self
            .dialogs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        stored.extend(incoming);
        Ok(stored.clone())
    }

    fn clear_dialogs(&self) -> Result<()> {
        let _ = (self.drain_dialogs)();
        self.dialogs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        Ok(())
    }

    fn navigate(&self, url: &str) -> Result<()> {
        // Clear errors from the previous document before starting the new navigation.
        let _ = (self.drain_script_errors)();
        self.script_errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        // Chromium can send the load event before it answers the command.
        let events = self
            .engine
            .subscribe_session("Page.lifecycleEvent", &self.session);
        let result = self.call("Page.navigate", json!({ "url": url }))?;
        if let Some(error) = result.get("errorText").and_then(Value::as_str) {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("Page.navigate {url}: {error}"),
            });
        }
        if result.get("isDownload").and_then(Value::as_bool) == Some(true) {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("Page.navigate {url} started a download"),
            });
        }
        let frame = result
            .get("frameId")
            .and_then(Value::as_str)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: "Page.navigate returned no frameId".into(),
            })?;
        let Some(loader) = result.get("loaderId").and_then(Value::as_str) else {
            // Same-document navigation keeps the current loader.
            return Ok(());
        };

        let clock = self.ctx.clock();
        let started = clock.now();
        loop {
            let remaining = self
                .navigate_timeout
                .saturating_sub(clock.now().saturating_duration_since(started));
            if let Ok(event) = events.receiver.recv_timeout(remaining) {
                if event.get("name").and_then(Value::as_str) == Some("load")
                    && event.get("frameId").and_then(Value::as_str) == Some(frame)
                    && event.get("loaderId").and_then(Value::as_str) == Some(loader)
                {
                    return Ok(());
                }
                if !remaining.is_zero() {
                    continue;
                }
            }
            if let Some(reason) = self.engine.closed_reason() {
                return Err(BrowserError::ConnectionLost { reason });
            }
            return Err(BrowserError::Timeout {
                op: format!("load {url}"),
                after_ms: u64::try_from(self.navigate_timeout.as_millis()).unwrap_or(u64::MAX),
            });
        }
    }

    fn evaluate(&self, expression: &str) -> Result<Value> {
        self.eval_retry
            .run(self.ctx, || self.evaluate_once(expression))
    }

    fn activate(&self) -> Result<()> {
        self.call("Page.bringToFront", json!({}))?;
        Ok(())
    }

    fn screenshot_png(&self) -> Result<Vec<u8>> {
        let limits = ScreenshotLimits::default();
        let wait_cfg = WaitConfig::default();
        capture_with_stability_bracket(
            &limits,
            || self.read_layout_snapshot(),
            || {
                let res = self.call("Page.captureScreenshot", json!({ "format": "png" }))?;
                let data = res.get("data").and_then(Value::as_str).ok_or_else(|| {
                    BrowserError::Protocol {
                        code: 0,
                        message: "captureScreenshot returned no data".into(),
                    }
                })?;
                base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .map_err(|e| BrowserError::Protocol {
                        code: 0,
                        message: format!("bad base64: {e}"),
                    })
            },
            |delay| pause(self.ctx, delay, &wait_cfg),
        )
    }

    fn capture_screenshot_mode(
        &self,
        mode: &ScreenshotMode,
        limits: &ScreenshotLimits,
    ) -> Result<ScreenshotCapture> {
        limits.validate()?;
        if limits.check_passwords {
            let fields = self.query_visible_password_fields()?;
            let clip_hint = match mode {
                ScreenshotMode::Clip(rect) => Some(normalize_clip(*rect)?),
                ScreenshotMode::Element { selector } => Some(self.resolve_element_clip(selector)?),
                ScreenshotMode::Viewport | ScreenshotMode::FullPage | ScreenshotMode::Stitched => {
                    None
                }
            };
            check_password_overlap(clip_hint, &fields)?;
        }
        let device_scale_factor = self.device_scale_factor()?;
        let wait_cfg = WaitConfig::default();

        capture_with_stability_bracket(
            limits,
            || self.read_layout_snapshot(),
            || match mode {
                ScreenshotMode::Viewport => {
                    let (png_bytes, width, height) = self.capture_cdp_png(
                        json!({
                            "format": "png",
                            "captureBeyondViewport": false
                        }),
                        limits,
                    )?;
                    Ok(ScreenshotCapture {
                        mode: mode.clone(),
                        png_bytes,
                        width,
                        height,
                        device_scale_factor,
                        clip: None,
                        tile_count: 1,
                    })
                }
                ScreenshotMode::Clip(rect) => {
                    let clip = normalize_clip(*rect)?;
                    self.capture_clipped_screenshot(mode, clip, limits, device_scale_factor)
                }
                ScreenshotMode::FullPage => {
                    let clip = self.full_page_clip(limits)?;
                    self.capture_clipped_screenshot(mode, clip, limits, device_scale_factor)
                }
                ScreenshotMode::Stitched => self.capture_stitched(limits, device_scale_factor),
                ScreenshotMode::Element { selector } => {
                    let clip = self.resolve_element_clip(selector)?;
                    self.capture_clipped_screenshot(mode, clip, limits, device_scale_factor)
                }
            },
            |delay| pause(self.ctx, delay, &wait_cfg),
        )
    }

    fn click_at(&self, x: f64, y: f64) -> Result<()> {
        for kind in ["mousePressed", "mouseReleased"] {
            self.call(
                "Input.dispatchMouseEvent",
                json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": 1 }),
            )?;
        }
        Ok(())
    }

    fn mouse_down_at(&self, x: f64, y: f64) -> Result<()> {
        self.call(
            "Input.dispatchMouseEvent",
            json!({
                "type": "mousePressed",
                "x": x,
                "y": y,
                "button": "left",
                "buttons": 1,
                "clickCount": 1,
            }),
        )?;
        Ok(())
    }

    fn mouse_move_at(&self, x: f64, y: f64, buttons: u32) -> Result<()> {
        let button = if buttons & 1 != 0 { "left" } else { "none" };
        self.call(
            "Input.dispatchMouseEvent",
            json!({
                "type": "mouseMoved",
                "x": x,
                "y": y,
                "button": button,
                "buttons": buttons,
            }),
        )?;
        Ok(())
    }

    fn mouse_up_at(&self, x: f64, y: f64) -> Result<()> {
        self.call(
            "Input.dispatchMouseEvent",
            json!({
                "type": "mouseReleased",
                "x": x,
                "y": y,
                "button": "left",
                "buttons": 0,
                "clickCount": 1,
            }),
        )?;
        Ok(())
    }

    fn mouse_wheel_at(&self, x: f64, y: f64, delta_x: f64, delta_y: f64) -> Result<()> {
        self.call(
            "Input.dispatchMouseEvent",
            json!({
                "type": "mouseWheel",
                "x": x,
                "y": y,
                "deltaX": delta_x,
                "deltaY": delta_y,
            }),
        )?;
        Ok(())
    }

    fn hover_at(&self, x: f64, y: f64) -> Result<()> {
        self.call(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseMoved", "x": x, "y": y }),
        )?;
        Ok(())
    }

    fn type_text(&self, text: &str) -> Result<()> {
        self.call("Input.insertText", json!({ "text": text }))?;
        Ok(())
    }

    fn press_key(&self, key: &str) -> Result<()> {
        let (code, vk) = cdp_key(key);
        let base = json!({ "key": key, "code": code, "windowsVirtualKeyCode": vk });
        let mut down = base.clone();
        down["type"] = json!("keyDown");
        if key == "Enter" {
            down["text"] = json!("\r");
            down["unmodifiedText"] = json!("\r");
        } else if key.chars().count() == 1 {
            down["text"] = json!(key);
        }
        self.call("Input.dispatchKeyEvent", down)?;
        let mut up = base;
        up["type"] = json!("keyUp");
        self.call("Input.dispatchKeyEvent", up)?;
        Ok(())
    }

    fn choose_files(
        &self,
        paths: &[PathBuf],
        timeout: Duration,
        open: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        let files = paths
            .iter()
            .map(|path| {
                path.to_str()
                    .filter(|_| {
                        path.is_absolute()
                            && !path.components().any(|part| part == Component::ParentDir)
                    })
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "Use an absolute UTF-8 path without parent components",
                        )
                    })
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let events = self
            .engine
            .subscribe_session("Page.fileChooserOpened", &self.session);
        self.call(
            "Page.setInterceptFileChooserDialog",
            json!({ "enabled": true }),
        )?;

        let selected = (|| {
            open()?;
            let chooser = events.receiver.recv_timeout(timeout).map_err(|_| {
                if let Some(reason) = self.engine.closed_reason() {
                    return BrowserError::ConnectionLost { reason };
                }
                BrowserError::Timeout {
                    op: "open file chooser".into(),
                    after_ms: timeout.as_millis().try_into().unwrap_or(u64::MAX),
                }
            })?;
            let node = chooser
                .get("backendNodeId")
                .and_then(Value::as_u64)
                .ok_or_else(|| BrowserError::Protocol {
                    code: 0,
                    message: "The chooser did not open from a file input".into(),
                })?;
            self.call(
                "DOM.setFileInputFiles",
                json!({ "backendNodeId": node, "files": files }),
            )?;
            Ok(())
        })();
        let reset = self.call(
            "Page.setInterceptFileChooserDialog",
            json!({ "enabled": false }),
        );
        selected.and(reset.map(|_| ()))
    }

    fn grant_permissions(&self, origin: Option<&str>, permissions: &[&str]) -> Result<()> {
        if let Some(context_id) = &self.browser_context_id {
            return grant_permissions_in_context(self.engine, context_id, origin, permissions);
        }
        let mut params = json!({ "permissions": permissions });
        if let Some(origin) = origin {
            params["origin"] = json!(origin);
        }
        self.engine.call("Browser.grantPermissions", params, None)?;
        Ok(())
    }

    fn intercept_network(&self, config: &FetchConfig) -> Result<NetworkInterceptor<'_>> {
        NetworkInterceptor::enable_session(self.engine, &self.session, config)
    }
}

/// Parse one CDP `Runtime.consoleAPICalled` event when its type is `"error"`.
#[must_use]
pub fn parse_console_api_error(event: &Value) -> Option<BrowserConsoleError> {
    let level = event.get("type").and_then(Value::as_str)?;
    if !level.eq_ignore_ascii_case("error") {
        return None;
    }
    let parts: Vec<String> = event
        .get("args")
        .and_then(Value::as_array)
        .map_or_default(|args| {
            args.iter()
                .filter_map(|arg| {
                    arg.get("value")
                        .and_then(|v| {
                            v.as_str()
                                .map(ToOwned::to_owned)
                                .or_else(|| Some(v.to_string()))
                        })
                        .or_else(|| {
                            arg.get("description")
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                })
                .collect()
        });
    let text = parts.join(" ").trim().to_owned();
    if text.is_empty() {
        return None;
    }
    let top_frame = event
        .get("stackTrace")
        .and_then(|trace| trace.get("callFrames"))
        .and_then(Value::as_array)
        .and_then(|frames| frames.first());
    let source_url = top_frame
        .and_then(|frame| frame.get("url"))
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .map(ToOwned::to_owned);
    let line = top_frame
        .and_then(|frame| frame.get("lineNumber"))
        .and_then(Value::as_u64)
        .and_then(|num| u32::try_from(num).ok())
        .map(|num| num.saturating_add(1));
    Some(BrowserConsoleError {
        level: "error".to_owned(),
        text,
        source_url,
        line,
    })
}

/// Parse one CDP `Page.javascriptDialogOpening` event payload.
#[must_use]
pub fn parse_javascript_dialog_event(event: &Value) -> Option<BrowserDialogEvent> {
    let dialog_type = event.get("type").and_then(Value::as_str)?.to_owned();
    let message = event
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let url = event
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let default_prompt = event
        .get("defaultPrompt")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Some(BrowserDialogEvent {
        dialog_type,
        message,
        url,
        default_prompt,
    })
}

/// Parse a `Page.javascriptDialogOpening` event and auto-dismiss it via `Page.handleJavaScriptDialog`.
///
/// # Errors
/// Returns a protocol error if the event is malformed or CDP rejects dismissal.
pub fn handle_javascript_dialog_opening<P: WireProtocol>(
    proto: &P,
    session: Option<&str>,
    event: &Value,
    accept: bool,
) -> Result<BrowserDialogEvent> {
    let parsed = parse_javascript_dialog_event(event).ok_or_else(|| BrowserError::Protocol {
        code: 0,
        message: "Page.javascriptDialogOpening missing dialog type".into(),
    })?;
    proto.call(
        "Page.handleJavaScriptDialog",
        json!({ "accept": accept }),
        session,
    )?;
    Ok(parsed)
}

/// Parse one Chrome `DevTools` Protocol (CDP) `Runtime.exceptionThrown` event payload.
fn parse_runtime_exception(event: &Value) -> Option<BrowserScriptError> {
    let details = event.get("exceptionDetails")?;
    let exception = details.get("exception");
    let description_line = exception
        .and_then(|value| value.get("description"))
        .and_then(Value::as_str)
        .and_then(|text| text.lines().map(str::trim).find(|line| !line.is_empty()));
    let exception_value = exception
        .and_then(|value| value.get("value"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let detail_text = details
        .get("text")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty());

    let message = description_line
        .or(exception_value)
        .or(detail_text)?
        .to_owned();

    let top_frame = details
        .get("stackTrace")
        .and_then(|trace| trace.get("callFrames"))
        .and_then(Value::as_array)
        .and_then(|frames| frames.first());

    let source_url = details
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .or_else(|| {
            top_frame
                .and_then(|frame| frame.get("url"))
                .and_then(Value::as_str)
                .filter(|url| !url.trim().is_empty())
        })
        .map(ToOwned::to_owned);

    let line = details
        .get("lineNumber")
        .and_then(Value::as_u64)
        .or_else(|| {
            top_frame
                .and_then(|frame| frame.get("lineNumber"))
                .and_then(Value::as_u64)
        })
        .and_then(|num| u32::try_from(num).ok())
        .map(|num| num.saturating_add(1));

    let column = details
        .get("columnNumber")
        .and_then(Value::as_u64)
        .or_else(|| {
            top_frame
                .and_then(|frame| frame.get("columnNumber"))
                .and_then(Value::as_u64)
        })
        .and_then(|num| u32::try_from(num).ok())
        .map(|num| num.saturating_add(1));

    Some(BrowserScriptError {
        message,
        source_url,
        line,
        column,
    })
}

/// Parse one Chrome `DevTools` Protocol (CDP) `Log.entryAdded` JavaScript error entry.
fn parse_log_entry_error(event: &Value) -> Option<BrowserScriptError> {
    let entry = event.get("entry")?;
    let level = entry.get("level").and_then(Value::as_str)?;
    let source = entry.get("source").and_then(Value::as_str)?;
    if !level.eq_ignore_ascii_case("error") || !source.eq_ignore_ascii_case("javascript") {
        return None;
    }
    let message = entry
        .get("text")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())?
        .to_owned();
    let source_url = entry
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .map(ToOwned::to_owned);
    let line = entry
        .get("lineNumber")
        .and_then(Value::as_u64)
        .and_then(|num| u32::try_from(num).ok())
        .map(|num| num.saturating_add(1));

    Some(BrowserScriptError {
        message,
        source_url,
        line,
        column: None,
    })
}

/// CDP `code` + `windowsVirtualKeyCode` for common keys (component-test set).
fn cdp_key(key: &str) -> (&'static str, i64) {
    match key {
        "Enter" => ("Enter", 13),
        "Tab" => ("Tab", 9),
        "Escape" => ("Escape", 27),
        " " => ("Space", 32),
        "ArrowUp" => ("ArrowUp", 38),
        "ArrowDown" => ("ArrowDown", 40),
        "ArrowLeft" => ("ArrowLeft", 37),
        "ArrowRight" => ("ArrowRight", 39),
        "Home" => ("Home", 36),
        "End" => ("End", 35),
        "Backspace" => ("Backspace", 8),
        _ => ("", 0),
    }
}
