//! Reusable Android user interface (UI) automation driver over Android Debug Bridge (`adb`).
//!
//! This module provides hierarchy parsing (`uiautomator dump`), element queries by
//! identifier (`resource-id` / Compose `testTag`), touch and keyboard input, scroll-to-element,
//! settled-state waiting, and screenshot capture for any Android application under test.

use std::{
    env, fs,
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::{SocketAddr, TcpStream, ToSocketAddrs as _},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver},
        Arc, Mutex, PoisonError,
    },
    thread,
    time::{Duration, Instant},
};

use foundation_mobile::{
    capture::{
        InProcessActionRequest, InProcessCaptureBridge, JsonInProcessBridge, MobileCaptureError,
    },
    inspection::{Device, MobileActionKind, MobileControlNode, MobileControlTree},
};

use super::{
    crop_png,
    mobile::{run_command_with_timeout, AndroidVisualDriver},
    VisualCrop,
};

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const SENTINEL_PREFIX: &str = "__EWE_ADB_RC_";
const IN_PROCESS_COMMAND_PATH: &str = "/command";

/// Configuration for [`AndroidUiDriver`].
///
/// Every timeout, poll interval, and gesture limit is configurable with documented defaults.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidUiConfig {
    /// Optional device serial passed to `adb -s <serial>`.
    pub serial: Option<String>,
    /// Path to the `adb` executable.
    pub adb_bin: PathBuf,
    /// Reuse one persistent `adb shell` session across commands (default: `true`).
    pub use_persistent_shell: bool,
    /// Optional on-device Hypertext Transfer Protocol (HTTP) endpoint speaking `foundation_mobile::capture::InProcessCommand` JSON at `POST /command` (for example `http://127.0.0.1:6791`).
    pub driver_endpoint: Option<String>,
    /// Native Android window identifier sent in `InProcessCommand` requests (default: `"main"`).
    pub window_id: String,
    /// Maximum duration for one `adb` command (default: 15 seconds, matching `AndroidVisualDriver`).
    pub command_timeout: Duration,
    /// Maximum duration for one transport health-check probe (default: 3 seconds).
    pub health_check_timeout: Duration,
    /// Maximum duration to wait for an element or UI state predicate (default: 15 seconds).
    pub wait_timeout: Duration,
    /// Initial poll delay before exponential backoff reaches `poll_interval` (default: 50 milliseconds).
    pub poll_initial_interval: Duration,
    /// Maximum pause between `uiautomator dump` polls while waiting (default: 250 milliseconds).
    pub poll_interval: Duration,
    /// Pause between consecutive hierarchy dumps while waiting for a settled UI (default: 250 milliseconds).
    pub settle_interval: Duration,
    /// Maximum duration for settled-state waiting when animations keep changing the tree (default: 1500 milliseconds).
    pub stuck_settle_cap: Duration,
    /// Number of identical consecutive dumps required to consider the UI settled (default: 2).
    pub settle_stable_dumps: usize,
    /// Maximum vertical swipe gestures when scrolling to locate an off-screen element (default: 10).
    pub max_scroll_steps: usize,
    /// Duration of one swipe gesture in milliseconds (default: 300 milliseconds).
    pub scroll_duration_ms: u32,
    /// Device-side path for temporary `uiautomator dump` Extensible Markup Language (XML) output.
    pub dump_remote_path: String,
    /// Maximum `KEYCODE_DEL` presses sent when clearing a focused text field (default: 64).
    pub clear_text_max_deletes: usize,
    /// Default viewport width in pixels when hierarchy bounds are unavailable (default: 1080).
    pub fallback_viewport_width: i32,
    /// Default viewport height in pixels when hierarchy bounds are unavailable (default: 2400).
    pub fallback_viewport_height: i32,
    /// Maximum number of active element identifiers included in timeout diagnostics (default: 24).
    pub diagnostic_id_limit: usize,
    /// Maximum bytes accumulated from one persistent shell command output (default: 16 MiB).
    pub max_shell_output_bytes: usize,
    /// Bounded line queue capacity for the persistent shell stdout reader (default: 4096 lines).
    pub shell_line_channel_capacity: usize,
    /// Maximum HTTP response body bytes accepted from an in-process endpoint (default: 16 MiB,
    /// matching `foundation_mobile::capture::InProcessCaptureConfig::max_png_bytes`).
    pub max_http_response_bytes: usize,
    /// Maximum HTTP response header bytes accepted before rejecting a reply (default: 16 KiB,
    /// matching nginx `large_client_header_buffers`).
    pub max_http_header_bytes: usize,
    /// Maximum HTTP error body bytes read on non-2xx responses (default: 4 KiB).
    pub max_http_error_bytes: usize,
    /// Disable Android system animation scales during a session and restore on `Drop` (default: `true`).
    pub disable_animations: bool,
    /// Maximum bytes captured from `adb logcat -b crash -d` on element wait timeout (default: 64 KiB).
    pub logcat_crash_max_bytes: usize,
    /// Maximum summary lines extracted from `adb logcat -b crash -d` on timeout (default: 8).
    pub logcat_crash_max_lines: usize,
    /// Maximum bytes captured from `adb shell dumpsys dropbox` (default: 64 KiB).
    pub dropbox_max_bytes: usize,
    /// Maximum bytes captured from `adb shell dumpsys activity exit-info` (default: 64 KiB).
    pub exit_info_max_bytes: usize,
}

impl Default for AndroidUiConfig {
    fn default() -> Self {
        Self {
            serial: None,
            adb_bin: PathBuf::from("adb"),
            use_persistent_shell: true,
            driver_endpoint: None,
            window_id: "main".to_string(),
            command_timeout: Duration::from_secs(15),
            health_check_timeout: Duration::from_secs(3),
            wait_timeout: Duration::from_secs(15),
            poll_initial_interval: Duration::from_millis(50),
            poll_interval: Duration::from_millis(250),
            settle_interval: Duration::from_millis(250),
            stuck_settle_cap: Duration::from_millis(1500),
            settle_stable_dumps: 2,
            max_scroll_steps: 10,
            scroll_duration_ms: 300,
            dump_remote_path: "/data/local/tmp/ewe-ui-hierarchy.xml".to_string(),
            clear_text_max_deletes: 64,
            fallback_viewport_width: 1080,
            fallback_viewport_height: 2400,
            diagnostic_id_limit: 24,
            max_shell_output_bytes: 16 * 1024 * 1024,
            shell_line_channel_capacity: 4096,
            max_http_response_bytes: 16 * 1024 * 1024,
            max_http_header_bytes: 16 * 1024,
            max_http_error_bytes: 4 * 1024,
            disable_animations: true,
            logcat_crash_max_bytes: 64 * 1024,
            logcat_crash_max_lines: 8,
            dropbox_max_bytes: 64 * 1024,
            exit_info_max_bytes: 64 * 1024,
        }
    }
}

impl AndroidUiConfig {
    /// Build configuration from environment variables (`EWE_ANDROID_SERIAL`,
    /// `EWE_ANDROID_DRIVER_URL`, and `ANDROID_HOME`).
    #[must_use]
    pub fn from_env() -> Self {
        let mut config = Self::default();
        if let Ok(serial) = env::var("EWE_ANDROID_SERIAL") {
            let trimmed = serial.trim();
            if !trimmed.is_empty() {
                config.serial = Some(trimmed.to_string());
            }
        }
        if let Ok(endpoint) = env::var("EWE_ANDROID_DRIVER_URL") {
            let trimmed = endpoint.trim();
            if !trimmed.is_empty() {
                config.driver_endpoint = Some(trimmed.to_string());
            }
        }
        if let Some(android_home) = env::var_os("ANDROID_HOME") {
            let binary = if cfg!(windows) { "adb.exe" } else { "adb" };
            let candidate = PathBuf::from(android_home)
                .join("platform-tools")
                .join(binary);
            if candidate.is_file() {
                config.adb_bin = candidate;
            }
        }
        config
    }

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

    /// Enable or disable the persistent `adb shell` session.
    #[must_use]
    pub const fn with_persistent_shell(mut self, enabled: bool) -> Self {
        self.use_persistent_shell = enabled;
        self
    }

    /// Set an optional on-device HTTP endpoint speaking `foundation_mobile::capture::InProcessCommand`.
    #[must_use]
    pub fn with_driver_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.driver_endpoint = Some(endpoint.into());
        self
    }

    /// Override the native Android window identifier sent in `InProcessCommand` payloads.
    #[must_use]
    pub fn with_window_id(mut self, window_id: impl Into<String>) -> Self {
        self.window_id = window_id.into();
        self
    }

    /// Override the per-command `adb` execution timeout.
    #[must_use]
    pub const fn with_command_timeout(mut self, timeout: Duration) -> Self {
        self.command_timeout = timeout;
        self
    }

    /// Override the maximum wait timeout for element and predicate polling.
    #[must_use]
    pub const fn with_wait_timeout(mut self, timeout: Duration) -> Self {
        self.wait_timeout = timeout;
        self
    }

    /// Override the initial poll delay used before exponential backoff.
    #[must_use]
    pub const fn with_poll_initial_interval(mut self, interval: Duration) -> Self {
        self.poll_initial_interval = interval;
        self
    }

    /// Override the maximum poll interval between hierarchy dumps.
    #[must_use]
    pub const fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }

    /// Override the pause between dumps when waiting for a settled UI.
    #[must_use]
    pub const fn with_settle_interval(mut self, interval: Duration) -> Self {
        self.settle_interval = interval;
        self
    }

    /// Override the maximum settle duration when animations keep mutating the tree.
    #[must_use]
    pub const fn with_stuck_settle_cap(mut self, cap: Duration) -> Self {
        self.stuck_settle_cap = cap;
        self
    }

    /// Override the required count of identical consecutive hierarchy dumps for settled state.
    #[must_use]
    pub const fn with_settle_stable_dumps(mut self, count: usize) -> Self {
        self.settle_stable_dumps = count;
        self
    }

    /// Override the maximum number of swipe gestures used while scrolling to an element.
    #[must_use]
    pub const fn with_max_scroll_steps(mut self, steps: usize) -> Self {
        self.max_scroll_steps = steps;
        self
    }

    /// Override the duration of one swipe gesture in milliseconds.
    #[must_use]
    pub const fn with_scroll_duration_ms(mut self, duration_ms: u32) -> Self {
        self.scroll_duration_ms = duration_ms;
        self
    }

    /// Override the device-side XML dump file path.
    #[must_use]
    pub fn with_dump_remote_path(mut self, path: impl Into<String>) -> Self {
        self.dump_remote_path = path.into();
        self
    }

    /// Override the maximum number of delete key events sent when clearing text.
    #[must_use]
    pub const fn with_clear_text_max_deletes(mut self, max_deletes: usize) -> Self {
        self.clear_text_max_deletes = max_deletes;
        self
    }

    /// Override the maximum number of active identifiers reported in timeout errors.
    #[must_use]
    pub const fn with_diagnostic_id_limit(mut self, limit: usize) -> Self {
        self.diagnostic_id_limit = limit;
        self
    }

    /// Override the timeout used for transport health checks.
    #[must_use]
    pub const fn with_health_check_timeout(mut self, timeout: Duration) -> Self {
        self.health_check_timeout = timeout;
        self
    }

    /// Override the maximum bytes accumulated from one persistent shell command output.
    #[must_use]
    pub const fn with_max_shell_output_bytes(mut self, max_bytes: usize) -> Self {
        self.max_shell_output_bytes = max_bytes;
        self
    }

    /// Override the bounded line queue capacity for the persistent shell stdout reader.
    #[must_use]
    pub const fn with_shell_line_channel_capacity(mut self, capacity: usize) -> Self {
        self.shell_line_channel_capacity = capacity;
        self
    }

    /// Override the maximum HTTP response body bytes accepted from an in-process endpoint.
    #[must_use]
    pub const fn with_max_http_response_bytes(mut self, max_bytes: usize) -> Self {
        self.max_http_response_bytes = max_bytes;
        self
    }

    /// Override the maximum HTTP response header bytes accepted from an in-process endpoint.
    #[must_use]
    pub const fn with_max_http_header_bytes(mut self, max_bytes: usize) -> Self {
        self.max_http_header_bytes = max_bytes;
        self
    }

    /// Override the maximum HTTP error body bytes read on non-2xx responses.
    #[must_use]
    pub const fn with_max_http_error_bytes(mut self, max_bytes: usize) -> Self {
        self.max_http_error_bytes = max_bytes;
        self
    }

    /// Enable or disable zeroing Android system animation scales during a test session.
    #[must_use]
    pub const fn with_disable_animations(mut self, enabled: bool) -> Self {
        self.disable_animations = enabled;
        self
    }

    /// Override the maximum bytes captured from `adb logcat -b crash -d` on timeout.
    #[must_use]
    pub const fn with_logcat_crash_max_bytes(mut self, max_bytes: usize) -> Self {
        self.logcat_crash_max_bytes = max_bytes;
        self
    }

    /// Override the maximum summary lines extracted from `adb logcat -b crash -d` on timeout.
    #[must_use]
    pub const fn with_logcat_crash_max_lines(mut self, max_lines: usize) -> Self {
        self.logcat_crash_max_lines = max_lines;
        self
    }

    /// Override the maximum bytes captured from `dumpsys dropbox`.
    #[must_use]
    pub const fn with_dropbox_max_bytes(mut self, max_bytes: usize) -> Self {
        self.dropbox_max_bytes = max_bytes;
        self
    }

    /// Override the maximum bytes captured from `dumpsys activity exit-info`.
    #[must_use]
    pub const fn with_exit_info_max_bytes(mut self, max_bytes: usize) -> Self {
        self.exit_info_max_bytes = max_bytes;
        self
    }
}

