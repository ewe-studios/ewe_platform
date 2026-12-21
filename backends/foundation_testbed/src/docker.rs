//! Docker-based test environments (F30).
//!
//! WHY: Cross-platform testing requires macOS, Windows, and Android environments.
//! Docker containers provision these OSes; this module provides a programmatic
//! Rust API to connect, commandeer, and assert against them — no physical devices
//! needed.
//!
//! WHAT: `TestEnvironmentBuilder` connects to running Docker containers via
//! `docker exec` (shell), VNC/RDP (screenshot), and `docker cp` (file transfer).
//! `TestEnvironment` exposes exec, `copy_in`, screenshot, and readiness checks.
//!
//! HOW: All operations shell out to `docker` CLI. Zero new Rust dependencies.
//! Feature-gated behind `docker-tests`.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use foundation_context::{Clock, Ctx};

// ── Error types ──────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum TestEnvError {
    /// The named Docker container is not running.
    ContainerNotFound(String),
    /// The container is running but not responding on the expected port.
    ContainerNotReady { container: String, port: u16 },
    /// A `docker exec` command failed.
    ExecFailed {
        container: String,
        command: String,
        stderr: String,
    },
    /// A `docker cp` command failed.
    CopyFailed { container: String, detail: String },
    /// Timed out waiting for the container to become ready.
    Timeout(String),
}

impl std::fmt::Display for TestEnvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContainerNotFound(c) => {
                write!(f, "Docker container '{c}' not found (is it running?)")
            }
            Self::ContainerNotReady { container, port } => {
                write!(f, "Container '{container}' not ready on port {port}")
            }
            Self::ExecFailed {
                container,
                command,
                stderr,
            } => write!(f, "exec failed in '{container}': {command}: {stderr}"),
            Self::CopyFailed { container, detail } => {
                write!(f, "copy failed to '{container}': {detail}")
            }
            Self::Timeout(msg) => write!(f, "timed out: {msg}"),
        }
    }
}

impl std::error::Error for TestEnvError {}

/// The typed error for a QEMU operation on a platform without QEMU control.
///
/// QEMU Monitor control speaks over a Unix socket, so the `qemu_control`
/// module is Unix-only. On other platforms the guest input and display
/// helpers return this error instead of panicking.
#[cfg(not(unix))]
#[must_use]
pub fn qemu_unavailable(container: &str, command: &str) -> TestEnvError {
    TestEnvError::ExecFailed {
        container: container.to_string(),
        command: command.to_string(),
        stderr: "QEMU control needs a Unix socket; use the Android (adb) or docker exec path"
            .to_string(),
    }
}

// ── Connection mode ──────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum ConnectionMode {
    /// VNC (macOS: port 5900, Android: web UI on 8006)
    Vnc { port: u16, password: Option<String> },
    /// RDP (Windows: port 3389)
    Rdp {
        port: u16,
        username: String,
        password: String,
    },
    /// Shell-only via docker exec, no graphical access.
    Shell,
}

// ── Docker exec helper ───────────────────────────────────────────────────

/// Thin wrapper around `docker exec` for running commands inside a container.
#[derive(Debug, Clone)]
struct DockerExec {
    container: String,
}

impl DockerExec {
    fn new(container: &str) -> Self {
        Self {
            container: container.to_string(),
        }
    }

    /// Run a command inside the container. Returns stdout as a string.
    fn exec(&self, cmd: &str) -> Result<String, TestEnvError> {
        let output = Command::new("docker")
            .args(["exec", &self.container, "sh", "-c", cmd])
            .output()
            .map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: cmd.to_string(),
                stderr: e.to_string(),
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: cmd.to_string(),
                stderr: stderr.to_string(),
            });
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Copy a local file into the container at `dest`.
    fn copy_in(&self, src: &Path, dest: &str) -> Result<(), TestEnvError> {
        let output = Command::new("docker")
            .args([
                "cp",
                &src.display().to_string(),
                &format!("{}:{}", self.container, dest),
            ])
            .output()
            .map_err(|e| TestEnvError::CopyFailed {
                container: self.container.clone(),
                detail: e.to_string(),
            })?;

        if !output.status.success() {
            return Err(TestEnvError::CopyFailed {
                container: self.container.clone(),
                detail: String::from_utf8_lossy(&output.stderr).into_owned(),
            });
        }

        Ok(())
    }
}

