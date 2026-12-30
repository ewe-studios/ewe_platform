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
    check(&browser, &page, address);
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
