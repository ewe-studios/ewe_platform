//! Observe a test application's desktop window with the host accessibility service.

use std::{
    fmt, fs,
    io::{self, Read, Write},
    process::{Child, Command, ExitStatus, Stdio},
    sync::Arc,
};

use tempfile::TempDir;

use foundation_inspect::window::{
    Bounds, Capture, CaptureScope, CoordinateSpace, ReportedElement, WindowFacts, WindowReport,
    WindowSource,
};

use super::{WindowObservation, WindowRequest};

/// A desktop test operation failed.
#[derive(Debug)]
pub enum DesktopError {
    /// Cannot launch, read, write, or stop a process or file.
    Io(io::Error),
    /// The Linux display or accessibility service could not complete the request.
    #[cfg(target_os = "linux")]
    Linux(super::linux::LinuxInspectionError),
    /// Cannot encode the request or decode the observer response.
    Json(serde_json::Error),
    /// A compiler or observer process failed.
    Command {
        /// Tool that failed.
        tool: &'static str,
        /// Process exit status.
        status: ExitStatus,
        /// Diagnostic output from the tool.
        stderr: String,
    },
    /// The request contains an invalid condition.
    InvalidRequest(&'static str),
    /// The application exited before observation.
    ApplicationExited(ExitStatus),
    /// The observer did not return the requested window.
    InvalidWindow,
    /// The capture does not have a valid PNG header and dimensions.
    InvalidCapture,
    /// The observer did not report a required element.
    MissingElement(String),
}

impl fmt::Display for DesktopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(target_os = "linux")]
            Self::Linux(error) => fmt::Display::fmt(error, f),
            Self::Io(error) => write!(f, "Desktop test input or output failed: {error}"),
            Self::Json(error) => write!(f, "Invalid desktop observer data: {error}"),
            Self::Command {
                tool,
                status,
                stderr,
            } => write!(f, "{tool} exited with {status}: {stderr}"),
            Self::InvalidRequest(detail) => {
                write!(f, "Invalid desktop observation request: {detail}")
            }
            Self::ApplicationExited(status) => {
                write!(f, "The desktop application exited with {status}")
            }
            Self::InvalidWindow => f.write_str("The observer returned an unexpected window"),
            Self::InvalidCapture => f.write_str("The desktop capture is not a PNG"),
            Self::MissingElement(id) => {
                write!(f, "The observer did not report element {id:?}")
            }
        }
    }
}

