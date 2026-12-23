//! CDP implementation of [`Backend`] (Chromium).
//!
//! Maps the operation set to `Page.*` / `Runtime.*` / `Input.*` over a flattened
//! target session (`sessionId` threaded through every call).

use std::{
    io,
    path::{Component, PathBuf},
    time::Duration,
};

use base64::Engine as _;
use foundation_context::Ctx;
use serde_json::{json, Value};

use crate::accessibility::{
    extract_dom_metadata, parse_cdp_ax_tree, AccessibilityLimits, AccessibilityTree,
};
use crate::backend::Backend;
use crate::browser::{BrowserRequest, RequestRecording};
use crate::cdp::attach_page;
use crate::error::{BrowserError, Result};
use crate::geometry::Rect;
use crate::jsonrpc::{RpcEngine, WireProtocol};
use crate::overlay_scan::{OverlayConfig, OverlayFindingMarker, OverlayState, OVERLAY_JS};
use crate::snapshot_dom::{
    parse_snapshot_dom, ProbeHitTestResult, ProbeStylesheetResult, ProbeWordRectsResult,
    SnapshotDom, SnapshotDomLimits, NATIVES_STASH_JS, SNAPSHOT_PROBE_JS,
};

/// A CDP page backend: a borrowed engine + the attached `sessionId`.
pub(crate) struct CdpBackend<'e> {
    engine: &'e RpcEngine,
    session: String,
    ctx: &'e Ctx,
    navigate_timeout: Duration,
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
        Self::for_session(engine, ctx, navigate_timeout, attach_page(engine)?)
    }

    pub(crate) fn for_session(
        engine: &'e RpcEngine,
        ctx: &'e Ctx,
        navigate_timeout: Duration,
        session: String,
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
        Ok(Self {
            engine,
            session,
            ctx,
            navigate_timeout,
        })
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

    fn navigate(&self, url: &str) -> Result<()> {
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
        let res = self.call(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
        )?;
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

    fn activate(&self) -> Result<()> {
        self.call("Page.bringToFront", json!({}))?;
        Ok(())
    }

    fn screenshot_png(&self) -> Result<Vec<u8>> {
        let res = self.call("Page.captureScreenshot", json!({ "format": "png" }))?;
        let data =
            res.get("data")
                .and_then(Value::as_str)
                .ok_or_else(|| BrowserError::Protocol {
                    code: 0,
                    message: "captureScreenshot returned no data".into(),
                })?;
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| BrowserError::Protocol {
                code: 0,
                message: format!("bad base64: {e}"),
            })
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
        if key.chars().count() == 1 {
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
