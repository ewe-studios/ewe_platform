//! Inspect a native Linux window through its display and accessibility services.

mod accessibility;
mod display;

use std::{error::Error, fmt, time::Duration};

use foundation_context::{
    Ctx, Instant,
    timer::{sleep_for, sleep_until},
};

use self::{
    accessibility::{Accessibility, Activation},
    display::Display,
};
use super::{
    ElementBounds, ElementObservation, ElementRole, WindowObservation, WindowRequest, WindowStep,
};

type BoxError = Box<dyn Error + Send + Sync>;

/// Timing for the display and accessibility services.
#[derive(Clone, Copy, Debug)]
pub struct LinuxInspectionTiming {
    /// Maximum time for each display command. The default is eight seconds.
    pub display_command: Duration,
    /// Maximum time for each accessibility request. The default is one second.
    pub accessibility_request: Duration,
    /// Delay before a new observation. The default is 50 milliseconds.
    pub poll_interval: Duration,
}

impl Default for LinuxInspectionTiming {
    fn default() -> Self {
        Self {
            display_command: Duration::from_secs(8),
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
    if !request.steps.is_empty() {
        perform_steps(display, &accessibility, pid, request, timing, deadline, ctx).await?;
    }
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

async fn perform_steps(
    display: Display,
    accessibility: &Accessibility,
    pid: u32,
    request: &WindowRequest,
    timing: LinuxInspectionTiming,
    deadline: Instant,
    ctx: &Ctx,
) -> Result<(), LinuxInspectionError> {
    loop {
        let windows = display
            .windows(pid, timing.display_command)
            .await
            .map_err(|error| LinuxInspectionError::Setup(error.into()))?;
        let mut matching = windows
            .into_iter()
            .filter(|window| window.id != 0 && request.window.is_none_or(|id| window.id == id));
        if let Some(window) = matching.next() {
            if matching.next().is_some() {
                return Err(LinuxInspectionError::TimedOut {
                    detail: format!("Process {pid} has more than one matching native window"),
                });
            }
            let target = match accessibility.window(pid, &window.title).await {
                Ok(target) => target,
                Err(error) if accessibility::is_stale_error(&error) => None,
                Err(error) => return Err(LinuxInspectionError::Setup(error)),
            };
            if let Some(target) = target {
                display
                    .focus(window.id, timing.display_command)
                    .await
                    .map_err(|error| LinuxInspectionError::Setup(error.into()))?;
                let mut ready = true;
                for step in &request.steps {
                    if !perform_step(
                        display,
                        accessibility,
                        &window,
                        &target,
                        step,
                        timing,
                        deadline,
                        ctx,
                    )
                    .await?
                    {
                        ready = false;
                        break;
                    }
                    sleep_for(Duration::from_millis(120), ctx).await;
                }
                if ready {
                    sleep_for(Duration::from_millis(250), ctx).await;
                    return Ok(());
                }
            }
        }
        if ctx.clock().now() >= deadline {
            return Err(LinuxInspectionError::TimedOut {
                detail: "The input target did not appear".into(),
            });
        }
        sleep_for(Duration::from_millis(50), ctx).await;
    }
}

#[allow(clippy::too_many_arguments)]
async fn perform_step(
    display: Display,
    accessibility: &Accessibility,
    window: &display::Window,
    target: &atspi::proxy::accessible::AccessibleProxy<'_>,
    step: &WindowStep,
    timing: LinuxInspectionTiming,
    deadline: Instant,
    ctx: &Ctx,
) -> Result<bool, LinuxInspectionError> {
    match step {
        WindowStep::Press { id } | WindowStep::Scroll { id, .. } => {
            let bounds = match accessibility.element_window_bounds(target, id).await {
                Ok(bounds) => bounds,
                Err(error) if accessibility::is_stale_error(&error) => None,
                Err(error) => return Err(LinuxInspectionError::Setup(error)),
            };
            let Some(bounds) = bounds else {
                return Ok(false);
            };
            let point = (
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            );
            let in_window = (0.0..window.bounds.width).contains(&point.0)
                && (0.0..window.bounds.height).contains(&point.1);
            let origin = window.origin();
            let send =
                |button| display.pointer(window.id, origin, point, button, timing.display_command);
            match (display, step) {
                (_, WindowStep::Scroll { notches, .. }) => {
                    let button = if *notches > 0 { "5" } else { "4" };
                    for _ in 0..notches.unsigned_abs() {
                        if ctx.clock().now() >= deadline {
                            return Err(LinuxInspectionError::TimedOut {
                                detail: format!("Scroll at {id:?}"),
                            });
                        }
                        send(button)
                            .await
                            .map_err(|error| LinuxInspectionError::Setup(error.into()))?;
                    }
                }
                (Display::X11, _) if in_window => send("1")
                    .await
                    .map_err(|error| LinuxInspectionError::Setup(error.into()))?,
                (Display::X11 | Display::Sway, _) => {
                    match accessibility.activate_element(target, id).await {
                        Ok(Activation::Activated) => {}
                        // Fall back to a pointer click when a disabled control has no action.
                        Ok(Activation::NoAction) => send("1")
                            .await
                            .map_err(|error| LinuxInspectionError::Setup(error.into()))?,
                        Ok(Activation::NotFound) => return Ok(false),
                        Err(error) if accessibility::is_stale_error(&error) => return Ok(false),
                        Err(error) => return Err(LinuxInspectionError::Setup(error)),
                    }
                }
            }
        }
        WindowStep::TypeText { text } => display
            .type_text(text, timing.display_command)
            .await
            .map_err(|error| LinuxInspectionError::Setup(error.into()))?,
    }
    Ok(true)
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
    let found = accessibility
        .elements(&target, request, window.bounds)
        .await?;
    for selector in &request.absent {
        if found.contains_key(&(selector.id.clone(), selector.role)) {
            return Err(format!("Window {} still exposes {:?}", window.id, selector.id).into());
        }
    }
    let mut elements = std::collections::BTreeMap::new();
    for selector in &request.required {
        let observed = found.get(&(selector.id.clone(), selector.role));
        let Some(observed) = observed.filter(|element| {
            let text_ok = !element.text.is_empty()
                || matches!(selector.role, ElementRole::TextField | ElementRole::Button);
            text_ok && (!selector.require_bounds || element.bounds.is_some())
        }) else {
            return Err(format!(
                "Window {} does not expose usable {:?}: {found:?}",
                window.id, selector.id
            )
            .into());
        };
        elements.insert(selector.id.clone(), observed.clone());
    }
    for ((id, role), observed) in found {
        if request
            .required
            .iter()
            .any(|selector| selector.id == id && selector.role == role)
        {
            continue;
        }
        if elements.insert(id.clone(), observed).is_some() {
            return Err(format!("More than one element has identifier {id:?}").into());
        }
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

    check_capture(display, &window, request, &mut elements, command_timeout).await?;

    Ok(WindowObservation {
        window: window.id,
        window_bounds: Some(window.bounds),
        elements,
    })
}

async fn check_capture(
    display: Display,
    window: &display::Window,
    request: &WindowRequest,
    elements: &mut std::collections::BTreeMap<String, ElementObservation>,
    command_timeout: Duration,
) -> Result<(), BoxError> {
    let border_requested = request
        .required
        .iter()
        .any(|selector| selector.border.is_some());
    if request.capture.is_some() || !request.pixels.is_empty() || border_requested {
        if !window.focused {
            return Err(
                format!("Window {} is not in the foreground for capture", window.id).into(),
            );
        }
        let png = window.capture(command_timeout).await?;
        let pixels = image::load_from_memory_with_format(&png, image::ImageFormat::Png)?.to_rgb8();
        // Sway can report accessible text before it presents the first painted frame.
        if matches!(display, Display::Sway)
            && request.capture.is_some()
            && request.pixels.is_empty()
            && !border_requested
            && request
                .required
                .iter()
                .any(|selector| selector.role == ElementRole::Text)
            && is_uniform(&pixels)
        {
            return Err(format!("Window {} has not painted the requested text", window.id).into());
        }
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
        if border_requested {
            sample_borders(request, elements, &pixels)?;
        }
        if let Some(path) = &request.capture {
            let path = path.clone();
            blocking::unblock(move || std::fs::write(path, png)).await?;
        }
    }

    Ok(())
}

fn is_uniform(image: &image::RgbImage) -> bool {
    let mut pixels = image.pixels();
    pixels
        .next()
        .is_some_and(|first| pixels.all(|pixel| pixel == first))
}

/// Sample the left border of each requested element in the window capture.
fn sample_borders(
    request: &WindowRequest,
    elements: &mut std::collections::BTreeMap<String, ElementObservation>,
    pixels: &image::RgbImage,
) -> Result<(), BoxError> {
    for selector in &request.required {
        let Some(sample) = &selector.border else {
            continue;
        };
        let element = elements
            .get_mut(&selector.id)
            .ok_or_else(|| format!("The requested element {:?} is missing", selector.id))?;
        let bounds = element
            .bounds
            .ok_or_else(|| format!("The requested element {:?} has no bounds", selector.id))?;
        let y = coordinate(bounds.y + bounds.height / 2.0);
        let mut actual = None;
        // Sample the exact left edge first so 1-pixel borders match before interior fill pixels.
        for offset in [0.0, 1.0, 2.0, 3.0, -1.0] {
            let candidate = bounds.x + offset;
            if candidate < 0.0 {
                continue;
            }
            let x = coordinate(candidate);
            if x >= pixels.width() || y >= pixels.height() {
                continue;
            }
            let color = pixels.get_pixel(x, y).0;
            actual.get_or_insert(color);
            if sample.colors.iter().any(|rgb| {
                color
                    .iter()
                    .zip(rgb)
                    .all(|(actual, expected)| actual.abs_diff(*expected) <= sample.tolerance)
            }) {
                element.border = Some(color);
                break;
            }
        }
        if element.border.is_none() {
            return Err(format!(
                "The element {:?} does not show the requested border: {actual:?}",
                selector.id
            )
            .into());
        }
    }
    Ok(())
}

/// Convert a logical coordinate to a nonnegative pixel index.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "The value is clamped to the unsigned integer range before conversion"
)]
fn coordinate(value: f64) -> u32 {
    value.round().clamp(0.0, f64::from(u32::MAX)) as u32
}
