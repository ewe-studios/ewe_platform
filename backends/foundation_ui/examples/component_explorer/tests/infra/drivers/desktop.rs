use std::{
    env, future::Future, net::TcpListener, pin::Pin, process::Command, sync::Arc, thread,
    time::Duration,
};

use foundation_context::Ctx;
use foundation_ui_http::http::ShutdownSignal;
use foundation_ui_native::infrastructure::testing::desktop::{
    DesktopApplication, DesktopFormOptions, ElementRole, ElementSelector, TextChange,
    WindowObservation, WindowRequest, WindowStep,
};

pub(crate) enum Example {
    Button,
    Select,
    Rating,
    Pagination,
    Tag,
    Alert,
    Tooltip,
    Kbd,
}

impl Example {
    fn route(self) -> &'static str {
        match self {
            Self::Button => "Button",
            Self::Select => "Select",
            Self::Rating => "Rating",
            Self::Pagination => "Pagination",
            Self::Tag => "Tag",
            Self::Alert => "Alert",
            Self::Tooltip => "Tooltip",
            Self::Kbd => "Kbd",
        }
    }
}

type Error = Box<dyn std::error::Error + Send + Sync>;

struct LoopbackServer {
    stop: Arc<ShutdownSignal>,
    worker: Option<thread::JoinHandle<()>>,
}

impl LoopbackServer {
    fn start(ctx: Ctx) -> Result<(Self, String), Error> {
        let app = component_explorer::server::app(ctx)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;
        let stop = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&stop);
        let worker = thread::spawn(move || {
            app.server(&address.to_string())
                .serve_with_listener(&listener, &signal);
        });
        Ok((
            Self {
                stop,
                worker: Some(worker),
            },
            format!("http://{address}"),
        ))
    }

    fn shutdown(&mut self) {
        self.stop.turn_on();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) struct DesktopDriver {
    ctx: Ctx,
    application: Option<DesktopApplication>,
    server: Option<LoopbackServer>,
}

impl DesktopDriver {
    pub(crate) fn new() -> Self {
        Self {
            ctx: foundation_core::env::host(),
            application: None,
            server: None,
        }
    }

    pub(crate) async fn prepare<const SIGNED: bool>(&mut self) -> Result<(), Error> {
        check_display()?;
        let command = || Command::new(env!("CARGO_BIN_EXE_component_explorer_desktop"));
        let application = if SIGNED {
            let (server, endpoint) = LoopbackServer::start(self.ctx.clone())?;
            let mut command = command();
            command.args(["--server", &endpoint]);
            let app = DesktopApplication::launch(command).await?;
            self.server = Some(server);
            app
        } else {
            DesktopApplication::launch(command()).await?
        };
        self.application = Some(application);
        let application = self.application.as_mut().expect("Launch Explorer first");
        application
            .observe(WindowRequest {
                required: vec![selector("component-search", ElementRole::TextField)],
                timeout_millis: 30_000,
                ..WindowRequest::default()
            })
            .await?;
        Ok(())
    }

