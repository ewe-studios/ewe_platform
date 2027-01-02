//! Observe a named text field and button in a desktop application.

use std::{path::PathBuf, process::Command, time::Duration};

use foundation_context::Ctx;
use foundation_ui_runtime::action::ActionRegistry;

use super::{
    BorderSample, DesktopApplication, DesktopError, ElementRole, ElementSelector, Error,
    ServerStub, WindowRequest, WindowStep,
};

/// Settings for a desktop form observation and its portable network graphics (PNG) files.
pub struct DesktopFormOptions {
    /// Directory for success and failure captures, when requested.
    pub captures: Option<PathBuf>,
    /// Time to observe a form after an action.
    pub timeout: Duration,
    /// Time between observations of the form.
    pub interval: Duration,
    /// Time to wait for one button press attempt before probing and retrying.
    pub press_slice: Duration,
    /// Time to probe for the expected result before repeating a button press.
    pub press_probe: Duration,
    /// Time to capture the window when an observation fails.
    pub diagnostic_timeout: Duration,
    /// Maximum difference in each color channel for a field border check.
    pub border_tolerance: u8,
}

impl Default for DesktopFormOptions {
    fn default() -> Self {
        Self {
            captures: None,
            timeout: Duration::from_secs(60),
            interval: Duration::from_millis(100),
            press_slice: Duration::from_secs(4),
            press_probe: Duration::from_millis(500),
            diagnostic_timeout: Duration::from_secs(5),
            border_tolerance: 32,
        }
    }
}

/// Text and bounds measured from one form and its optional result.
pub struct FormObservation {
    /// Text in the field.
    pub value: String,
    /// Bottom edge of the field in window coordinates.
    pub field_bottom: f64,
    /// Top edge of the button in window coordinates.
    pub button_top: f64,
    /// Left border color when the caller asks for a border check.
    pub border: Option<[u8; 3]>,
    /// Text shown by the requested result element.
    pub result: Option<String>,
}

/// A running desktop application with one named field and button.
pub struct DesktopForm<'a> {
    app: DesktopApplication,
    _server: ServerStub,
    ctx: Ctx,
    field: &'a str,
    button: &'a str,
    window: Option<u64>,
    options: DesktopFormOptions,
}

impl<'a> DesktopForm<'a> {
    /// Start the action service and open its desktop application.
    ///
    /// # Errors
    /// The capture directory, service, or application could not start.
    pub async fn launch(
        ctx: Ctx,
        field: &'a str,
        button: &'a str,
        options: DesktopFormOptions,
        actions: ActionRegistry,
        command: impl FnOnce(&str) -> Command,
    ) -> Result<Self, Error> {
        if let Some(directory) = options.captures.clone() {
            blocking::unblock(move || std::fs::create_dir_all(directory)).await?;
        }
        let (app, server) = DesktopApplication::launch_with_actions(&ctx, actions, command).await?;
        Ok(Self {
            app,
            _server: server,
            ctx,
            field,
            button,
            window: None,
            options,
        })
    }

    /// Wait for the form's field and button without sending an input action.
    ///
    /// # Errors
    /// The form did not become available.
    pub async fn open(&mut self, phase: &str) -> Result<FormObservation, DesktopError> {
        self.observe(phase, Vec::new(), None, None, None).await
    }

