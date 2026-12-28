//! Capabilities for one running desktop application under inspection.

use std::{
    io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
    time::Duration,
};

#[cfg(target_os = "linux")]
use super::linux::{self, LinuxInspectionTiming};
use super::{
    process::DesktopApplication, DesktopError, ElementBounds, ElementSelector, PixelSample,
    WindowObservation, WindowRequest, WindowStep,
};
#[cfg(target_os = "linux")]
use foundation_context::Ctx;

/// Measurements from a captured native window.
#[derive(Clone, Debug)]
pub struct WindowCapture {
    /// Native window identifier.
    pub window: u64,
    /// The written Portable Network Graphics (PNG) file.
    pub path: PathBuf,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
}

/// A running desktop application and its named inspection capabilities.
///
/// Launch one inspector per fixture application. The inspector owns the
/// application process and a temporary directory for captures.
pub struct WindowInspector {
    application: DesktopApplication,
    captures: tempfile::TempDir,
    sequence: u64,
}

impl WindowInspector {
    /// Launch the supplied application command under inspection.
    ///
    /// # Errors
    /// The capture directory could not be created, the native observer could
    /// not be prepared, or the application could not start.
    pub async fn launch(command: Command) -> Result<Self, DesktopError> {
        let captures = tempfile::Builder::new()
            .prefix("ewe-window-inspector-")
            .tempdir()?;
        let application = DesktopApplication::launch(command).await?;
        Ok(Self {
            application,
            captures,
            sequence: 0,
        })
    }

