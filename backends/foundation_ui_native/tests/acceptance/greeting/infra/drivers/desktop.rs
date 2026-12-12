//! Observe the greeting form in a real macOS desktop window.

use std::{
    ffi::OsStr,
    process::Command,
    time::{Duration, Instant},
};

use foundation_context::Ctx;
use foundation_ui_native::test_infrastructure::{
    desktop::{
        BorderSample, DesktopApplication, ElementRole, ElementSelector, WindowRequest, WindowStep,
    },
    ServerStub,
};

use crate::{
    app,
    protocol::{BorderState, FormObservation, GreetingProtocol},
    spec::PrepareGreeting,
};

const FIELD: &str = "name-input";
const BUTTON: &str = "submit-button";
const GREETING: &str = "greeting-text";
const RED: [u8; 3] = [0xba, 0x1a, 0x1a];
const NEUTRAL: [u8; 3] = [0x77, 0x69, 0x85];

pub(crate) struct DesktopGreetingDriver {
    app: Option<DesktopApplication>,
    server: Option<ServerStub>,
}

impl Default for DesktopGreetingDriver {
    fn default() -> Self {
        Self {
            app: None,
            server: None,
        }
    }
}

impl PrepareGreeting for DesktopGreetingDriver {}

impl GreetingProtocol for DesktopGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        assert!(self.app.is_none(), "start one desktop window per case");
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        ctx.store(foundation_ui_runtime::view::ViewIds::range(1, u32::MAX));
        let server = blocking::unblock(move || ServerStub::start(ctx, None))
            .await
            .expect("start the fixture server");
        let (_, actions) = app::application::action_registry();
        server
            .register_actions(actions)
            .expect("register the greeting actions");
        let endpoint = server.endpoint().to_owned();
        let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-desktop-greeting"));
        command.args([OsStr::new("--server"), OsStr::new(&endpoint)]);
        let app = DesktopApplication::launch(command)
            .await
            .expect("Launch the greeting desktop process");
        self.app = Some(app);
        self.server = Some(server);
        self.observe("open", Vec::new(), None, None).await
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        self.observe(
            "empty",
            vec![WindowStep::Press {
                id: BUTTON.to_owned(),
            }],
            Some(BorderState::Error),
            None,
        )
        .await
    }

    async fn enter_and_observe(&mut self, value: &str) -> FormObservation {
        let mut observed = self
            .observe(
                "value",
                vec![
                    WindowStep::Press {
                        id: FIELD.to_owned(),
                    },
                    WindowStep::TypeText {
                        text: value.to_owned(),
                    },
                ],
                Some(BorderState::Neutral),
                None,
            )
            .await;
        // The accessibility value can trail the rendered text by one update.
        let deadline = Instant::now() + Duration::from_secs(5);
        while observed.value != value && Instant::now() < deadline {
            blocking::unblock(|| std::thread::sleep(Duration::from_millis(100))).await;
            observed = self
                .observe("value", Vec::new(), Some(BorderState::Neutral), None)
                .await;
        }
        observed
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        self.observe(
            "greeting",
            vec![WindowStep::Press {
                id: BUTTON.to_owned(),
            }],
            None,
            Some(GREETING),
        )
        .await
    }
}

impl DesktopGreetingDriver {
    async fn observe(
        &mut self,
        phase: &str,
        steps: Vec<WindowStep>,
        border: Option<BorderState>,
        greeting: Option<&str>,
    ) -> FormObservation {
        let capture = std::env::var_os("EWE_GREETING_CAPTURES").map(|directory| {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).expect("create the greeting capture directory");
            directory.join(format!("desktop-{phase}.png"))
        });
        let mut required = vec![
            ElementSelector {
                id: FIELD.to_owned(),
                role: ElementRole::TextField,
                require_bounds: true,
                border: border.map(|state| BorderSample {
                    colors: vec![color(state)],
                    tolerance: 32,
                }),
            },
            ElementSelector {
                id: BUTTON.to_owned(),
                role: ElementRole::Button,
                require_bounds: true,
                border: None,
            },
        ];
        if let Some(id) = greeting {
            required.push(ElementSelector {
                id: id.to_owned(),
                role: ElementRole::Text,
                require_bounds: true,
                border: None,
            });
        }
        let app = self.app.as_mut().expect("open the greeting window");
        let diagnostic = capture
            .as_ref()
            .map(|path| path.with_file_name("desktop-failure.png"));
        let observed = match app
            .observe(WindowRequest {
                required,
                steps,
                capture,
                timeout_millis: 60_000,
                ..WindowRequest::default()
            })
            .await
        {
            Ok(observed) => observed,
            Err(error) => {
                let _ = app
                    .observe(WindowRequest {
                        required: vec![ElementSelector {
                            id: "foundation-splash".to_owned(),
                            role: ElementRole::Image,
                            require_bounds: false,
                            border: None,
                        }],
                        capture: diagnostic,
                        timeout_millis: 5_000,
                        ..WindowRequest::default()
                    })
                    .await;
                panic!("Observe the greeting window: {error}");
            }
        };
        let field = &observed.elements[FIELD];
        let button = &observed.elements[BUTTON];
        let measured_border = field.border.map(|pixel| {
            if near(pixel, RED) {
                BorderState::Error
            } else {
                BorderState::Neutral
            }
        });
        let field_bounds = field.bounds.expect("Measure the text input");
        let button_bounds = button.bounds.expect("Measure the submit button");
        FormObservation {
            value: field.text.clone(),
            field_bottom: field_bounds.y + field_bounds.height,
            button_top: button_bounds.y,
            border: border
                .and_then(|_| measured_border)
                .unwrap_or(BorderState::Neutral),
            greeting: greeting.map(|id| observed.elements[id].text.clone()),
        }
    }
}

fn color(state: BorderState) -> [u8; 3] {
    match state {
        BorderState::Neutral => NEUTRAL,
        BorderState::Error => RED,
    }
}

fn near(actual: [u8; 3], expected: [u8; 3]) -> bool {
    actual
        .iter()
        .zip(expected)
        .all(|(actual, expected)| actual.abs_diff(expected) <= 32)
}
