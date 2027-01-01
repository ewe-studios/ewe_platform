//! # `BrowserDriver` + Page (spec-43 §5)
//!
//! WHY: The public entrypoint — launch a browser, open a page, drive it from
//! Rust. Owns the process + engine as RAII so teardown is deterministic.
//!
//! WHAT: [`BrowserDriver`] (process + JSON-RPC engine) and [`Page`] (a backend
//! session: `goto`, `eval`, `screenshot`, and — via `locator` — element ops).
//!
//! HOW: `launch` spawns the browser ([`crate::supervisor`]) and connects the
//! engine ([`crate::jsonrpc`]); `new_page` builds the protocol [`Backend`] —
//! CDP (Chromium) or `BiDi` (Firefox) — behind one `Page` API.

use std::path::{Path, PathBuf};
use std::time::Duration;

use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::backend::Backend;
use crate::bidi::backend::BiDiBackend;
use crate::cdp::backend::CdpBackend;
use crate::cdp::launch::{Browser, LaunchConfig};
use crate::error::{BrowserError, Result};
use crate::jsonrpc::{RpcEngine, RpcEngineConfig, WireProtocol};
use crate::pause::{pause, WaitConfig};
use crate::supervisor::BrowserProcess;

/// The context a driver reads: an owned [`Ctx`], or a borrow from the host.
///
/// A launch with a [`LaunchConfig`] owns its `Ctx`; the testbed browser runner
/// already holds a `&Ctx`, so it borrows that same instance.
enum CtxSource<'a> {
    Shared(Ctx),
    Borrowed(&'a Ctx),
}

impl CtxSource<'_> {
    fn ctx_ref(&self) -> &Ctx {
        match self {
            Self::Shared(ctx) => ctx,
            Self::Borrowed(ctx) => ctx,
        }
    }
}

/// Measurements from one named element in a browser document.
#[derive(Debug, Deserialize)]
pub struct ElementObservation {
    /// The text in this element.
    pub text: String,
    /// Bounds in viewport pixels.
    pub bounds: crate::Rect,
    /// An identity token scoped to this document and runtime instance.
    pub identity: u64,
}

/// Measurements from a single browser document.
#[derive(Debug, Deserialize)]
pub struct DocumentObservation {
    /// The time origin of the observed document.
    pub document: String,
    /// One result per selector, in the same order as the request.
    pub elements: Vec<Option<ElementObservation>>,
}

/// A named item in an observed collection.
#[derive(Debug, Deserialize)]
pub struct CollectionElement {
    /// The element's label or identifier.
    pub name: String,
    /// Text, geometry, and document-local identity.
    #[serde(flatten)]
    pub element: ElementObservation,
}

/// Measurements of a collection in display order.
#[derive(Debug, Deserialize)]
pub struct CollectionObservation {
    /// Items in document order.
    pub elements: Vec<CollectionElement>,
    /// The index of the first item that matches the selection selector.
    pub selected: Option<usize>,
}

/// Readiness, layout and content measurements of an image.
#[derive(Debug, Deserialize)]
pub struct ImageObservation {
    /// Bounds in viewport pixels.
    pub bounds: crate::Rect,
    /// An identity token scoped to this document and runtime instance.
    pub identity: u64,
    /// Whether the browser has loaded an image with nonzero dimensions.
    pub decoded: bool,
    /// The selected image source.
    pub source: String,
    /// The natural image width in pixels.
    pub natural_width: u32,
    /// The natural image height in pixels.
    pub natural_height: u32,
    /// The image's computed opacity.
    pub opacity: f64,
    /// The image's computed filter.
    pub filter: String,
    /// An optional eight-pixel-square color and alpha sample in row order.
    pub pixels: Option<Vec<u8>>,
}

/// One uncaught JavaScript error captured from a live browser page.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct BrowserScriptError {
    /// Exception or error message text.
    pub message: String,
    /// Optional script source Uniform Resource Locator (URL).
    pub source_url: Option<String>,
    /// Optional one-based source line number.
    pub line: Option<u32>,
    /// Optional one-based source column number.
    pub column: Option<u32>,
}

