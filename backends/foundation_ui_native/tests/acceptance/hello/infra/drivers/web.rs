//! Observe the shared view through the production runtime in Chromium.

use super::shared::{application::IndexView, register_index};
use super::{HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};
use foundation_browser::{BrowserDriver, BrowserError, LaunchConfig, Page};
use foundation_context::Ctx;
use foundation_ui_native::test_infrastructure::ServerStub;

pub(super) struct BrowserHelloDriver {
    browser: Option<blocking::Task<BrowserDriver<'static>>>,
}

impl Default for BrowserHelloDriver {
    fn default() -> Self {
        Self {
            browser: Some(blocking::unblock(launch_browser)),
        }
    }
}

impl HelloProtocol for BrowserHelloDriver {
    async fn open_and_observe(&mut self, frames: &[u8]) -> HelloObservation {
        let browser = self.browser.take().expect("open this fixture once").await;
        let _ = frames;
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        let mut server = blocking::unblock(move || ServerStub::start(ctx, None))
            .await
            .expect("start the fixture server");
        register_index(
            &server,
            IndexView::new(
                "hello",
                super::shared::application::IndexSource::ServerBacked,
            ),
            false,
        );
        register_assets(&server).await;
        let endpoint = server.endpoint().to_owned();
        let observation = blocking::unblock(move || observe_local(&browser, &endpoint)).await;
        server.shutdown().await.expect("stop the fixture server");
        observation
    }
}

pub(super) async fn register_assets(server: &ServerStub) {
    for (name, data) in ASSETS {
        server
            .register_asset(name, "text/javascript", data.to_vec())
            .expect("register the fixture route");
    }
    server
        .register_asset(
            "theme.json",
            "application/json",
            super::hello_theme().native_manifest().into_bytes(),
        )
        .expect("register the fixture route");
    let status = server
        .prepare_asset("theme.css", "text/css", stylesheet().into_bytes())
        .await
        .expect("prepare the fixture stylesheet");
    assert_eq!(
        status,
        foundation_ui_native::test_infrastructure::Status::NoContent
    );
}

pub(super) fn stylesheet() -> String {
    let theme = super::hello_theme();
    format!(
        "html,body,#application{{height:100%;margin:0;font-family:system-ui,sans-serif}}
*,*::before,*::after{{box-sizing:border-box}}
{}
{}",
        foundation_ui_wire::vocab::CORE_CSS,
        theme.to_css(),
    )
}

fn launch_browser() -> BrowserDriver<'static> {
    BrowserDriver::launch(LaunchConfig::default().ctx(Ctx::host()))
        .expect("launch Chromium for the Hello fixture")
}

fn observe_local(browser: &BrowserDriver<'_>, endpoint: &str) -> HelloObservation {
    let page = browser.new_page().expect("open the Hello tab");
    page.goto(&format!("{endpoint}/"))
        .expect("open the Hello page");
    wait_for_app(&page);
    let element = page.locator("#shared-hello");
    let text = match element.expect().to_be_visible() {
        Ok(()) => element.text().expect("read the visible text"),
        Err(BrowserError::Assertion { .. }) => String::new(),
        Err(error) => panic!("observe the browser view: {error}"),
    };
    if let Some(path) = std::env::var_os("EWE_WEB_HELLO_SCREENSHOT") {
        page.screenshot(path)
            .expect("capture the rendered browser view");
    }
    HelloObservation {
        text,
        native_window: false,
    }
}

macro_rules! runtime_asset {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!(
                "../../../../../../foundation_wasm_ui/runtimes/",
                $name
            ))
            .as_slice(),
        )
    };
}

pub(super) const ASSETS: &[(&str, &[u8])] = &[
    ("hello.js", include_bytes!("../../app/web/hello.js")),
    runtime_asset!("foundation-ui-actions.js"),
    runtime_asset!("foundation-ui-bootstrap.js"),
    runtime_asset!("foundation-ui-behaviours.js"),
    runtime_asset!("foundation-ui-frames.js"),
    runtime_asset!("foundation-ui-live.js"),
    runtime_asset!("foundation-ui-recovery.js"),
    runtime_asset!("foundation-ui-vocab.js"),
    runtime_asset!("foundation-ui-wire.js"),
    runtime_asset!("foundation-wasm-ui.js"),
];

#[derive(Default)]
pub(super) struct RemoteBrowserDriver {
    session: Option<BrowserSession>,
}

