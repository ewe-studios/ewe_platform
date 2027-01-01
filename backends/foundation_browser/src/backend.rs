//! # The operation-level backend seam (spec-43 phase-2)
//!
//! WHY: `Page`/`Locator` express browser operations (navigate, evaluate, trusted
//! input) without caring whether the wire is CDP (Chromium) or `WebDriver` `BiDi`
//! (Firefox). `WireProtocol` abstracts the JSON-RPC *transport*; [`Backend`]
//! abstracts the *operations* on top of it, so one `Page`/`Locator` drives both.
//!
//! WHAT: [`Backend`] — the minimal operation set. All element READS (box, text,
//! attribute, computed style, visibility, count) are layered on `evaluate` in
//! `Locator`, so a backend only implements what genuinely differs: navigation,
//! script evaluation, screenshots, and trusted pointer/keyboard input.
//!
//! HOW: [`crate::cdp::backend::CdpBackend`] maps to `Page.*`/`Runtime.*`/`Input.*`;
//! [`crate::bidi::backend::BiDiBackend`] maps to `browsingContext.*`/`script.*`/
//! `input.performActions`. Both hold a borrowed `&RpcEngine` + their per-page id
//! (CDP `sessionId` / `BiDi` browsing-context id).

use std::{path::PathBuf, time::Duration};

use serde_json::Value;

use crate::accessibility::{
    AccessibilityLimits, AccessibilityTree, AxStabilityConfig, PartialAxNode,
};
use crate::browser::{
    BrowserConsoleError, BrowserDialogEvent, BrowserScriptError, RequestRecording,
};
use crate::cdp::fetch::{FetchConfig, NetworkInterceptor};
use crate::error::{BrowserError, Result};
use crate::overlay_scan::{OverlayConfig, OverlayFindingMarker, OverlayState};
use crate::screenshots::{ScreenshotCapture, ScreenshotLimits, ScreenshotMode};
use crate::snapshot_dom::{
    ProbeHitTestResult, ProbeStylesheetResult, ProbeWordRectsResult, SnapshotDom, SnapshotDomLimits,
};

/// A browser backend: the protocol-specific operations `Page`/`Locator` need.
///
/// Object-safe (`Page` holds `Box<dyn Backend>`). Coordinate-taking input methods
/// receive viewport CSS pixels (the caller computes them from a bounding box).
pub(crate) trait Backend {
    /// Navigate to `url` and wait for load to complete.
    fn navigate(&self, url: &str) -> Result<()>;

    /// Evaluate a JS expression and return its value as JSON (awaiting promises).
    fn evaluate(&self, expression: &str) -> Result<Value>;