/// One console error (`Runtime.consoleAPICalled` error or uncaught exception) captured from a page.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct BrowserConsoleError {
    /// Console severity level (for example `"error"` or `"exception"`).
    pub level: String,
    /// Rendered message text.
    pub text: String,
    /// Optional script source URL.
    pub source_url: Option<String>,
    /// Optional one-based source line number.
    pub line: Option<u32>,
}

/// One JavaScript dialog (`alert`, `confirm`, `prompt`, `beforeunload`) auto-dismissed by the driver.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct BrowserDialogEvent {
    /// Dialog kind (`alert`, `confirm`, `prompt`, or `beforeunload`).
    pub dialog_type: String,
    /// Message text displayed in the dialog.
    pub message: String,
    /// Page URL that opened the dialog.
    pub url: String,
    /// Optional default prompt value.
    pub default_prompt: String,
}

/// One request sent by the observed page.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserRequest {
    /// The request address.
    pub url: String,
    /// The Hypertext Transfer Protocol (HTTP) method.
    pub method: String,
    /// Whether the request carries a body.
    #[serde(default)]
    pub has_post_data: bool,
}

/// A page-scoped request recording.
pub struct RequestRecording<'page> {
    collect: Box<dyn FnOnce() -> Result<Vec<BrowserRequest>> + 'page>,
}

impl<'page> RequestRecording<'page> {
    pub(crate) fn new(collect: impl FnOnce() -> Result<Vec<BrowserRequest>> + 'page) -> Self {
        Self {
            collect: Box::new(collect),
        }
    }

    /// Finish the recording and return requests in the order the browser reports them.
    ///
    /// # Errors
    /// Returns a protocol or request decoding error.
    pub fn finish(self) -> Result<Vec<BrowserRequest>> {
        (self.collect)()
    }
}

/// A launched browser: the process + the JSON-RPC engine over its socket.
///
/// Drop order (fields, declaration order): `engine` (close socket / stop reader)
/// then `process` (kill + remove profile) — i.e. session before process.
pub struct BrowserDriver<'a> {
    engine: RpcEngine,
    browser: Browser,
    navigate_timeout: Duration,
    clock_mode: crate::controls::BrowserClockMode,
    ctx: CtxSource<'a>,
    process: BrowserProcess,
    wait: WaitConfig,
    close_timeout: Duration,
}

impl BrowserDriver<'static> {
    /// Launch a browser and connect the driver.
    ///
    /// # Errors
    /// [`BrowserError`] if the browser is missing, the launch fails, or the
    /// CDP/BiDi socket can't be reached.
    ///
    ///
    /// # Errors
    /// [`BrowserError::Launch`] if `config` has no context. Call
    /// [`LaunchConfig::ctx`] first.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "public API takes LaunchConfig by value; a reference would break every caller"
    )]
    pub fn launch(config: LaunchConfig) -> Result<Self> {
        let ctx = config.ctx.clone().ok_or_else(|| {
            BrowserError::Launch("LaunchConfig has no Ctx: call .ctx(ctx) before launch".into())
        })?;
        Self::launch_inner(&config, CtxSource::Shared(ctx))
    }
}