    /// Press the button and wait for the requested border or result.
    ///
    /// # Errors
    /// The input action or observation failed.
    pub async fn press(
        &mut self,
        phase: &str,
        border: Option<[u8; 3]>,
        result: Option<&str>,
    ) -> Result<FormObservation, DesktopError> {
        let slice = self.options.press_slice;
        if slice.is_zero() || slice >= self.options.timeout {
            let steps = vec![WindowStep::Press {
                id: self.button.into(),
            }];
            return self.observe(phase, steps, border, None, result).await;
        }
        let clock = self.ctx.clock();
        let deadline = clock.now() + self.options.timeout;
        let mut last_error = None;
        let mut attempt = 0_usize;
        // Retry the press in short slices so a dropped click recovers.
        loop {
            let remaining = deadline.saturating_duration_since(clock.now());
            if remaining.is_zero() {
                break;
            }
            if attempt > 0 && !self.options.press_probe.is_zero() {
                let probe_timeout = self.options.press_probe.min(remaining);
                match self
                    .observe_slice(phase, Vec::new(), border, None, result, probe_timeout)
                    .await
                {
                    Ok(observed) => return Ok(observed),
                    Err(error @ DesktopError::ApplicationExited(_)) => {
                        self.capture_failure().await;
                        return Err(error);
                    }
                    Err(_) => {}
                }
            }
            let remaining = deadline.saturating_duration_since(clock.now());
            if remaining.is_zero() {
                break;
            }
            let steps = vec![WindowStep::Press {
                id: self.button.into(),
            }];
            match self
                .observe_slice(phase, steps, border, None, result, slice.min(remaining))
                .await
            {
                Ok(observed) => return Ok(observed),
                Err(error @ DesktopError::ApplicationExited(_)) => {
                    self.capture_failure().await;
                    return Err(error);
                }
                Err(error) => last_error = Some(error),
            }
            attempt += 1;
        }
        self.capture_failure().await;
        Err(last_error.unwrap_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "The requested form press did not complete",
            )
            .into()
        }))
    }

    /// Press the named field, type once, and wait for the field to show the exact text.
    ///
    /// # Errors
    /// The input action or observation failed.
    pub async fn enter(
        &mut self,
        phase: &str,
        text: &str,
        border: Option<[u8; 3]>,
    ) -> Result<FormObservation, DesktopError> {
        let steps = vec![
            WindowStep::Press {
                id: self.field.into(),
            },
            WindowStep::TypeText { text: text.into() },
        ];
        self.observe(phase, steps, border, Some(text), None).await
    }

    async fn observe(
        &mut self,
        phase: &str,
        steps: Vec<WindowStep>,
        border: Option<[u8; 3]>,
        value: Option<&str>,
        result: Option<&str>,
    ) -> Result<FormObservation, DesktopError> {
        match self
            .observe_slice(phase, steps, border, value, result, self.options.timeout)
            .await
        {
            Ok(observed) => Ok(observed),
            Err(error) => {
                self.capture_failure().await;
                Err(error)
            }
        }
    }

    async fn observe_slice(
        &mut self,
        phase: &str,
        steps: Vec<WindowStep>,
        border: Option<[u8; 3]>,
        value: Option<&str>,
        result: Option<&str>,
        timeout: Duration,
    ) -> Result<FormObservation, DesktopError> {
        let mut required = vec![
            ElementSelector {
                border: border.map(|color| BorderSample {
                    colors: vec![color],
                    tolerance: self.options.border_tolerance,
                }),
                ..selector(self.field, ElementRole::TextField)
            },
            selector(self.button, ElementRole::Button),
        ];
        if let Some(id) = result {
            required.push(selector(id, ElementRole::Text));
        }
        let request = WindowRequest {
            window: self.window,
            required,
            steps,
            capture: self.capture_path(phase),
            timeout_millis: millis(timeout),
            ..WindowRequest::default()
        };
        let observed = self
            .app
            .observe_until(&self.ctx, request, self.options.interval, |window| {
                value.is_none_or(|text| {
                    window
                        .elements
                        .get(self.field)
                        .is_some_and(|field| field.text == text)
                })
            })
            .await?;
        self.window = Some(observed.window);
        let field = observed
            .elements
            .get(self.field)
            .ok_or_else(|| DesktopError::MissingElement(self.field.into()))?;
        let field_bounds = field
            .bounds
            .ok_or_else(|| DesktopError::MissingElement(self.field.into()))?;
        let button_bounds = observed
            .elements
            .get(self.button)
            .and_then(|button| button.bounds)
            .ok_or_else(|| DesktopError::MissingElement(self.button.into()))?;
        let result = result
            .map(|id| {
                observed
                    .elements
                    .get(id)
                    .map(|element| element.text.clone())
                    .ok_or_else(|| DesktopError::MissingElement(id.into()))
            })
            .transpose()?;
        Ok(FormObservation {
            value: field.text.clone(),
            field_bottom: field_bounds.y + field_bounds.height,
            button_top: button_bounds.y,
            border: field.border,
            result,
        })
    }

    fn capture_path(&self, phase: &str) -> Option<PathBuf> {
        self.options
            .captures
            .as_ref()
            .map(|dir| dir.join(format!("desktop-{phase}.png")))
    }

    async fn capture_failure(&mut self) {
        if let Some(path) = self.capture_path("failure") {
            if let Err(error) = self
                .app
                .observe(WindowRequest {
                    window: self.window,
                    capture: Some(path.clone()),
                    timeout_millis: millis(self.options.diagnostic_timeout),
                    ..WindowRequest::default()
                })
                .await
            {
                tracing::warn!(%error, path = %path.display(), "The desktop failure capture failed");
            }
        }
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

fn millis(duration: Duration) -> u64 {
    duration.as_millis().try_into().unwrap_or(u64::MAX)
}