    /// Return the owned application process identifier.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.application.id()
    }

    /// Return the private capture directory.
    #[must_use]
    pub fn capture_directory(&self) -> &Path {
        self.captures.path()
    }

    /// Wait for the requested conditions and return one window observation.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or observation failed.
    pub async fn observe(
        &mut self,
        request: WindowRequest,
    ) -> Result<WindowObservation, DesktopError> {
        #[cfg(target_os = "linux")]
        super::process::validate_request(&request)?;
        if let Some(status) = self.application.try_wait()? {
            return Err(DesktopError::ApplicationExited(status));
        }
        #[cfg(target_os = "linux")]
        {
            // The test host is the one place that builds the real context. The
            // window poll below is a host boundary.
            let ctx = Ctx::host();
            ctx.assert_minimum();
            linux::observe(
                self.application.id(),
                &request,
                LinuxInspectionTiming::default(),
                &ctx,
            )
            .await
            .map_err(DesktopError::Linux)
        }
        #[cfg(not(target_os = "linux"))]
        {
            self.application.observe(request).await
        }
    }

    /// Find the window that shows the required elements.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or no window matched
    /// before the deadline.
    pub async fn find_window(
        &mut self,
        required: Vec<ElementSelector>,
        timeout: Duration,
    ) -> Result<u64, DesktopError> {
        Ok(self
            .observe(required_request(required, timeout))
            .await?
            .window)
    }

    /// Select an existing window by its native identifier.
    ///
    /// # Errors
    /// The application exited, the identifier was invalid, or the window was
    /// not visible before the deadline.
    pub async fn select_window(&mut self, window: u64) -> Result<u64, DesktopError> {
        Ok(self.observe(selected_request(window)).await?.window)
    }

    /// Read the text of a required element after the absent elements disappear.
    ///
    /// # Errors
    /// The application exited, the element was missing, or the deadline passed.
    pub async fn read_text(
        &mut self,
        required: ElementSelector,
        absent: Vec<ElementSelector>,
        timeout: Duration,
    ) -> Result<String, DesktopError> {
        let id = required.id.clone();
        let mut observation = self
            .observe(WindowRequest {
                required: vec![required],
                absent,
                timeout_millis: millis(timeout),
                ..WindowRequest::default()
            })
            .await?;
        observation
            .elements
            .remove(&id)
            .map(|element| element.text)
            .ok_or(DesktopError::MissingElement(id))
    }

    /// Measure the bounds of a required element.
    ///
    /// # Errors
    /// The application exited, the element had no bounds, or the deadline passed.
    pub async fn measure(
        &mut self,
        required: ElementSelector,
        timeout: Duration,
    ) -> Result<ElementBounds, DesktopError> {
        let id = required.id.clone();
        let mut observation = self
            .observe(required_request(vec![required], timeout))
            .await?;
        observation
            .elements
            .remove(&id)
            .and_then(|element| element.bounds)
            .ok_or(DesktopError::MissingElement(id))
    }

    /// Capture the selected window as a PNG and return its dimensions.
    ///
    /// The capture goes to `path`, or to a private file in the inspector's
    /// capture directory when `path` is `None`.
    ///
    /// # Errors
    /// The application exited, the capture was invalid, or the deadline passed.
    pub async fn capture_png(
        &mut self,
        window: Option<u64>,
        required: Vec<ElementSelector>,
        path: Option<PathBuf>,
        timeout: Duration,
    ) -> Result<WindowCapture, DesktopError> {
        let path = path.unwrap_or_else(|| self.next_capture_path("window"));
        let observation = self
            .observe(WindowRequest {
                window,
                required,
                capture: Some(path.clone()),
                timeout_millis: millis(timeout),
                ..WindowRequest::default()
            })
            .await?;
        let (width, height) = image::image_dimensions(&path)
            .map_err(|error| DesktopError::Io(io::Error::other(error)))?;
        Ok(WindowCapture {
            window: observation.window,
            path,
            width,
            height,
        })
    }

    /// Read one pixel from a captured PNG.
    ///
    /// The percentages select a position from 0 to 99 in each axis.
    ///
    /// # Errors
    /// The position was invalid, or the capture could not be read.
    pub fn sample_capture_pixel(
        path: &Path,
        x_percent: u8,
        y_percent: u8,
    ) -> Result<[u8; 3], DesktopError> {
        if x_percent >= 100 || y_percent >= 100 {
            return Err(DesktopError::InvalidRequest("use percentages below 100"));
        }
        let image = image::open(path)
            .map_err(|error| DesktopError::Io(io::Error::other(error)))?
            .to_rgb8();
        let x = u64::from(image.width()) * u64::from(x_percent) / 100;
        let y = u64::from(image.height()) * u64::from(y_percent) / 100;
        let x = u32::try_from(x).map_err(|_| DesktopError::InvalidCapture)?;
        let y = u32::try_from(y).map_err(|_| DesktopError::InvalidCapture)?;
        Ok(image.get_pixel(x, y).0)
    }

    /// Sample one window pixel and compare it with the accepted colors.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or the deadline passed.
    pub async fn sample_window_pixel(
        &mut self,
        window: u64,
        sample: PixelSample,
        timeout: Duration,
    ) -> Result<bool, DesktopError> {
        if sample.x_percent >= 100 || sample.y_percent >= 100 || sample.colors.is_empty() {
            return Err(DesktopError::InvalidRequest(
                "use percentages below 100 and supply colors",
            ));
        }
        let path = self.next_capture_path("pixel");
        self.observe(WindowRequest {
            window: Some(window),
            capture: Some(path.clone()),
            timeout_millis: millis(timeout),
            ..WindowRequest::default()
        })
        .await?;
        let actual = Self::sample_capture_pixel(&path, sample.x_percent, sample.y_percent)?;
        Ok(sample
            .colors
            .iter()
            .any(|expected| color_matches(actual, *expected, sample.tolerance)))
    }

    /// Press the center of a named element and observe the window afterwards.
    ///
    /// # Errors
    /// The application exited, the element was missing, or the deadline passed.
    pub async fn press(
        &mut self,
        selector: ElementSelector,
        timeout: Duration,
    ) -> Result<WindowObservation, DesktopError> {
        let id = selector.id.clone();
        self.observe(WindowRequest {
            required: vec![selector],
            steps: vec![WindowStep::Press { id }],
            timeout_millis: millis(timeout),
            ..WindowRequest::default()
        })
        .await
    }

    /// Type text with the keyboard and observe the window afterwards.
    ///
    /// # Errors
    /// The application exited, the input was invalid, or the deadline passed.
    pub async fn type_text(
        &mut self,
        text: impl Into<String>,
        timeout: Duration,
    ) -> Result<WindowObservation, DesktopError> {
        self.observe(WindowRequest {
            steps: vec![WindowStep::TypeText { text: text.into() }],
            timeout_millis: millis(timeout),
            ..WindowRequest::default()
        })
        .await
    }

    /// Stop the owned process and wait for it to exit.
    ///
    /// # Errors
    /// Cannot signal or reap the process.
    pub async fn shutdown(self) -> Result<ExitStatus, DesktopError> {
        self.application.shutdown().await
    }

    fn next_capture_path(&mut self, stem: &str) -> PathBuf {
        let path = self
            .captures
            .path()
            .join(format!("{stem}-{}.png", self.sequence));
        self.sequence = self.sequence.saturating_add(1);
        path
    }
}

fn required_request(required: Vec<ElementSelector>, timeout: Duration) -> WindowRequest {
    WindowRequest {
        required,
        timeout_millis: millis(timeout),
        ..WindowRequest::default()
    }
}

fn selected_request(window: u64) -> WindowRequest {
    WindowRequest {
        window: Some(window),
        ..WindowRequest::default()
    }
}

fn millis(timeout: Duration) -> u64 {
    u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX)
}

fn color_matches(actual: [u8; 3], expected: [u8; 3], tolerance: u8) -> bool {
    actual
        .iter()
        .zip(expected)
        .all(|(actual, expected)| actual.abs_diff(expected) <= tolerance)
}