impl<'a> BrowserDriver<'a> {
    /// Launch a browser and connect the driver, borrowing `ctx`.
    ///
    /// Use this when the caller already holds a `&Ctx`, so no second
    /// context enters the launch path.
    ///
    /// # Errors
    /// [`BrowserError`] if the browser is missing, the launch fails, or the
    /// CDP/BiDi socket can't be reached.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "public API takes LaunchConfig by value; a reference would break every caller"
    )]
    pub fn launch_borrowed(config: LaunchConfig, ctx: &'a Ctx) -> Result<Self> {
        Self::launch_inner(&config, CtxSource::Borrowed(ctx))
    }

    fn launch_inner(config: &LaunchConfig, ctx: CtxSource<'a>) -> Result<Self> {
        let browser = config.browser;
        let process = BrowserProcess::launch(config, ctx.ctx_ref())?;
        // Firefox's remote agent takes a beat to start listening; CDP's endpoint
        // is ready as soon as DevToolsActivePort appears, so one shot suffices.
        let engine = connect_with_retry(
            process.ws_url(),
            browser,
            &config.wait,
            ctx.ctx_ref(),
            &config.engine,
        )?;
        // BiDi is connection-scoped: open the session once, up front.
        if browser == Browser::Firefox {
            crate::bidi::new_session(&engine)?;
        }
        Ok(Self {
            engine,
            browser,
            navigate_timeout: config.navigate_timeout,
            clock_mode: config.clock_mode,
            ctx,
            process,
            wait: config.wait,
            close_timeout: config.engine.call_timeout(),
        })
    }

    /// Close Chromium and wait for it to finish writing the test profile.
    ///
    /// # Errors
    /// The browser does not support graceful close, the command fails, or the browser does not exit.
    pub fn close(mut self) -> Result<()> {
        if self.browser != Browser::Chromium {
            return Err(BrowserError::Unsupported {
                browser: "Firefox",
                operation: "close browser gracefully",
            });
        }
        match self.engine.call("Browser.close", json!({}), None) {
            Ok(_) | Err(BrowserError::ConnectionLost { .. }) => {}
            Err(error) => return Err(error),
        }
        self.process
            .wait_for_exit(self.close_timeout, &self.wait, self.ctx.ctx_ref())
    }

    /// Open a fresh page (a CDP target session, or a `BiDi` browsing context).
    ///
    /// # Errors
    /// Protocol errors during session/context setup.
    pub fn new_page(&self) -> Result<Page<'_>> {
        let backend: Box<dyn Backend + '_> = match self.browser {
            Browser::Chromium => Box::new(CdpBackend::attach(
                &self.engine,
                self.ctx.ctx_ref(),
                self.navigate_timeout,
            )?),
            Browser::Firefox => Box::new(BiDiBackend::create(&self.engine)?),
        };
        let page = Page {
            backend,
            ctx: self.ctx.ctx_ref(),
        };
        if let crate::controls::BrowserClockMode::Virtual(clock_cfg) = self.clock_mode {
            let _ =
                crate::controls::VirtualClockBridge::install(&page, self.ctx.ctx_ref(), clock_cfg)?;
        }
        Ok(page)
    }
}

/// Connect the engine, retrying briefly (Firefox needs a moment to listen).
///
/// The retry deadline and the pause between attempts follow the `ctx` clock.
///
/// # Errors
/// The last connect error when the deadline passes.
#[doc(hidden)]
pub fn connect_with_retry(
    ws_url: &str,
    browser: Browser,
    wait: &WaitConfig,
    ctx: &Ctx,
    config: &RpcEngineConfig,
) -> Result<RpcEngine> {
    if browser == Browser::Chromium {
        return RpcEngine::connect(ws_url, *config);
    }
    let deadline = ctx.clock().now() + Duration::from_secs(20);
    loop {
        match RpcEngine::connect(ws_url, *config) {
            Ok(engine) => return Ok(engine),
            Err(e) if ctx.clock().now() >= deadline => return Err(e),
            Err(_) => pause(ctx, wait.poll_interval, wait),
        }
    }
}

/// A browser page (one CDP target session or `BiDi` browsing context).
pub struct Page<'d> {
    backend: Box<dyn Backend + 'd>,
    ctx: &'d Ctx,
}

impl<'d> Page<'d> {
    pub(crate) fn from_backend(backend: Box<dyn Backend + 'd>, ctx: &'d Ctx) -> Self {
        Self { backend, ctx }
    }
}

#[cfg(target_os = "macos")]
impl<'d> Page<'d> {
    pub(crate) fn from_chromium(backend: CdpBackend<'d>, ctx: &'d Ctx) -> Self {
        Self {
            backend: Box::new(backend),
            ctx,
        }
    }
}

