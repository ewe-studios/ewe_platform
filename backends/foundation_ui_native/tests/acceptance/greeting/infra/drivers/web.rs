//! Observe the greeting form through the production runtime in Chromium.

use std::{
    path::Path,
    time::{Duration, Instant},
};

use foundation_browser::{BrowserDriver, BrowserError, LaunchConfig, Page};
use foundation_context::Ctx;
use foundation_ui_native::test_infrastructure::ServerStub;

use crate::{
    app,
    protocol::{BorderState, FormObservation, GreetingProtocol},
    spec::{PreparationError, PrepareGreeting},
};

pub(crate) struct BrowserGreetingDriver {
    browser: Option<BrowserDriver<'static>>,
    server: Option<ServerStub>,
    session: Option<BrowserSession>,
}

impl Default for BrowserGreetingDriver {
    fn default() -> Self {
        Self {
            browser: None,
            server: None,
            session: None,
        }
    }
}

impl PrepareGreeting for BrowserGreetingDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        let browser = blocking::unblock(try_launch_browser).await?;
        self.browser = Some(browser);
        Ok(())
    }
}

fn try_launch_browser() -> Result<BrowserDriver<'static>, BrowserError> {
    BrowserDriver::launch(LaunchConfig::default().ctx(Ctx::host()))
}

enum Command {
    Submit,
    Enter(String),
    SubmitValue,
}

struct BrowserSession {
    commands: async_channel::Sender<Command>,
    observations: async_channel::Receiver<FormObservation>,
    worker: std::thread::JoinHandle<()>,
}

