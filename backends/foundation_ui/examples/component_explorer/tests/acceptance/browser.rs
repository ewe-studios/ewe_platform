mod language;
mod media;
mod portable_frames;
mod routing;

use std::{net::TcpListener, path::Path, sync::Arc, thread, time::Duration};

use foundation_browser::{supervisor::TestBrowserProfile, web, BrowserDriver, LaunchConfig, Page};
use foundation_context::Ctx;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui_http::http::{
    get,
    native::handlers::static_file::{StaticFileConfig, StaticFileHandler},
    shared::app::HttpApp,
    Serve, ShutdownSignal,
};

pub(crate) const TIMEOUT: Duration = Duration::from_secs(8);
pub(crate) const POLL: Duration = Duration::from_millis(25);

pub(crate) struct Loopback {
    stop: Arc<ShutdownSignal>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for Loopback {
    fn drop(&mut self) {
        self.stop.turn_on();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub(crate) fn read(page: &Page<'_>, name: &str, text: &str) {
    let selector = format!("#{name}");
    let locator = page.locator(&selector);
    block_on_future_scoped(page.wait_for_observation(text, TIMEOUT, POLL, || {
        locator.text().map(|actual| (actual == text).then_some(()))
    }))
    .unwrap_or_else(|error| panic!("Read {selector}: {error}. Observed: {:?}", locator.text()));
}

#[cfg(feature = "overlap-acceptance")]
pub(super) fn command(page: &Page<'_>, expected: &str) {
    read(page, "file-command", expected);
    let command = page.locator("button#file-command");
    assert_eq!(
        command.attribute("aria-label").unwrap().as_deref(),
        Some(expected)
    );
}

pub(super) fn capture(page: &Page<'_>, mode: &str, case: &str) {
    if let Some(directory) = std::env::var_os("EWE_EXPLORER_CAPTURES") {
        page.screenshot(Path::new(&directory).join(format!("{mode}-{case}.png")))
            .unwrap();
    }
}

pub(crate) fn wait_until_ready(page: &Page<'_>) {
    block_on_future_scoped(
        page.wait_for_observation("explorer ready", TIMEOUT, POLL, || {
            page.eval("document.getElementById('application')?.dataset.ready === 'true'")
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
        }),
    )
    .unwrap();
}

pub(super) fn assert_focused(page: &Page<'_>, name: &str) {
    assert_eq!(page.eval("document.activeElement.id").unwrap(), name);
}

pub(crate) fn click(page: &Page<'_>, name: &str) {
    let selector = format!("#{name}");
    let control = page.locator(&selector);
    control.scroll_into_view().unwrap();
    control.click().unwrap();
}

/// Assert that `selector` matches a rendered, visible, non-occluded control in the live DOM.
#[allow(dead_code)]
pub(crate) fn assert_rendered_control(page: &Page<'_>, selector: &str) {
    let quoted = serde_json::to_string(selector)
        .unwrap_or_else(|error| panic!("Encode selector {selector}: {error}"));
    let script = format!(
        "(() => {{ \
            const el = document.querySelector({quoted}); \
            if (!el) return {{ ok: false, reason: 'element not found' }}; \
            el.scrollIntoView({{ block: 'center', inline: 'center' }}); \
            const style = getComputedStyle(el); \
            if (style.display === 'none') return {{ ok: false, reason: 'display is none' }}; \
            if (style.visibility !== 'visible') return {{ ok: false, reason: 'visibility is ' + style.visibility }}; \
            const opacity = parseFloat(style.opacity || '1'); \
            if (!(opacity > 0)) return {{ ok: false, reason: 'opacity is ' + style.opacity }}; \
            const rect = el.getBoundingClientRect(); \
            if (!(rect.width > 0 && rect.height > 0)) {{ \
                return {{ ok: false, reason: 'empty bounds ' + rect.width + 'x' + rect.height }}; \
            }} \
            const cx = rect.left + rect.width / 2; \
            const cy = rect.top + rect.height / 2; \
            const hit = document.elementFromPoint(cx, cy); \
            if (!hit) {{ \
                return {{ ok: false, reason: 'elementFromPoint returned null at (' + Math.round(cx) + ',' + Math.round(cy) + ')' }}; \
            }} \
            if (hit !== el && !el.contains(hit)) {{ \
                const hitDesc = hit.tagName.toLowerCase() \
                    + (hit.id ? '#' + hit.id : '') \
                    + (hit.className && typeof hit.className === 'string' ? '.' + hit.className.trim().split(/\\s+/).join('.') : ''); \
                return {{ ok: false, reason: 'occluded at center by ' + hitDesc }}; \
            }} \
            return {{ ok: true }}; \
        }})()"
    );
    let result = page
        .eval(&script)
        .unwrap_or_else(|error| panic!("Check rendered control {selector}: {error}"));
    let ok = result
        .get("ok")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    if !ok {
        let reason = result
            .get("reason")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("unknown render failure");
        panic!("Control {selector} failed rendered visibility check: {reason}");
    }
}

/// Navigate directly to `/components/<slug>` and assert that the target panel renders cleanly.
#[allow(dead_code)]
pub(crate) fn open_component_route(page: &Page<'_>, address: &str, slug: &str, panel_key: &str) {
    let trimmed = slug.trim_start_matches('/');
    let url = format!("{address}/components/{trimmed}");
    page.goto(&url)
        .unwrap_or_else(|error| panic!("Navigate to component route {url}: {error}"));
    wait_until_ready(page);
    read(page, "panel-title", panel_key);
    assert_rendered_control(page, "#panel-title");
}

/// Assert that the active page logged zero uncaught exceptions or console errors.
pub(crate) fn assert_no_browser_errors(page: &Page<'_>, context: &str) {
    let script_errors = page.script_errors().expect("Read browser script errors");
    assert!(
        script_errors.is_empty(),
        "Unexpected page script errors during {context}: {script_errors:?}"
    );
    let console_errors = page
        .eval("window.__eweConsoleErrors || []")
        .expect("Read captured console.error calls");
    let entries = console_errors
        .as_array()
        .expect("Captured console errors must be a JSON array");
    assert!(
        entries.is_empty(),
        "Unexpected console.error calls during {context}: {entries:?}"
    );
    let cdp_console_errors = page.console_errors().expect("Read browser console errors");
    assert!(
        cdp_console_errors.is_empty(),
        "Unexpected browser console errors during {context}: {cdp_console_errors:?}"
    );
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

fn open_stories(page: &Page<'_>) {
    let section = page.locator("#story-section");
    if !section.is_visible().unwrap() {
        click(page, "catalog-stories");
        block_on_future_scoped(
            page.wait_for_observation("Stories section", TIMEOUT, POLL, || {
                section.is_visible().map(|visible| visible.then_some(()))
            }),
        )
        .expect("Open the Stories section");
    }
}

pub(super) fn open_story(page: &Page<'_>, name: &str) {
    open_stories(page);
    click(page, name);
}

pub(crate) fn run_browser(
    app: HttpApp<Arc<dyn Serve>>,
    ctx: Ctx,
    check: impl FnOnce(&BrowserDriver, &Page<'_>, &str),
) {
    let (_service, address) = serve_loopback(app);
    with_browser(ctx, &format!("http://{address}"), check);
}

/// Run a live browser test that intentionally triggers exact expected `console.error` payloads.
pub(crate) fn run_browser_expecting_console_errors(
    app: HttpApp<Arc<dyn Serve>>,
    ctx: Ctx,
    expected_substrings: &[&str],
    check: impl FnOnce(&BrowserDriver, &Page<'_>, &str),
) {
    let (_service, address) = serve_loopback(app);
    let url = format!("http://{address}");
    let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx).unwrap();
    let config = LaunchConfig::default()
        .ctx(ctx)
        .headless(!web::is_headful())
        .test_profile(profile);
    let browser = BrowserDriver::launch(config).unwrap();
    let page = browser.new_page().unwrap();
    install_console_error_hook(&page);
    check(&browser, &page, &url);
    let script_errors = page.script_errors().expect("Read browser script errors");
    assert!(
        script_errors.is_empty(),
        "Unexpected page script errors during {url}: {script_errors:?}"
    );
    let console_errors = page
        .eval("window.__eweConsoleErrors || []")
        .expect("Read captured console.error calls");
    let entries = console_errors
        .as_array()
        .expect("Captured console errors must be a JSON array");
    assert_eq!(
        entries.len(),
        expected_substrings.len(),
        "Expected {} console.error call(s) during {url}, got {}: {entries:?}",
        expected_substrings.len(),
        entries.len()
    );
    for (entry, expected) in entries.iter().zip(expected_substrings.iter()) {
        let text = entry.as_str().unwrap_or_default();
        assert!(
            text.contains(expected),
            "Expected console.error containing {expected:?} during {url}, got {text:?}"
        );
    }
    let cdp_console_errors = page.console_errors().expect("Read browser console errors");
    assert_eq!(
        cdp_console_errors.len(),
        expected_substrings.len(),
        "Expected {} CDP console error(s) during {url}, got {}: {cdp_console_errors:?}",
        expected_substrings.len(),
        cdp_console_errors.len()
    );
    drop(page);
    browser.close().expect("Close the isolated browser");
}

pub(crate) fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (Loopback, std::net::SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let stop = Arc::new(ShutdownSignal::new());
    let signal = Arc::clone(&stop);
    let worker = thread::spawn(move || {
        app.server(&address.to_string())
            .serve_with_listener(&listener, &signal);
    });
    (
        Loopback {
            stop,
            worker: Some(worker),
        },
        address,
    )
}

pub(super) fn with_browser(
    ctx: Ctx,
    address: &str,
    check: impl FnOnce(&BrowserDriver, &Page<'_>, &str),
) {
    let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx).unwrap();
    let config = LaunchConfig::default()
        .ctx(ctx)
        .headless(!web::is_headful())
        .test_profile(profile);
    let browser = BrowserDriver::launch(config).unwrap();
    let page = browser.new_page().unwrap();
    install_console_error_hook(&page);
    check(&browser, &page, address);
    assert_no_browser_errors(&page, address);
    drop(page);
    browser.close().expect("Close the isolated browser");
}

#[cfg(feature = "overlap-acceptance")]
pub(super) fn check_direction(page: &Page<'_>, id: &str, tag: &str) {
    let direction = if tag == "ar" { "rtl" } else { "ltr" };
    let root = page.locator(&format!("#{id}"));
    assert_eq!(root.attribute("lang").unwrap().as_deref(), Some(tag));
    assert_eq!(root.attribute("dir").unwrap().as_deref(), Some(direction));
    let child = if id == "language-case" {
        "file-command"
    } else {
        "catalog-title"
    };
    assert_eq!(
        page.eval(&format!(
            "getComputedStyle(document.getElementById('{child}')).direction"
        ))
        .unwrap(),
        direction
    );
    if id == "language-case" {
        let on_right = page.eval("(() => { const body = document.getElementById('language-content').getBoundingClientRect(); const button = document.getElementById('file-command').getBoundingClientRect(); return button.left + button.width / 2 > body.left + body.width / 2; })()")
            .unwrap();
        assert_eq!(on_right.as_bool(), Some(direction == "rtl"));
    }
}

pub(super) fn local_app(ctx: Ctx) -> HttpApp<Arc<dyn Serve>> {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("web/dist");
    let index = dist.join("index.html");
    assert!(
        index.is_file(),
        "Build the Component Explorer with ewe_ui build --target web"
    );
    let mut app = HttpApp::with_context(ctx);
    app.router
        .at(
            "/",
            get(StaticFileHandler::file(index, StaticFileConfig::default())),
        )
        .unwrap();
    app.router
        .at("/*", get(StaticFileHandler::new(dist)))
        .unwrap();
    app
}