struct BrowserSession {
    requests: async_channel::Sender<()>,
    observations: async_channel::Receiver<RemoteObservation>,
    worker: blocking::Task<()>,
}

impl RemoteHelloProtocol for RemoteBrowserDriver {
    async fn open(&mut self, endpoint: &str) -> RemoteObservation {
        let (requests, commands) = async_channel::bounded(1);
        let (replies, observations) = async_channel::bounded(1);
        let endpoint = endpoint.to_owned();
        let worker = blocking::unblock(move || {
            let browser = launch_browser();
            let page = browser.new_page().expect("open the browser tab");
            page.goto(&format!("{}/", endpoint.trim_end_matches('/')))
                .expect("open the server page");
            wait_for_app(&page);
            let initial = observe(&page, "initial");
            let previous = serde_json::json!(initial.server_text);
            page.eval("window.helloUpperForObservation = document.querySelector('#local-hello')")
                .expect("remember the initial upper element");
            replies
                .send_blocking(initial)
                .expect("return initial browser observation");

            if commands.recv_blocking().is_ok() {
                page.eval(&format!(
                    r##"(() => {{
                  const mount = document.querySelector("#application");
                  const inspect = () => {{
                    const label = mount.querySelector("#shared-hello");
                    if (label && label.textContent !== {previous}) {{
                      mount.dataset.greetingChanged = "yes";
                      observer.disconnect();
                    }}
                  }};
                  const observer = new MutationObserver(inspect);
                  observer.observe(mount, {{childList: true, subtree: true, characterData: true}});
                  inspect();
                }})()"##,
                ))
                .expect("observe the existing view for a text update");
                page.locator("#application[data-greeting-changed=yes]")
                    .expect()
                    .to_be_visible()
                    .expect("observe the streamed browser greeting");
                assert_eq!(
                    page.eval("window.helloUpperForObservation === document.querySelector('#local-hello')")
                        .expect("observe the identity of the upper element")
                        .as_bool(),
                    Some(true),
                );
                let updated = observe(&page, "updated");
                replies
                    .send_blocking(updated)
                    .expect("return updated browser observation");
            }
        });
        let session = self.session.insert(BrowserSession {
            requests,
            observations,
            worker,
        });
        session
            .observations
            .recv()
            .await
            .expect("open and observe the server page")
    }

    async fn observe_update(&mut self) -> RemoteObservation {
        let session = self
            .session
            .as_ref()
            .expect("open the browser before observing the update");
        session
            .requests
            .send(())
            .await
            .expect("wait for the browser to observe the update");
        session
            .observations
            .recv()
            .await
            .expect("observe the browser update")
    }
    async fn finish(&mut self) {
        let session = self
            .session
            .take()
            .expect("open the browser before finishing");
        drop(session.requests);
        session.worker.await;
    }
}

fn wait_for_app(page: &Page<'_>) {
    page.locator("#application[data-ready=true]")
        .expect()
        .to_be_visible()
        .expect("wait for the browser runtime to attach");
}

fn observe(page: &Page<'_>, phase: &str) -> RemoteObservation {
    let local = page.locator("#hello-local #local-hello");
    let label = page.locator("#hello-server #shared-hello");
    local
        .expect()
        .to_be_visible()
        .expect("observe the upper local greeting");
    label.expect().to_be_visible().unwrap_or_else(|error| {
        panic!(
            "greeting not visible: {error:?}, document: {:?}",
            page.eval("document.body.innerText")
        )
    });
    if let Some(captures) = std::env::var_os("EWE_HELLO_SERVER_CAPTURES") {
        page.screenshot(std::path::PathBuf::from(captures).join(format!("server-web-{phase}.png")))
            .expect("save the browser server screenshot");
    }
    RemoteObservation {
        local_text: local.text().expect("read the local greeting"),
        server_text: label.text().expect("read the server greeting"),
        local_top: element_top(page, "#hello-local #local-hello"),
        server_top: element_top(page, "#hello-server #shared-hello"),
        session: page
            .eval("String(performance.timeOrigin)")
            .expect("read the document identity")
            .as_str()
            .expect("identify this browser document")
            .to_owned(),
    }
}

fn element_top(page: &Page<'_>, selector: &str) -> f64 {
    let selector = serde_json::json!(selector);
    page.eval(&format!(
        "document.querySelector({selector}).getBoundingClientRect().top"
    ))
    .expect("read the location of the visible greeting")
    .as_f64()
    .expect("read the greeting's top coordinate")
}