impl GreetingProtocol for BrowserGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        assert!(
            self.session.is_none(),
            "start one greeting browser per case"
        );
        let browser = self.browser.take().expect("prepare the browser fixture");
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        ctx.store(foundation_ui_runtime::view::ViewIds::range(1, u32::MAX));
        let server = blocking::unblock(move || ServerStub::start(ctx, None))
            .await
            .expect("start the fixture server");
        let production = std::env::var_os("EWE_GREETING_PRODUCTION_RUNTIME").is_some();
        let runtime = if production {
            "bundle.js"
        } else {
            "bundle.tools.js"
        };
        app::server::register_index(&server, runtime);
        app::server::register_assets(&server, runtime).await;
        let (_, actions) = app::application::action_registry();
        server
            .register_actions(actions)
            .expect("register the greeting actions");
        let endpoint = server.endpoint().to_owned();
        self.server = Some(server);

        let (commands, command_queue) = async_channel::bounded(1);
        let (replies, observations) = async_channel::bounded(1);
        let worker = std::thread::spawn(move || {
            let page = browser.new_page().expect("open the greeting tab");
            let captures = std::env::var_os("EWE_GREETING_CAPTURES").map(std::path::PathBuf::from);
            if let Some(directory) = &captures {
                std::fs::create_dir_all(directory).expect("create the greeting capture directory");
            }
            let captures = captures.as_deref();
            page.goto(&format!("{endpoint}/"))
                .expect("open the greeting page");
            wait_for_app(&page, runtime);
            let observation = observe(&page);
            capture(&page, captures, "open");
            replies
                .send_blocking(observation)
                .expect("return the open form");
            while let Ok(command) = command_queue.recv_blocking() {
                let (phase, observation) = match command {
                    Command::Submit => {
                        page.locator("#submit-button")
                            .click()
                            .expect("click the submit button");
                        ("empty", wait_for_border(&page, BorderState::Error))
                    }
                    Command::Enter(text) => {
                        page.locator("#name-input")
                            .fill(&text)
                            .expect("enter the name with the keyboard");
                        let observation = wait_for_value(&page, &text);
                        // Let the last edit reply clear before the next submit.
                        std::thread::sleep(Duration::from_millis(250));
                        ("value", observation)
                    }
                    Command::SubmitValue => {
                        page.locator("#submit-button")
                            .click()
                            .expect("submit the entered value");
                        ("greeting", wait_for_greeting(&page))
                    }
                };
                capture(&page, captures, phase);
                if replies.send_blocking(observation).is_err() {
                    break;
                }
            }
        });
        self.session = Some(BrowserSession {
            commands,
            observations,
            worker,
        });
        match self
            .session
            .as_ref()
            .expect("open the browser session")
            .observations
            .recv()
            .await
        {
            Ok(observation) => observation,
            Err(error) => {
                let requests = self
                    .server
                    .as_ref()
                    .map(|server| {
                        server
                            .requests()
                            .into_iter()
                            .map(|request| {
                                (request.method.to_string(), request.request_url.url.clone())
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                panic!("observe the open greeting form: {error}; server requests: {requests:?}");
            }
        }
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        self.command(Command::Submit).await
    }

    async fn enter_and_observe(&mut self, value: &str) -> FormObservation {
        self.command(Command::Enter(value.to_owned())).await
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        self.command(Command::SubmitValue).await
    }
}

impl BrowserGreetingDriver {
    async fn command(&mut self, command: Command) -> FormObservation {
        let session = self
            .session
            .as_ref()
            .expect("open the greeting form before the next step");
        session
            .commands
            .send(command)
            .await
            .expect("send the next greeting step");
        match session.observations.recv().await {
            Ok(observation) => observation,
            Err(error) => {
                let requests = self
                    .server
                    .as_ref()
                    .map(|server| {
                        server
                            .requests()
                            .into_iter()
                            .map(|request| {
                                (request.method.to_string(), request.request_url.url.clone())
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                panic!("observe the next greeting step: {error}; server requests: {requests:?}");
            }
        }
    }
}

impl Drop for BrowserGreetingDriver {
    fn drop(&mut self) {
        if let Some(session) = self.session.take() {
            drop(session.commands);
            drop(session.worker);
        }
    }
}

fn capture(page: &Page<'_>, directory: Option<&Path>, phase: &str) {
    let Some(directory) = directory else {
        return;
    };
    page.screenshot(directory.join(format!("web-{phase}.png")))
        .expect("save the greeting browser capture");
}

fn wait_for_app(page: &Page<'_>, runtime: &str) {
    if let Err(error) = page
        .locator("#application[data-ready=true]")
        .expect()
        .timeout(Duration::from_secs(20))
        .to_be_visible()
    {
        let detail = page
            .eval(
                "JSON.stringify({ \
                 ready: document.querySelector('#application')?.dataset?.ready ?? null, \
                 errors: globalThis.__greetingErrors ?? [], \
                 text: document.body.innerText.slice(0, 300) })",
            )
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();
        panic!("wait for the browser runtime to attach: {error}: {detail}");
    }
    let runtime_requests = page
        .eval("performance.getEntriesByType('resource').map(entry => new URL(entry.name).pathname).filter(path => path.endsWith('.js')).sort()")
        .expect("read the browser script requests");
    assert_eq!(
        runtime_requests,
        serde_json::json!([format!("/app/{runtime}")]),
        "Request exactly one runtime script",
    );
}

fn observe(page: &Page<'_>) -> FormObservation {
    page.locator("#name-input")
        .expect()
        .to_be_visible()
        .expect("see the text input");
    page.locator("#submit-button")
        .expect()
        .to_be_visible()
        .expect("see the submit button");
    let measured = page
        .observe_elements(&["#name-input", "#submit-button"])
        .expect("measure the form");
    let mut elements = measured.elements.into_iter();
    let field = elements.next().flatten().expect("measure the text input");
    let button = elements
        .next()
        .flatten()
        .expect("measure the submit button");
    let value = page
        .eval("document.querySelector('#name-input').value")
        .expect("read the text input value")
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let greeting = greeting_text(page);
    FormObservation {
        value,
        field_bottom: field.bounds.y + field.bounds.height,
        button_top: button.bounds.y,
        border: border(page),
        greeting,
    }
}

fn border(page: &Page<'_>) -> BorderState {
    let color = page
        .eval("getComputedStyle(document.querySelector('#name-input')).borderTopColor")
        .expect("read the field border")
        .as_str()
        .unwrap_or_default()
        .to_owned();
    if color == "rgb(186, 26, 26)" {
        BorderState::Error
    } else {
        BorderState::Neutral
    }
}

fn greeting_text(page: &Page<'_>) -> Option<String> {
    page.eval(
        "(() => { const el = document.querySelector('#greeting-text'); \
         return el && el.getClientRects().length ? el.textContent : null; })()",
    )
    .ok()
    .and_then(|value| value.as_str().map(str::to_owned))
}

fn wait_for_border(page: &Page<'_>, expected: BorderState) -> FormObservation {
    wait_until(page, "the field border", |page| {
        (border(page) == expected).then(|| observe(page))
    })
}

fn wait_for_value(page: &Page<'_>, value: &str) -> FormObservation {
    wait_until(page, "the entered value", |page| {
        let observed = observe(page);
        (observed.value == value && observed.border == BorderState::Neutral).then_some(observed)
    })
}

fn wait_for_greeting(page: &Page<'_>) -> FormObservation {
    wait_until(page, "the greeting modal", |page| {
        greeting_text(page).map(|greeting| FormObservation {
            value: String::new(),
            field_bottom: 0.0,
            button_top: 0.0,
            border: BorderState::Neutral,
            greeting: Some(greeting),
        })
    })
}

fn wait_until(
    page: &Page<'_>,
    what: &str,
    mut check: impl FnMut(&Page<'_>) -> Option<FormObservation>,
) -> FormObservation {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(observed) = check(page) {
            return observed;
        }
        if Instant::now() >= deadline {
            let detail = page
                .eval(
                    "JSON.stringify((() => { \
                     const input = document.querySelector('#name-input'); \
                     const button = document.querySelector('#submit-button'); \
                     return { \
                       input: input && { value: input.value, classes: input.className, \
                         change: input.getAttribute('primal:onchange'), \
                         submit: input.getAttribute('primal:onsubmit'), \
                         border: getComputedStyle(input).borderTopColor }, \
                       button: button && { classes: button.className }, \
                       errors: globalThis.__greetingErrors ?? [], \
                       text: document.body.innerText.slice(0, 200) }; \
                     })())",
                )
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default();
            panic!("The host did not show {what} before the deadline: {detail}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