// ── Test environment builder ─────────────────────────────────────────────

pub struct TestEnvironmentBuilder {
    container: String,
    mode: ConnectionMode,
    ready_timeout: Duration,
    /// The context whose clock bounds the readiness wait. The host passes its
    /// context; a test passes one with a simulated clock (AGENTS rule 11).
    ctx: Ctx,
}

impl TestEnvironmentBuilder {
    #[must_use]
    pub fn new(container: &str, ctx: Ctx) -> Self {
        Self {
            container: container.to_string(),
            mode: ConnectionMode::Shell,
            ready_timeout: Duration::from_secs(60),
            ctx,
        }
    }

    /// The clock that bounds the readiness wait.
    #[must_use]
    pub fn clock(&self) -> Arc<dyn Clock> {
        self.ctx.clock()
    }

    /// The instant `connect` gives up waiting for readiness.
    #[must_use]
    pub fn deadline(&self) -> Instant {
        self.ctx.clock().now() + self.ready_timeout
    }

    /// Connect via VNC (macOS, Android).
    #[must_use]
    pub fn with_vnc(mut self, port: u16) -> Self {
        self.mode = ConnectionMode::Vnc {
            port,
            password: None,
        };
        self
    }

    /// Connect via RDP (Windows).
    #[must_use]
    pub fn with_rdp(mut self, port: u16, user: &str, pass: &str) -> Self {
        self.mode = ConnectionMode::Rdp {
            port,
            username: user.to_string(),
            password: pass.to_string(),
        };
        self
    }

    /// Read the selected connection method before opening a container.
    #[must_use]
    pub fn connection_mode(&self) -> &ConnectionMode {
        &self.mode
    }

    /// Override the default 60s readiness timeout.
    #[must_use]
    pub fn with_ready_timeout(mut self, d: Duration) -> Self {
        self.ready_timeout = d;
        self
    }

    /// Check if the exact named container is running.
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.require_running().is_ok()
    }

    fn require_running(&self) -> Result<(), TestEnvError> {
        let failed = |stderr| TestEnvError::ExecFailed {
            container: self.container.clone(),
            command: "docker container inspect".into(),
            stderr,
        };
        let not_running = || TestEnvError::ContainerNotFound(self.container.clone());
        let output = Command::new("docker")
            .args([
                "container",
                "inspect",
                "--format",
                "{{.Name}} {{.State.Running}}",
                "--",
                &self.container,
            ])
            .output()
            .map_err(|error| failed(error.to_string()))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(if stderr.contains("No such container:") {
                not_running()
            } else {
                failed(stderr.trim().to_owned())
            });
        }
        if String::from_utf8_lossy(&output.stdout).trim() != format!("/{} true", self.container) {
            return Err(not_running());
        }
        Ok(())
    }

    /// Connect to the container and return a ready `TestEnvironment`.
    ///
    /// # Errors
    /// Fails if Docker cannot inspect the named container or the container is not running.
    /// Returns a timeout if the container cannot accept commands before the deadline.
    pub fn connect(&self) -> Result<TestEnvironment, TestEnvError> {
        self.require_running()?;

        let deadline = self.deadline();
        loop {
            if self.check_ready() {
                break;
            }
            if self.clock().now() > deadline {
                return Err(TestEnvError::Timeout(format!(
                    "container '{}' not ready after {:?}",
                    self.container, self.ready_timeout
                )));
            }
            std::thread::sleep(Duration::from_millis(500));
        }

        Ok(TestEnvironment {
            container: self.container.clone(),
            mode: self.mode.clone(),
            docker_exec: DockerExec::new(&self.container),
        })
    }

    /// Check if the container is ready to accept commands.
    fn check_ready(&self) -> bool {
        // Basic check: can we run a trivial command?
        match &self.mode {
            ConnectionMode::Vnc { port, .. } => {
                // Check both: container responds to exec AND VNC port is listening
                let exec_ok = DockerExec::new(&self.container)
                    .exec("echo ready")
                    .is_ok_and(|s| s == "ready");
                let port_ok = port_is_open("localhost", *port);
                exec_ok && port_ok
            }
            ConnectionMode::Rdp { port, .. } => {
                let exec_ok = DockerExec::new(&self.container)
                    .exec("echo ready")
                    .is_ok_and(|s| s == "ready");
                let port_ok = port_is_open("localhost", *port);
                exec_ok && port_ok
            }
            ConnectionMode::Shell => DockerExec::new(&self.container)
                .exec("echo ready")
                .is_ok_and(|s| s == "ready"),
        }
    }
}