impl std::error::Error for DesktopError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            #[cfg(target_os = "linux")]
            Self::Linux(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for DesktopError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for DesktopError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// A supervised desktop process with its native observer.
pub struct DesktopApplication {
    child: Child,
    tools: Arc<TempDir>,
}

impl DesktopApplication {
    /// Prepare the packaged observer and open the supplied application command.
    ///
    /// # Errors
    /// The observer could not be prepared or the application could not start.
    pub async fn launch(mut command: Command) -> Result<Self, DesktopError> {
        blocking::unblock(move || {
            let tools = Arc::new(prepare_observer()?);
            let child = command.stdin(Stdio::null()).spawn()?;
            Ok(Self { child, tools })
        })
        .await
    }

    /// Return the owned process identifier.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Return the exit status when the application has stopped.
    ///
    /// # Errors
    /// Cannot query the process.
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    /// Wait for the requested conditions and capture the matching window.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or observation failed.
    pub async fn observe(
        &mut self,
        request: WindowRequest,
    ) -> Result<WindowObservation, DesktopError> {
        validate_request(&request)?;
        if let Some(status) = self.child.try_wait()? {
            return Err(DesktopError::ApplicationExited(status));
        }
        observe_process(
            self.id(),
            Arc::clone(&self.tools),
            request,
            #[cfg(target_os = "macos")]
            false,
        )
        .await
    }

    /// Measure the requested elements and capture the selected native window.
    ///
    /// # Errors
    /// The application or observer failed, or the capture is invalid.
    pub async fn inspect(
        &mut self,
        target: impl Into<String>,
        request: WindowRequest,
    ) -> Result<WindowFacts, DesktopError> {
        let names: Vec<_> = request
            .required
            .iter()
            .map(|selector| selector.id.clone())
            .collect();
        let capture = request.capture.clone();
        let observation = self.observe(request).await?;
        let capture = blocking::unblock(move || {
            capture
                .map(|path| {
                    Capture::read_png_header(fs::File::open(path)?, CaptureScope::SelectedWindow)
                })
                .transpose()
        })
        .await?;
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let elements = observation
            .elements
            .into_iter()
            .map(|(name, element)| {
                let bounds = element.bounds.map(|bounds| Bounds {
                    x: bounds.x,
                    y: bounds.y,
                    width: bounds.width,
                    height: bounds.height,
                });
                (
                    name,
                    ReportedElement {
                        text: element.text,
                        bounds,
                    },
                )
            })
            .collect();
        #[cfg(target_os = "macos")]
        let coordinates = CoordinateSpace::ScreenPoints;
        #[cfg(not(target_os = "macos"))]
        let coordinates = CoordinateSpace::ScreenPixels;
        Ok(WindowFacts::from_report(
            WindowSource::Gpui,
            target,
            coordinates,
            WindowReport {
                window: observation.window.to_string(),
                elements,
            },
            &names,
            capture,
        ))
    }

    /// Stop the owned process and wait for it to exit.
    ///
    /// # Errors
    /// Cannot signal or reap the process.
    pub async fn shutdown(mut self) -> Result<ExitStatus, DesktopError> {
        blocking::unblock(move || stop_child(&mut self.child)).await
    }
}

fn stop_child(child: &mut Child) -> Result<ExitStatus, DesktopError> {
    if let Some(status) = child.try_wait()? {
        return Ok(status);
    }
    if let Err(error) = child.kill() {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        return Err(error.into());
    }
    Ok(child.wait()?)
}

impl Drop for DesktopApplication {
    fn drop(&mut self) {
        if let Err(error) = stop_child(&mut self.child) {
            tracing::error!(%error, "Stop test desktop process");
        }
    }
}

/// Read the current window through the operating system accessibility service.
///
/// On macOS, this observer selects a nonactivating popup panel.
pub struct CurrentApplicationInspector {
    #[cfg(target_os = "linux")]
    ctx: foundation_context::Ctx,
    #[cfg(not(target_os = "linux"))]
    tools: Arc<TempDir>,
}

impl CurrentApplicationInspector {
    /// Prepare the system observer for the current application.
    ///
    /// # Errors
    /// The system observer cannot start.
    pub async fn prepare(
        #[cfg(target_os = "linux")] ctx: &foundation_context::Ctx,
    ) -> Result<Self, DesktopError> {
        #[cfg(target_os = "linux")]
        {
            std::future::ready(Ok(Self { ctx: ctx.clone() })).await
        }
        #[cfg(not(target_os = "linux"))]
        {
            let tools = blocking::unblock(prepare_observer).await?;
            Ok(Self {
                tools: Arc::new(tools),
            })
        }
    }

    /// Observe a window owned by the current process without input.
    ///
    /// # Errors
    /// The request contains input steps, the observer is unavailable, or the window is absent.
    pub async fn observe(&self, request: WindowRequest) -> Result<WindowObservation, DesktopError> {
        validate_request(&request)?;
        if !request.steps.is_empty() {
            return Err(DesktopError::InvalidRequest(
                "Current application observation is read-only",
            ));
        }
        let pid = std::process::id();
        #[cfg(target_os = "linux")]
        {
            super::linux::observe(
                pid,
                &request,
                super::linux::LinuxInspectionTiming::default(),
                &self.ctx,
            )
            .await
            .map_err(DesktopError::Linux)
        }
        #[cfg(not(target_os = "linux"))]
        observe_process(
            pid,
            Arc::clone(&self.tools),
            request,
            #[cfg(target_os = "macos")]
            true,
        )
        .await
    }
}

fn validate_request(request: &WindowRequest) -> Result<(), DesktopError> {
    if request.timeout_millis == 0
        || request.timeout_millis > i64::MAX as u64
        || request.window == Some(0)
    {
        return Err(DesktopError::InvalidRequest(
            "use a positive timeout and window identifier",
        ));
    }
    if request.pixels.iter().any(|sample| {
        sample.x_percent >= 100 || sample.y_percent >= 100 || sample.colors.is_empty()
    }) {
        return Err(DesktopError::InvalidRequest(
            "use percentages below 100 and supply colors",
        ));
    }
    if request.text_change.as_ref().is_some_and(|change| {
        !request
            .required
            .iter()
            .any(|selector| selector.id == change.id)
    }) {
        return Err(DesktopError::InvalidRequest(
            "the changing element must be required",
        ));
    }
    Ok(())
}

async fn observe_process(
    pid: u32,
    tools: Arc<TempDir>,
    request: WindowRequest,
    #[cfg(target_os = "macos")] popup_panel: bool,
) -> Result<WindowObservation, DesktopError> {
    blocking::unblock(move || {
        let mut command = observer_command(&tools);
        command.arg(pid.to_string());
        let mut config = tempfile::NamedTempFile::new_in(tools.path())?;
        serde_json::to_writer(config.as_file_mut(), &request)?;
        config.as_file_mut().flush()?;
        command.arg(config.path());
        #[cfg(target_os = "macos")]
        if popup_panel {
            command.arg("--popup-panel");
        }
        let output = run(&mut command, "Native window observer")?;
        let observation: WindowObservation = serde_json::from_slice(&output)?;
        if observation.window == 0 || request.window.is_some_and(|id| id != observation.window) {
            return Err(DesktopError::InvalidWindow);
        }
        if let Some(path) = request.capture {
            let mut header = [0; 24];
            fs::File::open(path)?.read_exact(&mut header)?;
            if &header[..16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR"
                || header[16..20] == [0; 4]
                || header[20..24] == [0; 4]
            {
                return Err(DesktopError::InvalidCapture);
            }
        }
        Ok(observation)
    })
    .await
}

fn run(command: &mut Command, tool: &'static str) -> Result<Vec<u8>, DesktopError> {
    let output = command.output()?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(DesktopError::Command {
            tool,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }
}

fn prepare_observer() -> Result<TempDir, DesktopError> {
    let directory = tempfile::Builder::new()
        .prefix("ewe-desktop-observer-")
        .tempdir()?;
    #[cfg(target_os = "linux")]
    fs::write(
        directory.path().join("observe.py"),
        include_str!("process/linux_observe.py"),
    )?;
    #[cfg(target_os = "windows")]
    fs::write(
        directory.path().join("observe.ps1"),
        include_str!("process/windows_observe.ps1"),
    )?;
    #[cfg(target_os = "macos")]
    {
        let shared = directory.path().join("ObservationModels.swift");
        let library = directory.path().join("Observations.swift");
        let main = directory.path().join("main.swift");
        fs::write(&shared, ewe_mobile_ios::OBSERVATION_MODELS_SOURCE)?;
        fs::write(&library, ewe_mobile_ios::MACOS_OBSERVATIONS_SOURCE)?;
        fs::write(&main, ewe_mobile_ios::DESKTOP_OBSERVER_MAIN_SOURCE)?;
        run(
            Command::new("/usr/bin/swiftc")
                .args([
                    "-emit-library",
                    "-emit-module",
                    "-module-name",
                    "EweObservationSupport",
                ])
                .arg("-emit-module-path")
                .arg(directory.path().join("EweObservationSupport.swiftmodule"))
                .arg(&shared)
                .arg("-o")
                .arg(directory.path().join("libEweObservationSupport.dylib"))
                .args(["-Xlinker", "-rpath", "-Xlinker"])
                .arg(directory.path()),
            "Swift observation support compiler",
        )?;
        run(
            Command::new("/usr/bin/swiftc")
                .args([
                    "-emit-library",
                    "-emit-module",
                    "-module-name",
                    "EweMacOSObservations",
                ])
                .arg("-emit-module-path")
                .arg(directory.path().join("EweMacOSObservations.swiftmodule"))
                .arg("-I")
                .arg(directory.path())
                .arg("-L")
                .arg(directory.path())
                .arg("-lEweObservationSupport")
                .arg(&library)
                .arg("-o")
                .arg(directory.path().join("libEweMacOSObservations.dylib"))
                .args(["-Xlinker", "-rpath", "-Xlinker"])
                .arg(directory.path()),
            "Swift macOS observer library compiler",
        )?;
        run(
            Command::new("/usr/bin/swiftc")
                .arg("-I")
                .arg(directory.path())
                .arg("-L")
                .arg(directory.path())
                .arg(&main)
                .args(["-lEweMacOSObservations", "-lEweObservationSupport", "-o"])
                .arg(directory.path().join("observe"))
                .args(["-Xlinker", "-rpath", "-Xlinker"])
                .arg(directory.path()),
            "Swift desktop observer executable compiler",
        )?;
    }
    Ok(directory)
}

fn observer_command(directory: &TempDir) -> Command {
    #[cfg(target_os = "macos")]
    let command = Command::new(directory.path().join("observe"));
    #[cfg(target_os = "linux")]
    let command = {
        let mut command = Command::new("/usr/bin/python3");
        command.arg(directory.path().join("observe.py"));
        command
    };
    #[cfg(target_os = "windows")]
    let command = {
        let mut command = Command::new("powershell.exe");
        command.args(["-NoProfile", "-STA", "-File"]);
        command.arg(directory.path().join("observe.ps1"));
        command
    };
    command
}
