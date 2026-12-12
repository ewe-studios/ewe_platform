//! Observe the shared view through the production runtime in Chromium.

use super::{
    shared::{
        self,
        application::{hello_theme, IndexView},
        register_index_with_runtime,
    },
    HelloObservation, HelloProtocol, PreparationError, PrepareHello, RemoteObservation,
};
use std::{panic::AssertUnwindSafe, time::Duration};

use foundation_browser::{
    web::{ApplicationPage, Runtime},
    BrowserDriver, BrowserError,
};
use foundation_context::Ctx;
use foundation_ui_native::test_infrastructure::{
    IndexRepresentation, RemoteApplication, ServerStub,
};
use futures_util::FutureExt;

#[derive(Default)]
pub(super) struct BrowserHelloDriver {
    browser: Option<BrowserDriver<'static>>,
}

impl PrepareHello for BrowserHelloDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        let browser = blocking::unblock(try_launch_browser).await?;
        self.browser = Some(browser);
        Ok(())
    }
}

impl HelloProtocol for BrowserHelloDriver {
    async fn open_and_observe(&mut self) -> HelloObservation {
        let browser = self.browser.take().expect("prepare the browser fixture");
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        let mut server = blocking::unblock(move || ServerStub::start(ctx, None))
            .await
            .expect("start the fixture server");
        let runtime = selected_runtime();
        register_index_with_runtime(
            &server,
            IndexView::new(
                "hello",
                super::shared::application::IndexSource::ServerBacked,
            ),
            false,
            runtime,
        );
        register_assets_with_runtime(&server, runtime).await;
        let endpoint = server.endpoint().to_owned();
        let observation =
            blocking::unblock(move || observe_local(&browser, &endpoint, runtime)).await;
        server.shutdown().await.expect("stop the fixture server");
        observation
    }
}

fn selected_runtime() -> Runtime {
    if std::env::var_os("EWE_HELLO_PRODUCTION_RUNTIME").is_some() {
        Runtime::Production
    } else {
        Runtime::Tools
    }
}

async fn register_assets_with_runtime(server: &ServerStub, runtime: Runtime) {
    server
        .register_asset(
            runtime.file(),
            "text/javascript",
            foundation_browser::web::runtime_source(runtime).to_vec(),
        )
        .expect("register the browser runtime");
    server
        .register_asset(
            "theme.json",
            "application/json",
            hello_theme().native_manifest().into_bytes(),
        )
        .expect("register the fixture route");
    let status = server
        .prepare_asset(
            "theme.css",
            "text/css",
            foundation_browser::web::application_stylesheet(&hello_theme().to_css()).into_bytes(),
        )
        .await
        .expect("prepare the fixture stylesheet");
    assert_eq!(
        status,
        foundation_ui_native::test_infrastructure::Status::NoContent
    );
}

fn try_launch_browser() -> Result<BrowserDriver<'static>, BrowserError> {
    foundation_browser::web::launch(Ctx::host())
}

fn observe_local(
    browser: &BrowserDriver<'_>,
    endpoint: &str,
    runtime: Runtime,
) -> HelloObservation {
    let page = ApplicationPage::open(browser, &format!("{endpoint}/"), runtime)
        .expect("open the Hello tab");
    let element = page.page().locator("#shared-hello");
    let text = match element.expect().to_be_visible() {
        Ok(()) if runtime == Runtime::Production => {
            element.text().expect("read the production greeting")
        }
        Ok(()) => {
            page.observe(&["#shared-hello"])
                .expect("measure the visible greeting")
                .elements
                .into_iter()
                .next()
                .flatten()
                .expect("read the visible greeting")
                .text
        }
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

#[derive(Default)]
pub(super) struct RemoteBrowserDriver {
    session: Option<BrowserSession>,
}

struct BrowserSession {
    requests: async_channel::Sender<()>,
    observations: async_channel::Receiver<RemoteObservation>,
    worker: blocking::Task<()>,
}

impl BrowserSession {
    async fn close(self) {
        let Self {
            requests,
            observations,
            worker,
        } = self;
        drop(requests);
        worker.await;
        drop(observations);
    }
}

impl PrepareHello for RemoteBrowserDriver {}

impl RemoteApplication for RemoteBrowserDriver {
    type Index = IndexView;

    async fn configure(server: &ServerStub, index: IndexView) -> IndexRepresentation {
        shared::register_index(server, index, false);
        register_assets_with_runtime(server, Runtime::Tools).await;
        IndexRepresentation::WebDocument
    }

    async fn open(&mut self, server: &ServerStub) -> RemoteObservation {
        let (requests, commands) = async_channel::bounded(1);
        let (replies, observations) = async_channel::bounded(1);
        let endpoint = server.endpoint().to_owned();
        let worker = blocking::unblock(move || {
            let browser = try_launch_browser().expect("launch Chromium for the remote fixture");
            let page = ApplicationPage::open(
                &browser,
                &format!("{}/", endpoint.trim_end_matches('/')),
                Runtime::Tools,
            )
            .expect("open the server page");
            let (initial, local_identity) = observe(&page, "initial");
            let previous = initial.server_text.clone();
            replies
                .send_blocking(initial)
                .expect("return initial browser observation");

            if commands.recv_blocking().is_ok() {
                page.wait_for_text_change(SERVER_GREETING, &previous, Duration::from_secs(5))
                    .expect("observe the streamed browser greeting");
                let (updated, updated_local_identity) = observe(&page, "updated");
                assert_eq!(
                    local_identity, updated_local_identity,
                    "Keep the upper element after the update",
                );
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
        session.close().await;
    }

    async fn abort(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(session) = self.session.take() {
            if let Err(panic) = AssertUnwindSafe(session.close()).catch_unwind().await {
                let message = panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap_or("The browser worker panicked");
                return Err(std::io::Error::other(message.to_owned()).into());
            }
        }
        Ok(())
    }
}

const LOCAL_GREETING: &str = "#hello-local #local-hello";
const SERVER_GREETING: &str = "#hello-server #shared-hello";

fn observe(page: &ApplicationPage<'_>, phase: &str) -> (RemoteObservation, u64) {
    for selector in [LOCAL_GREETING, SERVER_GREETING] {
        page.page()
            .locator(selector)
            .expect()
            .to_be_visible()
            .unwrap_or_else(|error| {
                panic!(
                    "greeting not visible: {error:?}, document: {:?}",
                    page.page().eval("document.body.innerText")
                )
            });
    }
    let measured = page
        .observe(&[LOCAL_GREETING, SERVER_GREETING])
        .expect("measure the browser greetings");
    let mut elements = measured.elements.into_iter();
    let local = elements.next().flatten().expect("read the local greeting");
    let server = elements.next().flatten().expect("read the server greeting");

    if let Some(captures) = std::env::var_os("EWE_HELLO_SERVER_CAPTURES") {
        page.screenshot(std::path::PathBuf::from(captures).join(format!("server-web-{phase}.png")))
            .expect("save the browser server screenshot");
    }
    (
        RemoteObservation {
            local_text: local.text,
            server_text: server.text,
            local_top: local.bounds.y,
            server_top: server.bounds.y,
            session: measured.document,
        },
        local.identity,
    )
}