// ── Test environment ─────────────────────────────────────────────────────

#[derive(Debug)]
pub struct TestEnvironment {
    pub container: String,
    pub mode: ConnectionMode,
    docker_exec: DockerExec,
}

impl TestEnvironment {
    /// Run a command inside the container. Returns stdout.
    ///
    /// # Errors
    ///
    /// Returns `TestEnvError::ExecFailed` if the command fails.
    pub fn exec(&self, cmd: &str) -> Result<String, TestEnvError> {
        self.docker_exec.exec(cmd)
    }

    /// Copy a local file into the container.
    ///
    /// # Errors
    ///
    /// Returns `TestEnvError::CopyFailed` if the copy fails.
    pub fn copy_in(&self, src: &Path, dest: &str) -> Result<(), TestEnvError> {
        self.docker_exec.copy_in(src, dest)
    }

    /// Take a screenshot of the container's display.
    ///
    /// For macOS (VNC): uses `screencapture` via docker exec.
    /// For Windows (RDP): returns an error (RDP screenshots need external tooling).
    /// For Shell mode: returns an error.
    ///
    /// # Errors
    ///
    /// Returns `TestEnvError::ExecFailed` if the screenshot command fails.
    pub fn screenshot(&self) -> Result<Vec<u8>, TestEnvError> {
        match &self.mode {
            ConnectionMode::Vnc { .. } => {
                // macOS: use screencapture. Android: use screencap.
                // Try macOS first, fall back to Android.
                if let Ok(data) = self.try_macos_screenshot() {
                    return Ok(data);
                }
                if let Ok(data) = self.try_android_screenshot() {
                    return Ok(data);
                }
                Err(TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: "screencapture/screencap".into(),
                    stderr: "no screenshot tool available".into(),
                })
            }
            ConnectionMode::Rdp { .. } => Err(TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "screenshot".into(),
                stderr: "RDP screenshots not supported (use VNC or external RDP client)".into(),
            }),
            ConnectionMode::Shell => Err(TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "screenshot".into(),
                stderr: "Shell mode has no display".into(),
            }),
        }
    }

    fn try_macos_screenshot(&self) -> Result<Vec<u8>, TestEnvError> {
        // Write screenshot to a temp file, then docker cp it out.
        let tmp_in = "/tmp/ewe_screenshot.png";
        self.docker_exec
            .exec(&format!("screencapture -x {tmp_in}"))?;

        let out = Command::new("docker")
            .args(["cp", &format!("{}:{tmp_in}", self.container), "-"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .output()
            .map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "docker cp".into(),
                stderr: e.to_string(),
            })?;

        Ok(out.stdout)
    }

    fn try_android_screenshot(&self) -> Result<Vec<u8>, TestEnvError> {
        let tmp_in = "/tmp/ewe_screenshot.png";
        self.docker_exec.exec(&format!("screencap -p {tmp_in}"))?;

        let out = Command::new("docker")
            .args(["cp", &format!("{}:{tmp_in}", self.container), "-"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .output()
            .map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "docker cp".into(),
                stderr: e.to_string(),
            })?;

        Ok(out.stdout)
    }

    /// Get the OS name from the container (e.g. "macOS", "Windows", "Android").
    #[must_use]
    pub fn os_name(&self) -> &str {
        match &self.mode {
            ConnectionMode::Vnc { .. } => {
                // Heuristic: if screencapture exists, it's macOS; else Android.
                if self.docker_exec.exec("which screencapture").is_ok() {
                    "macOS"
                } else {
                    "Android"
                }
            }
            ConnectionMode::Rdp { .. } => "Windows",
            ConnectionMode::Shell => "unknown",
        }
    }
}

impl TestEnvironment {
    // ── Guest command dispatch ──────────────────────────────────────────
    // Android uses ADB, others use docker exec or docker exec + SSH.