/// Transport abstraction for running Android shell commands and binary `exec-out` streams.
///
/// The default implementation maintains one persistent `adb shell` process with automatic
/// recovery. Tests can inject a mock transport to verify polling, scrolling, and diagnostics.
pub trait AndroidShellTransport: Send + Sync + std::fmt::Debug {
    /// Execute one shell command line on the device and return standard output.
    ///
    /// # Errors
    /// Returns an error when the transport fails, times out, or returns a non-zero exit code.
    fn shell_exec(&self, command: &str, timeout: Duration) -> Result<String, String>;

    /// Execute `adb exec-out <args...>` and return raw standard output bytes.
    ///
    /// # Errors
    /// Returns an error when the command fails or times out.
    fn exec_out(&self, args: &[&str], timeout: Duration) -> Result<Vec<u8>, String>;

    /// Return true when the underlying session or endpoint is healthy.
    fn health_check(&self) -> bool {
        true
    }

    /// Close any persistent transport resources cleanly.
    fn shutdown(&self) {}
}

struct PersistentAdbShell {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<Result<String, String>>,
    seq: AtomicU64,
}

impl std::fmt::Debug for PersistentAdbShell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersistentAdbShell")
            .field("pid", &self.child.id())
            .field("seq", &self.seq.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

impl PersistentAdbShell {
    fn spawn(
        adb_bin: &Path,
        serial: Option<&str>,
        line_channel_capacity: usize,
    ) -> Result<Self, String> {
        let mut command = Command::new(adb_bin);
        if let Some(target) = serial {
            command.args(["-s", target]);
        }
        command
            .arg("shell")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let mut child = command
            .spawn()
            .map_err(|error| format!("Spawn persistent adb shell failed: {error}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Missing persistent adb shell stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Missing persistent adb shell stdout".to_string())?;

        let (tx, rx) = mpsc::sync_channel(line_channel_capacity.max(1));
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => {
                        let _ = tx.send(Err("Persistent adb shell reached EOF".to_string()));
                        break;
                    }
                    Ok(_) => {
                        if tx.send(Ok(line.clone())).is_err() {
                            break;
                        }
                    }
                    Err(error) => {
                        let _ = tx.send(Err(format!("Read persistent adb shell failed: {error}")));
                        break;
                    }
                }
            }
        });

        Ok(Self {
            child,
            stdin,
            lines: rx,
            seq: AtomicU64::new(1),
        })
    }

    fn exec(
        &mut self,
        command: &str,
        timeout: Duration,
        max_output_bytes: usize,
    ) -> Result<(i32, String), String> {
        let token = self.seq.fetch_add(1, Ordering::Relaxed);
        let framed =
            format!("{{ {command}; }} 2>&1; printf '\\n{SENTINEL_PREFIX}%d__%u__\\n' $? {token}\n");
        self.stdin
            .write_all(framed.as_bytes())
            .and_then(|()| self.stdin.flush())
            .map_err(|error| format!("Write to persistent adb shell failed: {error}"))?;

        let started = Instant::now();
        let mut output = String::new();
        let token_suffix = format!("__{token}__");
        let output_cap = max_output_bytes.max(1);

        loop {
            let Some(remaining) = timeout.checked_sub(started.elapsed()) else {
                return Err(format!(
                    "Persistent adb shell timed out after {}ms running {command:?}",
                    timeout.as_millis()
                ));
            };
            let line = self
                .lines
                .recv_timeout(remaining)
                .map_err(|_| {
                    format!(
                        "Persistent adb shell timed out after {}ms running {command:?}",
                        timeout.as_millis()
                    )
                })?
                .map_err(|error| format!("Persistent adb shell error: {error}"))?;

            let trimmed = line.trim_end_matches(['\r', '\n']);
            if let Some(rest) = trimmed.strip_prefix(SENTINEL_PREFIX) {
                if let Some(rc_str) = rest.strip_suffix(&token_suffix) {
                    let code = rc_str.parse::<i32>().unwrap_or(1);
                    return Ok((code, output.trim().to_string()));
                }
            }
            if output.len().saturating_add(line.len()) > output_cap {
                return Err(format!(
                    "Persistent adb shell output exceeded max_shell_output_bytes ({output_cap}) running {command:?}"
                ));
            }
            output.push_str(&line);
        }
    }

    fn kill_and_wait(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for PersistentAdbShell {
    fn drop(&mut self) {
        self.kill_and_wait();
    }
}

#[derive(Debug)]
struct AdbShellTransport {
    adb_bin: PathBuf,
    serial: Option<String>,
    use_persistent_shell: bool,
    health_check_timeout: Duration,
    max_shell_output_bytes: usize,
    shell_line_channel_capacity: usize,
    shell: Mutex<Option<PersistentAdbShell>>,
}

impl AdbShellTransport {
    fn new(config: &AndroidUiConfig) -> Self {
        Self {
            adb_bin: config.adb_bin.clone(),
            serial: config.serial.clone(),
            use_persistent_shell: config.use_persistent_shell,
            health_check_timeout: config.health_check_timeout,
            max_shell_output_bytes: config.max_shell_output_bytes,
            shell_line_channel_capacity: config.shell_line_channel_capacity,
            shell: Mutex::new(None),
        }
    }

    fn run_one_shot(
        &self,
        args: &[&str],
        timeout: Duration,
    ) -> Result<super::mobile::CommandResult, String> {
        let mut command = Command::new(&self.adb_bin);
        if let Some(serial) = &self.serial {
            command.args(["-s", serial.as_str()]);
        }
        command.args(args);
        run_command_with_timeout(&mut command, timeout)
    }

    fn exec_one_shot_shell(&self, command: &str, timeout: Duration) -> Result<String, String> {
        let output = self.run_one_shot(&["shell", command], timeout)?;
        if !output.success {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            return Err(format!(
                "adb shell {command:?} failed: stderr={} stdout={}",
                stderr.trim(),
                stdout.trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

impl AndroidShellTransport for AdbShellTransport {
    fn shell_exec(&self, command: &str, timeout: Duration) -> Result<String, String> {
        if !self.use_persistent_shell {
            return self.exec_one_shot_shell(command, timeout);
        }

        let mut guard = self.shell.lock().unwrap_or_else(PoisonError::into_inner);
        for attempt in 0..2 {
            if guard.is_none() {
                match PersistentAdbShell::spawn(
                    &self.adb_bin,
                    self.serial.as_deref(),
                    self.shell_line_channel_capacity,
                ) {
                    Ok(session) => *guard = Some(session),
                    Err(_) if attempt == 0 => return self.exec_one_shot_shell(command, timeout),
                    Err(error) => return Err(error),
                }
            }

            if let Some(session) = guard.as_mut() {
                match session.exec(command, timeout, self.max_shell_output_bytes) {
                    Ok((0, stdout)) => return Ok(stdout),
                    Ok((code, output)) => {
                        return Err(format!(
                            "adb shell {command:?} exited with status {code}: {output}"
                        ));
                    }
                    Err(_transport_err) if attempt == 0 => {
                        // Drop the broken shell and retry once with a fresh session.
                        *guard = None;
                    }
                    Err(error) => {
                        *guard = None;
                        return Err(error);
                    }
                }
            }
        }
        self.exec_one_shot_shell(command, timeout)
    }

    fn exec_out(&self, args: &[&str], timeout: Duration) -> Result<Vec<u8>, String> {
        let mut full_args = Vec::with_capacity(args.len() + 1);
        full_args.push("exec-out");
        full_args.extend_from_slice(args);
        let output = self.run_one_shot(&full_args, timeout)?;
        if !output.success {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("adb exec-out {args:?} failed: {}", stderr.trim()));
        }
        Ok(output.stdout)
    }

    fn health_check(&self) -> bool {
        self.shell_exec("true", self.health_check_timeout).is_ok()
    }

    fn shutdown(&self) {
        let mut guard = self.shell.lock().unwrap_or_else(PoisonError::into_inner);
        *guard = None;
    }
}

#[allow(clippy::struct_field_names)]
#[derive(Clone, Copy)]
struct HttpResponseLimits {
    max_header_bytes: usize,
    max_response_bytes: usize,
    max_error_bytes: usize,
}

#[allow(clippy::too_many_lines)]
fn http_post_json(
    endpoint: &str,
    path: &str,
    body: &str,
    timeout: Duration,
    limits: HttpResponseLimits,
) -> Result<String, MobileCaptureError> {
    let trimmed = endpoint.trim().trim_end_matches('/');
    let host_port =
        trimmed
            .strip_prefix("http://")
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("Unsupported HTTP endpoint {endpoint:?}"),
            })?;
    let addr: SocketAddr = host_port
        .to_socket_addrs()
        .map_err(|error| MobileCaptureError::CaptureFailed {
            reason: format!("Resolve {host_port}: {error}"),
        })?
        .next()
        .ok_or_else(|| MobileCaptureError::CaptureFailed {
            reason: format!("No socket address for {host_port}"),
        })?;

    let mut stream = TcpStream::connect_timeout(&addr, timeout).map_err(|error| {
        MobileCaptureError::CaptureFailed {
            reason: format!("Connect {addr}: {error}"),
        }
    })?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| MobileCaptureError::CaptureFailed {
            reason: format!("Write HTTP POST {path}: {error}"),
        })?;

    let mut reader = BufReader::new(stream);
    let mut header_bytes = 0usize;
    let header_cap = limits.max_header_bytes.max(1);

    let mut status_line = String::new();
    let status_read =
        reader
            .read_line(&mut status_line)
            .map_err(|error| MobileCaptureError::CaptureFailed {
                reason: format!("Read HTTP status line from {endpoint}{path}: {error}"),
            })?;
    if status_read == 0 {
        return Err(MobileCaptureError::CaptureFailed {
            reason: format!("Empty HTTP response from {endpoint}{path}"),
        });
    }
    header_bytes = header_bytes.saturating_add(status_read);
    if header_bytes > header_cap {
        return Err(MobileCaptureError::CaptureFailed {
            reason: format!("HTTP status line exceeded max_http_header_bytes ({header_cap})"),
        });
    }

    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| MobileCaptureError::CaptureFailed {
            reason: format!("Malformed HTTP status line {status_line:?} from {endpoint}{path}"),
        })?;

    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let read =
            reader
                .read_line(&mut line)
                .map_err(|error| MobileCaptureError::CaptureFailed {
                    reason: format!("Read HTTP header from {endpoint}{path}: {error}"),
                })?;
        if read == 0 {
            return Err(MobileCaptureError::CaptureFailed {
                reason: format!("Truncated HTTP headers from {endpoint}{path}"),
            });
        }
        header_bytes = header_bytes.saturating_add(read);
        if header_bytes > header_cap {
            return Err(MobileCaptureError::CaptureFailed {
                reason: format!("HTTP headers exceeded max_http_header_bytes ({header_cap})"),
            });
        }
        let trimmed_line = line.trim_end_matches(['\r', '\n']);
        if trimmed_line.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed_line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse::<usize>().ok();
            }
        }
    }

    // Check status before touching the body; read only a bounded snippet on error.
    if !(200..300).contains(&status_code) {
        let error_cap = limits.max_error_bytes.max(1);
        let mut snippet = Vec::new();
        let _ = reader.take(error_cap as u64).read_to_end(&mut snippet);
        let detail = String::from_utf8_lossy(&snippet);
        return Err(MobileCaptureError::CaptureFailed {
            reason: format!(
                "HTTP POST {endpoint}{path} returned status {status_code}: {}",
                detail.trim()
            ),
        });
    }

    let body_cap = limits.max_response_bytes.max(1);
    if let Some(len) = content_length {
        if len > body_cap {
            return Err(MobileCaptureError::CaptureFailed {
                reason: format!(
                    "HTTP response Content-Length ({len}) exceeds max_http_response_bytes ({body_cap})"
                ),
            });
        }
    }

    let read_limit = content_length.map_or(body_cap.saturating_add(1), |len| {
        len.min(body_cap.saturating_add(1))
    }) as u64;
    let mut response_body = Vec::new();
    reader
        .take(read_limit)
        .read_to_end(&mut response_body)
        .map_err(|error| MobileCaptureError::CaptureFailed {
            reason: format!("Read HTTP body from {endpoint}{path}: {error}"),
        })?;
    if response_body.len() > body_cap {
        return Err(MobileCaptureError::CaptureFailed {
            reason: format!("HTTP response body exceeded max_http_response_bytes ({body_cap})"),
        });
    }
    Ok(String::from_utf8_lossy(&response_body).into_owned())
}