    fn record_requests(&self) -> Result<RequestRecording<'_>> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "record page requests",
        })
    }

    /// Return uncaught JavaScript errors captured on this page since the last navigation.
    fn script_errors(&self) -> Result<Vec<BrowserScriptError>> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "collect page script errors",
        })
    }

    /// Return buffered JavaScript console errors (`console.error` and uncaught exceptions).
    fn console_errors(&self) -> Result<Vec<BrowserConsoleError>> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "collect page console errors",
        })
    }

    /// Clear buffered JavaScript console errors for this page.
    fn clear_console_errors(&self) -> Result<()> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "clear page console errors",
        })
    }

    /// Return auto-dismissed JavaScript dialogs (`alert`, `confirm`, `prompt`) observed on this page.
    fn dialogs(&self) -> Result<Vec<BrowserDialogEvent>> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "collect page dialogs",
        })
    }

    /// Clear buffered JavaScript dialog events for this page.
    fn clear_dialogs(&self) -> Result<()> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "clear page dialogs",
        })
    }

    fn add_init_script(&self, _script: &str) -> Result<()> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "add page initialization script",
        })
    }

    fn set_viewport(&self, _width: u32, _height: u32) -> Result<()> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "set desktop viewport",
        })
    }

    /// Discover the computed accessibility tree without changing focus.
    fn observe_accessibility(&self, _limits: &AccessibilityLimits) -> Result<AccessibilityTree> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "observe accessibility tree",
        })
    }

    /// Query `Accessibility.getPartialAXTree` for one selector and verify DOM node identity stability.
    fn observe_partial_ax_node(
        &self,
        _selector: &str,
        _config: AxStabilityConfig,
    ) -> Result<PartialAxNode> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "observe partial accessibility node",
        })
    }

    /// Probe renderer liveness using the configured `page_silent_after` threshold.
    fn check_renderer_alive(&self, _op: &str) -> Result<()> {
        Ok(())
    }

    /// Capture a CSP-safe serialized DOM snapshot from the live page.
    fn capture_snapshot_dom(&self, _limits: &SnapshotDomLimits) -> Result<SnapshotDom> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "capture snapshot DOM",
        })
    }

    /// Run a live viewport hit-test query at `(x, y)`.
    fn probe_hit_test(&self, _x: f64, _y: f64) -> Result<ProbeHitTestResult> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "probe hit test",
        })
    }

    /// Read readable linked stylesheets matching live elements.
    fn probe_linked_stylesheets(&self) -> Result<ProbeStylesheetResult> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "probe linked stylesheets",
        })
    }

    /// Read last-two-word client rectangles for a captured element identity.
    fn probe_last_word_rects(&self, _element_id: u32) -> Result<ProbeWordRectsResult> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "probe last word rects",
        })
    }

    /// Render the isolated presentation overlay for finding markers on the live page.
    fn set_overlay(
        &self,
        _markers: &[OverlayFindingMarker],
        _config: &OverlayConfig,
    ) -> Result<OverlayState> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "render presentation overlay",
        })
    }

    /// Remove all presentation overlay elements, styles, and listeners from the live page.
    fn clear_overlay(&self) -> Result<OverlayState> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "clear presentation overlay",
        })
    }

    /// Select this tab in the browser.
    fn activate(&self) -> Result<()>;

    /// Capture a full-page PNG screenshot (raw bytes).
    fn screenshot_png(&self) -> Result<Vec<u8>>;

    /// Capture a PNG screenshot in the requested mode with enforced limits.
    fn capture_screenshot_mode(
        &self,
        _mode: &ScreenshotMode,
        _limits: &ScreenshotLimits,
    ) -> Result<ScreenshotCapture> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "capture screenshot mode",
        })
    }

    /// Trusted left click (press + release) at viewport `(x, y)`.
    fn click_at(&self, x: f64, y: f64) -> Result<()>;

    /// Trusted left mouse button press at viewport `(x, y)`.
    fn mouse_down_at(&self, x: f64, y: f64) -> Result<()>;

    /// Trusted pointer move to viewport `(x, y)` with a bitmask of held buttons (`1` = primary).
    fn mouse_move_at(&self, x: f64, y: f64, buttons: u32) -> Result<()>;

    /// Trusted left mouse button release at viewport `(x, y)`.
    fn mouse_up_at(&self, x: f64, y: f64) -> Result<()>;

    /// Trusted mouse wheel event at viewport `(x, y)` with scroll deltas `(delta_x, delta_y)`.
    fn mouse_wheel_at(&self, x: f64, y: f64, delta_x: f64, delta_y: f64) -> Result<()>;

    /// Trusted pointer move to viewport `(x, y)`.
    fn hover_at(&self, x: f64, y: f64) -> Result<()>;

    /// Trusted text entry into the currently focused element.
    fn type_text(&self, text: &str) -> Result<()>;

    /// Trusted key press (named keys like `Enter`/`ArrowDown`, or a single char).
    fn press_key(&self, key: &str) -> Result<()>;

    /// Open a file chooser and supply paths to its file input.
    fn choose_files(
        &self,
        paths: &[PathBuf],
        timeout: Duration,
        open: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()>;

    /// Grant browser permissions for `origin`.
    fn grant_permissions(&self, _origin: Option<&str>, _permissions: &[&str]) -> Result<()> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "grant browser permissions",
        })
    }

    /// Enable CDP `Fetch` network interception on this page session.
    fn intercept_network(&self, _config: &FetchConfig) -> Result<NetworkInterceptor<'_>> {
        Err(BrowserError::Unsupported {
            browser: "Firefox",
            operation: "intercept network requests",
        })
    }
}
