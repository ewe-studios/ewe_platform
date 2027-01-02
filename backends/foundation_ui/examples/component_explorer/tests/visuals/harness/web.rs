//! Web visual driver built on `foundation_browser::BrowserDriver` and
//! `component_explorer::server`.

use std::{
    fs,
    net::{SocketAddr, TcpListener},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    thread,
};

use foundation_browser::{
    screenshots::{ScreenshotLimits, ScreenshotMode},
    supervisor::TestBrowserProfile,
    web, BrowserDriver, LaunchConfig, Page,
};
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, StillVisualSpec, VisualCaptureConfig, VisualComparison,
    VisualCrop, VisualPlatform, VisualThresholds,
};

static CAPTURE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Loopback Hypertext Transfer Protocol (HTTP) server guard.
struct LoopbackServer {
    stop: Arc<ShutdownSignal>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.stop.turn_on();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Run a web visual test session with an isolated browser and loopback server.
///
/// The session starts `component_explorer::server`, opens an isolated browser
/// page with the requested viewport, installs console error tracking, and
/// closes the browser cleanly when `action` finishes.
pub(crate) fn with_web_session<R>(
    config: VisualCaptureConfig,
    action: impl FnOnce(&WebVisualPage<'_>) -> R,
) -> R {
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        foundation_ui::components::fields::CalendarDate::new(2026, 12, 16)
            .expect("Valid deterministic visual test date"),
    ));
    let app = component_explorer::server::app(ctx.clone()).expect("Build explorer HTTP app");
    let (_server, address) = serve_loopback(app);
    let url = format!("http://{address}");

    let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx)
        .expect("Create isolated browser profile");
    let launch_config = LaunchConfig::default()
        .ctx(ctx)
        .headless(!web::is_headful())
        .test_profile(profile);
    let browser = BrowserDriver::launch(launch_config).expect("Launch headless browser");
    let page = browser.new_page().expect("Open browser page");
    page.set_viewport(config.viewport_width, config.viewport_height)
        .expect("Set browser viewport");
    install_console_error_hook(&page);

    let session = WebVisualPage {
        page: &page,
        base_url: &url,
        config,
    };
    session.open_root();
    let output = action(&session);
    session.assert_no_errors(&url);

    drop(page);
    browser.close().expect("Close isolated browser");
    output
}

/// Active browser page helper for visual acceptance tests.
pub(crate) struct WebVisualPage<'a> {
    page: &'a Page<'a>,
    base_url: &'a str,
    config: VisualCaptureConfig,
}