fn build_http_in_process_bridge(
    endpoint: String,
    config: &AndroidUiConfig,
) -> Arc<Mutex<dyn InProcessCaptureBridge + Send>> {
    let timeout = config.command_timeout;
    let limits = HttpResponseLimits {
        max_header_bytes: config.max_http_header_bytes,
        max_response_bytes: config.max_http_response_bytes,
        max_error_bytes: config.max_http_error_bytes,
    };
    let bridge = JsonInProcessBridge::new(move |command_json: &str| {
        http_post_json(
            &endpoint,
            IN_PROCESS_COMMAND_PATH,
            command_json,
            timeout,
            limits,
        )
    });
    Arc::new(Mutex::new(bridge))
}

/// Screen-pixel bounding box reported by Android `uiautomator`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AndroidBounds {
    /// Left edge in device pixels.
    pub left: i32,
    /// Top edge in device pixels.
    pub top: i32,
    /// Right edge in device pixels.
    pub right: i32,
    /// Bottom edge in device pixels.
    pub bottom: i32,
}

impl AndroidBounds {
    /// Parse an Android `uiautomator` bounds attribute formatted as `"[left,top][right,bottom]"`.
    ///
    /// # Errors
    /// Returns an error when the input does not contain four signed integers.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let numbers: Vec<i32> = raw
            .split(|ch: char| ch != '-' && !ch.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Invalid Android bounds {raw:?}: {error}"))?;
        let [left, top, right, bottom]: [i32; 4] = numbers
            .try_into()
            .map_err(|_| format!("Expected 4 coordinates in Android bounds {raw:?}"))?;
        Ok(Self {
            left,
            top,
            right,
            bottom,
        })
    }

    /// Return the width in pixels, clamped to zero for empty bounds.
    #[must_use]
    pub fn width(self) -> i32 {
        (self.right - self.left).max(0)
    }

    /// Return the height in pixels, clamped to zero for empty bounds.
    #[must_use]
    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(0)
    }

    /// Return true when the bounding box has positive area.
    #[must_use]
    pub const fn is_visible(self) -> bool {
        self.left < self.right && self.top < self.bottom
    }

    /// Return true when both bounding boxes are visible and intersect with positive area.
    #[must_use]
    pub const fn overlaps(&self, other: &Self) -> bool {
        self.is_visible()
            && other.is_visible()
            && self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    /// Return the integer center coordinate `(x, y)` of this bounding box.
    #[must_use]
    pub const fn center(self) -> (i32, i32) {
        (
            i32::midpoint(self.left, self.right),
            i32::midpoint(self.top, self.bottom),
        )
    }

    /// Convert visible non-negative bounds into a [`VisualCrop`] rectangle.
    #[must_use]
    pub fn to_visual_crop(self) -> Option<VisualCrop> {
        if !self.is_visible() {
            return None;
        }
        let x = u32::try_from(self.left.max(0)).ok()?;
        let y = u32::try_from(self.top.max(0)).ok()?;
        let width = u32::try_from(self.width()).ok()?;
        let height = u32::try_from(self.height()).ok()?;
        (width > 0 && height > 0).then_some(VisualCrop::new(x, y, width, height))
    }
}

/// One accessibility node parsed from an Android `uiautomator dump` hierarchy.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Mirrors the boolean accessibility attributes reported by Android uiautomator XML"
)]
pub struct AndroidUiNode {
    /// Normalized element identifier derived from `resource-id` (strips `<package>:id/` prefix).
    pub id: Option<String>,
    /// Raw `resource-id` attribute reported by Android.
    pub resource_id: String,
    /// Android view class name (for example `android.widget.TextView`).
    pub class_name: String,
    /// Android package name that owns this node.
    pub package: String,
    /// Direct `text` attribute on this node.
    pub text: String,
    /// Combined non-empty text of descendant nodes, separated by spaces.
    pub descendant_text: String,
    /// Combined non-empty text of descendant nodes concatenated directly without synthetic spaces.
    pub raw_descendant_text: String,
    /// Accessibility `content-desc` attribute on this node.
    pub content_desc: String,
    /// Combined non-empty `content-desc` of descendant nodes, separated by spaces.
    pub descendant_content_desc: String,
    /// Whether this node can be checked.
    pub checkable: bool,
    /// Whether this node is currently checked.
    pub checked: bool,
    /// Whether this node accepts click or tap input.
    pub clickable: bool,
    /// Whether this node is enabled.
    pub enabled: bool,
    /// Whether this node can hold focus.
    pub focusable: bool,
    /// Whether this node currently holds focus.
    pub focused: bool,
    /// Whether this node is scrollable.
    pub scrollable: bool,
    /// Whether this node is selected.
    pub selected: bool,
    /// Screen-pixel bounding box of this node.
    pub bounds: AndroidBounds,
}

impl AndroidUiNode {
    /// Return true when this node has non-empty screen bounds.
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.bounds.is_visible()
    }

    /// Return true when this node is disabled (`!self.enabled`).
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        !self.enabled
    }

    /// Return direct text when present, otherwise descendant text, otherwise `content-desc`.
    #[must_use]
    pub fn effective_text(&self) -> &str {
        if !self.text.is_empty() {
            &self.text
        } else if !self.descendant_text.is_empty() {
            &self.descendant_text
        } else {
            &self.content_desc
        }
    }
}

/// Parsed snapshot of an Android `uiautomator` accessibility hierarchy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidUiHierarchy {
    /// All parsed nodes in pre-order traversal order.
    pub nodes: Vec<AndroidUiNode>,
}