    pub(crate) fn open_example(
        &mut self,
        example: Example,
    ) -> Pin<Box<dyn Future<Output = WindowObservation> + Send + '_>> {
        // Keep the native future type out of the generated scenario tests.
        Box::pin(async move {
            let name = example.route();
            // A tall preview can put the footer below the window. The rail opens the same panel.
            #[cfg(target_os = "linux")]
            let button = format!("gallery-side-{name}");
            #[cfg(not(target_os = "linux"))]
            let button = name.to_owned();
            let window = self.search_target(name, &button).await;
            let required = vec![
                selector("panel-description", ElementRole::Text),
                selector("panel-back", ElementRole::Button),
            ];
            let application = self.application.as_mut().expect("Launch Explorer first");
            let mut last_error = None;
            // Retry the press in short slices so a click dropped during a pending frame recovers.
            for attempt in 0..5 {
                if attempt > 0 {
                    if let Ok(observation) = application
                        .observe(WindowRequest {
                            window: Some(window),
                            required: required.clone(),
                            timeout_millis: 500,
                            ..WindowRequest::default()
                        })
                        .await
                    {
                        return observation;
                    }
                }
                match application
                    .observe(WindowRequest {
                        window: Some(window),
                        steps: vec![press(&button)],
                        required: required.clone(),
                        timeout_millis: 4_000,
                        ..WindowRequest::default()
                    })
                    .await
                {
                    Ok(observation) => return observation,
                    Err(error) => last_error = Some(error),
                }
            }
            panic!(
                "Observe the Explorer window: {}",
                last_error.expect("Record the last observation error")
            );
        })
    }

    pub(crate) async fn search_example(&mut self, name: &str) -> u64 {
        self.search_target(name, name).await
    }

    async fn search_target(&mut self, name: &str, button: &str) -> u64 {
        let search = "component-search";
        let field = selector(search, ElementRole::TextField);
        let query = self
            .observe(WindowRequest {
                steps: vec![press(search)],
                required: vec![field.clone()],
                ..WindowRequest::default()
            })
            .await
            .elements[search]
            .text
            .clone();
        assert!(query.is_empty(), "Open the example from a fresh catalog");

        let _ = self
            .observe(WindowRequest {
                steps: vec![WindowStep::TypeText {
                    text: name.to_owned(),
                }],
                required: vec![field.clone()],
                text_change: Some(TextChange {
                    id: search.into(),
                    previous: query,
                }),
                timeout_millis: 20_000,
                ..WindowRequest::default()
            })
            .await;
        let absent = if button.starts_with("gallery-side-") {
            let other = if name == "Accordion" {
                "gallery-side-Alert"
            } else {
                "gallery-side-Accordion"
            };
            vec![selector(other, ElementRole::Button)]
        } else {
            Vec::new()
        };
        self.observe_until(
            WindowRequest {
                required: vec![field, selector(button, ElementRole::Button)],
                absent,
                timeout_millis: 20_000,
                ..WindowRequest::default()
            },
            DesktopFormOptions::default().interval,
            |window| window.elements[search].text == name && button_is_in_window(window, button),
        )
        .await
        .window
    }

    pub(crate) async fn observe(&mut self, request: WindowRequest) -> WindowObservation {
        self.application
            .as_mut()
            .expect("Launch Explorer first")
            .observe(request)
            .await
            .expect("Observe the Explorer window")
    }

    pub(crate) async fn observe_until(
        &mut self,
        request: WindowRequest,
        interval: Duration,
        accept: impl Fn(&WindowObservation) -> bool,
    ) -> WindowObservation {
        self.application
            .as_mut()
            .expect("Launch Explorer first")
            .observe_until(&self.ctx, request, interval, accept)
            .await
            .expect("Observe the Explorer result")
    }

    pub(crate) async fn finish(&mut self) -> Result<(), Error> {
        let application = if let Some(application) = self.application.take() {
            application.shutdown().await.map(|_| ())
        } else {
            Ok(())
        };
        if let Some(mut server) = self.server.take() {
            server.shutdown();
        }
        application?;
        Ok(())
    }
}

fn button_is_in_window(window: &WindowObservation, name: &str) -> bool {
    let (Some(viewport), Some(button)) = (window.window_bounds, window.elements[name].bounds)
    else {
        return false;
    };
    // Native accessibility can report bounds for a card outside the window.
    let x = button.x + button.width / 2.0;
    let y = button.y + button.height / 2.0;
    x >= viewport.x
        && x < viewport.x + viewport.width
        && y >= viewport.y
        && y < viewport.y + viewport.height
}

fn selector(id: &str, role: ElementRole) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role,
        require_bounds: true,
        border: None,
    }
}

fn press(id: &str) -> WindowStep {
    WindowStep::Press { id: id.into() }
}

fn check_display() -> Result<(), Error> {
    let hosted = env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
        && env::var("RUNNER_ENVIRONMENT").as_deref() == Ok("github-hosted");
    let isolated = env::var("EWE_EXPLORER_ISOLATED_DISPLAY").as_deref() == Ok("1")
        || (cfg!(target_os = "macos") && env::var("EWE_EXPLORER_MAC_PANEL").as_deref() == Ok("1"));
    if !hosted && !isolated {
        return Err("Run the desktop specifications on an approved isolated runner".into());
    }
    if cfg!(target_os = "linux")
        && env::var_os("DISPLAY").is_none()
        && env::var_os("WAYLAND_DISPLAY").is_none()
    {
        return Err("Start an isolated X11 or Wayland display before the desktop tests".into());
    }
    Ok(())
}