impl WebVisualPage<'_> {
    /// Navigate to the Component Explorer root document and wait until ready.
    pub(crate) fn open_root(&self) {
        self.goto_path("");
    }

    /// Navigate to a route path under the Component Explorer loopback server.
    pub(crate) fn goto_path(&self, path: &str) {
        let target = if path.is_empty() {
            self.base_url.to_string()
        } else {
            format!("{}{path}", self.base_url)
        };
        self.page
            .goto(&target)
            .unwrap_or_else(|error| panic!("Navigate to {target}: {error}"));
        self.wait_for_condition(
            "explorer application ready",
            "document.getElementById('application')?.dataset.ready === 'true'",
        );
    }

    /// Open a component detail panel by its named catalog card identifier.
    pub(crate) fn open_panel(&self, panel_key: &str) {
        self.click_id(panel_key);
        self.wait_for_text("panel-title", panel_key);
        self.settle_reactive();
    }

    /// Navigate directly to `/components/<slug>` and wait until the component panel renders.
    #[allow(dead_code)]
    pub(crate) fn open_component_route(&self, slug: &str, panel_key: &str) {
        let trimmed = slug.trim_start_matches('/');
        self.goto_path(&format!("/components/{trimmed}"));
        self.wait_for_text("panel-title", panel_key);
        self.settle_reactive();
    }

    /// Move the pointer to viewport `(x, y)` with no held buttons.
    #[allow(dead_code)]
    pub(crate) fn mouse_move(&self, x: f64, y: f64) {
        self.page
            .mouse_move(x, y)
            .unwrap_or_else(|error| panic!("Move mouse to ({x}, {y}): {error}"));
    }

    /// Press the primary mouse button at viewport `(x, y)`.
    #[allow(dead_code)]
    pub(crate) fn mouse_down(&self, x: f64, y: f64) {
        self.page
            .mouse_down(x, y)
            .unwrap_or_else(|error| panic!("Mouse down at ({x}, {y}): {error}"));
    }

    /// Release the primary mouse button at viewport `(x, y)`.
    #[allow(dead_code)]
    pub(crate) fn mouse_up(&self, x: f64, y: f64) {
        self.page
            .mouse_up(x, y)
            .unwrap_or_else(|error| panic!("Mouse up at ({x}, {y}): {error}"));
    }

    /// Drag the pointer from `(x1, y1)` to `(x2, y2)` across `steps` interpolated moves.
    #[allow(dead_code)]
    pub(crate) fn mouse_drag(&self, x1: f64, y1: f64, x2: f64, y2: f64, steps: u32) {
        self.page
            .mouse_drag(x1, y1, x2, y2, steps)
            .unwrap_or_else(|error| {
                panic!("Drag mouse from ({x1}, {y1}) to ({x2}, {y2}) in {steps} steps: {error}")
            });
    }

    /// Dispatch a mouse wheel scroll event at viewport `(x, y)` with `(delta_x, delta_y)`.
    #[allow(dead_code)]
    pub(crate) fn mouse_wheel(&self, x: f64, y: f64, delta_x: f64, delta_y: f64) {
        self.page
            .mouse_wheel(x, y, delta_x, delta_y)
            .unwrap_or_else(|error| {
                panic!("Mouse wheel at ({x}, {y}) by ({delta_x}, {delta_y}): {error}")
            });
    }

    /// Switch the Document Object Model (DOM) theme attribute (`"light"` or `"dark"`).
    pub(crate) fn set_theme(&self, mode: &str) {
        self.page
            .eval(&format!(
                "document.documentElement.dataset.theme = '{mode}'; \
                 getComputedStyle(document.body).backgroundColor"
            ))
            .expect("Apply data-theme mode");
        self.settle_reactive();
    }

    /// Scroll a named element into view and click it.
    pub(crate) fn click_id(&self, element_id: &str) {
        let selector = format!("#{element_id}");
        let control = self.page.locator(&selector);
        control
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll {selector} into view: {error}"));
        control
            .click()
            .unwrap_or_else(|error| panic!("Click {selector}: {error}"));
    }

    /// Dispatch a real browser key press against a CSS selector.
    #[allow(dead_code)]
    pub(crate) fn press_key(&self, selector: &str, key: &str) {
        self.page
            .locator(selector)
            .press(key)
            .unwrap_or_else(|error| panic!("Press {key} on {selector}: {error}"));
    }

    /// Scroll a named element into view without clicking it.
    #[allow(dead_code)]
    pub(crate) fn scroll_into_view(&self, element_id: &str) {
        let selector = format!("#{element_id}");
        self.page
            .locator(&selector)
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll {selector} into view: {error}"));
        self.settle_reactive();
    }

    /// Wait until the named element displays the exact expected text.
    pub(crate) fn wait_for_text(&self, element_id: &str, expected: &str) {
        let selector = format!("#{element_id}");
        let locator = self.page.locator(&selector);
        block_on_future_scoped(self.page.wait_for_observation(
            expected,
            self.config.timeout,
            self.config.poll_interval,
            || {
                locator
                    .text()
                    .map(|actual| (actual == expected).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            panic!(
                "Wait for {selector} == {expected:?}: {error}. Observed: {:?}",
                locator.text()
            )
        });
    }

    /// Wait until a JavaScript boolean expression evaluates to `true`.
    pub(crate) fn wait_for_condition(&self, label: &str, script: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            label,
            self.config.timeout,
            self.config.poll_interval,
            || {
                self.page
                    .eval(script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Wait for {label}: {error}"));
    }

    /// Evaluate a JavaScript expression in the active page.
    #[allow(dead_code)]
    pub(crate) fn eval(&self, script: &str) -> serde_json::Value {
        self.page
            .eval(script)
            .unwrap_or_else(|error| panic!("Evaluate script `{script}`: {error}"))
    }

    /// Wait for pending reactive frames to settle.
    pub(crate) fn settle_reactive(&self) {
        self.page
            .wait_for_reactive(self.config.settle_ms, self.config.reactive_timeout_ms)
            .expect("Wait for reactive frame to settle");
    }

    /// Assert that the page logged no uncaught script or console errors.
    pub(crate) fn assert_no_errors(&self, context: &str) {
        let script_errors = self
            .page
            .script_errors()
            .expect("Read browser script errors");
        assert!(
            script_errors.is_empty(),
            "Unexpected page script errors during {context}: {script_errors:?}"
        );
        let cdp_console_errors = self
            .page
            .console_errors()
            .expect("Read browser console errors");
        assert!(
            cdp_console_errors.is_empty(),
            "Unexpected browser console errors during {context}: {cdp_console_errors:?}"
        );
        let console_errors = self
            .page
            .eval("window.__eweConsoleErrors || []")
            .expect("Read captured console errors");
        let entries = console_errors
            .as_array()
            .expect("Captured console errors must be a JSON array");
        assert!(
            entries.is_empty(),
            "Unexpected console.error calls during {context}: {entries:?}"
        );
    }

    /// Capture the current viewport as Portable Network Graphics (PNG) bytes.
    #[must_use]
    pub(crate) fn capture_png_bytes(&self) -> Vec<u8> {
        let sequence = CAPTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = std::env::temp_dir().join(format!(
            "ewe-visual-capture-{}-{sequence}.png",
            std::process::id()
        ));
        self.page
            .screenshot(&temp_path)
            .unwrap_or_else(|error| panic!("Capture browser screenshot: {error}"));
        let bytes = fs::read(&temp_path).unwrap_or_else(|error| {
            panic!("Read temporary screenshot {}: {error}", temp_path.display())
        });
        let _ = fs::remove_file(&temp_path);
        bytes
    }

    /// Capture the full scrollable page top-to-bottom as PNG bytes (`ScreenshotMode::FullPage`).
    #[allow(dead_code)]
    #[must_use]
    pub(crate) fn capture_full_page_png_bytes(&self) -> Vec<u8> {
        self.page
            .capture_screenshot_mode(&ScreenshotMode::FullPage, &ScreenshotLimits::default())
            .unwrap_or_else(|error| panic!("Capture full-page browser screenshot: {error}"))
            .png_bytes
    }

    /// Scroll a Cascading Style Sheets (CSS) selector into view and capture only its cropped PNG.
    ///
    /// Reads `element.getBoundingClientRect()` and `window.devicePixelRatio` from the
    /// active Document Object Model (DOM), captures the viewport, and slices the element
    /// rectangle with `crop_png`.
    ///
    /// # Errors
    /// Returns an error when the selector matches no element, has empty bounds, or
    /// cropping fails.
    pub(crate) fn capture_element(&self, selector: &str) -> Result<Vec<u8>, String> {
        self.page
            .locator(selector)
            .scroll_into_view()
            .map_err(|error| format!("Scroll {selector} into view: {error}"))?;
        self.settle_reactive();

        let crop = self.element_crop_rect(selector)?;
        let full_png = self.capture_png_bytes();
        crop_png(&full_png, crop)
    }

    /// Measure a CSS selector's viewport bounds in device pixels after verifying
    /// computed visibility (`display !== 'none'`, `visibility === 'visible'`, `opacity > 0`).
    ///
    /// # Errors
    /// Returns an error when the selector matches no visible element, is hidden by
    /// computed style, or returns non-positive dimensions.
    pub(crate) fn element_crop_rect(&self, selector: &str) -> Result<VisualCrop, String> {
        let quoted = serde_json::to_string(selector)
            .map_err(|error| format!("Encode selector {selector}: {error}"))?;
        let script = format!(
            "(() => {{ \
                const el = document.querySelector({quoted}); \
                if (!el) return null; \
                const style = getComputedStyle(el); \
                const r = el.getBoundingClientRect(); \
                return {{ \
                    x: r.left, \
                    y: r.top, \
                    width: r.width, \
                    height: r.height, \
                    dpr: window.devicePixelRatio || 1, \
                    display: style.display, \
                    visibility: style.visibility, \
                    opacity: parseFloat(style.opacity || '1') \
                }}; \
            }})()"
        );
        let value = self
            .page
            .eval(&script)
            .map_err(|error| format!("Measure bounds for {selector}: {error}"))?;
        if value.is_null() {
            return Err(format!("Element not found for selector {selector}"));
        }
        let display = value
            .get("display")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        if display == "none" {
            return Err(format!("Element {selector} has computed display: none"));
        }
        let visibility = value
            .get("visibility")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        if visibility != "visible" {
            return Err(format!(
                "Element {selector} has computed visibility: {visibility}"
            ));
        }
        let opacity = value
            .get("opacity")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        if opacity <= 0.0 || opacity.is_nan() {
            return Err(format!(
                "Element {selector} has computed opacity: {opacity}"
            ));
        }
        let x = value
            .get("x")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("Missing numeric x bound for {selector}"))?;
        let y = value
            .get("y")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("Missing numeric y bound for {selector}"))?;
        let width = value
            .get("width")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("Missing numeric width bound for {selector}"))?;
        let height = value
            .get("height")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("Missing numeric height bound for {selector}"))?;
        let dpr = value
            .get("dpr")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(1.0);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "Browser devicePixelRatio fits cleanly in f32"
        )]
        let scale = dpr as f32;
        VisualCrop::from_logical(x, y, width, height, scale)
            .ok_or_else(|| format!("Element {selector} has empty bounds ({width}x{height})"))
    }
}