impl AndroidUiHierarchy {
    /// Parse an Android `uiautomator dump` XML document into a queryable hierarchy.
    ///
    /// When `package_filter` is `Some(pkg)`, only nodes belonging to `pkg` are retained.
    ///
    /// # Errors
    /// Returns an error when the XML document contains malformed bounds attributes.
    #[allow(
        clippy::too_many_lines,
        reason = "XML hierarchy parser propagates descendant text and content descriptions in one pass"
    )]
    pub fn parse_xml(xml: &str, package_filter: Option<&str>) -> Result<Self, String> {
        let mut nodes: Vec<AndroidUiNode> = Vec::new();
        let mut open_stack: Vec<Option<usize>> = Vec::new();
        let bytes = xml.as_bytes();
        let mut index = 0;

        while index < bytes.len() {
            let Some(rel_start) = xml[index..].find('<') else {
                break;
            };
            let start = index + rel_start;
            let Some(rel_end) = xml[start..].find('>') else {
                break;
            };
            let end = start + rel_end;
            let tag = xml[start + 1..end].trim();
            index = end + 1;

            if tag.starts_with('?') || tag.starts_with('!') {
                continue;
            }
            if tag.starts_with("/node") {
                let _ = open_stack.pop();
                continue;
            }
            if !tag.starts_with("node") {
                continue;
            }

            let self_closing = tag.ends_with('/');
            let attr_slice = tag
                .strip_prefix("node")
                .unwrap_or("")
                .trim_end_matches('/')
                .trim();
            let attrs = parse_xml_attributes(attr_slice);
            let attr = |key: &str| {
                attrs
                    .iter()
                    .find(|(k, _)| k == key)
                    .map_or("", |(_, v)| v.as_str())
            };

            let package = attr("package").to_string();
            let include = package_filter.is_none_or(|expected| package == expected);
            let text = attr("text").to_string();

            let inserted_index = if include {
                let bounds_raw = attr("bounds");
                let bounds = if bounds_raw.is_empty() {
                    AndroidBounds {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    }
                } else {
                    AndroidBounds::parse(bounds_raw)?
                };
                let resource_id = attr("resource-id").to_string();
                let id = normalize_resource_id(&resource_id);
                let content_desc = attr("content-desc").to_string();
                let node = AndroidUiNode {
                    id,
                    resource_id,
                    class_name: attr("class").to_string(),
                    package,
                    text: text.clone(),
                    descendant_text: String::new(),
                    raw_descendant_text: String::new(),
                    content_desc: content_desc.clone(),
                    descendant_content_desc: String::new(),
                    checkable: attr("checkable") == "true",
                    checked: attr("checked") == "true",
                    clickable: attr("clickable") == "true",
                    enabled: attr("enabled") != "false",
                    focusable: attr("focusable") == "true",
                    focused: attr("focused") == "true",
                    scrollable: attr("scrollable") == "true",
                    selected: attr("selected") == "true",
                    bounds,
                };
                let node_index = nodes.len();
                nodes.push(node);

                if !text.is_empty() {
                    for ancestor in open_stack.iter().flatten() {
                        let target = &mut nodes[*ancestor].descendant_text;
                        if !target.is_empty() {
                            target.push(' ');
                        }
                        target.push_str(&text);
                        nodes[*ancestor].raw_descendant_text.push_str(&text);
                    }
                }
                if !content_desc.is_empty() {
                    for ancestor in open_stack.iter().flatten() {
                        let target = &mut nodes[*ancestor].descendant_content_desc;
                        if !target.is_empty() {
                            target.push(' ');
                        }
                        target.push_str(&content_desc);
                    }
                }
                Some(node_index)
            } else {
                None
            };

            if !self_closing {
                open_stack.push(inserted_index);
            }
        }

        Ok(Self { nodes })
    }

    /// Find the first node matching normalized `id` or raw `resource-id`, preferring visible nodes.
    #[must_use]
    pub fn by_id(&self, id: &str) -> Option<&AndroidUiNode> {
        self.nodes
            .iter()
            .find(|node| node.is_visible() && matches_id(node, id))
            .or_else(|| self.nodes.iter().find(|node| matches_id(node, id)))
    }

    /// Return all nodes matching normalized `id` or raw `resource-id`.
    #[must_use]
    pub fn all_by_id(&self, id: &str) -> Vec<&AndroidUiNode> {
        self.nodes
            .iter()
            .filter(|node| matches_id(node, id))
            .collect()
    }

    /// Find the first node whose `text` or `content-desc` matches `expected` exactly.
    #[must_use]
    pub fn by_text(&self, expected: &str) -> Option<&AndroidUiNode> {
        self.nodes
            .iter()
            .find(|node| {
                node.is_visible() && (node.text == expected || node.content_desc == expected)
            })
            .or_else(|| {
                self.nodes
                    .iter()
                    .find(|node| node.text == expected || node.content_desc == expected)
            })
    }

    /// Find the first visible node whose `text` or `content-desc` contains `needle`.
    #[must_use]
    pub fn by_text_contains(&self, needle: &str) -> Option<&AndroidUiNode> {
        self.nodes.iter().find(|node| {
            node.is_visible() && (node.text.contains(needle) || node.content_desc.contains(needle))
        })
    }

    /// Return all nodes matching an Android class name (for example `android.widget.EditText`).
    #[must_use]
    pub fn by_class(&self, class_name: &str) -> Vec<&AndroidUiNode> {
        self.nodes
            .iter()
            .filter(|node| node.class_name == class_name)
            .collect()
    }

    /// Return all visible non-empty text labels in traversal order.
    #[must_use]
    pub fn visible_texts(&self) -> Vec<&str> {
        self.nodes
            .iter()
            .filter(|node| node.is_visible() && !node.text.is_empty())
            .map(|node| node.text.as_str())
            .collect()
    }

    /// Return all normalized element identifiers present in this hierarchy.
    #[must_use]
    pub fn ids(&self) -> Vec<&str> {
        self.nodes
            .iter()
            .filter_map(|node| node.id.as_deref())
            .collect()
    }

    /// Return the largest visible bounding box in this hierarchy, representing the app viewport.
    #[must_use]
    pub fn viewport_bounds(&self) -> Option<AndroidBounds> {
        self.nodes
            .iter()
            .filter(|node| node.is_visible())
            .map(|node| node.bounds)
            .max_by_key(|bounds| i64::from(bounds.width()) * i64::from(bounds.height()))
    }

    /// Compute a stable 64-bit fingerprint of visible node identities, text, and bounds.
    ///
    /// Used to detect scroll progress and settled UI states without storing full XML strings.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |h: &mut u64, bytes: &[u8]| {
            for &byte in bytes {
                *h ^= u64::from(byte);
                *h = h.wrapping_mul(0x0100_0000_01b3);
            }
        };
        for node in &self.nodes {
            if !node.is_visible() {
                continue;
            }
            if let Some(id) = &node.id {
                mix(&mut hash, id.as_bytes());
            }
            mix(&mut hash, node.text.as_bytes());
            mix(&mut hash, &node.bounds.left.to_le_bytes());
            mix(&mut hash, &node.bounds.top.to_le_bytes());
            mix(&mut hash, &node.bounds.right.to_le_bytes());
            mix(&mut hash, &node.bounds.bottom.to_le_bytes());
            mix(
                &mut hash,
                &[
                    u8::from(node.checked),
                    u8::from(node.selected),
                    u8::from(node.enabled),
                ],
            );
        }
        hash
    }

    /// Format a bounded summary of active identifiers and visible text for timeout errors.
    #[must_use]
    pub fn diagnostic_summary(&self, limit: usize) -> String {
        let ids: Vec<&str> = self.ids().into_iter().take(limit).collect();
        let texts: Vec<&str> = self.visible_texts().into_iter().take(limit).collect();
        format!(
            "nodes={}, visible_ids={ids:?}, visible_texts={texts:?}",
            self.nodes.len()
        )
    }

    /// Convert a `foundation_mobile` [`MobileControlTree`] captured in-process into an
    /// [`AndroidUiHierarchy`].
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "Screen pixel bounds are bounded by display dimensions"
    )]
    pub fn from_mobile_control_tree(tree: &MobileControlTree) -> Self {
        let nodes = tree
            .nodes
            .iter()
            .filter(|node| !node.hidden)
            .map(android_node_from_mobile_control)
            .collect();
        Self { nodes }
    }
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "Screen pixel bounds are bounded by display dimensions"
)]
fn android_node_from_mobile_control(node: &MobileControlNode) -> AndroidUiNode {
    let bounds = node.bounds.map_or(
        AndroidBounds {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        |rect| AndroidBounds {
            left: rect.x.round() as i32,
            top: rect.y.round() as i32,
            right: (rect.x + rect.width).round() as i32,
            bottom: (rect.y + rect.height).round() as i32,
        },
    );
    let raw_id = node.author_id.clone().unwrap_or_else(|| node.id.clone());
    let id = normalize_resource_id(&raw_id);
    let label = node.accessible_label.clone().unwrap_or_default();
    let value = node.value.clone().unwrap_or_default();
    let text = if value.is_empty() {
        label.clone()
    } else {
        value
    };
    let clickable = node
        .supported_actions
        .iter()
        .any(|action| matches!(action, MobileActionKind::Click | MobileActionKind::Activate));
    let checkable =
        node.checked.is_some() || node.supported_actions.contains(&MobileActionKind::Toggle);
    let scrollable = node.supported_actions.contains(&MobileActionKind::Scroll);
    AndroidUiNode {
        id,
        resource_id: raw_id,
        class_name: node.role.clone(),
        package: String::new(),
        text,
        descendant_text: String::new(),
        raw_descendant_text: String::new(),
        content_desc: label,
        descendant_content_desc: String::new(),
        checkable,
        checked: node.checked.unwrap_or(false),
        clickable,
        enabled: node.enabled.unwrap_or(true),
        focusable: node.focused.is_some() || clickable,
        focused: node.focused.unwrap_or(false),
        scrollable,
        selected: node.selected.unwrap_or(false),
        bounds,
    }
}

/// Reusable Android UI automation driver backed by `foundation_mobile::capture` in-process
/// observation when configured, with persistent `adb shell` and `uiautomator` as fallback.
#[derive(Clone)]
pub struct AndroidUiDriver {
    config: AndroidUiConfig,
    transport: Arc<dyn AndroidShellTransport>,
    in_process: Option<Arc<Mutex<dyn InProcessCaptureBridge + Send>>>,
    action_revision: Arc<AtomicU64>,
    cached_viewport: Arc<Mutex<Option<AndroidBounds>>>,
    saved_animation_scales: Arc<Mutex<Option<SavedAnimationScales>>>,
}

/// Saved Android system animation scales restored when [`AndroidUiDriver`] drops.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SavedAnimationScales {
    /// Original `window_animation_scale` setting value.
    pub window: String,
    /// Original `transition_animation_scale` setting value.
    pub transition: String,
    /// Original `animator_duration_scale` setting value.
    pub animator: String,
}

/// Parsed crash or Application Not Responding (ANR) summary from Android `logcat`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidCrashSummary {
    /// Crash category (`FATAL EXCEPTION`, `ANR`, or `Fatal signal`).
    pub kind: String,
    /// Crashing process or package name when detected.
    pub process: Option<String>,
    /// Bounded diagnostic lines extracted from `logcat`.
    pub summary_lines: Vec<String>,
}

/// Validate that `bounds` has positive area and intersects `viewport` before tapping.
///
/// # Errors
/// Returns an explicit diagnostic error when `bounds` is zero-area or completely off-screen.
pub fn validate_tap_bounds(
    id: &str,
    bounds: AndroidBounds,
    viewport: AndroidBounds,
) -> Result<(), String> {
    if bounds.width() <= 0 || bounds.height() <= 0 {
        return Err(format!(
            "Refusing to tap element {id:?}: zero-area bounds ({}, {}, {}, {})",
            bounds.left, bounds.top, bounds.right, bounds.bottom
        ));
    }
    if bounds.right <= viewport.left
        || bounds.left >= viewport.right
        || bounds.bottom <= viewport.top
        || bounds.top >= viewport.bottom
    {
        return Err(format!(
            "Refusing to tap element {id:?}: bounds ({}, {}, {}, {}) lie outside viewport ({}, {}, {}, {})",
            bounds.left,
            bounds.top,
            bounds.right,
            bounds.bottom,
            viewport.left,
            viewport.top,
            viewport.right,
            viewport.bottom
        ));
    }
    Ok(())
}

/// Parse bounded `adb logcat` output for Android crashes (`FATAL EXCEPTION`, `Fatal signal`)
/// and Application Not Responding (`ANR in`) summaries.
#[must_use]
pub fn parse_android_crash_summary(logcat: &str, max_lines: usize) -> Option<AndroidCrashSummary> {
    if max_lines == 0 {
        return None;
    }
    let lines: Vec<&str> = logcat.lines().collect();
    let mut start_idx = None;
    let mut kind = None;
    for (idx, line) in lines.iter().enumerate() {
        if line.contains("FATAL EXCEPTION:") {
            start_idx = Some(idx);
            kind = Some("FATAL EXCEPTION");
        } else if line.contains("ANR in ") {
            start_idx = Some(idx);
            kind = Some("ANR");
        } else if line.contains("Fatal signal ") {
            start_idx = Some(idx);
            kind = Some("Fatal signal");
        }
    }
    let start = start_idx?;
    let kind = kind?.to_owned();
    let slice: Vec<String> = lines[start..]
        .iter()
        .take(max_lines)
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    let process = slice.iter().find_map(|line| {
        if let Some((_, rest)) = line.split_once("Process:") {
            return rest
                .trim()
                .split([' ', ',', '('])
                .next()
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
        }
        if let Some((_, rest)) = line.split_once("ANR in ") {
            return rest
                .trim()
                .split([' ', '('])
                .next()
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
        }
        None
    });
    Some(AndroidCrashSummary {
        kind,
        process,
        summary_lines: slice,
    })
}

/// One unrooted `dumpsys dropbox` crash, ANR, or tombstone entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidDropboxEntry {
    /// Dropbox category tag (for example `data_app_crash` or `SYSTEM_TOMBSTONE`).
    pub tag: String,
    /// Timestamp prefix reported by `dumpsys dropbox`.
    pub timestamp: String,
    /// Concise line summary for diagnostics.
    pub summary: String,
}

/// One unrooted `dumpsys activity exit-info` process termination record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidExitInfo {
    /// Process identifier when reported.
    pub pid: Option<u32>,
    /// Process or package name.
    pub process: String,
    /// Exit reason token (for example `LOW_MEMORY`, `CRASH`, or `ANR`).
    pub reason: String,
    /// Optional subreason token.
    pub subreason: Option<String>,
    /// True when terminated by Android Low Memory Killer Daemon (LMKD).
    pub is_lmk: bool,
}

