//! Launch a desktop fixture and delegate inspection to the window inspector.

use std::process::{Command, ExitStatus};

use foundation_context::Ctx;
use foundation_ui_runtime::{action::ActionRegistry, view::ViewIds};

use super::ServerStub;

mod form;
pub use form::{DesktopForm, DesktopFormOptions, FormObservation};

type Error = Box<dyn std::error::Error + Send + Sync>;

pub use foundation_ui::gpui::inspection::{
    BorderSample, CurrentApplicationInspector, DesktopError, ElementBounds, ElementCollection,
    ElementObservation, ElementRole, ElementSelector, PixelSample, TextChange, WindowCapture,
    WindowInspector, WindowObservation, WindowRequest, WindowStep,
};

/// A supervised desktop process with its native observer.
///
/// The fixture launch and stop behavior stays here. Every observation
/// capability delegates to [`WindowInspector`].
pub struct DesktopApplication {
    inspector: WindowInspector,
}

impl DesktopApplication {
    /// Prepare the packaged observer and open the supplied application command.
    ///
    /// # Errors
    /// The observer could not be prepared or the application could not start.
    pub async fn launch(command: Command) -> Result<Self, DesktopError> {
        Ok(Self {
            inspector: WindowInspector::launch(command).await?,
        })
    }

    /// Serve the actions on a loopback address and launch the command for that address.
    /// Keep the returned server alive for the application session.
    ///
    /// # Errors
    /// The fixture server, action registration, or desktop launch failed.
    pub async fn launch_with_actions(
        ctx: &Ctx,
        actions: ActionRegistry,
        command: impl FnOnce(&str) -> Command,
    ) -> Result<(Self, ServerStub), Error> {
        ctx.store(ViewIds::range(1, u32::MAX));
        let ctx = ctx.clone();
        let server = blocking::unblock(move || ServerStub::start(ctx, None)).await?;
        server.register_actions(actions)?;
        let application = Self::launch(command(server.endpoint())).await?;
        Ok((application, server))
    }

    /// Return the owned process identifier.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.inspector.id()
    }

    /// Wait for the requested conditions and capture the matching window.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or observation failed.
    pub async fn observe(
        &mut self,
        request: WindowRequest,
    ) -> Result<WindowObservation, DesktopError> {
        self.inspector.observe(request).await
    }

    /// Run the steps once. Repeat the observation until it satisfies the predicate.
    ///
    /// # Errors
    /// Returns an observer error, an invalid interval, or an expired deadline.
    pub async fn observe_until(
        &mut self,
        ctx: &foundation_context::Ctx,
        mut request: WindowRequest,
        interval: std::time::Duration,
        accept: impl Fn(&WindowObservation) -> bool,
    ) -> Result<WindowObservation, DesktopError> {
        let clock = ctx.clock();
        let timer = ctx
            .require_env()
            .map_err(std::io::Error::other)?
            .timer()
            .ok_or_else(|| std::io::Error::other(foundation_context::TimerError::Missing))?;
        let start = clock.now();
        let timeout = std::time::Duration::from_millis(request.timeout_millis);
        if interval.is_zero() {
            return Err(DesktopError::InvalidRequest(
                "The observation interval must be positive",
            ));
        }
        loop {
            let observed = self.observe(request.clone()).await?;
            if accept(&observed) {
                return Ok(observed);
            }
            request.steps.clear();
            let now = clock.now();
            let remaining = timeout.saturating_sub(now.saturating_duration_since(start));
            if remaining <= interval {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "The requested window measurement did not appear",
                )
                .into());
            }
            timer.sleep_until(ctx.clone(), now + interval).await;
            request.timeout_millis = remaining
                .saturating_sub(interval)
                .as_millis()
                .try_into()
                .unwrap_or(u64::MAX)
                .max(1);
        }
    }

    /// Stop the owned process and wait for it to exit.
    ///
    /// # Errors
    /// Cannot signal or reap the process.
    pub async fn shutdown(self) -> Result<ExitStatus, DesktopError> {
        self.inspector.shutdown().await
    }
}