/// Compare a live Web capture directly against the component's audited Desktop GPUI golden
/// at `tests/visuals/<component>/desktop_gpui/references/light.png`.
#[allow(dead_code)]
pub(crate) fn assert_web_matches_desktop_golden(
    component: &str,
    case_name: &str,
    png_bytes: &[u8],
    reference_crop: Option<VisualCrop>,
    thresholds: VisualThresholds,
) -> VisualComparison {
    let root = super::visuals_root();
    let mut spec = StillVisualSpec::new(&root, component, case_name, VisualPlatform::Web)
        .against_desktop_gpui_golden(&root, "light")
        .with_thresholds(thresholds);
    if let Some(crop) = reference_crop {
        spec = spec.with_reference_crop(crop);
    }
    assert_still_matches(&spec, png_bytes)
}

fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
    let address = listener.local_addr().expect("Read bound loopback address");
    let stop = Arc::new(ShutdownSignal::new());
    let signal = Arc::clone(&stop);
    let worker = thread::spawn(move || {
        app.server(&address.to_string())
            .serve_with_listener(&listener, &signal);
    });
    (
        LoopbackServer {
            stop,
            worker: Some(worker),
        },
        address,
    )
}

fn install_console_error_hook(page: &Page<'_>) {
    page.add_init_script(
        r"
        window.__eweConsoleErrors = [];
        const originalError = console.error.bind(console);
        console.error = (...args) => {
            window.__eweConsoleErrors.push(args.map((item) => {
                if (item && typeof item === 'object') {
                    try { return JSON.stringify(item); } catch (_) { return String(item); }
                }
                return String(item);
            }).join(' '));
            originalError(...args);
        };
        ",
    )
    .expect("Install console error hook");
}