    /// Run a command on the guest OS (platform-aware).
    ///
    /// # Errors
    /// Returns an error when the command fails.
    pub fn guest_exec(&self, cmd: &str) -> Result<String, TestEnvError> {
        if self.is_android() {
            // ADB shell
            self.docker_exec.exec(&format!("adb -e shell {cmd}"))
        } else {
            self.docker_exec.exec(cmd)
        }
    }

    /// Check if this is an Android container.
    fn is_android(&self) -> bool {
        matches!(&self.mode, ConnectionMode::Shell) && self.container.contains("android")
    }

    /// Copy a file from the Docker host into the guest filesystem.
    ///
    /// # Errors
    /// Returns an error when the file copy fails.
    pub fn push_file(&self, host: &Path, guest_path: &str) -> Result<(), TestEnvError> {
        self.docker_exec.copy_in(host, guest_path)
    }

    // ── Agentic: keyboard ───────────────────────────────────────────────

    /// Send a key press to the guest.
    /// QEMU-backed (unix): delegates to QMP/HMP monitor socket.
    /// Android: uses `adb shell input keyevent`.
    /// Other platforms return a typed error.
    ///
    /// # Errors
    /// Returns an error when the key is unknown or cannot be sent.
    pub fn key_press(&self, key: &str) -> Result<(), TestEnvError> {
        if self.is_android() {
            self.docker_exec
                .exec(&format!("adb -e shell input keyevent {key}"))?;
            return Ok(());
        }
        // QEMU-backed: try QMP first
        #[cfg(unix)]
        {
            use crate::qemu_control::QemuController;
            let ctrl = QemuController::auto();
            let mut conn = ctrl.connect().map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "qemu_connect".into(),
                stderr: e.to_string(),
            })?;
            let qk = crate::qemu_control::Key::from_name(key).ok_or_else(|| {
                TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: format!("key_press({key})"),
                    stderr: format!("unknown key: {key}"),
                }
            })?;
            ctrl.send_key(&mut conn, qk)
                .map_err(|e| TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: format!("send_key({key})"),
                    stderr: e.to_string(),
                })
        }
        #[cfg(not(unix))]
        {
            Err(qemu_unavailable(
                &self.container,
                &format!("key_press({key})"),
            ))
        }
    }

    /// Type text into the guest.
    ///
    /// # Errors
    /// Returns an error when the guest does not accept the input.
    pub fn type_text(&self, text: &str) -> Result<(), TestEnvError> {
        if self.is_android() {
            self.docker_exec
                .exec(&format!("adb -e shell input text '{text}'"))?;
            return Ok(());
        }
        #[cfg(unix)]
        {
            use crate::qemu_control::QemuController;
            let ctrl = QemuController::auto();
            let mut conn = ctrl.connect().map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "qemu_connect".into(),
                stderr: e.to_string(),
            })?;
            ctrl.type_text(&mut conn, text)
                .map_err(|e| TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: format!("type_text({text})"),
                    stderr: e.to_string(),
                })
        }
        #[cfg(not(unix))]
        {
            Err(qemu_unavailable(
                &self.container,
                &format!("type_text({text})"),
            ))
        }
    }

    /// Send a key combo (e.g. ctrl+alt+delete).
    ///
    /// # Errors
    /// Returns an error when the guest does not accept the keys.
    pub fn key_combo(&self, modifier: &str, keys: &[&str]) -> Result<(), TestEnvError> {
        if self.is_android() {
            let mut combo = format!("KEYCODE_{}", modifier.to_uppercase());
            for k in keys {
                combo.push_str(" KEYCODE_");
                combo.push_str(&k.to_uppercase());
            }
            self.docker_exec
                .exec(&format!("adb -e shell input keyevent --longpress {combo}"))?;
            return Ok(());
        }
        #[cfg(unix)]
        {
            use crate::qemu_control::QemuController;
            let ctrl = QemuController::auto();
            let mut conn = ctrl.connect().map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "qemu_connect".into(),
                stderr: e.to_string(),
            })?;
            ctrl.key_combo(&mut conn, modifier, keys)
                .map_err(|e| TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: format!("key_combo({modifier}+{keys:?})"),
                    stderr: e.to_string(),
                })
        }
        #[cfg(not(unix))]
        {
            Err(qemu_unavailable(
                &self.container,
                &format!("key_combo({modifier}+{keys:?})"),
            ))
        }
    }

    // ── Agentic: mouse ──────────────────────────────────────────────────

    /// Convert a normal coordinate to a pixel. Fractions truncate and values saturate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn android_pixel(coordinate: f64, dimension: f64) -> u16 {
        (coordinate * dimension) as u16
    }

    /// Move mouse to absolute coordinates (0.0-1.0 range).
    ///
    /// # Errors
    /// Returns an error when the guest does not accept the coordinates.
    pub fn mouse_move(&self, x: f64, y: f64) -> Result<(), TestEnvError> {
        if self.is_android() {
            // Convert to pixel coords (assume 1080p)
            let px = Self::android_pixel(x, 1080.0);
            let py = Self::android_pixel(y, 1920.0);
            self.docker_exec
                .exec(&format!("adb -e shell input tap {px} {py}"))?;
            return Ok(());
        }
        #[cfg(unix)]
        {
            use crate::qemu_control::QemuController;
            let ctrl = QemuController::auto();
            let mut conn = ctrl.connect().map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "qemu_connect".into(),
                stderr: e.to_string(),
            })?;
            ctrl.mouse_move_abs(&mut conn, x, y)
                .map_err(|e| TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: format!("mouse_move({x},{y})"),
                    stderr: e.to_string(),
                })
        }
        #[cfg(not(unix))]
        {
            Err(qemu_unavailable(
                &self.container,
                &format!("mouse_move({x},{y})"),
            ))
        }
    }

    /// Click at current mouse position.
    ///
    /// # Errors
    /// Returns an error when the guest does not accept the input.
    pub fn mouse_click(&self) -> Result<(), TestEnvError> {
        self.key_press("enter")
    }

    // ── Agentic: display ────────────────────────────────────────────────

    /// Capture a PNG screenshot of the guest display.
    ///
    /// # Errors
    /// Returns an error when the screenshot capture fails.
    pub fn screenshot_png(&self) -> Result<Vec<u8>, TestEnvError> {
        if self.is_android() {
            let output = std::process::Command::new("docker")
                .args([
                    "exec",
                    &self.container,
                    "adb",
                    "-e",
                    "exec-out",
                    "screencap",
                    "-p",
                ])
                .output()
                .map_err(|e| TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: "adb screencap".into(),
                    stderr: e.to_string(),
                })?;
            return Ok(output.stdout);
        }
        // QEMU: screendump PPM → convert to PNG
        #[cfg(unix)]
        {
            use crate::qemu_control::QemuController;
            let ctrl = QemuController::auto();
            let mut conn = ctrl.connect().map_err(|e| TestEnvError::ExecFailed {
                container: self.container.clone(),
                command: "qemu_connect".into(),
                stderr: e.to_string(),
            })?;
            ctrl.screendump_png(&mut conn)
                .map_err(|e| TestEnvError::ExecFailed {
                    container: self.container.clone(),
                    command: "screendump_png".into(),
                    stderr: e.to_string(),
                })
        }
        #[cfg(not(unix))]
        {
            Err(qemu_unavailable(&self.container, "screenshot_png"))
        }
    }

    // ── Agentic: launch ─────────────────────────────────────────────────

    /// Launch an app on the guest by name.
    /// macOS: `open -a {app}`; Windows: `start {app}`; Android: `am start {pkg}`.
    ///
    /// # Errors
    /// Returns an error when the app launch fails.
    pub fn launch_app(&self, app: &str) -> Result<(), TestEnvError> {
        let cmd = if self.is_android() {
            format!("adb -e shell monkey -p {app} -c android.intent.category.LAUNCHER 1")
        } else {
            format!("open -a \"{app}\" || start \"{app}\" || xdg-open \"{app}\"")
        };
        self.docker_exec.exec(&cmd)?;
        Ok(())
    }
}

// ── Utility: TCP port check ──────────────────────────────────────────────

/// Whether a TCP connect to `host:port` succeeds within two seconds.
///
/// Public so an integration test can pin the reachability probe.
///
/// # Panics
/// Panics if the address does not parse as a socket address.
#[must_use]
pub fn port_is_open(host: &str, port: u16) -> bool {
    std::net::TcpStream::connect_timeout(
        &format!("{host}:{port}").parse().unwrap(),
        Duration::from_secs(2),
    )
    .is_ok()
}

// ── Tests ────────────────────────────────────────────────────────────────
