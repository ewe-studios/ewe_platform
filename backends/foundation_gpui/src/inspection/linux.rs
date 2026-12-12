//! Inspect a native Linux window through its display and accessibility services.

mod accessibility;
mod display;

use std::{error::Error, fmt, time::Duration};

use foundation_context::{timer::sleep_until, Ctx};

use self::{accessibility::Accessibility, display::Display};
use super::{ElementBounds, ElementObservation, ElementRole, WindowObservation, WindowRequest};

type BoxError = Box<dyn Error + Send + Sync>;

/// Timing for the display and accessibility services.
#[derive(Clone, Copy, Debug)]
pub struct LinuxInspectionTiming {
    /// Maximum time for each display command. The default is three seconds.
    pub display_command: Duration,
    /// Maximum time for each accessibility request. The default is one second.
    pub accessibility_request: Duration,
    /// Delay before a new observation. The default is 50 milliseconds.
    pub poll_interval: Duration,
}

impl Default for LinuxInspectionTiming {
    fn default() -> Self {
        Self {
            display_command: Duration::from_secs(3),
            accessibility_request: Duration::from_secs(1),
            poll_interval: Duration::from_millis(50),
        }
    }
}

impl LinuxInspectionTiming {
    /// Set the maximum duration of a display command.
    #[must_use]
    pub fn with_display_command(mut self, timeout: Duration) -> Self {
        self.display_command = timeout;
        self
    }

    /// Set the maximum duration of an accessibility request.
    #[must_use]
    pub fn with_accessibility_request(mut self, timeout: Duration) -> Self {
        self.accessibility_request = timeout;
        self
    }

    /// Set the delay between observation attempts.
    #[must_use]
    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }
}

/// Linux window inspection failed.
#[derive(Debug)]
pub enum LinuxInspectionError {
    /// The observation request is invalid.
    InvalidRequest,
    /// The display or accessibility service could not start.
    Setup(Box<dyn Error + Send + Sync>),
    /// No matching observation arrived before the deadline.
    TimedOut {
        /// Most recent reason the window could not be observed.
        detail: String,
    },
}

impl fmt::Display for LinuxInspectionError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRequest => output.write_str("Invalid Linux window observation request"),
            Self::Setup(source) => write!(output, "Cannot start Linux window inspection: {source}"),
            Self::TimedOut { detail } => {
                write!(output, "Cannot observe the Linux window: {detail}")
            }
        }
    }
}

impl Error for LinuxInspectionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Setup(source) => Some(source.as_ref()),
            _ => None,
        }
    }
}

/// Wait for the requested Linux window, elements, and capture.
///
/// All time comes from `ctx`: the deadline and the poll interval use
/// [`Ctx::clock`], and the waits use [`foundation_context::timer::sleep_until`].
/// The host entry builds a real [`Ctx`]. A test can pass a context with a
/// simulated clock.
///
/// # Errors
/// Returns an error if the request is invalid, the observer cannot connect, or
/// the requested observation is not available before its deadline.
pub async fn observe(
    pid: u32,
    request: &WindowRequest,
    timing: LinuxInspectionTiming,
    ctx: &Ctx,
) -> Result<WindowObservation, LinuxInspectionError> {
    if pid == 0
        || request.timeout_millis == 0
        || request.window == Some(0)
        || request.pixels.iter().any(|sample| {
            sample.x_percent >= 100 || sample.y_percent >= 100 || sample.colors.is_empty()
        })
        || request.text_change.as_ref().is_some_and(|change| {
            !request
                .required
                .iter()
                .any(|selector| selector.id == change.id)
        })
    {
        return Err(LinuxInspectionError::InvalidRequest);
    }
    let deadline = ctx
        .clock()
        .now()
        .checked_add(Duration::from_millis(request.timeout_millis))
        .ok_or(LinuxInspectionError::InvalidRequest)?;
    let display =
        Display::from_environment().map_err(|error| LinuxInspectionError::Setup(error.into()))?;
    let accessibility = futures_lite::future::race(
        async {
            Accessibility::connect(timing.accessibility_request)
                .await
                .map_err(LinuxInspectionError::Setup)
        },
        async {
            sleep_until(deadline, ctx).await;
            Err(LinuxInspectionError::TimedOut {
                detail: "The accessibility service did not connect".into(),
            })
        },
    )
    .await?;
    let mut detail = String::from("The process has no visible window");
    while ctx.clock().now() < deadline {
        let result = futures_lite::future::race(
            async {
                Some(
                    observe_once(
                        &accessibility,
                        display,
                        pid,
                        request,
                        timing.display_command,
                    )
                    .await,
                )
            },
            async {
                sleep_until(deadline, ctx).await;
                None
            },
        )
        .await;
        match result {
            Some(Ok(result)) => return Ok(result),
            Some(Err(error)) => detail = error.to_string(),
            None => return Err(LinuxInspectionError::TimedOut { detail }),
        }
        let next_poll = ctx
            .clock()
            .now()
            .checked_add(timing.poll_interval)
            .unwrap_or(deadline);
        sleep_until(next_poll.min(deadline), ctx).await;
    }
    Err(LinuxInspectionError::TimedOut { detail })
}