/// Extract conflicting `UiAutomation` instrumentation holder packages from
/// `cmd activity get-current-instrumentation` output.
#[must_use]
pub fn parse_ui_automation_conflict_packages(output: &str) -> Vec<String> {
    let mut packages = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            continue;
        }
        if let Some((_, rest)) = trimmed.split_once("ComponentInfo{") {
            if let Some((pkg, _)) = rest.split_once('/') {
                let pkg = pkg.trim();
                if !pkg.is_empty() && !packages.iter().any(|existing| existing == pkg) {
                    packages.push(pkg.to_owned());
                }
            }
            continue;
        }
        for token in trimmed.split_whitespace() {
            if let Some(rest) = token
                .strip_prefix("target=")
                .or_else(|| token.strip_prefix("package="))
                .or_else(|| token.strip_prefix("package:"))
            {
                let pkg = rest.trim_matches(|ch: char| matches!(ch, ',' | ';' | ')' | '}'));
                if !pkg.is_empty() && !packages.iter().any(|existing| existing == pkg) {
                    packages.push(pkg.to_owned());
                }
            } else if let Some((pkg, _)) = token.split_once('/') {
                if pkg.contains('.') && !pkg.contains(':') {
                    let pkg = pkg.trim_matches(|ch: char| matches!(ch, '{' | '(' | '[' | ','));
                    if !pkg.is_empty() && !packages.iter().any(|existing| existing == pkg) {
                        packages.push(pkg.to_owned());
                    }
                }
            }
        }
    }
    packages
}

/// Extract the installed base APK path from `pm path <package>` output.
#[must_use]
pub fn parse_pm_path_output(output: &str) -> Option<String> {
    for line in output.lines() {
        if let Some(path) = line.trim().strip_prefix("package:") {
            let trimmed = path.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}

/// Extract the lowercase hexadecimal SHA-256 digest from `sha256sum <path>` output.
#[must_use]
pub fn parse_sha256sum_output(output: &str) -> Option<String> {
    let token = output.split_whitespace().next()?.trim();
    if token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(token.to_ascii_lowercase())
    } else {
        None
    }
}

/// Parse unrooted `dumpsys dropbox` output for crash, ANR, tombstone, and LMKD entries.
#[must_use]
pub fn parse_android_dropbox(output: &str, max_entries: usize) -> Vec<AndroidDropboxEntry> {
    const TAGS: &[&str] = &[
        "data_app_crash",
        "data_app_anr",
        "data_app_native_crash",
        "system_app_crash",
        "system_app_anr",
        "SYSTEM_TOMBSTONE",
        "lowmemorykiller",
    ];
    if max_entries == 0 {
        return Vec::new();
    }
    let mut entries = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(&tag) = TAGS.iter().find(|tag| trimmed.contains(**tag)) else {
            continue;
        };
        let timestamp = trimmed
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ");
        entries.push(AndroidDropboxEntry {
            tag: tag.to_owned(),
            timestamp,
            summary: trimmed.to_owned(),
        });
        if entries.len() >= max_entries {
            break;
        }
    }
    entries
}

/// Parse unrooted `dumpsys activity exit-info` output for process termination records.
#[must_use]
pub fn parse_android_exit_info(output: &str, max_entries: usize) -> Vec<AndroidExitInfo> {
    if max_entries == 0 {
        return Vec::new();
    }
    let mut entries = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if !trimmed.contains("process=") || !trimmed.contains("reason=") {
            continue;
        }
        let mut pid = None;
        let mut process = None;
        let mut reason = None;
        let mut subreason = None;
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        let mut idx = 0usize;
        while idx < tokens.len() {
            let clean = tokens[idx].trim_matches(|ch: char| matches!(ch, ',' | ';' | ')' | ']'));
            if let Some(val) = clean.strip_prefix("pid=") {
                pid = val.parse::<u32>().ok();
            } else if let Some(val) = clean.strip_prefix("process=") {
                process = Some(val.to_owned());
            } else if let Some(val) = clean.strip_prefix("reason=") {
                let mut full = val.to_owned();
                if let Some(next) = tokens.get(idx + 1) {
                    if next.starts_with('(') {
                        full.push(' ');
                        full.push_str(next.trim_end_matches([',', ';']));
                        idx += 1;
                    }
                }
                reason = Some(full);
            } else if let Some(val) = clean.strip_prefix("subreason=") {
                let mut full = val.to_owned();
                if let Some(next) = tokens.get(idx + 1) {
                    if next.starts_with('(') {
                        full.push(' ');
                        full.push_str(next.trim_end_matches([',', ';']));
                        idx += 1;
                    }
                }
                subreason = Some(full);
            }
            idx += 1;
        }
        if let (Some(process), Some(reason)) = (process, reason) {
            let is_lmk = reason.contains("LOW_MEMORY")
                || reason.contains("LMK")
                || subreason
                    .as_deref()
                    .is_some_and(|s| s.contains("LMK") || s.contains("LOW_MEMORY"));
            entries.push(AndroidExitInfo {
                pid,
                process,
                reason,
                subreason,
                is_lmk,
            });
            if entries.len() >= max_entries {
                break;
            }
        }
    }
    entries
}

impl Drop for AndroidUiDriver {
    fn drop(&mut self) {
        // Restore animation scales only when the last handle to this session drops.
        if Arc::strong_count(&self.saved_animation_scales) == 1 {
            let _ = self.restore_system_animations();
        }
    }
}

impl std::fmt::Debug for AndroidUiDriver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AndroidUiDriver")
            .field("config", &self.config)
            .field("transport", &self.transport)
            .field("has_in_process_bridge", &self.in_process.is_some())
            .finish_non_exhaustive()
    }
}

impl AndroidUiDriver {
    /// Construct a new driver from explicit configuration.
    ///
    /// Attaches a `foundation_mobile::capture::JsonInProcessBridge` when `config.driver_endpoint`
    /// is set, and keeps a persistent `adb shell` transport as fallback.
    #[must_use]
    pub fn new(config: AndroidUiConfig) -> Self {
        let transport: Arc<dyn AndroidShellTransport> = Arc::new(AdbShellTransport::new(&config));
        let in_process = config
            .driver_endpoint
            .clone()
            .map(|endpoint| build_http_in_process_bridge(endpoint, &config));
        Self {
            config,
            transport,
            in_process,
            action_revision: Arc::new(AtomicU64::new(1)),
            cached_viewport: Arc::new(Mutex::new(None)),
            saved_animation_scales: Arc::new(Mutex::new(None)),
        }
    }

    /// Construct a new driver backed by an injected [`AndroidShellTransport`].
    #[must_use]
    pub fn with_transport(
        config: AndroidUiConfig,
        transport: Arc<dyn AndroidShellTransport>,
    ) -> Self {
        let in_process = config
            .driver_endpoint
            .clone()
            .map(|endpoint| build_http_in_process_bridge(endpoint, &config));
        Self {
            config,
            transport,
            in_process,
            action_revision: Arc::new(AtomicU64::new(1)),
            cached_viewport: Arc::new(Mutex::new(None)),
            saved_animation_scales: Arc::new(Mutex::new(None)),
        }
    }

