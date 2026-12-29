//! Reusable mobile visual capture drivers for Android and Apple iOS targets.
//!
//! These drivers wrap Android Debug Bridge (`adb`) and Xcode `xcrun simctl`
//! with configurable timeouts, device targeting, and in-memory Portable Network
//! Graphics (PNG) cropping via `crop_png`.

use std::{
    env, fs,
    io::Read as _,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use super::{crop_png, VisualCrop};

static SCREENSHOT_COUNTER: AtomicU64 = AtomicU64::new(0);

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Configurable Android visual capture driver backed by Android Debug Bridge (`adb`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidVisualDriver {
    /// Optional device serial passed to `adb -s <serial>`.
    pub serial: Option<String>,
    /// Path to the `adb` executable.
    pub adb_bin: PathBuf,
    /// Maximum duration to wait for one `adb` command.
    pub timeout: Duration,
}

impl Default for AndroidVisualDriver {
    /// Build default Android driver configuration using `adb` on `PATH` and a 15 second timeout.
    fn default() -> Self {
        Self {
            serial: None,
            adb_bin: PathBuf::from("adb"),
            timeout: Duration::from_secs(15),
        }
    }
}

impl AndroidVisualDriver {
    /// Target one specific Android device or emulator by serial.
    #[must_use]
    pub fn with_serial(mut self, serial: impl Into<String>) -> Self {
        self.serial = Some(serial.into());
        self
    }

    /// Override the `adb` executable path.
    #[must_use]
    pub fn with_adb_bin(mut self, adb_bin: impl Into<PathBuf>) -> Self {
        self.adb_bin = adb_bin.into();
        self
    }

    /// Override the per-command execution timeout.
    #[must_use]
    pub const fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Build `adb` arguments for listing attached devices.
    #[must_use]
    pub fn devices_args(&self) -> Vec<String> {
        vec!["devices".to_string()]
    }

    /// Build `adb` arguments for capturing a full-screen PNG via `exec-out screencap -p`.
    #[must_use]
    pub fn screencap_args(&self) -> Vec<String> {
        let mut args = self.serial_prefix();
        args.extend([
            "exec-out".to_string(),
            "screencap".to_string(),
            "-p".to_string(),
        ]);
        args
    }

    /// Build `adb` arguments for dispatching a single tap at `(x, y)` device pixels.
    #[must_use]
    pub fn tap_args(&self, x: u32, y: u32) -> Vec<String> {
        let mut args = self.serial_prefix();
        args.extend([
            "shell".to_string(),
            "input".to_string(),
            "tap".to_string(),
            x.to_string(),
            y.to_string(),
        ]);
        args
    }

    /// Return true when a matching Android device or emulator reports `device` state.
    #[must_use]
    pub fn is_device_ready(&self) -> bool {
        let mut command = Command::new(&self.adb_bin);
        command.args(self.devices_args());
        let Ok(output) = run_command_with_timeout(&mut command, self.timeout) else {
            return false;
        };
        if !output.success {
            return false;
        }
        let listing = String::from_utf8_lossy(&output.stdout);
        parse_adb_device_ready(&listing, self.serial.as_deref())
    }

    /// Capture the full Android display as raw PNG bytes.
    ///
    /// # Errors
    /// Returns an error when `adb` fails, times out, or returns invalid PNG bytes.
    pub fn capture_screen_png(&self) -> Result<Vec<u8>, String> {
        let mut command = Command::new(&self.adb_bin);
        command.args(self.screencap_args());
        let output = run_command_with_timeout(&mut command, self.timeout)?;
        if !output.success {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("adb screencap failed: {}", stderr.trim()));
        }
        if output.stdout.len() < PNG_SIGNATURE.len() || &output.stdout[..8] != PNG_SIGNATURE {
            return Err(format!(
                "adb screencap returned invalid PNG data ({} bytes)",
                output.stdout.len()
            ));
        }
        Ok(output.stdout)
    }

    /// Capture the Android display and slice it to the given device-pixel crop region.
    ///
    /// # Errors
    /// Returns an error when screen capture or PNG cropping fails.
    pub fn capture_cropped_png(&self, crop: VisualCrop) -> Result<Vec<u8>, String> {
        let full = self.capture_screen_png()?;
        crop_png(&full, crop)
    }

    /// Send a touch tap event at `(x, y)` device pixels.
    ///
    /// # Errors
    /// Returns an error when `adb shell input tap` fails or times out.
    pub fn tap(&self, x: u32, y: u32) -> Result<(), String> {
        let mut command = Command::new(&self.adb_bin);
        command.args(self.tap_args(x, y));
        let output = run_command_with_timeout(&mut command, self.timeout)?;
        if !output.success {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("adb tap ({x}, {y}) failed: {}", stderr.trim()));
        }
        Ok(())
    }

    fn serial_prefix(&self) -> Vec<String> {
        match &self.serial {
            Some(serial) => vec!["-s".to_string(), serial.clone()],
            None => Vec::new(),
        }
    }
}

/// Configurable Apple iOS Simulator visual capture driver backed by `xcrun simctl`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IosVisualDriver {
    /// Target simulator Unique Device Identifier (UDID), or `"booted"`.
    pub udid: String,
    /// Optional Xcode `DEVELOPER_DIR` override for `xcrun`.
    pub developer_dir: Option<PathBuf>,
    /// Maximum duration to wait for one `xcrun simctl` command.
    pub timeout: Duration,
}