impl Page<'_> {
    /// The protocol backend — used by [`crate::locator`] for trusted input.
    pub(crate) fn backend(&self) -> &dyn Backend {
        self.backend.as_ref()
    }

    /// Select a form and restrict its control locators to that form.
    #[must_use]
    pub fn form(&self, selector: impl Into<String>) -> crate::web::Form<'_> {
        crate::web::Form {
            page: self,
            selector: selector.into(),
        }
    }

    /// Poll an observation with the page clock and timer.
    ///
    /// # Errors
    /// Returns the first observation error or a timeout.
    pub async fn wait_for_observation<T>(
        &self,
        description: &str,
        timeout: Duration,
        interval: Duration,
        mut observe: impl FnMut() -> Result<Option<T>>,
    ) -> Result<T> {
        let clock = self.ctx.clock();
        let timer = self
            .ctx
            .require_env()
            .map_err(std::io::Error::other)?
            .timer()
            .ok_or_else(|| std::io::Error::other(foundation_context::TimerError::Missing))?;
        let start = clock.now();
        loop {
            if let Some(value) = observe()? {
                return Ok(value);
            }
            let now = clock.now();
            let elapsed = now.saturating_duration_since(start);
            if elapsed >= timeout || interval.is_zero() {
                return Err(BrowserError::Timeout {
                    op: description.to_owned(),
                    after_ms: timeout.as_millis().try_into().unwrap_or(u64::MAX),
                });
            }
            let deadline = now
                .checked_add(interval.min(timeout.saturating_sub(elapsed)))
                .ok_or_else(|| std::io::Error::other("Invalid browser observation interval"))?;
            timer.sleep_until(self.ctx.clone(), deadline).await;
        }
    }

    /// A [`Locator`](crate::locator::Locator) for `selector`.
    #[must_use]
    pub fn locator<'s>(&'s self, selector: &str) -> crate::locator::Locator<'s> {
        crate::locator::Locator::new(self, selector, self.ctx)
    }

    /// Select this tab. A visible browser can take desktop focus.
    ///
    /// # Errors
    /// The browser cannot activate this page.
    pub fn activate(&self) -> Result<()> {
        self.backend.activate()
    }

    /// Check if the browser displays this document.
    ///
    /// # Errors
    /// The browser cannot report document visibility.
    pub fn is_document_visible(&self) -> Result<bool> {
        Ok(serde_json::from_value(
            self.eval("document.visibilityState === 'visible'")?,
        )?)
    }

    /// Check whether this document has input focus.
    ///
    /// # Errors
    /// The browser cannot report focus for this document.
    pub fn has_document_focus(&self) -> Result<bool> {
        Ok(serde_json::from_value(self.eval("document.hasFocus()")?)?)
    }

    /// Navigate to `url` and wait for load to complete.
    ///
    /// # Errors
    /// Protocol error or a load timeout.
    pub fn goto(&self, url: &str) -> Result<()> {
        self.backend.navigate(url)
    }

    /// Move the pointer to viewport `(x, y)` with no held buttons.
    ///
    /// # Errors
    /// Returns a protocol error if the browser rejects the pointer move event.
    pub fn mouse_move(&self, x: f64, y: f64) -> Result<()> {
        self.backend.mouse_move_at(x, y, 0)
    }

    /// Press the primary mouse button at viewport `(x, y)`.
    ///
    /// # Errors
    /// Returns a protocol error if the browser rejects the mouse press event.
    pub fn mouse_down(&self, x: f64, y: f64) -> Result<()> {
        self.backend.mouse_down_at(x, y)
    }

    /// Release the primary mouse button at viewport `(x, y)`.
    ///
    /// # Errors
    /// Returns a protocol error if the browser rejects the mouse release event.
    pub fn mouse_up(&self, x: f64, y: f64) -> Result<()> {
        self.backend.mouse_up_at(x, y)
    }

    /// Drag the pointer from `(x1, y1)` to `(x2, y2)` across `steps` interpolated moves.
    ///
    /// Sends `mouseMoved` to `(x1, y1)`, `mousePressed` with primary button held,
    /// stepped `mouseMoved` events with `buttons: 1`, and `mouseReleased` at `(x2, y2)`.
    ///
    /// # Errors
    /// Returns a protocol error if any dispatched mouse event fails.
    pub fn mouse_drag(&self, x1: f64, y1: f64, x2: f64, y2: f64, steps: u32) -> Result<()> {
        self.backend.mouse_move_at(x1, y1, 0)?;
        self.backend.mouse_down_at(x1, y1)?;
        for (x, y) in interpolate_drag_points(x1, y1, x2, y2, steps) {
            self.backend.mouse_move_at(x, y, 1)?;
        }
        self.backend.mouse_up_at(x2, y2)
    }

    /// Dispatch a mouse wheel scroll event at viewport `(x, y)` with `(delta_x, delta_y)`.
    ///
    /// # Errors
    /// Returns a protocol error if the browser rejects the wheel event.
    pub fn mouse_wheel(&self, x: f64, y: f64, delta_x: f64, delta_y: f64) -> Result<()> {
        self.backend.mouse_wheel_at(x, y, delta_x, delta_y)
    }

    /// Press the primary mouse button at viewport `(x, y)`.
    ///
    /// # Errors
    /// Protocol error.
    pub fn mouse_down_at(&self, x: f64, y: f64) -> Result<()> {
        self.backend.mouse_down_at(x, y)
    }

    /// Move the pointer to viewport `(x, y)` with a bitmask of held buttons (`1` = primary).
    ///
    /// # Errors
    /// Protocol error.
    pub fn mouse_move_at(&self, x: f64, y: f64, buttons: u32) -> Result<()> {
        self.backend.mouse_move_at(x, y, buttons)
    }

    /// Release the primary mouse button at viewport `(x, y)`.
    ///
    /// # Errors
    /// Protocol error.
    pub fn mouse_up_at(&self, x: f64, y: f64) -> Result<()> {
        self.backend.mouse_up_at(x, y)
    }

    /// Evaluate a JS expression in the page and return its value (escape hatch).
    ///
    /// # Errors
    /// Protocol error, or a thrown exception surfaced as [`BrowserError::Protocol`].
    pub fn eval(&self, expression: &str) -> Result<Value> {
        self.backend.evaluate(expression)
    }

    /// Return whether the current document can use cross-origin isolated features.
    ///
    /// # Errors
    /// The browser fails to report the document state.
    pub fn is_cross_origin_isolated(&self) -> Result<bool> {
        Ok(serde_json::from_value(
            self.eval("globalThis.crossOriginIsolated === true")?,
        )?)
    }

    /// Access storage and picker fixtures for the current page origin.
    #[must_use]
    pub fn origin_storage(&self) -> crate::storage::OriginStorage<'_> {
        crate::storage::OriginStorage::new(self)
    }

    /// Hold the next stream opened for the named file.
    ///
    /// # Errors
    /// The browser fails to install the file read fixture.
    pub fn defer_file_read(&self, name: &str) -> Result<crate::controls::DeferredFileRead<'_>> {
        crate::controls::DeferredFileRead::install(self, name)
    }

    /// Select the timer delays to hold on future page loads.
    ///
    /// # Errors
    /// The browser fails to install the timer fixture for future loads.
    pub fn control_timers(
        &self,
        delays: std::ops::RangeInclusive<Duration>,
    ) -> Result<crate::controls::TimerControl<'_>> {
        crate::controls::TimerControl::install(self, delays)
    }

    /// Install a virtual browser clock backed by `ctx.clock()` (`foundation_context::Clock`).
    ///
    /// # Errors
    /// Returns a configuration or protocol error if installation fails.
    pub fn install_virtual_clock<'c>(
        &'c self,
        ctx: &'c Ctx,
        config: crate::controls::VirtualClockConfig,
    ) -> Result<crate::controls::VirtualClockBridge<'c>> {
        crate::controls::VirtualClockBridge::install(self, ctx, config)
    }

    /// Enable CDP `Fetch.enable` network request interception on this page session.
    ///
    /// # Errors
    /// Returns a protocol or unsupported-operation error.
    pub fn intercept_network(
        &self,
        config: &crate::cdp::fetch::FetchConfig,
    ) -> Result<crate::cdp::fetch::NetworkInterceptor<'_>> {
        self.backend.intercept_network(config)
    }

    /// Record requests from this page, including requests during later navigation.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn record_requests(&self) -> Result<RequestRecording<'_>> {
        self.backend.record_requests()
    }

    /// Return uncaught JavaScript errors captured on this page since the last navigation.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn script_errors(&self) -> Result<Vec<BrowserScriptError>> {
        self.backend.script_errors()
    }

    /// Return buffered JavaScript console errors (`console.error` and uncaught exceptions).
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn console_errors(&self) -> Result<Vec<BrowserConsoleError>> {
        self.backend.console_errors()
    }

    /// Clear buffered JavaScript console errors for this page.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn clear_console_errors(&self) -> Result<()> {
        self.backend.clear_console_errors()
    }

    /// Return auto-dismissed JavaScript dialog events observed on this page.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn dialogs(&self) -> Result<Vec<BrowserDialogEvent>> {
        self.backend.dialogs()
    }

    /// Clear buffered JavaScript dialog events for this page.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn clear_dialogs(&self) -> Result<()> {
        self.backend.clear_dialogs()
    }

    /// Run a fixture script before application scripts in each new document on this page.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn add_init_script(&self, script: &str) -> Result<()> {
        self.backend.add_init_script(script)
    }

    /// Set the desktop viewport in pixels at a device scale factor of one.
    ///
    /// # Errors
    /// Returns a protocol error or an unsupported-operation error.
    pub fn set_viewport(&self, width: u32, height: u32) -> Result<()> {
        self.backend.set_viewport(width, height)
    }

    /// Run the user action that opens a file input chooser and select the given paths.
    ///
    /// Supply absolute paths without parent components. Use a directory path for a directory input.
    /// The timeout bounds the wait for the chooser to open.
    ///
    /// # Errors
    /// Returns a callback, path, protocol, timeout, or unsupported-operation error.
    pub fn choose_files(
        &self,
        paths: &[PathBuf],
        timeout: Duration,
        mut open: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.backend.choose_files(paths, timeout, &mut open)
    }

    /// Read element text, bounds, and identity from the Ewe browser runtime.
    ///
    /// # Errors
    /// The runtime is unavailable, a selector is invalid, or the result is invalid.
    pub fn observe_elements(&self, selectors: &[&str]) -> Result<DocumentObservation> {
        let selectors = json!(selectors);
        let value = self.eval(&format!(
            "FoundationUiObservation.observeElements({selectors})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Discover the computed accessibility tree without changing focus.
    ///
    /// # Errors
    /// Returns a protocol or unsupported-operation error.
    pub fn observe_accessibility(
        &self,
        limits: &crate::accessibility::AccessibilityLimits,
    ) -> Result<crate::accessibility::AccessibilityTree> {
        self.backend.observe_accessibility(limits)
    }

    /// Capture a CSP-safe serialized DOM snapshot from the live page.
    ///
    /// # Errors
    /// Returns a protocol, JSON decoding, or unsupported-operation error.
    pub fn capture_snapshot_dom(
        &self,
        limits: &crate::snapshot_dom::SnapshotDomLimits,
    ) -> Result<crate::snapshot_dom::SnapshotDom> {
        self.backend.capture_snapshot_dom(limits)
    }

    /// Run a live viewport hit-test query at `(x, y)` in CSS pixels.
    ///
    /// # Errors
    /// Returns a protocol, JSON decoding, or unsupported-operation error.
    pub fn probe_hit_test(
        &self,
        x: f64,
        y: f64,
    ) -> Result<crate::snapshot_dom::ProbeHitTestResult> {
        self.backend.probe_hit_test(x, y)
    }

    /// Read readable linked stylesheets matching live elements on this page.
    ///
    /// # Errors
    /// Returns a protocol, JSON decoding, or unsupported-operation error.
    pub fn probe_linked_stylesheets(&self) -> Result<crate::snapshot_dom::ProbeStylesheetResult> {
        self.backend.probe_linked_stylesheets()
    }

    /// Read last-two-word client rectangles for a captured element identity.
    ///
    /// # Errors
    /// Returns a protocol, JSON decoding, or unsupported-operation error.
    pub fn probe_last_word_rects(
        &self,
        element_id: u32,
    ) -> Result<crate::snapshot_dom::ProbeWordRectsResult> {
        self.backend.probe_last_word_rects(element_id)
    }

    /// Render the isolated presentation overlay for finding markers on the live page.
    ///
    /// Every injected node carries `data-ewe-overlay="true"` so `capture_snapshot_dom`
    /// excludes overlay elements from measurements.
    ///
    /// # Errors
    /// Returns a configuration, protocol, JSON decoding, or unsupported-operation error.
    pub fn set_overlay(
        &self,
        markers: &[crate::overlay_scan::OverlayFindingMarker],
        config: &crate::overlay_scan::OverlayConfig,
    ) -> Result<crate::overlay_scan::OverlayState> {
        self.backend.set_overlay(markers, config)
    }

    /// Remove all presentation overlay elements, styles, and listeners from the live page.
    ///
    /// # Errors
    /// Returns a protocol, JSON decoding, or unsupported-operation error.
    pub fn clear_overlay(&self) -> Result<crate::overlay_scan::OverlayState> {
        self.backend.clear_overlay()
    }

    /// Read the named collection and its selection through the browser tools.
    ///
    /// # Errors
    /// Returns a protocol, tools, or result decoding error.
    pub fn observe_collection(
        &self,
        selector: &str,
        selected_selector: &str,
    ) -> Result<CollectionObservation> {
        let selector = json!(selector);
        let selected = json!(selected_selector);
        let value = self.eval(&format!(
            "FoundationUiObservation.observeCollection({selector}, {selected})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Read images in document order through the browser tools.
    ///
    /// Cross-origin images can provide layout and readiness without a pixel sample.
    ///
    /// # Errors
    /// Returns a protocol, tools, or result decoding error.
    pub fn observe_images(
        &self,
        selector: &str,
        sample_pixels: bool,
    ) -> Result<Vec<ImageObservation>> {
        let selector = json!(selector);
        let value = self.eval(&format!(
            "FoundationUiObservation.observeImages({selector}, {{samplePixels: {sample_pixels}}})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Wait for each matching image to decode through the browser tools.
    ///
    /// # Errors
    /// Returns an error if the tools are unavailable or an image fails to decode.
    pub fn decode_images(&self, selector: &str) -> Result<()> {
        self.eval(&format!(
            "FoundationUiObservation.decodeImages({})",
            json!(selector)
        ))?;
        Ok(())
    }

    /// Pause the matching animations at a capture time.
    ///
    /// The count applies to both elements and animations. Returns false if the
    /// requested count does not occur before the deadline.
    ///
    /// # Errors
    /// Returns a protocol or browser tools error.
    pub fn pause_animations(
        &self,
        selector: &str,
        count: usize,
        at: Duration,
        timeout: Duration,
    ) -> Result<bool> {
        let selector = json!(selector);
        let options = json!({
            "count": count,
            "atMs": u64::try_from(at.as_millis()).unwrap_or(u64::MAX),
            "timeoutMs": u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX),
        });
        let value = self.eval(&format!(
            "FoundationUiObservation.pauseAnimations({selector}, {options})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Resume animations paused for capture.
    ///
    /// # Errors
    /// Returns a protocol or browser tools error.
    pub fn resume_animations(&self) -> Result<()> {
        self.eval("FoundationUiObservation.resumeAnimations()")?;
        Ok(())
    }

    /// Wait for a named element to expose text different from `previous`.
    ///
    /// A change that has already arrived also satisfies this check.
    ///
    /// # Errors
    /// A protocol error or an expired wait budget.
    pub fn wait_for_text_change(
        &self,
        selector: &str,
        previous: &str,
        timeout: Duration,
    ) -> Result<String> {
        let timeout_ms = timeout.as_millis().try_into().unwrap_or(u64::MAX);
        let selector = json!(selector);
        let previous = json!(previous);
        let value = self.eval(&format!(
            "FoundationUiObservation.waitForTextChange({selector}, {previous}, {{timeoutMs: {timeout_ms}}})"
        ))?;
        serde_json::from_value::<Option<String>>(value)?.ok_or_else(|| BrowserError::Timeout {
            op: format!("wait for text change in {selector}"),
            after_ms: timeout_ms,
        })
    }

    /// Capture a PNG screenshot to `path`.
    ///
    /// # Errors
    /// Protocol error, or an IO error writing the file.
    pub fn screenshot(&self, path: impl AsRef<Path>) -> Result<()> {
        let bytes = self.backend.screenshot_png()?;
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
        Ok(())
    }

    /// Capture a Portable Network Graphics (PNG) screenshot in the requested mode.
    ///
    /// # Errors
    /// Returns a limit, selector, protocol, or unsupported-operation error.
    pub fn capture_screenshot_mode(
        &self,
        mode: &crate::screenshots::ScreenshotMode,
        limits: &crate::screenshots::ScreenshotLimits,
    ) -> Result<crate::screenshots::ScreenshotCapture> {
        self.backend.capture_screenshot_mode(mode, limits)
    }

    /// Wait until the server-driven DOM has SETTLED — no applied frame for
    /// `quiet_ms` — or `timeout_ms` elapses. Reads the runtime's always-on frame
    /// instrument (`globalThis.__primalFrames`, bumped by `Patcher.route`), so it
    /// needs no in-page helper. Returns `true` if it settled, `false` on timeout.
    ///
    /// # Errors
    /// Protocol error from the evaluate call.
    pub fn wait_for_reactive(&self, quiet_ms: u64, timeout_ms: u64) -> Result<bool> {
        let step = quiet_ms.clamp(1, 25);
        let expr = format!(
            "(async () => {{ const t=()=>performance.now(); const start=t(); \
             for(;;) {{ const f=globalThis.__primalFrames; \
             if (f && t()-f.at >= {quiet_ms}) return true; \
             if (t()-start > {timeout_ms}) return false; \
             await new Promise(r=>setTimeout(r,{step})); }} }})()"
        );
        Ok(self.eval(&expr)?.as_bool().unwrap_or(false))
    }

    /// Grant browser permissions such as `clipboardReadWrite` for `origin`.
    ///
    /// # Errors
    /// Returns a protocol or unsupported-operation error.
    pub fn grant_permissions(&self, origin: Option<&str>, permissions: &[&str]) -> Result<()> {
        self.backend.grant_permissions(origin, permissions)
    }

    /// Probe whether the page renderer responds within `page_silent_after`.
    ///
    /// # Errors
    /// Returns [`BrowserError::HungRenderer`] when the page stays silent past the threshold.
    pub fn check_renderer_alive(&self, op: &str) -> Result<()> {
        self.backend.check_renderer_alive(op)
    }

    /// Query `Accessibility.getPartialAXTree` for `selector` after verifying that
    /// the matched DOM node stayed mounted with the same identity across the call.
    ///
    /// # Errors
    /// Returns [`BrowserError::SelectorNotFound`], [`BrowserError::Protocol`], or
    /// [`BrowserError::Unsupported`].
    pub fn observe_partial_ax_node(
        &self,
        selector: &str,
        config: crate::accessibility::AxStabilityConfig,
    ) -> Result<crate::accessibility::PartialAxNode> {
        self.backend.observe_partial_ax_node(selector, config)
    }

    /// Read the bounding boxes of many selectors in ONE layout pass. Returns a
    /// JSON object `{ selector: {x,y,width,height} | null }`.
    ///
    /// # Errors
    /// Protocol error from the evaluate call.
    pub fn bounding_boxes(&self, selectors: &[&str]) -> Result<Value> {
        let list = serde_json::to_string(selectors).unwrap_or_else(|_| "[]".into());
        let expr = format!(
            "Object.fromEntries({list}.map(s => {{ const el=document.querySelector(s); \
             if(!el) return [s,null]; const r=el.getBoundingClientRect(); \
             return [s,{{x:r.x,y:r.y,width:r.width,height:r.height}}]; }}))"
        );
        self.eval(&expr)
    }
}

/// Compute intermediate viewport coordinates for a linear pointer drag.
///
/// Always returns at least one point so a zero step count moves directly to `(x2, y2)`.
#[must_use]
pub fn interpolate_drag_points(x1: f64, y1: f64, x2: f64, y2: f64, steps: u32) -> Vec<(f64, f64)> {
    let count = steps.max(1);
    let total = f64::from(count);
    (1..=count)
        .map(|step| {
            let ratio = f64::from(step) / total;
            (x1 + (x2 - x1) * ratio, y1 + (y2 - y1) * ratio)
        })
        .collect()
}