    /// Save current Android global animation scales and set them to `0` when
    /// `config.disable_animations` is enabled.
    ///
    /// Saved scales are automatically restored when this [`AndroidUiDriver`] drops.
    ///
    /// # Errors
    /// Returns an error when reading or updating Android global settings fails.
    pub fn disable_system_animations(&self) -> Result<bool, String> {
        if !self.config.disable_animations {
            return Ok(false);
        }
        let mut guard = self
            .saved_animation_scales
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if guard.is_some() {
            return Ok(true);
        }
        let timeout = self.config.command_timeout;
        let read_scale = |key: &str| -> Result<String, String> {
            let raw = self
                .transport
                .shell_exec(&format!("settings get global {key}"), timeout)?;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
                Ok("1.0".to_owned())
            } else {
                Ok(trimmed.to_owned())
            }
        };
        let saved = SavedAnimationScales {
            window: read_scale("window_animation_scale")?,
            transition: read_scale("transition_animation_scale")?,
            animator: read_scale("animator_duration_scale")?,
        };
        self.transport.shell_exec(
            "settings put global window_animation_scale 0 && \
             settings put global transition_animation_scale 0 && \
             settings put global animator_duration_scale 0",
            timeout,
        )?;
        *guard = Some(saved);
        Ok(true)
    }

    /// Restore previously saved Android global animation scales.
    ///
    /// # Errors
    /// Returns an error when restoring settings via the transport fails.
    pub fn restore_system_animations(&self) -> Result<bool, String> {
        let saved = self
            .saved_animation_scales
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(scales) = saved else {
            return Ok(false);
        };
        self.transport.shell_exec(
            &format!(
                "settings put global window_animation_scale {} && \
                 settings put global transition_animation_scale {} && \
                 settings put global animator_duration_scale {}",
                scales.window, scales.transition, scales.animator
            ),
            self.config.command_timeout,
        )?;
        Ok(true)
    }

    /// Detect active `UiAutomation` instrumentation holders and force-stop conflicting packages.
    ///
    /// Prevents `java.lang.IllegalStateException: UiAutomationService already registered!`.
    ///
    /// # Errors
    /// Returns an error when querying instrumentation or force-stopping a package fails.
    pub fn check_ui_automation_conflict(
        &self,
        expected_package: Option<&str>,
    ) -> Result<Vec<String>, String> {
        let output = self.transport.shell_exec(
            "cmd activity get-current-instrumentation",
            self.config.health_check_timeout,
        )?;
        let conflicts = parse_ui_automation_conflict_packages(&output);
        let mut stopped = Vec::new();
        for pkg in conflicts {
            if expected_package.is_some_and(|expected| expected == pkg) {
                continue;
            }
            self.transport.shell_exec(
                &format!("am force-stop {pkg}"),
                self.config.health_check_timeout,
            )?;
            stopped.push(pkg);
        }
        Ok(stopped)
    }

    /// Return `true` when `package` is already installed on the device and its base APK
    /// matches `expected_sha256` (case-insensitive 64-character hex digest).
    ///
    /// # Errors
    /// Returns an error when `pm path` or `sha256sum` fails unexpectedly.
    pub fn installed_apk_matches_sha256(
        &self,
        package: &str,
        expected_sha256: &str,
    ) -> Result<bool, String> {
        let path_out = self.transport.shell_exec(
            &format!("pm path {package}"),
            self.config.health_check_timeout,
        )?;
        let Some(apk_path) = parse_pm_path_output(&path_out) else {
            return Ok(false);
        };
        let hash_out = self.transport.shell_exec(
            &format!("sha256sum {apk_path}"),
            self.config.command_timeout,
        )?;
        let Some(actual) = parse_sha256sum_output(&hash_out) else {
            return Ok(false);
        };
        Ok(actual.eq_ignore_ascii_case(expected_sha256.trim()))
    }

    /// Collect bounded unrooted `dumpsys dropbox` crash, ANR, and tombstone entries.
    #[must_use]
    pub fn collect_dropbox_entries(&self, max_entries: usize) -> Vec<AndroidDropboxEntry> {
        if self.config.dropbox_max_bytes == 0 || max_entries == 0 {
            return Vec::new();
        }
        let Ok(raw) = self
            .transport
            .shell_exec("dumpsys dropbox", self.config.health_check_timeout)
        else {
            return Vec::new();
        };
        let limit = raw.len().min(self.config.dropbox_max_bytes);
        let bounded = &raw[..raw.floor_char_boundary(limit)];
        parse_android_dropbox(bounded, max_entries)
    }

    /// Collect bounded unrooted `dumpsys activity exit-info` termination records.
    #[must_use]
    pub fn collect_exit_info(&self, max_entries: usize) -> Vec<AndroidExitInfo> {
        if self.config.exit_info_max_bytes == 0 || max_entries == 0 {
            return Vec::new();
        }
        let Ok(raw) = self.transport.shell_exec(
            "dumpsys activity exit-info",
            self.config.health_check_timeout,
        ) else {
            return Vec::new();
        };
        let limit = raw.len().min(self.config.exit_info_max_bytes);
        let bounded = &raw[..raw.floor_char_boundary(limit)];
        parse_android_exit_info(bounded, max_entries)
    }

    /// Attach a `foundation_mobile::capture::InProcessCaptureBridge` (such as
    /// [`JsonInProcessBridge`]) as the primary in-process observation and action transport.
    #[must_use]
    pub fn with_in_process_bridge(
        mut self,
        bridge: Arc<Mutex<dyn InProcessCaptureBridge + Send>>,
    ) -> Self {
        self.in_process = Some(bridge);
        self
    }

    /// Return the active driver configuration.
    #[must_use]
    pub const fn config(&self) -> &AndroidUiConfig {
        &self.config
    }

    /// Return the current UI mutation epoch counter.
    ///
    /// Every touch, swipe, key event, text input, launch, or force-stop increments this counter
    /// so higher-level drivers can safely cache hierarchy snapshots between mutations.
    #[must_use]
    pub fn action_epoch(&self) -> u64 {
        self.action_revision.load(Ordering::Relaxed)
    }

    fn bump_action_epoch(&self) {
        self.action_revision.fetch_add(1, Ordering::Relaxed);
    }

    fn resolve_viewport(&self, hierarchy: Option<&AndroidUiHierarchy>) -> AndroidBounds {
        hierarchy
            .and_then(AndroidUiHierarchy::viewport_bounds)
            .or_else(|| {
                *self
                    .cached_viewport
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
            })
            .unwrap_or(AndroidBounds {
                left: 0,
                top: 0,
                right: self.config.fallback_viewport_width,
                bottom: self.config.fallback_viewport_height,
            })
    }

    /// Return true when `node` has positive bounds whose center lies inside the active viewport.
    #[must_use]
    pub fn is_node_in_viewport(
        &self,
        node: &AndroidUiNode,
        hierarchy: &AndroidUiHierarchy,
    ) -> bool {
        if !node.is_visible() {
            return false;
        }
        let viewport = self.resolve_viewport(Some(hierarchy));
        if !node.bounds.overlaps(&viewport) {
            return false;
        }
        let (cx, cy) = node.bounds.center();
        cx >= viewport.left && cx < viewport.right && cy >= viewport.top && cy < viewport.bottom
    }

    /// Return true when the in-process bridge or persistent `adb shell` session is healthy.
    #[must_use]
    pub fn is_session_healthy(&self) -> bool {
        if let Some(bridge) = &self.in_process {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            if guard
                .capture_control_tree(Device::Android, &self.config.window_id)
                .is_ok()
            {
                return true;
            }
        }
        self.transport.health_check()
    }

    /// Close any persistent shell child process cleanly.
    pub fn shutdown_session(&self) {
        self.transport.shutdown();
    }

    /// Build a matching [`AndroidVisualDriver`] sharing this driver's serial, `adb` path, and timeout.
    #[must_use]
    pub fn visual(&self) -> AndroidVisualDriver {
        let mut driver = AndroidVisualDriver::default()
            .with_adb_bin(&self.config.adb_bin)
            .with_timeout(self.config.command_timeout);
        if let Some(serial) = &self.config.serial {
            driver = driver.with_serial(serial);
        }
        driver
    }

    /// Return true when the configured Android device or emulator reports `device` state.
    #[must_use]
    pub fn is_device_ready(&self) -> bool {
        self.visual().is_device_ready()
    }

    /// Return true when `package` is installed on the targeted device.
    ///
    /// # Errors
    /// Returns an error when `pm path` fails to run.
    pub fn is_package_installed(&self, package: &str) -> Result<bool, String> {
        match self.shell(&["pm", "path", package]) {
            Ok(output) => Ok(output.contains("package:")),
            Err(_) => Ok(false),
        }
    }

    /// Stop `package` so the next launch starts from a fresh process state.
    ///
    /// # Errors
    /// Returns an error when `am force-stop` fails.
    pub fn force_stop(&self, package: &str) -> Result<(), String> {
        self.bump_action_epoch();
        self.shell(&["am", "force-stop", package]).map(|_| ())
    }

    /// Resolve the launcher activity component (`package/activity`) for `package`.
    ///
    /// # Errors
    /// Returns an error when no launcher activity belongs to `package`.
    pub fn resolve_launcher_activity(&self, package: &str) -> Result<String, String> {
        let output = self.shell(&[
            "cmd",
            "package",
            "resolve-activity",
            "--brief",
            "-a",
            "android.intent.action.MAIN",
            "-c",
            "android.intent.category.LAUNCHER",
            "-p",
            package,
        ])?;
        let component = output.lines().last().unwrap_or_default().trim().to_string();
        if !component.starts_with(&format!("{package}/")) {
            return Err(format!(
                "Could not resolve launcher activity for package {package}: {output:?}"
            ));
        }
        Ok(component)
    }

    /// Launch `package` using its launcher activity with optional string intent extras.
    ///
    /// # Errors
    /// Returns an error when resolution or `am start -W` fails.
    pub fn launch_package(&self, package: &str, extras: &[(&str, &str)]) -> Result<(), String> {
        let component = self.resolve_launcher_activity(package)?;
        self.launch_component(&component, extras)
    }

    /// Launch a resolved Android activity component (`package/activity`) with optional string extras.
    ///
    /// # Errors
    /// Returns an error when `am start -W` fails.
    pub fn launch_component(&self, component: &str, extras: &[(&str, &str)]) -> Result<(), String> {
        self.launch_component_with_flags(component, extras, None)
    }

    /// Warm-restart a resolved Android activity component (`package/activity`) in a fresh task
    /// (`FLAG_ACTIVITY_NEW_TASK | FLAG_ACTIVITY_CLEAR_TASK`, `0x10008000`) without killing the
    /// application process.
    ///
    /// # Errors
    /// Returns an error when `am start -W` fails.
    pub fn launch_component_warm(
        &self,
        component: &str,
        extras: &[(&str, &str)],
    ) -> Result<(), String> {
        self.launch_component_with_flags(component, extras, Some("0x10008000"))
    }

    fn launch_component_with_flags(
        &self,
        component: &str,
        extras: &[(&str, &str)],
        flags_hex: Option<&str>,
    ) -> Result<(), String> {
        self.bump_action_epoch();
        let mut args = vec!["am", "start", "-W"];
        if let Some(flags) = flags_hex {
            args.extend(["-f", flags]);
        }
        args.extend([
            "-n",
            component,
            "-a",
            "android.intent.action.MAIN",
            "-c",
            "android.intent.category.LAUNCHER",
        ]);
        for (key, value) in extras {
            args.extend(["--es", *key, *value]);
        }
        let output = self.shell(&args)?;
        if output.lines().any(|line| line.starts_with("Error:")) {
            return Err(format!("Android failed to launch {component}: {output}"));
        }
        Ok(())
    }

    /// Dump and parse the current Android accessibility hierarchy.
    ///
    /// Queries the `foundation_mobile::capture` in-process control tree first when attached,
    /// falling back to one compound `uiautomator dump ... >/dev/null && cat ...` command over
    /// the persistent `adb shell` session.
    ///
    /// # Errors
    /// Returns an error when hierarchy capture or XML parsing fails.
    pub fn dump_hierarchy(
        &self,
        package_filter: Option<&str>,
    ) -> Result<AndroidUiHierarchy, String> {
        if let Some(bridge) = &self.in_process {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            if let Ok(tree) = guard.capture_control_tree(Device::Android, &self.config.window_id) {
                let hierarchy = AndroidUiHierarchy::from_mobile_control_tree(&tree);
                if let Some(viewport) = hierarchy.viewport_bounds() {
                    *self
                        .cached_viewport
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner) = Some(viewport);
                }
                return Ok(hierarchy);
            }
        }

        let xml = self.dump_hierarchy_xml_via_shell()?;
        let hierarchy = AndroidUiHierarchy::parse_xml(&xml, package_filter)?;
        if let Some(viewport) = hierarchy.viewport_bounds() {
            *self
                .cached_viewport
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(viewport);
        }
        Ok(hierarchy)
    }

    fn dump_hierarchy_xml_via_shell(&self) -> Result<String, String> {
        let remote = self.config.dump_remote_path.as_str();
        let command = format!("uiautomator dump {remote} >/dev/null && cat {remote}");
        self.transport
            .shell_exec(&command, self.config.command_timeout)
    }

    /// Poll the UI hierarchy with exponential backoff until `predicate` returns `Some(value)`
    /// or `wait_timeout` expires.
    ///
    /// # Errors
    /// Returns a timeout error describing the last observed identifiers and text labels.
    pub fn wait_for<T>(
        &self,
        package_filter: Option<&str>,
        description: &str,
        mut predicate: impl FnMut(&AndroidUiHierarchy) -> Option<T>,
    ) -> Result<T, String> {
        let started = Instant::now();
        let mut delay = self
            .config
            .poll_initial_interval
            .min(self.config.poll_interval);
        let mut last_summary = String::from("no hierarchy captured");
        let mut last_error: Option<String>;

        loop {
            match self.dump_hierarchy(package_filter) {
                Ok(hierarchy) => {
                    if let Some(value) = predicate(&hierarchy) {
                        return Ok(value);
                    }
                    last_summary = hierarchy.diagnostic_summary(self.config.diagnostic_id_limit);
                    last_error = None;
                }
                Err(error) => {
                    last_error = Some(error);
                }
            }

            if started.elapsed() >= self.config.wait_timeout {
                let crash_note = self.format_crash_note();
                return Err(format!(
                    "Timed out after {}ms waiting for {description} (last_error={last_error:?}, {last_summary}{crash_note})",
                    self.config.wait_timeout.as_millis()
                ));
            }
            thread::sleep(delay);
            delay = (delay.saturating_mul(2)).min(self.config.poll_interval);
        }
    }

    /// Poll one element by `id` with exponential backoff until `predicate` returns true.
    ///
    /// On timeout, returns diagnostics indicating whether `id` was present (with its observed
    /// text, bounds, and flags) or missing alongside active hierarchy identifiers.
    ///
    /// # Errors
    /// Returns an error when the predicate does not match before `wait_timeout`.
    pub fn wait_for_element(
        &self,
        package_filter: Option<&str>,
        id: &str,
        mut predicate: impl FnMut(&AndroidUiNode) -> bool,
    ) -> Result<AndroidUiNode, String> {
        let started = Instant::now();
        let mut delay = self
            .config
            .poll_initial_interval
            .min(self.config.poll_interval);
        let mut last_match_detail = format!("element {id:?} missing");
        let mut last_summary = String::from("no hierarchy captured");
        let mut last_error: Option<String>;

        loop {
            match self.dump_hierarchy(package_filter) {
                Ok(hierarchy) => {
                    if let Some(node) = hierarchy.by_id(id) {
                        if predicate(node) {
                            return Ok(node.clone());
                        }
                        last_match_detail = format!(
                            "element {id:?} matched but predicate was false (text={:?}, bounds={:?}, enabled={}, checked={}, selected={})",
                            node.effective_text(),
                            node.bounds,
                            node.enabled,
                            node.checked,
                            node.selected
                        );
                    } else {
                        last_match_detail = format!("element {id:?} missing");
                    }
                    last_summary = hierarchy.diagnostic_summary(self.config.diagnostic_id_limit);
                    last_error = None;
                }
                Err(error) => {
                    last_error = Some(error);
                }
            }

            if started.elapsed() >= self.config.wait_timeout {
                let crash_note = self.format_crash_note();
                return Err(format!(
                    "Timed out after {}ms waiting for element {id:?} ({last_match_detail}; last_error={last_error:?}; {last_summary}{crash_note})",
                    self.config.wait_timeout.as_millis()
                ));
            }
            thread::sleep(delay);
            delay = (delay.saturating_mul(2)).min(self.config.poll_interval);
        }
    }

    fn format_crash_note(&self) -> String {
        self.diagnose_recent_crash()
            .map_or_else(String::new, |crash| {
                format!(
                    "; crash_detected={} (process={:?}): {}",
                    crash.kind,
                    crash.process,
                    crash.summary_lines.join(" | ")
                )
            })
    }

    fn diagnose_recent_crash(&self) -> Option<AndroidCrashSummary> {
        if self.config.logcat_crash_max_bytes == 0 {
            return None;
        }
        let raw = self
            .transport
            .shell_exec("logcat -b crash -d -t 50", self.config.health_check_timeout)
            .ok()?;
        let limit = raw.len().min(self.config.logcat_crash_max_bytes);
        let bounded = &raw[..raw.floor_char_boundary(limit)];
        parse_android_crash_summary(bounded, self.config.logcat_crash_max_lines)
    }

    /// Wait until an element with normalized `id` appears in the UI hierarchy.
    ///
    /// # Errors
    /// Returns an error if the element does not appear before `wait_timeout`.
    pub fn wait_for_id(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<AndroidUiNode, String> {
        self.wait_for(package_filter, &format!("element id {id:?}"), |hierarchy| {
            hierarchy.by_id(id).cloned()
        })
    }

    /// Wait until no element with normalized `id` exists in the UI hierarchy.
    ///
    /// # Errors
    /// Returns an error if the element remains present past `wait_timeout`.
    pub fn wait_for_id_absent(&self, package_filter: Option<&str>, id: &str) -> Result<(), String> {
        self.wait_for(
            package_filter,
            &format!("element id {id:?} absent"),
            |hierarchy| hierarchy.by_id(id).is_none().then_some(()),
        )
    }

    /// Wait until an element with exact `text` or `content-desc` appears in the UI hierarchy.
    ///
    /// # Errors
    /// Returns an error if the text does not appear before `wait_timeout`.
    pub fn wait_for_text(
        &self,
        package_filter: Option<&str>,
        text: &str,
    ) -> Result<AndroidUiNode, String> {
        self.wait_for(package_filter, &format!("text {text:?}"), |hierarchy| {
            hierarchy.by_text(text).cloned()
        })
    }

    /// Wait until consecutive hierarchy dumps stop changing, bounded by `stuck_settle_cap`.
    ///
    /// Caps settle waiting when continuous animations (such as spinners) mutate every frame.
    ///
    /// # Errors
    /// Returns an error when no hierarchy dump succeeds before the settle cap expires.
    pub fn wait_until_settled(
        &self,
        package_filter: Option<&str>,
    ) -> Result<AndroidUiHierarchy, String> {
        let required = self.config.settle_stable_dumps.max(1);
        let effective_cap = self.config.wait_timeout.min(self.config.stuck_settle_cap);
        let started = Instant::now();
        let mut previous: Option<(u64, AndroidUiHierarchy)> = None;
        let mut stable_count = 0usize;

        loop {
            if let Ok(current) = self.dump_hierarchy(package_filter) {
                let fp = current.fingerprint();
                if previous.as_ref().is_some_and(|(prev_fp, _)| *prev_fp == fp) {
                    stable_count += 1;
                } else {
                    stable_count = 1;
                    previous = Some((fp, current));
                }
                if stable_count >= required {
                    if let Some((_, settled)) = previous {
                        return Ok(settled);
                    }
                }
            }
            if started.elapsed() >= effective_cap {
                if let Some((_, last)) = previous {
                    return Ok(last);
                }
                return Err(format!(
                    "Timed out after {}ms waiting for settled Android UI",
                    effective_cap.as_millis()
                ));
            }
            thread::sleep(self.config.settle_interval);
        }
    }

    /// Wait until consecutive hierarchy dumps stop changing, indicating a settled UI state.
    ///
    /// # Errors
    /// Returns an error when no hierarchy dump succeeds before timeout.
    pub fn wait_for_settled(
        &self,
        package_filter: Option<&str>,
    ) -> Result<AndroidUiHierarchy, String> {
        self.wait_until_settled(package_filter)
    }

    /// Tap a screen pixel coordinate `(x, y)`.
    ///
    /// # Errors
    /// Returns an error when `adb shell input tap` fails.
    pub fn tap_point(&self, x: i32, y: i32) -> Result<(), String> {
        self.bump_action_epoch();
        let x_str = x.to_string();
        let y_str = y.to_string();
        self.shell(&["input", "tap", &x_str, &y_str]).map(|_| ())
    }

    /// Dispatch a touch swipe gesture from `(x1, y1)` to `(x2, y2)` over `duration_ms`.
    ///
    /// # Errors
    /// Returns an error when `adb shell input swipe` fails.
    pub fn swipe(
        &self,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        duration_ms: u32,
    ) -> Result<(), String> {
        self.bump_action_epoch();
        let x1_s = x1.to_string();
        let y1_s = y1.to_string();
        let x2_s = x2.to_string();
        let y2_s = y2.to_string();
        let dur_s = duration_ms.to_string();
        self.shell(&["input", "swipe", &x1_s, &y1_s, &x2_s, &y2_s, &dur_s])
            .map(|_| ())
    }

    /// Scroll down one page within the active viewport (swipe upward).
    ///
    /// # Errors
    /// Returns an error when the swipe command fails.
    pub fn scroll_down(&self, package_filter: Option<&str>) -> Result<(), String> {
        let (x, start_y, end_y) = self.vertical_swipe_coords(package_filter, true);
        self.swipe(x, start_y, x, end_y, self.config.scroll_duration_ms)
    }

    /// Scroll up one page within the active viewport (swipe downward).
    ///
    /// # Errors
    /// Returns an error when the swipe command fails.
    pub fn scroll_up(&self, package_filter: Option<&str>) -> Result<(), String> {
        let (x, start_y, end_y) = self.vertical_swipe_coords(package_filter, false);
        self.swipe(x, start_y, x, end_y, self.config.scroll_duration_ms)
    }

    /// Scroll vertically until an element with `id` becomes visible in the hierarchy.
    ///
    /// Stops scrolling a direction early when consecutive hierarchies have identical
    /// fingerprints, and reports active hierarchy diagnostics on failure.
    ///
    /// # Errors
    /// Returns an error when `id` is not found after bounded scrolling.
    pub fn scroll_until_visible(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<AndroidUiNode, String> {
        let initial = self.dump_hierarchy(package_filter).ok();
        self.scroll_until_visible_from(package_filter, id, initial)
    }

    fn scroll_until_visible_from(
        &self,
        package_filter: Option<&str>,
        id: &str,
        initial: Option<AndroidUiHierarchy>,
    ) -> Result<AndroidUiNode, String> {
        let mut last_fp = None;
        let mut last_summary = String::from("no hierarchy captured");
        let mut scroll_up_first = false;
        let mut last_hierarchy = initial.clone();
        if let Some(hierarchy) = initial {
            if let Some(node) = hierarchy.by_id(id) {
                if self.is_node_in_viewport(node, &hierarchy) {
                    return Ok(node.clone());
                }
                let viewport = self.resolve_viewport(Some(&hierarchy));
                if node.is_visible() && node.bounds.center().1 < viewport.top {
                    scroll_up_first = true;
                }
            }
            last_fp = Some(hierarchy.fingerprint());
            last_summary = hierarchy.diagnostic_summary(self.config.diagnostic_id_limit);
        }

        let mut steps_taken = 0usize;
        let pause = self
            .config
            .poll_initial_interval
            .min(self.config.poll_interval);
        let directions = if scroll_up_first {
            [false, true]
        } else {
            [true, false]
        };

        for scroll_down in directions {
            let mut prev_fp = last_fp;
            let mut retry_lane: u8 = 0;
            for _ in 0..self.config.max_scroll_steps {
                let (mut x, start_y, end_y) = self.vertical_swipe_coords_for_hierarchy(
                    package_filter,
                    last_hierarchy.as_ref(),
                    scroll_down,
                );
                let in_popup = last_hierarchy
                    .as_ref()
                    .is_some_and(|h| h.by_id("ewe-popover-backdrop").is_some());
                if !in_popup {
                    match retry_lane {
                        1 => x = 140,
                        2 => x = 940,
                        _ => {}
                    }
                }
                self.swipe(x, start_y, x, end_y, self.config.scroll_duration_ms)?;
                steps_taken += 1;
                thread::sleep(pause);
                if let Ok(hierarchy) = self.dump_hierarchy(package_filter) {
                    if let Some(node) = hierarchy
                        .by_id(id)
                        .filter(|node| self.is_node_in_viewport(node, &hierarchy))
                    {
                        return Ok(node.clone());
                    }
                    let fp = hierarchy.fingerprint();
                    last_fp = Some(fp);
                    last_summary = hierarchy.diagnostic_summary(self.config.diagnostic_id_limit);
                    last_hierarchy = Some(hierarchy);
                    if prev_fp == Some(fp) {
                        if !in_popup && retry_lane < 2 {
                            retry_lane += 1;
                            continue;
                        }
                        // Viewport stopped moving in this direction; stop early.
                        break;
                    }
                    retry_lane = 0;
                    prev_fp = Some(fp);
                }
            }
        }

        Err(format!(
            "Element id {id:?} was not found after {steps_taken} scroll steps (max {} per direction; {last_summary})",
            self.config.max_scroll_steps
        ))
    }

    /// Scroll vertically until an element with `id` becomes visible in the hierarchy.
    ///
    /// # Errors
    /// Returns an error when `id` is not found after scrolling.
    pub fn scroll_to_id(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<AndroidUiNode, String> {
        self.scroll_until_visible(package_filter, id)
    }

    /// Locate an element by `id` (scrolling if off-screen) and tap it.
    ///
    /// When an in-process `foundation_mobile::capture` bridge is attached, dispatches
    /// `InProcessActionRequest::click(id)` directly and falls back to `adb input tap`
    /// only when the target is out-of-process.
    ///
    /// # Errors
    /// Returns an error when the element is not found or the tap fails.
    pub fn tap_id(&self, package_filter: Option<&str>, id: &str) -> Result<AndroidUiNode, String> {
        let initial = self.dump_hierarchy(package_filter).ok();
        let node = match initial.as_ref().and_then(|hierarchy| {
            hierarchy
                .by_id(id)
                .filter(|n| self.is_node_in_viewport(n, hierarchy))
                .cloned()
        }) {
            Some(visible) => visible,
            None => self.scroll_until_visible_from(package_filter, id, initial)?,
        };
        let viewport = self.resolve_viewport(None);
        validate_tap_bounds(id, node.bounds, viewport)?;
        if let Some(bridge) = &self.in_process {
            let revision = self.action_revision.fetch_add(1, Ordering::Relaxed);
            let request = InProcessActionRequest::click(id);
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            if guard
                .perform_action(Device::Android, revision, &request)
                .is_ok()
            {
                return Ok(node);
            }
        }
        let (x, y) = node.bounds.center();
        self.tap_point(x, y)?;
        Ok(node)
    }

    /// Wait for an element with exact `text` or `content-desc` and tap its center.
    ///
    /// # Errors
    /// Returns an error when the text is not found or the tap fails.
    pub fn tap_text(
        &self,
        package_filter: Option<&str>,
        text: &str,
    ) -> Result<AndroidUiNode, String> {
        let node = self.wait_for_text(package_filter, text)?;
        let (x, y) = node.bounds.center();
        self.tap_point(x, y)?;
        Ok(node)
    }

    /// Send text input to the currently focused Android field.
    ///
    /// # Errors
    /// Returns an error when `adb shell input text` fails.
    pub fn input_text(&self, text: &str) -> Result<(), String> {
        if text.is_empty() {
            return Ok(());
        }
        self.bump_action_epoch();
        let encoded = encode_adb_input_text(text);
        self.shell(&["input", "text", &encoded]).map(|_| ())
    }

    /// Send a single Android key event (for example `KEYCODE_ENTER`, `KEYCODE_BACK`, `KEYCODE_TAB`).
    ///
    /// # Errors
    /// Returns an error when `adb shell input keyevent` fails.
    pub fn press_key(&self, keycode: &str) -> Result<(), String> {
        self.bump_action_epoch();
        self.shell(&["input", "keyevent", keycode]).map(|_| ())
    }

    /// Press the Android system Back key (`KEYCODE_BACK`).
    ///
    /// # Errors
    /// Returns an error when the key event fails.
    pub fn press_back(&self) -> Result<(), String> {
        self.press_key("KEYCODE_BACK")
    }

    /// Clear text in the currently focused Android text input field.
    ///
    /// Moves the cursor to the end and sends delete key events up to `clear_text_max_deletes`.
    ///
    /// # Errors
    /// Returns an error when key event dispatch fails.
    pub fn clear_focused_text(&self, existing_len: usize) -> Result<(), String> {
        let count = existing_len
            .saturating_add(4)
            .min(self.config.clear_text_max_deletes);
        if count == 0 {
            return Ok(());
        }
        self.bump_action_epoch();
        self.press_key("KEYCODE_MOVE_END")?;
        let mut args = vec!["input", "keyevent"];
        args.extend(std::iter::repeat_n("KEYCODE_DEL", count));
        args.extend(std::iter::repeat_n("KEYCODE_FORWARD_DEL", 4));
        self.shell(&args).map(|_| ())
    }

    /// Tap an element by `id`, clear any existing text, and type `text`.
    ///
    /// # Errors
    /// Returns an error when locating, tapping, clearing, or typing fails.
    pub fn type_into_id(
        &self,
        package_filter: Option<&str>,
        id: &str,
        text: &str,
    ) -> Result<(), String> {
        let node = self.tap_id(package_filter, id)?;
        thread::sleep(self.config.poll_interval);
        if !node.text.is_empty() {
            self.clear_focused_text(node.text.chars().count())?;
        }
        self.input_text(text)
    }

    /// Tap an element by `id` and clear its text content.
    ///
    /// # Errors
    /// Returns an error when locating, tapping, or clearing fails.
    pub fn clear_text_by_id(&self, package_filter: Option<&str>, id: &str) -> Result<(), String> {
        let node = self.tap_id(package_filter, id)?;
        thread::sleep(self.config.poll_interval);
        let len = node.text.chars().count().max(1);
        self.clear_focused_text(len)
    }

    /// Read the current [`AndroidUiNode`] matching `id`, if present.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn read_node(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Option<AndroidUiNode>, String> {
        Ok(self.dump_hierarchy(package_filter)?.by_id(id).cloned())
    }

    /// Read the effective text of the element matching `id`, if present.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn read_text(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Option<String>, String> {
        Ok(self
            .read_node(package_filter, id)?
            .map(|node| node.effective_text().to_string()))
    }

    /// Read the `checked` state of the element matching `id`, if present.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn is_checked(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Option<bool>, String> {
        Ok(self.read_node(package_filter, id)?.map(|node| node.checked))
    }

    /// Read the disabled state (`!enabled`) of the element matching `id`, if present.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn is_disabled(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Option<bool>, String> {
        Ok(self
            .read_node(package_filter, id)?
            .map(|node| node.is_disabled()))
    }

    /// Read the `selected` state of the element matching `id`, if present.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn is_selected(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Option<bool>, String> {
        Ok(self
            .read_node(package_filter, id)?
            .map(|node| node.selected))
    }

    /// Return true when an element matching `id` exists and has non-empty screen bounds.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn is_visible(&self, package_filter: Option<&str>, id: &str) -> Result<bool, String> {
        Ok(self
            .read_node(package_filter, id)?
            .is_some_and(|node| node.is_visible()))
    }

    /// Read the screen-pixel bounding box of the element matching `id`, if present.
    ///
    /// # Errors
    /// Returns an error when dumping or parsing the hierarchy fails.
    pub fn bounds(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Option<AndroidBounds>, String> {
        Ok(self.read_node(package_filter, id)?.map(|node| node.bounds))
    }

    /// Capture the full Android display as Portable Network Graphics (PNG) bytes.
    ///
    /// Uses `InProcessCaptureBridge::capture_lossless_png` (`PixelCopy`) when attached,
    /// falling back to `adb exec-out screencap -p` directly without temporary device files.
    ///
    /// # Errors
    /// Returns an error when capture fails or returns invalid PNG bytes.
    pub fn capture_screenshot(&self) -> Result<Vec<u8>, String> {
        if let Some(bridge) = &self.in_process {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            if let Ok(bytes) = guard.capture_lossless_png(Device::Android, &self.config.window_id) {
                if bytes.len() >= PNG_SIGNATURE.len() && &bytes[..8] == PNG_SIGNATURE {
                    return Ok(bytes);
                }
            }
        }
        let bytes = self
            .transport
            .exec_out(&["screencap", "-p"], self.config.command_timeout)?;
        if bytes.len() < PNG_SIGNATURE.len() || &bytes[..8] != PNG_SIGNATURE {
            return Err(format!(
                "adb screencap returned invalid PNG data ({} bytes)",
                bytes.len()
            ));
        }
        Ok(bytes)
    }

    /// Capture the full Android display and write it to `path`.
    ///
    /// # Errors
    /// Returns an error when capture or file creation fails.
    pub fn capture_screenshot_to(&self, path: &Path) -> Result<(), String> {
        let bytes = self.capture_screenshot()?;
        if let Some(parent) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|error| {
                format!("Create screenshot directory {}: {error}", parent.display())
            })?;
        }
        fs::write(path, bytes)
            .map_err(|error| format!("Write Android screenshot {}: {error}", path.display()))
    }

    /// Capture the screen and crop it to the bounds of the element matching `id`.
    ///
    /// # Errors
    /// Returns an error when the element is absent, has empty bounds, or capture/crop fails.
    pub fn capture_element_png(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<Vec<u8>, String> {
        let node = self.wait_for_id(package_filter, id)?;
        let crop = node
            .bounds
            .to_visual_crop()
            .ok_or_else(|| format!("Element {id:?} has empty bounds {:?}", node.bounds))?;
        let full = self.capture_screenshot()?;
        crop_png(&full, crop)
    }

    /// Run a shell command over the persistent `adb shell` transport and return its trimmed output.
    ///
    /// # Errors
    /// Returns an error when the transport fails or exits with a non-zero status.
    pub fn shell(&self, args: &[&str]) -> Result<String, String> {
        let command = args.join(" ");
        self.transport
            .shell_exec(&command, self.config.command_timeout)
    }

    fn vertical_swipe_coords(
        &self,
        package_filter: Option<&str>,
        scroll_down: bool,
    ) -> (i32, i32, i32) {
        self.vertical_swipe_coords_for_hierarchy(package_filter, None, scroll_down)
    }

    fn vertical_swipe_coords_for_hierarchy(
        &self,
        package_filter: Option<&str>,
        hierarchy: Option<&AndroidUiHierarchy>,
        scroll_down: bool,
    ) -> (i32, i32, i32) {
        if let Some(active) = hierarchy {
            if let Some(backdrop_idx) = active
                .nodes
                .iter()
                .position(|node| node.id.as_deref() == Some("ewe-popover-backdrop"))
            {
                let overlay_nodes = &active.nodes[backdrop_idx + 1..];
                let popup_bounds = overlay_nodes
                    .iter()
                    .find(|node| {
                        node.scrollable && node.is_visible() && node.bounds.height() >= 120
                    })
                    .or_else(|| {
                        overlay_nodes
                            .iter()
                            .filter(|node| node.is_visible() && node.bounds.height() >= 120)
                            .max_by_key(|node| {
                                i64::from(node.bounds.width()) * i64::from(node.bounds.height())
                            })
                    })
                    .map(|node| node.bounds);
                if let Some(bounds) = popup_bounds {
                    let x = i32::midpoint(bounds.left, bounds.right);
                    let height = bounds.height().max(1);
                    let top_y = bounds.top + (height * 22) / 100;
                    let bottom_y = bounds.top + (height * 78) / 100;
                    return if scroll_down {
                        (x, bottom_y, top_y)
                    } else {
                        (x, top_y, bottom_y)
                    };
                }
            }
        }
        let cached = *self
            .cached_viewport
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let viewport = cached
            .or_else(|| {
                self.dump_hierarchy(package_filter)
                    .ok()
                    .and_then(|hierarchy| hierarchy.viewport_bounds())
            })
            .unwrap_or(AndroidBounds {
                left: 0,
                top: 0,
                right: self.config.fallback_viewport_width,
                bottom: self.config.fallback_viewport_height,
            });
        let x = i32::midpoint(viewport.left, viewport.right);
        let height = viewport.height().max(1);
        let top_y = viewport.top + (height * 28) / 100;
        let bottom_y = viewport.top + (height * 75) / 100;
        if scroll_down {
            (x, bottom_y, top_y)
        } else {
            (x, top_y, bottom_y)
        }
    }
}

