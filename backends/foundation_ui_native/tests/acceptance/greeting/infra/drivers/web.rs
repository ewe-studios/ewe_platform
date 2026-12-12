//! Observe the greeting form through the production runtime in Chromium.

use std::{path::Path, time::Duration};

use foundation_browser::web::{self, Runtime};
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
    BrowserDriver::launch(LaunchConfig::default().ctx(foundation_core::env::host()))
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
            Runtime::Production
        } else {
            Runtime::Tools
        };
        app::server::register_index(&server, runtime.file());
        app::server::register_assets(&server, runtime.file()).await;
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
            web::wait_for_application(&page, runtime).expect("wait for the requested runtime");
            let observation = observe(&page);
            capture(&page, captures, "open");
            replies
                .send_blocking(observation)
                .expect("return the open form");
            while let Ok(command) = command_queue.recv_blocking() {
                let (phase, observation) = match command {
                    Command::Submit => {
                        page.form("#greeting-form")
                            .control("#submit-button")
                            .click()
                            .expect("click the submit button");
                        ("empty", wait_for_border(&page, BorderState::Error))
                    }
                    Command::Enter(text) => {
                        page.form("#greeting-form")
                            .control("#name-input")
                            .fill(&text)
                            .expect("enter the name with the keyboard");
                        let observation = wait_for_value(&page, &text);
                        // Let the last edit reply clear before the next submit.
                        assert!(
                            page.wait_for_reactive(250, 10_000)
                                .expect("observe the final edit"),
                            "the final edit must settle"
                        );
                        ("value", observation)
                    }
                    Command::SubmitValue => {
                        page.form("#greeting-form")
                            .control("#submit-button")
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

fn observe(page: &Page<'_>) -> FormObservation {
    let form = page
        .form("#greeting-form")
        .observe("#name-input", "#submit-button")
        .expect("measure the greeting form");
    let border = form
        .classify_border(&[
            (BorderState::Error, "rgb(186, 26, 26)"),
            (BorderState::Neutral, "rgb(119, 105, 133)"),
        ])
        .expect("classify the greeting field border");
    FormObservation {
        value: form.value,
        field_bottom: form.field_bottom,
        button_top: form.button_top,
        border,
        greeting: web::visible_text(page, "#greeting-text").expect("observe the greeting text"),
    }
}

fn wait_for_border(page: &Page<'_>, expected: BorderState) -> FormObservation {
    wait_until(page, "the field border", |form| form.border == expected)
}

fn wait_for_value(page: &Page<'_>, value: &str) -> FormObservation {
    wait_until(page, "the entered value", |form| {
        form.value == value && form.border == BorderState::Neutral
    })
}

fn wait_for_greeting(page: &Page<'_>) -> FormObservation {
    let greeting = foundation_core::valtron::block_on_future_scoped(page.wait_for_observation(
        "the greeting modal",
        Duration::from_secs(10),
        Duration::from_millis(50),
        || web::visible_text(page, "#greeting-text"),
    ))
    .expect("observe the greeting modal");
    FormObservation {
        value: String::new(),
        field_bottom: 0.0,
        button_top: 0.0,
        border: BorderState::Neutral,
        greeting: Some(greeting),
    }
}

fn wait_until(
    page: &Page<'_>,
    what: &str,
    accept: impl Fn(&FormObservation) -> bool,
) -> FormObservation {
    foundation_core::valtron::block_on_future_scoped(page.wait_for_observation(
        what,
        Duration::from_secs(10),
        Duration::from_millis(50),
        || {
            let form = observe(page);
            Ok(accept(&form).then_some(form))
        },
    ))
    .expect("observe the greeting form before the deadline")
}
