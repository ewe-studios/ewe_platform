use std::{env, process::Command, time::Duration};

use foundation_context::Ctx;
use foundation_ui_native::infrastructure::testing::{
    desktop::{
        DesktopApplication, ElementRole, ElementSelector, WindowObservation, WindowRequest,
        WindowStep,
    },
    ServerStub,
};

pub(crate) enum Example {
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

pub(crate) struct DesktopDriver {
    ctx: Ctx,
    application: Option<DesktopApplication>,
    server: Option<ServerStub>,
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
            component_explorer::server::app(self.ctx.clone())?;
            let (app, server) = DesktopApplication::launch_with_actions(
                &self.ctx,
                component_explorer::registry::<true>()?,
                |endpoint| {
                    let mut command = command();
                    command.args(["--server", endpoint]);
                    command
                },
            )
            .await?;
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
                ..WindowRequest::default()
            })
            .await?;
        Ok(())
    }

    pub(crate) async fn open_example(&mut self, example: Example) {
        let name = example.route();
        self.observe(WindowRequest {
            steps: vec![
                press("component-search"),
                WindowStep::TypeText { text: name.into() },
            ],
            required: vec![selector(name, ElementRole::Button)],
            ..WindowRequest::default()
        })
        .await;
        self.observe(WindowRequest {
            steps: vec![press(name)],
            required: vec![
                selector("panel-description", ElementRole::Text),
                selector("panel-back", ElementRole::Button),
            ],
            ..WindowRequest::default()
        })
        .await;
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
        let server = if let Some(mut server) = self.server.take() {
            server.shutdown().await
        } else {
            Ok(())
        };
        application?;
        server?;
        Ok(())
    }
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