/// Encode text for `adb shell input text` with `%s` spaces and shell-safe quoting.
#[must_use]
pub fn encode_adb_input_text(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len() + 2);
    encoded.push('\'');
    for ch in text.chars() {
        match ch {
            ' ' => encoded.push_str("%s"),
            '\'' => encoded.push_str("'\"'\"'"),
            _ => encoded.push(ch),
        }
    }
    encoded.push('\'');
    encoded
}

fn normalize_resource_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = trimmed
        .rsplit_once('/')
        .map_or(trimmed, |(_, suffix)| suffix);
    (!normalized.is_empty()).then(|| normalized.to_string())
}

fn matches_id(node: &AndroidUiNode, id: &str) -> bool {
    node.id.as_deref() == Some(id) || node.resource_id == id
}

fn parse_xml_attributes(input: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = input.as_bytes();
    let mut pos = 0;

    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let name_start = pos;
        while pos < bytes.len() && bytes[pos] != b'=' && !bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let name = &input[name_start..pos];
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() || bytes[pos] != b'=' {
            break;
        }
        pos += 1;
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let quote = bytes[pos];
        if quote != b'"' && quote != b'\'' {
            break;
        }
        pos += 1;
        let val_start = pos;
        while pos < bytes.len() && bytes[pos] != quote {
            pos += 1;
        }
        let raw_value = &input[val_start..pos];
        if pos < bytes.len() {
            pos += 1;
        }
        attrs.push((name.to_string(), unescape_xml(raw_value)));
    }

    attrs
}

fn unescape_xml(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';') {
            let entity = &after[..semi];
            match entity {
                "amp" => out.push('&'),
                "lt" => out.push('<'),
                "gt" => out.push('>'),
                "quot" => out.push('"'),
                "apos" => out.push('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    if let Some(ch) = u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                    {
                        out.push(ch);
                    } else {
                        out.push('&');
                        out.push_str(entity);
                        out.push(';');
                    }
                }
                _ if entity.starts_with('#') => {
                    if let Some(ch) = entity[1..].parse::<u32>().ok().and_then(char::from_u32) {
                        out.push(ch);
                    } else {
                        out.push('&');
                        out.push_str(entity);
                        out.push(';');
                    }
                }
                _ => {
                    out.push('&');
                    out.push_str(entity);
                    out.push(';');
                }
            }
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}