async fn observe_once(
    accessibility: &Accessibility,
    display: Display,
    pid: u32,
    request: &WindowRequest,
    command_timeout: Duration,
) -> Result<WindowObservation, BoxError> {
    let windows = display.windows(pid, command_timeout).await?;
    let mut matching = windows
        .into_iter()
        .filter(|window| window.id != 0 && request.window.is_none_or(|id| window.id == id));
    let window = matching
        .next()
        .ok_or("The process has no matching visible window")?;
    if matching.next().is_some() {
        return Err(format!("Process {pid} has more than one matching native window").into());
    }
    let target = accessibility
        .window(pid, &window.title)
        .await?
        .ok_or_else(|| {
            format!(
                "Window {} has no accessibility window named {:?}",
                window.id, window.title
            )
        })?;
    let found = accessibility.elements(&target, request).await?;
    for selector in &request.absent {
        if found.contains_key(&(selector.id.clone(), selector.role)) {
            return Err(format!("Window {} still exposes {:?}", window.id, selector.id).into());
        }
    }
    let mut elements = std::collections::BTreeMap::new();
    for selector in &request.required {
        let observed = found.get(&(selector.id.clone(), selector.role));
        let Some(observed) = observed.filter(|element| {
            !element.text.is_empty() && (!selector.require_bounds || element.bounds.is_some())
        }) else {
            return Err(format!(
                "Window {} does not expose usable {:?}: {found:?}",
                window.id, selector.id
            )
            .into());
        };
        elements.insert(selector.id.clone(), observed.clone());
    }
    if let Some(change) = &request.text_change {
        if elements
            .get(&change.id)
            .is_none_or(|element| element.text == change.previous)
        {
            return Err(format!(
                "Window {} still displays {:?} in {:?}",
                window.id, change.previous, change.id
            )
            .into());
        }
    }

    if request.capture.is_some() || !request.pixels.is_empty() {
        if !window.focused {
            return Err(
                format!("Window {} is not in the foreground for capture", window.id).into(),
            );
        }
        let png = window.capture(command_timeout).await?;
        let pixels = image::load_from_memory_with_format(&png, image::ImageFormat::Png)?.to_rgb8();
        for sample in &request.pixels {
            let x = u64::from(pixels.width()) * u64::from(sample.x_percent) / 100;
            let y = u64::from(pixels.height()) * u64::from(sample.y_percent) / 100;
            let actual = pixels.get_pixel(u32::try_from(x)?, u32::try_from(y)?).0;
            if !sample.colors.iter().any(|rgb| {
                actual
                    .iter()
                    .zip(rgb)
                    .all(|(actual, expected)| actual.abs_diff(*expected) <= sample.tolerance)
            }) {
                return Err(format!(
                    "Window {} does not match sample at ({x}, {y}): {actual:?}",
                    window.id
                )
                .into());
            }
        }
        if let Some(path) = &request.capture {
            let path = path.clone();
            blocking::unblock(move || std::fs::write(path, png)).await?;
        }
    }

    Ok(WindowObservation {
        window: window.id,
        elements,
    })
}
