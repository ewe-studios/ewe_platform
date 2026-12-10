//! Observe a test application's desktop window with the host accessibility service.

use std::{
    collections::BTreeMap,
    fmt, fs,
    io::{self, Read, Write},
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::Arc,
};

use serde::{Deserialize, Serialize};
use tempfile::TempDir;

/// An accessibility role supported by all desktop observers.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementRole {
    /// A visible text element.
    Text,
    /// An image with an accessible name.
    Image,
}

/// Find an element by its application-defined identifier and role.
#[derive(Clone, Debug, Serialize)]
pub struct ElementSelector {
    /// The accessibility identifier.
    pub id: String,
    /// The role to match.
    pub role: ElementRole,
    /// Require the accessibility service to report nonempty bounds.
    pub require_bounds: bool,
}

/// Wait for a required element to show different text.
#[derive(Debug, Serialize)]
pub struct TextChange {
    /// The identifier of the required element.
    pub id: String,
    /// The text seen in the preceding observation.
    pub previous: String,
}

/// Compare one captured pixel with any of the accepted colors.
#[derive(Debug, Serialize)]
pub struct PixelSample {
    /// Horizontal position as a percentage of the image width, from 0 to 99.
    pub x_percent: u8,
    /// Vertical position as a percentage of the image height, from 0 to 99.
    pub y_percent: u8,
    /// Accepted colors as red, green, and blue channels.
    pub colors: Vec<[u8; 3]>,
    /// Maximum difference in any color channel.
    pub tolerance: u8,
}

/// Observations to collect from one window.
#[derive(Debug, Serialize)]
pub struct WindowRequest {
    /// Restrict the observation to this native identifier when supplied.
    pub window: Option<u64>,
    /// Named elements that must have visible text or an accessible image name.
    pub required: Vec<ElementSelector>,
    /// Named elements that must be absent from the accessibility tree.
    pub absent: Vec<ElementSelector>,
    /// An optional text change to wait for on the selected window.
    pub text_change: Option<TextChange>,
    /// Write a Portable Network Graphics (PNG) capture to this path.
    pub capture: Option<PathBuf>,
    /// Conditions to check against pixels in the same window capture.
    pub pixels: Vec<PixelSample>,
    /// Maximum observation time in milliseconds. The default is eight seconds.
    pub timeout_millis: u64,
}

impl Default for WindowRequest {
    fn default() -> Self {
        Self {
            window: None,
            required: Vec::new(),
            absent: Vec::new(),
            text_change: None,
            capture: None,
            pixels: Vec::new(),
            timeout_millis: 8_000,
        }
    }
}

/// Element bounds as reported by the host accessibility service.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct ElementBounds {
    /// Left coordinate.
    pub x: f64,
    /// Top coordinate.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// Values read from the host accessibility tree.
#[derive(Debug, Deserialize)]
pub struct ElementObservation {
    /// Displayed text or the accessible image name.
    pub text: String,
    /// Bounds when available.
    pub bounds: Option<ElementBounds>,
}

/// Measurements from one native window.
#[derive(Debug, Deserialize)]
pub struct WindowObservation {
    /// Native window identifier.
    pub window: u64,
    /// Measurements indexed by the requested element identifier.
    pub elements: BTreeMap<String, ElementObservation>,
}

/// A desktop test operation failed.
#[derive(Debug)]
pub enum DesktopError {
    /// Cannot launch, read, write, or stop a process or file.
    Io(io::Error),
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
}

impl fmt::Display for DesktopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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
        }
    }
}

impl std::error::Error for DesktopError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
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
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Wait for the requested conditions and capture the matching window.
    ///
    /// # Errors
    /// The application exited, the request was invalid, or observation failed.
    pub async fn observe(
        &mut self,
        request: WindowRequest,
    ) -> Result<WindowObservation, DesktopError> {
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
        if let Some(status) = self.child.try_wait()? {
            return Err(DesktopError::ApplicationExited(status));
        }
        let tools = Arc::clone(&self.tools);
        let pid = self.id();
        blocking::unblock(move || {
            let mut observer = observer_command(&tools);
            observer.arg(pid.to_string());
            let mut config = tempfile::NamedTempFile::new_in(tools.path())?;
            serde_json::to_writer(config.as_file_mut(), &request)?;
            config.as_file_mut().flush()?;
            observer.arg(config.path());
            let output = run(&mut observer, "Native window observer")?;
            let observed: WindowObservation = serde_json::from_slice(&output)?;
            if observed.window == 0 || request.window.is_some_and(|id| id != observed.window) {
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
            Ok(observed)
        })
        .await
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
        include_str!("desktop/linux_observe.py"),
    )?;
    #[cfg(target_os = "windows")]
    fs::write(
        directory.path().join("observe.ps1"),
        include_str!("desktop/windows_observe.ps1"),
    )?;
    #[cfg(target_os = "macos")]
    {
        let library = directory.path().join("Observations.swift");
        let main = directory.path().join("main.swift");
        fs::write(&library, include_str!("desktop/Observations.swift"))?;
        fs::write(&main, include_str!("desktop/main.swift"))?;
        run(
            Command::new("/usr/bin/swiftc")
                .arg(library)
                .arg(main)
                .arg("-o")
                .arg(directory.path().join("observe")),
            "Swift window observer compiler",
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