impl Default for IosVisualDriver {
    /// Build default iOS Simulator driver targeting `"booted"` with a 15 second timeout.
    fn default() -> Self {
        Self {
            udid: "booted".to_string(),
            developer_dir: None,
            timeout: Duration::from_secs(15),
        }
    }
}

impl IosVisualDriver {
    /// Target a specific simulator by UDID.
    #[must_use]
    pub fn with_udid(mut self, udid: impl Into<String>) -> Self {
        self.udid = udid.into();
        self
    }

    /// Override `DEVELOPER_DIR` when running `xcrun`.
    #[must_use]
    pub fn with_developer_dir(mut self, developer_dir: impl Into<PathBuf>) -> Self {
        self.developer_dir = Some(developer_dir.into());
        self
    }

    /// Override the per-command execution timeout.
    #[must_use]
    pub const fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Build `xcrun` arguments for listing booted simulators.
    #[must_use]
    pub fn list_booted_args(&self) -> Vec<String> {
        vec![
            "simctl".to_string(),
            "list".to_string(),
            "devices".to_string(),
            "booted".to_string(),
        ]
    }

    /// Build `xcrun` arguments for writing a PNG simulator screenshot to `output_path`.
    #[must_use]
    pub fn screenshot_args(&self, output_path: &Path) -> Vec<String> {
        vec![
            "simctl".to_string(),
            "io".to_string(),
            self.udid.clone(),
            "screenshot".to_string(),
            "--type=png".to_string(),
            output_path.display().to_string(),
        ]
    }

    /// Return true when the targeted iOS Simulator is booted and ready.
    #[must_use]
    pub fn is_simulator_booted(&self) -> bool {
        let mut command = self.xcrun_command();
        command.args(self.list_booted_args());
        let Ok(output) = run_command_with_timeout(&mut command, self.timeout) else {
            return false;
        };
        if !output.success {
            return false;
        }
        let listing = String::from_utf8_lossy(&output.stdout);
        parse_simctl_booted(&listing, &self.udid)
    }

    /// Capture the full iOS Simulator screen as raw PNG bytes.
    ///
    /// # Errors
    /// Returns an error when `xcrun simctl io screenshot` fails, times out, or produces invalid PNG bytes.
    pub fn capture_screen_png(&self) -> Result<Vec<u8>, String> {
        let sequence = SCREENSHOT_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = env::temp_dir().join(format!(
            "ewe-ios-visual-{}-{sequence}.png",
            std::process::id()
        ));
        let mut command = self.xcrun_command();
        command.args(self.screenshot_args(&temp_path));
        let output = run_command_with_timeout(&mut command, self.timeout)?;
        if !output.success {
            let _ = fs::remove_file(&temp_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("xcrun simctl screenshot failed: {}", stderr.trim()));
        }
        let bytes = fs::read(&temp_path).map_err(|error| {
            format!(
                "Read temporary iOS screenshot {}: {error}",
                temp_path.display()
            )
        });
        let _ = fs::remove_file(&temp_path);
        let bytes = bytes?;
        if bytes.len() < PNG_SIGNATURE.len() || &bytes[..8] != PNG_SIGNATURE {
            return Err(format!(
                "xcrun simctl screenshot returned invalid PNG data ({} bytes)",
                bytes.len()
            ));
        }
        Ok(bytes)
    }

    /// Capture the iOS Simulator display and slice it to the given device-pixel crop region.
    ///
    /// # Errors
    /// Returns an error when screen capture or PNG cropping fails.
    pub fn capture_cropped_png(&self, crop: VisualCrop) -> Result<Vec<u8>, String> {
        let full = self.capture_screen_png()?;
        crop_png(&full, crop)
    }

    fn xcrun_command(&self) -> Command {
        let mut command = Command::new("xcrun");
        if let Some(developer_dir) = &self.developer_dir {
            command.env("DEVELOPER_DIR", developer_dir);
        }
        command
    }
}

pub(super) struct CommandResult {
    pub(super) success: bool,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
}

pub(super) fn run_command_with_timeout(
    command: &mut Command,
    timeout: Duration,
) -> Result<CommandResult, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("Spawn command failed: {error}"))?;

    let mut stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| "Missing child stdout pipe".to_string())?;
    let mut stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| "Missing child stderr pipe".to_string())?;

    let stdout_reader = thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buffer);
        buffer
    });
    let stderr_reader = thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buffer);
        buffer
    });

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(format!("Command timed out after {}ms", timeout.as_millis()));
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(format!("Wait for command failed: {error}"));
            }
        }
    };

    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();

    Ok(CommandResult {
        success: status.success(),
        stdout,
        stderr,
    })
}

fn parse_adb_device_ready(output: &str, expected_serial: Option<&str>) -> bool {
    output.lines().skip(1).any(|line| {
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else {
            return false;
        };
        let Some(state) = parts.next() else {
            return false;
        };
        state == "device" && expected_serial.is_none_or(|target| target == serial)
    })
}

fn parse_simctl_booted(output: &str, target_udid: &str) -> bool {
    output.lines().any(|line| {
        line.contains("(Booted)") && (target_udid == "booted" || line.contains(target_udid))
    })
}
