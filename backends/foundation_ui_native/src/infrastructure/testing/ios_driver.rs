//! Reusable iOS Simulator acceptance bridge and command protocol.
//!
//! This module pairs a Rust `Mailbox<IosCommandResponse>` with the generic
//! Swift `ExplorerUITests` command loop so component tests write only thin
//! Rust bindings with zero per-component Swift code.

use std::{
    fs,
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::{SocketAddr, TcpStream, ToSocketAddrs as _},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex, PoisonError,
    },
    time::{Duration, Instant},
};

use base64::Engine as _;
use foundation_mobile::{
    capture::{
        InProcessActionRequest, InProcessCaptureBridge, JsonInProcessBridge, MobileCaptureError,
    },
    inspection::{Device, MobileControlNode},
};
use foundation_tasks::{TaskContext, TaskError, TaskResult};
use serde::{Deserialize, Serialize};

use super::ios::{AttachmentExport, Mailbox, MailboxConfig, TestSession};
use crate::{
    inspect::visual::{IosVisualDriver, VisualRenderMode},
    tasks::device::ios::Simulator,
};

static RESULT_BUNDLE_COUNTER: AtomicU64 = AtomicU64::new(0);
const IN_PROCESS_COMMAND_PATH: &str = "/command";

/// Configurable limits, timeouts, and targeting for an iOS acceptance session.
///
/// Defaults follow established host runner baselines (15s per command, 10s UI
/// settle timeout, 25ms-100ms backoff polling, 250ms mailbox long-poll, and
/// 1 MiB response cap).
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent runner reuse flags mirror explicit session lifecycle options"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IosDriverConfig {
    /// Target simulator Unique Device Identifier (UDID), or `"booted"`.
    pub udid: String,
    /// Optional Xcode `DEVELOPER_DIR` override.
    pub developer_dir: Option<PathBuf>,
    /// Frame origin under test: on-device or server-rendered.
    pub render_mode: VisualRenderMode,
    /// Application bundle identifier for `VisualRenderMode::OnDevice`.
    pub local_bundle_id: Option<String>,
    /// Optional application bundle identifier override for `VisualRenderMode::ServerRendered`.
    pub server_bundle_id: Option<String>,
    /// Initial route path passed to `EWE_INDEX_PATH` in server-rendered mode.
    pub index_path: String,
    /// Server action names passed to `EWE_SERVER_ACTIONS` in server-rendered mode.
    pub server_actions: Vec<String>,
    /// Initial poll delay before exponential backoff reaches `poll_interval` (default: 25 milliseconds).
    pub poll_initial_interval: Duration,
    /// Maximum interval between polling attempts in both Swift and Rust wait loops (default: 100 milliseconds).
    pub poll_interval: Duration,
    /// Maximum duration the mailbox `/next` endpoint waits for a new command (default: 250 milliseconds).
    pub mailbox_long_poll_timeout: Duration,
    /// Maximum wait for one `XCTest` element lookup or `simctl` command.
    pub command_timeout: Duration,
    /// Maximum wait for an observation predicate in `wait_until`.
    pub settle_timeout: Duration,
    /// Delay used by `wait_settled` after a UI transition.
    pub settle_delay: Duration,
    /// Consecutive identical snapshots required by `wait_until_settled` (default: 2).
    pub settle_stable_polls: usize,
    /// Maximum settle duration when animations keep changing element state (default: 1500 milliseconds).
    pub stuck_settle_cap: Duration,
    /// Maximum wait for the iOS application to reach its initial ready state.
    pub launch_timeout: Duration,
    /// Maximum scroll gestures performed while searching for an off-screen element.
    pub max_scroll_attempts: usize,
    /// Maximum JSON observation payload size accepted by `Mailbox` and in-process HTTP responses.
    pub max_response_bytes: usize,
    /// Maximum HTTP response header bytes accepted from an in-process endpoint (default: 16 KiB,
    /// matching nginx `large_client_header_buffers`).
    pub max_http_header_bytes: usize,
    /// Maximum HTTP error body bytes read on non-2xx responses (default: 4 KiB).
    pub max_http_error_bytes: usize,
    /// Reuse a prebuilt `.xctestrun` manifest with `xcodebuild test-without-building` when available (default: `true`).
    pub reuse_prebuilt_xctestrun: bool,
    /// Reuse a healthy persistent `ExplorerUITests` runner across tests in the same process (default: `true`).
    pub reuse_session: bool,
    /// Maximum number of visible accessibility identifiers reported in timeout diagnostics (default: 24).
    pub diagnostic_id_limit: usize,
    /// Optional in-process HTTP endpoint speaking `foundation_mobile::capture::InProcessCommand` JSON at `POST /command`.
    pub in_process_endpoint: Option<String>,
    /// Native iOS window identifier sent in `InProcessCommand` requests (default: `"main"`).
    pub window_id: String,
    /// Optional `xcodebuild` derived data directory.
    pub derived_data_dir: Option<PathBuf>,
    /// Optional directory where `.xcresult` bundles are stored.
    pub result_bundle_dir: Option<PathBuf>,
    /// Optional directory where screenshots are written when captured.
    pub screenshot_dir: Option<PathBuf>,
    /// Keep Xcode `.xcresult` diagnostic attachments (default: `false`, patches `.xctestrun` with `keepNever`).
    pub keep_xcode_attachments: bool,
    /// Maximum time allowed for on-demand failure diagnostic capture (default: 10 seconds).
    pub diagnostic_capture_timeout: Duration,
    /// Maximum byte size captured from simulator `log show` output on failure (default: 64 KiB).
    pub diagnostic_log_max_bytes: usize,
    /// Lookback window passed to `xcrun simctl spawn <udid> log show --last <window>` (default: `"30s"`).
    pub diagnostic_log_window: String,
    /// Maximum byte size read from a simulator `.ips` crash report (default: 512 KiB).
    pub diagnostic_ips_max_bytes: usize,
    /// Maximum byte size read when patching a prebuilt `.xctestrun` manifest (default: 4 MiB).
    pub xctestrun_max_bytes: usize,
    /// Record simulator video and retain it only when a test fails (default: `false`).
    pub record_video_on_failure: bool,
    /// Duration in seconds passed to `sample <pid> <seconds>` when capturing stall diagnostics (default: `2`).
    pub stall_sample_seconds: u32,
    /// Maximum time allowed for `capture_stall_diagnostics` (default: 10 seconds).
    pub stall_diagnostics_timeout: Duration,
    /// Maximum bytes captured per command inside `capture_stall_diagnostics` (default: 64 KiB).
    pub stall_diagnostics_max_bytes: usize,
}

impl Default for IosDriverConfig {
    /// Build default iOS acceptance driver configuration with documented limits.
    fn default() -> Self {
        Self {
            udid: "booted".to_owned(),
            developer_dir: None,
            render_mode: VisualRenderMode::ServerRendered,
            local_bundle_id: None,
            server_bundle_id: None,
            index_path: "/catalog/frame".to_owned(),
            server_actions: Vec::new(),
            poll_initial_interval: Duration::from_millis(25),
            poll_interval: Duration::from_millis(100),
            mailbox_long_poll_timeout: Duration::from_millis(250),
            command_timeout: Duration::from_secs(15),
            settle_timeout: Duration::from_secs(10),
            settle_delay: Duration::from_millis(250),
            settle_stable_polls: 2,
            stuck_settle_cap: Duration::from_millis(1500),
            launch_timeout: Duration::from_secs(30),
            max_scroll_attempts: 6,
            max_response_bytes: 1024 * 1024,
            max_http_header_bytes: 16 * 1024,
            max_http_error_bytes: 4 * 1024,
            reuse_prebuilt_xctestrun: true,
            reuse_session: true,
            diagnostic_id_limit: 24,
            in_process_endpoint: None,
            window_id: "main".to_owned(),
            derived_data_dir: None,
            result_bundle_dir: None,
            screenshot_dir: None,
            keep_xcode_attachments: false,
            diagnostic_capture_timeout: Duration::from_secs(10),
            diagnostic_log_max_bytes: 64 * 1024,
            diagnostic_log_window: "30s".to_owned(),
            diagnostic_ips_max_bytes: 512 * 1024,
            xctestrun_max_bytes: 4 * 1024 * 1024,
            record_video_on_failure: false,
            stall_sample_seconds: 2,
            stall_diagnostics_timeout: Duration::from_secs(10),
            stall_diagnostics_max_bytes: 64 * 1024,
        }
    }
}

impl IosDriverConfig {
    /// Set the target simulator UDID.
    #[must_use]
    pub fn with_udid(mut self, udid: impl Into<String>) -> Self {
        self.udid = udid.into();
        self
    }

    /// Set the Xcode `DEVELOPER_DIR` override.
    #[must_use]
    pub fn with_developer_dir(mut self, developer_dir: impl Into<PathBuf>) -> Self {
        self.developer_dir = Some(developer_dir.into());
        self
    }

    /// Select on-device or server-rendered execution mode.
    #[must_use]
    pub const fn with_render_mode(mut self, render_mode: VisualRenderMode) -> Self {
        self.render_mode = render_mode;
        self
    }

    /// Set the installed application bundle identifier for on-device mode.
    #[must_use]
    pub fn with_local_bundle_id(mut self, bundle_id: impl Into<String>) -> Self {
        self.local_bundle_id = Some(bundle_id.into());
        self
    }

    /// Override the installed application bundle identifier for server-rendered mode.
    #[must_use]
    pub fn with_server_bundle_id(mut self, bundle_id: impl Into<String>) -> Self {
        self.server_bundle_id = Some(bundle_id.into());
        self
    }

    /// Override the initial server route path.
    #[must_use]
    pub fn with_index_path(mut self, index_path: impl Into<String>) -> Self {
        self.index_path = index_path.into();
        self
    }

    /// Set the list of server actions forwarded to `EWE_SERVER_ACTIONS`.
    #[must_use]
    pub fn with_server_actions(mut self, actions: Vec<String>) -> Self {
        self.server_actions = actions;
        self
    }

    /// Set the initial polling delay before exponential backoff.
    #[must_use]
    pub const fn with_poll_initial_interval(mut self, interval: Duration) -> Self {
        self.poll_initial_interval = interval;
        self
    }

    /// Set the polling interval for wait loops.
    #[must_use]
    pub const fn with_poll_interval(mut self, poll_interval: Duration) -> Self {
        self.poll_interval = poll_interval;
        self
    }

    /// Set the mailbox `/next` long-poll wait timeout.
    #[must_use]
    pub const fn with_mailbox_long_poll_timeout(mut self, timeout: Duration) -> Self {
        self.mailbox_long_poll_timeout = timeout;
        self
    }

    /// Set the per-command timeout.
    #[must_use]
    pub const fn with_command_timeout(mut self, command_timeout: Duration) -> Self {
        self.command_timeout = command_timeout;
        self
    }

    /// Set the maximum wait for `wait_until` predicates.
    #[must_use]
    pub const fn with_settle_timeout(mut self, settle_timeout: Duration) -> Self {
        self.settle_timeout = settle_timeout;
        self
    }

    /// Set the delay used by `wait_settled`.
    #[must_use]
    pub const fn with_settle_delay(mut self, settle_delay: Duration) -> Self {
        self.settle_delay = settle_delay;
        self
    }

    /// Set the required count of identical consecutive polls for `wait_until_settled`.
    #[must_use]
    pub const fn with_settle_stable_polls(mut self, count: usize) -> Self {
        self.settle_stable_polls = count;
        self
    }

    /// Set the maximum settle duration when animations keep changing element state.
    #[must_use]
    pub const fn with_stuck_settle_cap(mut self, cap: Duration) -> Self {
        self.stuck_settle_cap = cap;
        self
    }

    /// Set the application launch readiness timeout.
    #[must_use]
    pub const fn with_launch_timeout(mut self, launch_timeout: Duration) -> Self {
        self.launch_timeout = launch_timeout;
        self
    }

    /// Set the maximum scroll attempts when locating off-screen elements.
    #[must_use]
    pub const fn with_max_scroll_attempts(mut self, attempts: usize) -> Self {
        self.max_scroll_attempts = attempts;
        self
    }

    /// Set the maximum observation payload size in bytes.
    #[must_use]
    pub const fn with_max_response_bytes(mut self, max_bytes: usize) -> Self {
        self.max_response_bytes = max_bytes;
        self
    }

    /// Set the maximum HTTP response header bytes accepted from an in-process endpoint.
    #[must_use]
    pub const fn with_max_http_header_bytes(mut self, max_bytes: usize) -> Self {
        self.max_http_header_bytes = max_bytes;
        self
    }

    /// Set the maximum HTTP error body bytes read on non-2xx responses.
    #[must_use]
    pub const fn with_max_http_error_bytes(mut self, max_bytes: usize) -> Self {
        self.max_http_error_bytes = max_bytes;
        self
    }

    /// Enable or disable `xcodebuild test-without-building` reuse of prebuilt `.xctestrun` files.
    #[must_use]
    pub const fn with_reuse_prebuilt_xctestrun(mut self, reuse: bool) -> Self {
        self.reuse_prebuilt_xctestrun = reuse;
        self
    }

    /// Enable or disable persistent `ExplorerUITests` session reuse across tests.
    #[must_use]
    pub const fn with_reuse_session(mut self, reuse: bool) -> Self {
        self.reuse_session = reuse;
        self
    }

    /// Set the maximum number of visible identifiers included in timeout diagnostics.
    #[must_use]
    pub const fn with_diagnostic_id_limit(mut self, limit: usize) -> Self {
        self.diagnostic_id_limit = limit;
        self
    }

    /// Set an optional in-process HTTP endpoint speaking `foundation_mobile::capture::InProcessCommand`.
    #[must_use]
    pub fn with_in_process_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.in_process_endpoint = Some(endpoint.into());
        self
    }

    /// Override the native iOS window identifier sent in `InProcessCommand` payloads.
    #[must_use]
    pub fn with_window_id(mut self, window_id: impl Into<String>) -> Self {
        self.window_id = window_id.into();
        self
    }

    /// Set the `xcodebuild` derived data directory.
    #[must_use]
    pub fn with_derived_data_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.derived_data_dir = Some(path.into());
        self
    }

    /// Set the directory that receives `.xcresult` bundles.
    #[must_use]
    pub fn with_result_bundle_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.result_bundle_dir = Some(path.into());
        self
    }

    /// Set the directory where captured screenshots are saved.
    #[must_use]
    pub fn with_screenshot_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.screenshot_dir = Some(path.into());
        self
    }

    /// Enable or disable Xcode `.xcresult` attachment retention (default: `false`, `keepNever`).
    #[must_use]
    pub const fn with_keep_xcode_attachments(mut self, keep: bool) -> Self {
        self.keep_xcode_attachments = keep;
        self
    }

    /// Override the maximum time allowed for on-demand failure diagnostic capture.
    #[must_use]
    pub const fn with_diagnostic_capture_timeout(mut self, timeout: Duration) -> Self {
        self.diagnostic_capture_timeout = timeout;
        self
    }

    /// Override the maximum byte size captured from simulator `log show` output.
    #[must_use]
    pub const fn with_diagnostic_log_max_bytes(mut self, max_bytes: usize) -> Self {
        self.diagnostic_log_max_bytes = max_bytes;
        self
    }

    /// Override the lookback window for simulator `log show` capture (for example `"30s"`).
    #[must_use]
    pub fn with_diagnostic_log_window(mut self, window: impl Into<String>) -> Self {
        self.diagnostic_log_window = window.into();
        self
    }

    /// Override the maximum byte size read from a simulator `.ips` crash report.
    #[must_use]
    pub const fn with_diagnostic_ips_max_bytes(mut self, max_bytes: usize) -> Self {
        self.diagnostic_ips_max_bytes = max_bytes;
        self
    }

    /// Override the maximum byte size read when patching a `.xctestrun` manifest.
    #[must_use]
    pub const fn with_xctestrun_max_bytes(mut self, max_bytes: usize) -> Self {
        self.xctestrun_max_bytes = max_bytes;
        self
    }

    /// Enable or disable retaining simulator video recordings on failure.
    #[must_use]
    pub const fn with_record_video_on_failure(mut self, enabled: bool) -> Self {
        self.record_video_on_failure = enabled;
        self
    }

    /// Override the duration in seconds passed to `sample <pid> <seconds>`.
    #[must_use]
    pub const fn with_stall_sample_seconds(mut self, seconds: u32) -> Self {
        self.stall_sample_seconds = seconds;
        self
    }

    /// Override the timeout budget for `capture_stall_diagnostics`.
    #[must_use]
    pub const fn with_stall_diagnostics_timeout(mut self, timeout: Duration) -> Self {
        self.stall_diagnostics_timeout = timeout;
        self
    }

    /// Override the per-command byte cap for `capture_stall_diagnostics`.
    #[must_use]
    pub const fn with_stall_diagnostics_max_bytes(mut self, max_bytes: usize) -> Self {
        self.stall_diagnostics_max_bytes = max_bytes;
        self
    }

    /// Build the `xcodebuild -destination` string for the configured simulator.
    #[must_use]
    pub fn xcode_destination(&self) -> String {
        if self.udid == "booted" {
            "platform=iOS Simulator".to_owned()
        } else {
            format!("platform=iOS Simulator,id={}", self.udid)
        }
    }

    /// Build a matching `IosVisualDriver` from this configuration.
    #[must_use]
    pub fn visual_driver(&self) -> IosVisualDriver {
        let mut driver = IosVisualDriver::default()
            .with_udid(self.udid.clone())
            .with_timeout(self.command_timeout);
        if let Some(developer_dir) = &self.developer_dir {
            driver = driver.with_developer_dir(developer_dir.clone());
        }
        driver
    }
}

/// Logical screen rectangle of one `XCUIElement` in points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct IosElementFrame {
    /// Left edge in logical points.
    pub x: f64,
    /// Top edge in logical points.
    pub y: f64,
    /// Width in logical points.
    pub width: f64,
    /// Height in logical points.
    pub height: f64,
}

/// Observable properties of one `XCUIElement` addressed by accessibility identifier.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IosElementState {
    /// Accessibility identifier requested by the host test.
    pub id: String,
    /// True when a matching element exists in the current accessibility tree.
    pub exists: bool,
    /// Accessibility label text reported by `XCUIElement.label`.
    pub label: String,
    /// Optional accessibility value stringified from `XCUIElement.value`.
    pub value: Option<String>,
    /// True when `XCUIElement.isSelected` is set.
    pub selected: bool,
    /// True when `XCUIElement.isEnabled` is set.
    pub enabled: bool,
    /// True when `XCUIElement.isHittable` is set.
    pub hittable: bool,
    /// Logical frame when the element exists.
    pub frame: Option<IosElementFrame>,
}

impl IosElementState {
    /// Convert one `foundation_mobile` [`MobileControlNode`] captured in-process into an
    /// [`IosElementState`] for `id`.
    #[must_use]
    pub fn from_mobile_control_node(id: &str, node: Option<&MobileControlNode>) -> Self {
        let Some(node) = node else {
            return Self {
                id: id.to_owned(),
                exists: false,
                label: String::new(),
                value: None,
                selected: false,
                enabled: false,
                hittable: false,
                frame: None,
            };
        };
        let frame = node.bounds.map(|rect| IosElementFrame {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
        });
        let visible =
            !node.hidden && frame.is_some_and(|rect| rect.width > 0.0 && rect.height > 0.0);
        let enabled = node.enabled.unwrap_or(true);
        Self {
            id: id.to_owned(),
            exists: !node.hidden,
            label: node.accessible_label.clone().unwrap_or_default(),
            value: node.value.clone(),
            selected: node.selected.unwrap_or(false) || node.checked.unwrap_or(false),
            enabled,
            hittable: visible && enabled,
            frame,
        }
    }
}

/// Payload describing how a persistent `ExplorerUITests` runner should relaunch the app.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IosRelaunchConfig {
    /// Render mode slug (`"server"` or `"on-device"`).
    pub render_mode: String,
    /// Loopback server endpoint for server-rendered mode.
    pub server_endpoint: Option<String>,
    /// Initial route path passed to `EWE_INDEX_PATH`.
    pub index_path: String,
    /// Optional server actions forwarded to `EWE_SERVER_ACTIONS`.
    #[serde(default)]
    pub server_actions: Vec<String>,
    /// Application bundle identifier for on-device mode.
    pub local_bundle_id: Option<String>,
    /// Optional application bundle identifier override for server-rendered mode.
    pub server_bundle_id: Option<String>,
}

/// Response returned by `ExplorerUITests` for each executed command.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IosCommandResponse {
    /// True when the command succeeded.
    pub ok: bool,
    /// Error message when `ok` is false.
    pub error: Option<String>,
    /// Observed element snapshots for `read` commands.
    #[serde(default)]
    pub elements: Vec<IosElementState>,
    /// Optional output path written by a `screenshot` command.
    pub screenshot_path: Option<String>,
    /// Active accessibility identifiers reported by `dump_ids` for timeout diagnostics.
    #[serde(default)]
    pub visible_ids: Vec<String>,
}

/// Generic command dispatched from Rust to `ExplorerUITests.swift`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IosCommand {
    /// Verify the persistent `ExplorerUITests` command loop is alive and responsive.
    Health,
    /// Wait for the launched app to report initial readiness.
    Launch,
    /// Terminate the current app and launch a clean instance inside the same `XCTest` runner.
    Relaunch(IosRelaunchConfig),
    /// Return active accessibility identifiers from the current window for failure diagnostics.
    DumpIds,
    /// Search the catalog and open a named component panel.
    OpenPanel { title: String },
    /// Tap `panel-back` and return to the catalog view.
    GoBack,
    /// Tap the element with the given accessibility identifier.
    Tap { id: String },
    /// Focus the text field with `id` and type `text`.
    TypeText { id: String, text: String },
    /// Clear the text field with `id`.
    ClearText { id: String },
    /// Send a named keyboard key (`down`, `up`, `left`, `right`, `tab`, `shift-tab`, `return`, `escape`).
    Key { key: String },
    /// Scroll the first matching scroll view or a named container in `direction` (`up`, `down`, `left`, `right`).
    Scroll {
        direction: String,
        id: Option<String>,
    },
    /// Read state for each requested accessibility identifier.
    Read { ids: Vec<String> },
    /// Pause for `delay_ms` milliseconds to allow animations and frame updates to settle.
    WaitSettled { delay_ms: u64 },
    /// Capture an `XCUIApplication` screenshot attachment and optionally write it to `path`.
    Screenshot { name: String, path: Option<String> },
}

impl IosCommand {
    /// Encode this command into the single-line wire format consumed by `ExplorerUITests.swift`.
    #[must_use]
    pub fn encode(&self) -> String {
        match self {
            Self::Health => "health".to_owned(),
            Self::Launch => "launch".to_owned(),
            Self::Relaunch(config) => {
                let json = serde_json::to_string(config).unwrap_or_else(|_| "{}".to_owned());
                format!("relaunch:{}", encode_b64(&json))
            }
            Self::DumpIds => "dump_ids".to_owned(),
            Self::OpenPanel { title } => format!("open:{}", encode_b64(title)),
            Self::GoBack => "back".to_owned(),
            Self::Tap { id } => format!("tap:{}", encode_b64(id)),
            Self::TypeText { id, text } => {
                format!("type:{}:{}", encode_b64(id), encode_b64(text))
            }
            Self::ClearText { id } => format!("clear:{}", encode_b64(id)),
            Self::Key { key } => format!("key:{}", encode_b64(key)),
            Self::Scroll { direction, id } => match id {
                Some(target) => format!("scroll:{direction}:{}", encode_b64(target)),
                None => format!("scroll:{direction}:"),
            },
            Self::Read { ids } => {
                let json = serde_json::to_string(ids).unwrap_or_else(|_| "[]".to_owned());
                format!("read:{}", encode_b64(&json))
            }
            Self::WaitSettled { delay_ms } => format!("settle:{delay_ms}"),
            Self::Screenshot { name, path } => match path {
                Some(dest) => format!("screenshot:{}:{}", encode_b64(name), encode_b64(dest)),
                None => format!("screenshot:{}:", encode_b64(name)),
            },
        }
    }
}

fn encode_b64(value: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(value.as_bytes())
}

#[allow(clippy::struct_field_names)]
#[derive(Clone, Copy)]
struct IosHttpResponseLimits {
    max_header_bytes: usize,
    max_response_bytes: usize,
    max_error_bytes: usize,
}

#[allow(clippy::too_many_lines)]
fn http_post_in_process_json(
    endpoint: &str,
    body: &str,
    timeout: Duration,
    limits: IosHttpResponseLimits,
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
        "POST {IN_PROCESS_COMMAND_PATH} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| MobileCaptureError::CaptureFailed {
            reason: format!("Write HTTP POST {IN_PROCESS_COMMAND_PATH}: {error}"),
        })?;

    let mut reader = BufReader::new(stream);
    let mut header_bytes = 0usize;
    let header_cap = limits.max_header_bytes.max(1);

    let mut status_line = String::new();
    let status_read =
        reader
            .read_line(&mut status_line)
            .map_err(|error| MobileCaptureError::CaptureFailed {
                reason: format!(
                    "Read HTTP status line from {endpoint}{IN_PROCESS_COMMAND_PATH}: {error}"
                ),
            })?;
    if status_read == 0 {
        return Err(MobileCaptureError::CaptureFailed {
            reason: format!("Empty HTTP response from {endpoint}{IN_PROCESS_COMMAND_PATH}"),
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
            reason: format!(
                "Malformed HTTP status line {status_line:?} from {endpoint}{IN_PROCESS_COMMAND_PATH}"
            ),
        })?;

    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let read =
            reader
                .read_line(&mut line)
                .map_err(|error| MobileCaptureError::CaptureFailed {
                    reason: format!(
                        "Read HTTP header from {endpoint}{IN_PROCESS_COMMAND_PATH}: {error}"
                    ),
                })?;
        if read == 0 {
            return Err(MobileCaptureError::CaptureFailed {
                reason: format!("Truncated HTTP headers from {endpoint}{IN_PROCESS_COMMAND_PATH}"),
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
                "HTTP POST {endpoint}{IN_PROCESS_COMMAND_PATH} returned status {status_code}: {}",
                detail.trim()
            ),
        });
    }

    let body_cap = limits.max_response_bytes.max(1);
    if let Some(len) = content_length {
        if len > body_cap {
            return Err(MobileCaptureError::CaptureFailed {
                reason: format!(
                    "HTTP response Content-Length ({len}) exceeds max_response_bytes ({body_cap})"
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
            reason: format!("Read HTTP body from {endpoint}{IN_PROCESS_COMMAND_PATH}: {error}"),
        })?;
    if response_body.len() > body_cap {
        return Err(MobileCaptureError::CaptureFailed {
            reason: format!("HTTP response body exceeded max_response_bytes ({body_cap})"),
        });
    }
    Ok(String::from_utf8_lossy(&response_body).into_owned())
}

fn build_ios_in_process_bridge(
    endpoint: String,
    config: &IosDriverConfig,
) -> Arc<Mutex<dyn InProcessCaptureBridge + Send>> {
    let timeout = config.command_timeout;
    let limits = IosHttpResponseLimits {
        max_header_bytes: config.max_http_header_bytes,
        max_response_bytes: config.max_response_bytes,
        max_error_bytes: config.max_http_error_bytes,
    };
    let bridge = JsonInProcessBridge::new(move |command_json: &str| {
        http_post_in_process_json(&endpoint, command_json, timeout, limits)
    });
    Arc::new(Mutex::new(bridge))
}

/// Reusable Rust bridge driving one live iOS session via `foundation_mobile::capture`
/// in-process observation when configured, with `ExplorerUITests` (`XCTest`) as fallback.
pub struct IosAcceptanceBridge {
    session: Option<TestSession<IosCommandResponse>>,
    in_process: Option<Arc<Mutex<dyn InProcessCaptureBridge + Send>>>,
    action_revision: AtomicU64,
    config: IosDriverConfig,
    result_bundle: PathBuf,
    transport_failed: bool,
}

impl IosAcceptanceBridge {
    /// Construct an in-process iOS bridge backed by an injected `foundation_mobile::capture`
    /// [`InProcessCaptureBridge`] with zero `xcodebuild` overhead.
    #[must_use]
    pub fn with_in_process_bridge(
        config: IosDriverConfig,
        bridge: Arc<Mutex<dyn InProcessCaptureBridge + Send>>,
    ) -> Self {
        Self {
            session: None,
            in_process: Some(bridge),
            action_revision: AtomicU64::new(1),
            config,
            result_bundle: PathBuf::new(),
            transport_failed: false,
        }
    }

    /// Connect directly to a running in-process `InProcessWindowObserver` HTTP endpoint
    /// configured in `config.in_process_endpoint` without launching `xcodebuild`.
    ///
    /// # Errors
    /// Returns an error when `in_process_endpoint` is unset or fails its initial health check.
    pub fn connect_in_process(config: IosDriverConfig) -> Result<Self, TaskError> {
        let endpoint = config.in_process_endpoint.clone().ok_or_else(|| {
            TaskError::operation("connect_in_process requires IosDriverConfig.in_process_endpoint")
        })?;
        let bridge = build_ios_in_process_bridge(endpoint, &config);
        {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            guard
                .capture_control_tree(Device::Ios, &config.window_id)
                .map_err(|error| {
                    TaskError::operation(format!(
                        "In-process iOS observer health check failed: {error}"
                    ))
                })?;
        }
        Ok(Self::with_in_process_bridge(config, bridge))
    }
    /// Start `xcodebuild test` against `project` and wait for the app to launch.
    ///
    /// # Errors
    /// Returns an error when configuration is invalid, the simulator is not ready,
    /// `xcodebuild` fails to launch, or the initial `launch` handshake fails.
    #[allow(clippy::too_many_lines)]
    pub async fn launch(
        ctx: TaskContext,
        project: &Path,
        scheme: &str,
        test_identifier: &str,
        config: IosDriverConfig,
        server_endpoint: Option<&str>,
    ) -> Result<Self, TaskError> {
        let visual = config.visual_driver();
        if !visual.is_simulator_booted() {
            return Err(TaskError::operation(format!(
                "iOS simulator '{}' is not booted",
                config.udid
            )));
        }

        match config.render_mode {
            VisualRenderMode::ServerRendered => {
                if server_endpoint.is_none_or(str::is_empty) {
                    return Err(TaskError::operation(
                        "ServerRendered mode requires a non-empty server endpoint",
                    ));
                }
            }
            VisualRenderMode::OnDevice => {
                if config.local_bundle_id.as_deref().is_none_or(str::is_empty) {
                    return Err(TaskError::operation(
                        "OnDevice mode requires IosDriverConfig.local_bundle_id",
                    ));
                }
            }
        }

        let derived_data = config
            .derived_data_dir
            .clone()
            .unwrap_or_else(|| std::env::temp_dir().join("ewe-ios-acceptance-derived-data"));
        fs::create_dir_all(&derived_data).map_err(TaskError::operation)?;

        let result_root = config
            .result_bundle_dir
            .clone()
            .unwrap_or_else(|| std::env::temp_dir().join("ewe-ios-acceptance-results"));
        fs::create_dir_all(&result_root).map_err(TaskError::operation)?;
        let seq = RESULT_BUNDLE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let result_bundle = result_root.join(format!(
            "ios-{}-{}-{seq}.xcresult",
            config.render_mode.slug(),
            std::process::id()
        ));

        let mailbox = Mailbox::<IosCommandResponse>::with_config(
            MailboxConfig::default()
                .with_max_response_bytes(config.max_response_bytes)
                .with_long_poll_timeout(config.mailbox_long_poll_timeout),
        );
        let mailbox_url = mailbox.address();

        let simulator = Simulator::new(ctx, config.xcode_destination());
        let base_command = if config.reuse_prebuilt_xctestrun {
            if let Some(xctestrun) = Simulator::find_prebuilt_xctestrun(&derived_data, scheme) {
                let effective_xctestrun = prepare_xctestrun_for_session(
                    &xctestrun,
                    config.keep_xcode_attachments,
                    config.xctestrun_max_bytes,
                )?;
                simulator.test_without_building_command(
                    &effective_xctestrun,
                    test_identifier,
                    &result_bundle,
                )?
            } else {
                simulator.test_command(
                    project,
                    scheme,
                    test_identifier,
                    &derived_data,
                    &result_bundle,
                )?
            }
        } else {
            simulator.test_command(
                project,
                scheme,
                test_identifier,
                &derived_data,
                &result_bundle,
            )?
        };
        let mut command = base_command
            .env("TEST_RUNNER_EWE_EXPLORER_MAILBOX", mailbox_url)
            .env(
                "TEST_RUNNER_EWE_EXPLORER_RENDER_MODE",
                config.render_mode.slug(),
            )
            .env(
                "TEST_RUNNER_EWE_EXPLORER_KEEP_ATTACHMENTS",
                if config.keep_xcode_attachments {
                    "1"
                } else {
                    "0"
                },
            )
            .env(
                "TEST_RUNNER_EWE_EXPLORER_POLL_MS",
                config.poll_interval.as_millis().to_string(),
            )
            .env(
                "TEST_RUNNER_EWE_EXPLORER_TIMEOUT_MS",
                config.command_timeout.as_millis().to_string(),
            )
            .env(
                "TEST_RUNNER_EWE_EXPLORER_LAUNCH_TIMEOUT_MS",
                config.launch_timeout.as_millis().to_string(),
            )
            .env(
                "TEST_RUNNER_EWE_EXPLORER_MAX_SCROLL",
                config.max_scroll_attempts.to_string(),
            )
            .env("TEST_RUNNER_EWE_EXPLORER_INDEX_PATH", &config.index_path);

        if let Some(endpoint) = server_endpoint {
            command = command.env("TEST_RUNNER_EWE_EXPLORER_SERVER", endpoint);
        }
        if !config.server_actions.is_empty() {
            command = command.env(
                "TEST_RUNNER_EWE_EXPLORER_SERVER_ACTIONS",
                config.server_actions.join(","),
            );
        }
        if let Some(bundle_id) = &config.local_bundle_id {
            command = command.env("TEST_RUNNER_EWE_EXPLORER_LOCAL_APP", bundle_id);
        }
        if let Some(bundle_id) = &config.server_bundle_id {
            command = command.env("TEST_RUNNER_EWE_EXPLORER_SERVER_APP", bundle_id);
        }

        let in_process = config
            .in_process_endpoint
            .clone()
            .map(|endpoint| build_ios_in_process_bridge(endpoint, &config));
        let session = mailbox.start(simulator, command);
        let mut bridge = Self {
            session: Some(session),
            in_process,
            action_revision: AtomicU64::new(1),
            config,
            result_bundle,
            transport_failed: false,
        };
        bridge.send(IosCommand::Launch).await?;
        Ok(bridge)
    }

    /// Return `true` when the underlying `XCTest` runner transport failed.
    #[must_use]
    pub const fn has_transport_failure(&self) -> bool {
        self.transport_failed
    }

    /// Return the active driver configuration.
    #[must_use]
    pub const fn config(&self) -> &IosDriverConfig {
        &self.config
    }

    /// Update the screenshot output directory when reusing a persistent session.
    pub fn set_screenshot_dir(&mut self, dir: Option<PathBuf>) {
        self.config.screenshot_dir = dir;
    }

    /// Return the `.xcresult` bundle path for this session.
    #[must_use]
    pub fn result_bundle(&self) -> &Path {
        &self.result_bundle
    }

    /// Send one typed command and verify that the Swift runner reported success.
    ///
    /// # Errors
    /// Returns an error when no `XCTest` session is active, the runner exits, times out,
    /// or returns `ok == false`.
    pub async fn send(&mut self, command: IosCommand) -> Result<IosCommandResponse, TaskError> {
        let Some(session) = self.session.as_mut() else {
            return Err(TaskError::operation(format!(
                "iOS command {command:?} requires an active XCTest fallback session"
            )));
        };
        let encoded = command.encode();
        let response = match session.request(&encoded).await {
            Ok(response) => response,
            Err(error) => {
                self.transport_failed = true;
                return Err(error);
            }
        };
        if !response.ok {
            let detail = response
                .error
                .unwrap_or_else(|| "iOS command failed without details".to_owned());
            return Err(TaskError::operation(format!(
                "iOS command {command:?} failed: {detail}"
            )));
        }
        Ok(response)
    }

    /// Open a component panel by catalog title.
    ///
    /// # Errors
    /// Returns an error when the catalog search or detail transition fails.
    pub async fn open_panel(&mut self, title: &str) -> Result<(), TaskError> {
        self.send(IosCommand::OpenPanel {
            title: title.to_owned(),
        })
        .await?;
        Ok(())
    }

    /// Tap `panel-back` and return to the catalog screen.
    ///
    /// # Errors
    /// Returns an error when `panel-back` is missing or navigation fails.
    pub async fn go_back(&mut self) -> Result<(), TaskError> {
        self.send(IosCommand::GoBack).await?;
        Ok(())
    }

    /// Tap an element by its accessibility identifier.
    ///
    /// Dispatches `InProcessActionRequest::click(id)` directly through `foundation_mobile::capture`
    /// when an in-process bridge is attached, falling back to `ExplorerUITests` otherwise.
    ///
    /// # Errors
    /// Returns an error when the element cannot be found or tapped.
    pub async fn tap(&mut self, id: &str) -> Result<(), TaskError> {
        if let Some(bridge) = &self.in_process {
            let revision = self.action_revision.fetch_add(1, Ordering::Relaxed);
            let request = InProcessActionRequest::click(id);
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            match guard.perform_action(Device::Ios, revision, &request) {
                Ok(_) => return Ok(()),
                Err(error) if self.session.is_none() => {
                    return Err(TaskError::operation(format!(
                        "In-process iOS tap '{id}' failed: {error}"
                    )));
                }
                Err(_) => {}
            }
        }
        self.send(IosCommand::Tap { id: id.to_owned() }).await?;
        Ok(())
    }

    /// Focus the text field with `id` and type `text`.
    ///
    /// Dispatches `InProcessActionRequest::type_text(id, text)` directly when an in-process
    /// bridge is attached, falling back to `ExplorerUITests` otherwise.
    ///
    /// # Errors
    /// Returns an error when the text field cannot be found or edited.
    pub async fn type_text(&mut self, id: &str, text: &str) -> Result<(), TaskError> {
        if let Some(bridge) = &self.in_process {
            let revision = self.action_revision.fetch_add(1, Ordering::Relaxed);
            let request = InProcessActionRequest::type_text(id, text);
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            match guard.perform_action(Device::Ios, revision, &request) {
                Ok(_) => return Ok(()),
                Err(error) if self.session.is_none() => {
                    return Err(TaskError::operation(format!(
                        "In-process iOS type_text '{id}' failed: {error}"
                    )));
                }
                Err(_) => {}
            }
        }
        self.send(IosCommand::TypeText {
            id: id.to_owned(),
            text: text.to_owned(),
        })
        .await?;
        Ok(())
    }

    /// Clear text from the text field with `id`.
    ///
    /// # Errors
    /// Returns an error when the text field cannot be found or cleared.
    pub async fn clear_text(&mut self, id: &str) -> Result<(), TaskError> {
        self.send(IosCommand::ClearText { id: id.to_owned() })
            .await?;
        Ok(())
    }

    /// Dispatch a named keyboard key event.
    ///
    /// # Errors
    /// Returns an error when the key name is unsupported or dispatch fails.
    pub async fn press_key(&mut self, key: &str) -> Result<(), TaskError> {
        self.send(IosCommand::Key {
            key: key.to_owned(),
        })
        .await?;
        Ok(())
    }

    /// Scroll the active scroll view or a named scroll container.
    ///
    /// # Errors
    /// Returns an error when no matching scroll view exists.
    pub async fn scroll(&mut self, direction: &str, id: Option<&str>) -> Result<(), TaskError> {
        self.send(IosCommand::Scroll {
            direction: direction.to_owned(),
            id: id.map(str::to_owned),
        })
        .await?;
        Ok(())
    }

    /// Read one element's state by accessibility identifier.
    ///
    /// # Errors
    /// Returns an error when the runner fails or omits the requested element entry.
    pub async fn read_element(&mut self, id: &str) -> Result<IosElementState, TaskError> {
        let mut elements = self.read_elements(&[id]).await?;
        elements.pop().ok_or_else(|| {
            TaskError::operation(format!("iOS runner omitted element state for '{id}'"))
        })
    }

    /// Read multiple elements' states in one round-trip.
    ///
    /// Queries `InProcessCaptureBridge::capture_control_tree` when an in-process bridge is
    /// attached, falling back to `ExplorerUITests` otherwise.
    ///
    /// # Errors
    /// Returns an error when the runner command fails.
    pub async fn read_elements(&mut self, ids: &[&str]) -> Result<Vec<IosElementState>, TaskError> {
        if let Some(bridge) = &self.in_process {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            match guard.capture_control_tree(Device::Ios, &self.config.window_id) {
                Ok(tree) => {
                    let states = ids
                        .iter()
                        .map(|id| {
                            let matched = tree.nodes.iter().find(|node| {
                                node.author_id.as_deref() == Some(*id) || node.id == *id
                            });
                            IosElementState::from_mobile_control_node(id, matched)
                        })
                        .collect();
                    return Ok(states);
                }
                Err(error) if self.session.is_none() => {
                    return Err(TaskError::operation(format!(
                        "In-process iOS control tree capture failed: {error}"
                    )));
                }
                Err(_) => {}
            }
        }
        let response = self
            .send(IosCommand::Read {
                ids: ids.iter().map(|id| (*id).to_owned()).collect(),
            })
            .await?;
        Ok(response.elements)
    }

    /// Check whether the in-process bridge or live `ExplorerUITests` runner is responsive.
    ///
    /// # Errors
    /// Returns an error when the runner transport has closed.
    pub async fn health_check(&mut self) -> Result<bool, TaskError> {
        if let Some(bridge) = &self.in_process {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            if guard
                .capture_control_tree(Device::Ios, &self.config.window_id)
                .is_ok()
            {
                return Ok(true);
            }
        }
        if self.session.is_none() {
            return Ok(false);
        }
        match self.send(IosCommand::Health).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Relaunch the app cleanly inside the active `ExplorerUITests` session without
    /// restarting `xcodebuild`.
    ///
    /// # Errors
    /// Returns an error when the runner fails to relaunch or reach catalog readiness.
    pub async fn relaunch(&mut self, relaunch: IosRelaunchConfig) -> Result<(), TaskError> {
        self.send(IosCommand::Relaunch(relaunch)).await?;
        Ok(())
    }

    /// Query active accessibility identifiers from the current window for failure diagnostics.
    ///
    /// # Errors
    /// Returns an error when the runner command fails.
    pub async fn dump_visible_ids(&mut self) -> Result<Vec<String>, TaskError> {
        if let Some(bridge) = &self.in_process {
            let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
            if let Ok(tree) = guard.capture_control_tree(Device::Ios, &self.config.window_id) {
                let ids = tree
                    .nodes
                    .iter()
                    .filter(|node| !node.hidden)
                    .filter_map(|node| node.author_id.clone().or_else(|| Some(node.id.clone())))
                    .collect();
                return Ok(ids);
            }
        }
        let response = self.send(IosCommand::DumpIds).await?;
        Ok(response.visible_ids)
    }

    /// Wait for the configured settle delay inside the simulator runner.
    ///
    /// # Errors
    /// Returns an error when the runner command fails.
    pub async fn wait_settled(&mut self) -> Result<(), TaskError> {
        let delay_ms = u64::try_from(self.config.settle_delay.as_millis()).unwrap_or(u64::MAX);
        self.send(IosCommand::WaitSettled { delay_ms }).await?;
        Ok(())
    }

    /// Poll `ids` until consecutive snapshots stop changing or `stuck_settle_cap` expires.
    ///
    /// # Errors
    /// Returns an error when a runner command fails.
    pub async fn wait_until_settled(
        &mut self,
        ids: &[&str],
    ) -> Result<Vec<IosElementState>, TaskError> {
        if ids.is_empty() {
            self.wait_settled().await?;
            return Ok(Vec::new());
        }
        let required = self.config.settle_stable_polls.max(1);
        let cap = self.config.settle_timeout.min(self.config.stuck_settle_cap);
        let deadline = Instant::now() + cap;
        let mut delay = self
            .config
            .poll_initial_interval
            .min(self.config.poll_interval);
        let mut previous: Option<Vec<IosElementState>> = None;
        let mut stable = 0usize;

        loop {
            let current = self.read_elements(ids).await?;
            if previous.as_ref() == Some(&current) {
                stable += 1;
            } else {
                stable = 1;
                previous = Some(current);
            }
            if stable >= required || Instant::now() >= deadline {
                return Ok(previous.unwrap_or_default());
            }
            let sleep_for = delay;
            blocking::unblock(move || std::thread::sleep(sleep_for)).await;
            delay = (delay.saturating_mul(2)).min(self.config.poll_interval);
        }
    }

    /// Scroll in `direction` until element `id` exists and is visible on screen, stopping
    /// early if the element frame stops changing across scroll steps.
    ///
    /// # Errors
    /// Returns an error with active accessibility ID diagnostics when the element is not found.
    pub async fn scroll_until_visible(
        &mut self,
        id: &str,
        direction: &str,
    ) -> Result<IosElementState, TaskError> {
        let is_visible = |state: &IosElementState| {
            state.exists
                && (state.hittable || !state.enabled)
                && state
                    .frame
                    .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
        };

        let mut last_state = self.read_element(id).await?;
        if is_visible(&last_state) {
            return Ok(last_state);
        }

        let mut prev_frame = last_state.frame;
        let mut steps = 0usize;
        for _ in 0..self.config.max_scroll_attempts {
            self.scroll(direction, None).await?;
            steps += 1;
            let state = self.read_element(id).await?;
            if is_visible(&state) {
                return Ok(state);
            }
            if state.exists && prev_frame.is_some() && state.frame == prev_frame {
                last_state = state;
                break;
            }
            prev_frame = state.frame;
            last_state = state;
        }

        let visible_ids = self.dump_visible_ids().await.unwrap_or_default();
        let sample: Vec<&str> = visible_ids
            .iter()
            .take(self.config.diagnostic_id_limit)
            .map(String::as_str)
            .collect();
        Err(TaskError::operation(format!(
            "Element '{id}' did not become visible after {steps} '{direction}' scroll steps \
             (last_state={last_state:?}, visible_ids={sample:?})"
        )))
    }

    /// Poll one element with exponential backoff until `predicate` returns `true` or
    /// `config.settle_timeout` expires.
    ///
    /// # Errors
    /// Returns an error with matched/missing state and active accessibility IDs on timeout.
    pub async fn wait_for_element(
        &mut self,
        id: &str,
        description: &str,
        mut predicate: impl FnMut(&IosElementState) -> bool,
    ) -> Result<IosElementState, TaskError> {
        let deadline = Instant::now() + self.config.settle_timeout;
        let mut delay = self
            .config
            .poll_initial_interval
            .min(self.config.poll_interval);
        loop {
            let state = self.read_element(id).await?;
            if predicate(&state) {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                let visible_ids = self.dump_visible_ids().await.unwrap_or_default();
                let sample: Vec<&str> = visible_ids
                    .iter()
                    .take(self.config.diagnostic_id_limit)
                    .map(String::as_str)
                    .collect();
                return Err(TaskError::operation(format!(
                    "Timed out after {}ms waiting for {description} \
                     (matched={}, last_state={state:?}, visible_ids={sample:?})",
                    self.config.settle_timeout.as_millis(),
                    state.exists
                )));
            }
            let sleep_for = delay;
            blocking::unblock(move || std::thread::sleep(sleep_for)).await;
            delay = (delay.saturating_mul(2)).min(self.config.poll_interval);
        }
    }

    /// Poll a batch of elements with exponential backoff until `predicate` returns `true`
    /// or `config.settle_timeout` expires.
    ///
    /// # Errors
    /// Returns an error with matched vs missing IDs and active accessibility IDs on timeout.
    pub async fn wait_for_elements(
        &mut self,
        ids: &[&str],
        description: &str,
        mut predicate: impl FnMut(&[IosElementState]) -> bool,
    ) -> Result<Vec<IosElementState>, TaskError> {
        let deadline = Instant::now() + self.config.settle_timeout;
        let mut delay = self
            .config
            .poll_initial_interval
            .min(self.config.poll_interval);
        loop {
            let states = self.read_elements(ids).await?;
            if predicate(&states) {
                return Ok(states);
            }
            if Instant::now() >= deadline {
                let matched: Vec<&str> = states
                    .iter()
                    .filter(|s| s.exists)
                    .map(|s| s.id.as_str())
                    .collect();
                let missing: Vec<&str> = states
                    .iter()
                    .filter(|s| !s.exists)
                    .map(|s| s.id.as_str())
                    .collect();
                let visible_ids = self.dump_visible_ids().await.unwrap_or_default();
                let sample: Vec<&str> = visible_ids
                    .iter()
                    .take(self.config.diagnostic_id_limit)
                    .map(String::as_str)
                    .collect();
                return Err(TaskError::operation(format!(
                    "Timed out after {}ms waiting for {description} \
                     (matched={matched:?}, missing={missing:?}, last_states={states:?}, visible_ids={sample:?})",
                    self.config.settle_timeout.as_millis()
                )));
            }
            let sleep_for = delay;
            blocking::unblock(move || std::thread::sleep(sleep_for)).await;
            delay = (delay.saturating_mul(2)).min(self.config.poll_interval);
        }
    }

    /// Capture a PNG screenshot from the simulator and optionally persist it to `config.screenshot_dir`.
    ///
    /// Uses `InProcessCaptureBridge::capture_lossless_png` when an in-process bridge is
    /// attached, falling back to `xcrun simctl io screenshot` otherwise.
    ///
    /// # Errors
    /// Returns an error when capture or file persistence fails.
    pub async fn capture_screenshot(&mut self, name: &str) -> Result<Vec<u8>, TaskError> {
        let bytes = if let Some(bridge) = &self.in_process {
            let captured = {
                let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
                guard.capture_lossless_png(Device::Ios, &self.config.window_id)
            };
            if let Ok(png) = captured {
                png
            } else {
                let visual = self.config.visual_driver();
                blocking::unblock(move || visual.capture_screen_png())
                    .await
                    .map_err(TaskError::operation)?
            }
        } else {
            let visual = self.config.visual_driver();
            blocking::unblock(move || visual.capture_screen_png())
                .await
                .map_err(TaskError::operation)?
        };
        if let Some(dir) = &self.config.screenshot_dir {
            let output_dir = dir.clone();
            let file_name = format!("{name}.png");
            let data = bytes.clone();
            blocking::unblock(move || {
                fs::create_dir_all(&output_dir)?;
                fs::write(output_dir.join(file_name), data)
            })
            .await
            .map_err(TaskError::operation)?;
        }
        Ok(bytes)
    }

    /// Finish the simulator session and optionally export result-bundle attachments.
    ///
    /// # Errors
    /// Returns an error when the simulator runner exits with a failure.
    pub async fn finish(self) -> TaskResult {
        if let Some(session) = self.session {
            session.finish().await?;
        }
        Ok(())
    }

    /// Finish the simulator session and export matching attachments from `.xcresult`.
    ///
    /// # Errors
    /// Returns an error when the simulator runner or attachment export fails.
    pub async fn finish_with_attachments(self, directory: &Path, filter: &str) -> TaskResult {
        if let Some(session) = self.session {
            session
                .finish_with_attachments(Some(AttachmentExport {
                    result_bundle: &self.result_bundle,
                    directory,
                    filter,
                }))
                .await?;
        }
        Ok(())
    }

    /// Capture bounded on-demand failure diagnostics (screenshot, control tree,
    /// visible identifiers, `.ips` crash/jetsam summary, and simulator log slice).
    ///
    /// # Errors
    /// Returns an error when the output directory or bundle files cannot be written.
    #[allow(clippy::too_many_lines)]
    pub async fn capture_failure_diagnostics(
        &mut self,
        reason: &str,
        output_dir: &Path,
    ) -> Result<IosFailureDiagnosticBundle, TaskError> {
        let started = Instant::now();
        let budget = self.config.diagnostic_capture_timeout;
        fs::create_dir_all(output_dir).map_err(TaskError::operation)?;

        let mut screenshot_path = None;
        if started.elapsed() < budget {
            if let Ok(png) = self.capture_screenshot("failure").await {
                let target = output_dir.join("failure.png");
                if fs::write(&target, &png).is_ok() {
                    screenshot_path = Some(target);
                }
            }
        }

        let mut control_tree_path = None;
        if started.elapsed() < budget {
            if let Some(bridge) = &self.in_process {
                let tree = {
                    let guard = bridge.lock().unwrap_or_else(PoisonError::into_inner);
                    guard.capture_control_tree(Device::Ios, &self.config.window_id)
                };
                if let Ok(tree) = tree {
                    let target = output_dir.join("control_tree.json");
                    let nodes_json: Vec<serde_json::Value> = tree
                        .nodes
                        .iter()
                        .map(|node| {
                            serde_json::json!({
                                "id": node.id,
                                "author_id": node.author_id,
                                "accessible_label": node.accessible_label,
                                "role": node.role,
                                "enabled": node.enabled,
                                "selected": node.selected,
                                "bounds": node.bounds.map(|b| serde_json::json!({
                                    "x": b.x,
                                    "y": b.y,
                                    "width": b.width,
                                    "height": b.height,
                                })),
                            })
                        })
                        .collect();
                    let snapshot = serde_json::json!({
                        "window": tree.window,
                        "scale_factor": tree.scale_factor,
                        "nodes": nodes_json,
                    });
                    if let Ok(payload) = serde_json::to_string_pretty(&snapshot) {
                        if fs::write(&target, payload).is_ok() {
                            control_tree_path = Some(target);
                        }
                    }
                }
            }
        }

        let visible_ids = if started.elapsed() < budget {
            self.dump_visible_ids().await.unwrap_or_default()
        } else {
            Vec::new()
        };

        let crash_summary = if started.elapsed() < budget {
            std::env::var_os("HOME").and_then(|home| {
                let reports_dir = PathBuf::from(home).join("Library/Logs/DiagnosticReports");
                find_recent_ips_crash_summary(
                    &reports_dir,
                    None,
                    self.config.diagnostic_ips_max_bytes,
                )
            })
        } else {
            None
        };

        let simulator_log_tail = if let Some(remaining) = budget.checked_sub(started.elapsed()) {
            if remaining.is_zero() {
                Vec::new()
            } else {
                let udid = self.config.udid.clone();
                let developer_dir = self.config.developer_dir.clone();
                let window = self.config.diagnostic_log_window.clone();
                let max_bytes = self.config.diagnostic_log_max_bytes;
                blocking::unblock(move || {
                    capture_bounded_simulator_log(
                        &udid,
                        developer_dir.as_deref(),
                        &window,
                        max_bytes,
                        remaining,
                    )
                })
                .await
            }
        } else {
            Vec::new()
        };

        let bundle = IosFailureDiagnosticBundle {
            reason: reason.to_owned(),
            screenshot_path,
            control_tree_path,
            visible_ids,
            crash_summary,
            simulator_log_tail,
            video_path: None,
        };
        bundle.write_to_dir(output_dir)?;
        Ok(bundle)
    }
}

/// Patch an XML `.xctestrun` plist to stop Xcode's automatic attachment bloat.
///
/// When `keep_xcode_attachments` is `true`, returns `xml` unchanged.
/// When `false`, sets `PreferredScreenCaptureFormat=screenshots`,
/// `SystemAttachmentLifetime=keepNever`, and `UserAttachmentLifetime=keepNever`.
#[must_use]
pub fn patch_xctestrun_attachment_policy(xml: &str, keep_xcode_attachments: bool) -> String {
    if keep_xcode_attachments {
        return xml.to_owned();
    }
    let mut patched = xml.to_owned();
    let entries = [
        ("PreferredScreenCaptureFormat", "screenshots"),
        ("SystemAttachmentLifetime", "keepNever"),
        ("UserAttachmentLifetime", "keepNever"),
    ];
    for (key, value) in entries {
        patched = upsert_plist_string_key(&patched, key, value);
    }
    patched
}

fn upsert_plist_string_key(xml: &str, key: &str, value: &str) -> String {
    let key_tag = format!("<key>{key}</key>");
    let replacement = format!("{key_tag}\n\t\t<string>{value}</string>");
    if let Some(pos) = xml.find(&key_tag) {
        let after_key = &xml[pos + key_tag.len()..];
        if let Some(str_start) = after_key.find("<string>") {
            let value_tail = &after_key[str_start..];
            if let Some(str_end) = value_tail.find("</string>") {
                let end_idx = pos + key_tag.len() + str_start + str_end + "</string>".len();
                let mut out = String::with_capacity(xml.len() + 32);
                out.push_str(&xml[..pos]);
                out.push_str(&replacement);
                out.push_str(&xml[end_idx..]);
                return out;
            }
        }
    }
    if let Some(anchor) = xml.find("<key>TestHostPath</key>") {
        let mut out = String::with_capacity(xml.len() + replacement.len() + 8);
        out.push_str(&xml[..anchor]);
        out.push_str(&replacement);
        out.push_str("\n\t\t");
        out.push_str(&xml[anchor..]);
        return out;
    }
    if let Some(last_dict) = xml.rfind("</dict>") {
        let mut out = String::with_capacity(xml.len() + replacement.len() + 8);
        out.push_str(&xml[..last_dict]);
        out.push('\t');
        out.push_str(&replacement);
        out.push('\n');
        out.push_str(&xml[last_dict..]);
        return out;
    }
    xml.to_owned()
}

/// Read a `.xctestrun` manifest within `max_bytes` and write a `keepNever`-patched copy
/// when `keep_xcode_attachments` is `false`.
///
/// # Errors
/// Returns an error when the file cannot be read, exceeds `max_bytes`, or cannot be written.
pub fn prepare_xctestrun_for_session(
    source: &Path,
    keep_xcode_attachments: bool,
    max_bytes: usize,
) -> Result<PathBuf, TaskError> {
    if keep_xcode_attachments {
        return Ok(source.to_path_buf());
    }
    if max_bytes == 0 {
        return Err(TaskError::operation(
            "xctestrun_max_bytes must be greater than zero",
        ));
    }
    let file = fs::File::open(source).map_err(|error| {
        TaskError::operation(format!(
            "Cannot open xctestrun manifest {}: {error}",
            source.display()
        ))
    })?;
    let limit = u64::try_from(max_bytes)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut raw = Vec::new();
    file.take(limit).read_to_end(&mut raw).map_err(|error| {
        TaskError::operation(format!(
            "Cannot read xctestrun manifest {}: {error}",
            source.display()
        ))
    })?;
    if raw.len() > max_bytes {
        return Err(TaskError::operation(format!(
            "xctestrun manifest {} exceeds maximum size of {max_bytes} bytes",
            source.display()
        )));
    }
    let Ok(xml) = String::from_utf8(raw) else {
        // Binary plist: keep original path untouched.
        return Ok(source.to_path_buf());
    };
    let patched = patch_xctestrun_attachment_policy(&xml, false);
    let mut stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("patched");
    while let Some(stripped) = stem.strip_suffix(".keepnever") {
        stem = stripped;
    }
    let dest_dir = source.parent().unwrap_or_else(|| Path::new("."));
    let dest = dest_dir.join(format!("{stem}.keepnever.xctestrun"));
    fs::write(&dest, patched).map_err(|error| {
        TaskError::operation(format!(
            "Cannot write patched xctestrun manifest {}: {error}",
            dest.display()
        ))
    })?;
    Ok(dest)
}

/// Parsed summary of one Apple `.ips` crash or jetsam report without debug symbols.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IpsCrashSummary {
    /// Crashing process name when reported.
    pub process_name: String,
    /// Exception type or bug category (for example `"EXC_BAD_ACCESS"` or `"JetsamEvent"`).
    pub exception_type: String,
    /// Optional termination reason string.
    pub termination_reason: Option<String>,
    /// True when the report indicates a simulator memory jetsam kill.
    pub is_jetsam: bool,
    /// One-line human-readable summary for diagnostic output.
    pub summary_line: String,
}

/// Parse an Apple `.ips` (JSON-header + JSON-body or legacy text) crash/jetsam report.
#[must_use]
pub fn parse_ips_crash_report(raw: &str) -> Option<IpsCrashSummary> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Modern `.ips` format: line 1 is JSON header, remaining lines are JSON body.
    if let Some((first_line, rest)) = trimmed.split_once('\n') {
        if let Ok(header) = serde_json::from_str::<serde_json::Value>(first_line.trim()) {
            let bug_type = header
                .get("bug_type")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let header_proc = header
                .get("app_name")
                .or_else(|| header.get("name"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("unknown");
            let body = serde_json::from_str::<serde_json::Value>(rest.trim()).ok();
            let proc_name = body
                .as_ref()
                .and_then(|b| b.get("procName").and_then(serde_json::Value::as_str))
                .unwrap_or(header_proc)
                .to_owned();
            let is_jetsam =
                bug_type == "298" || rest.contains("JetsamEvent") || rest.contains("memorystatus");
            let exception_type = body
                .as_ref()
                .and_then(|b| {
                    b.get("exception")
                        .and_then(|e| e.get("type"))
                        .and_then(serde_json::Value::as_str)
                })
                .map_or_else(
                    || {
                        if is_jetsam {
                            "JetsamEvent".to_owned()
                        } else {
                            format!("bug_type:{bug_type}")
                        }
                    },
                    ToOwned::to_owned,
                );
            let termination_reason = body
                .as_ref()
                .and_then(|b| {
                    b.get("termination")
                        .and_then(|t| t.get("indicator").or_else(|| t.get("reason")))
                        .and_then(serde_json::Value::as_str)
                })
                .map(ToOwned::to_owned);
            let summary_line = match &termination_reason {
                Some(reason) => format!("{proc_name}: {exception_type} ({reason})"),
                None => format!("{proc_name}: {exception_type}"),
            };
            return Some(IpsCrashSummary {
                process_name: proc_name,
                exception_type,
                termination_reason,
                is_jetsam,
                summary_line,
            });
        }
    }

    // Legacy text `.crash` / `.ips` fallback.
    let mut process_name = None;
    let mut exception_type = None;
    let mut termination_reason = None;
    let mut is_jetsam = false;
    for line in trimmed.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Process:") {
            process_name = rest.split_whitespace().next().map(ToOwned::to_owned);
        } else if let Some(rest) = line.strip_prefix("Exception Type:") {
            exception_type = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("Termination Reason:") {
            termination_reason = Some(rest.trim().to_owned());
        }
        if line.contains("JetsamEvent") || line.contains("per-process-limit") {
            is_jetsam = true;
        }
    }
    if process_name.is_none() && exception_type.is_none() && !is_jetsam {
        return None;
    }
    let proc_name = process_name.unwrap_or_else(|| "unknown".to_owned());
    let exc = exception_type.unwrap_or_else(|| {
        if is_jetsam {
            "JetsamEvent".to_owned()
        } else {
            "Crash".to_owned()
        }
    });
    let summary_line = match &termination_reason {
        Some(reason) => format!("{proc_name}: {exc} ({reason})"),
        None => format!("{proc_name}: {exc}"),
    };
    Some(IpsCrashSummary {
        process_name: proc_name,
        exception_type: exc,
        termination_reason,
        is_jetsam,
        summary_line,
    })
}

/// Scan `crash_dir` for the newest `.ips` report matching optional `process_hint`, reading
/// at most `max_bytes` from the selected file.
#[must_use]
pub fn find_recent_ips_crash_summary(
    crash_dir: &Path,
    process_hint: Option<&str>,
    max_bytes: usize,
) -> Option<IpsCrashSummary> {
    if max_bytes == 0 {
        return None;
    }
    let entries = fs::read_dir(crash_dir).ok()?;
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("ips") {
            continue;
        }
        if let Some(hint) = process_hint {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if !name.contains(hint) {
                continue;
            }
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        if best.as_ref().is_none_or(|(t, _)| modified > *t) {
            best = Some((modified, path));
        }
    }
    let (_, newest) = best?;
    let file = fs::File::open(newest).ok()?;
    let mut buf = Vec::new();
    let limit = u64::try_from(max_bytes).unwrap_or(u64::MAX);
    file.take(limit).read_to_end(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf);
    parse_ips_crash_report(&text)
}

/// Bounded on-demand diagnostic bundle captured when an iOS acceptance test fails.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IosFailureDiagnosticBundle {
    /// Failure description that triggered diagnostic capture.
    pub reason: String,
    /// Path to a lossless PNG screenshot when captured.
    pub screenshot_path: Option<PathBuf>,
    /// Path to a serialized `MobileControlTree` JSON snapshot when captured.
    pub control_tree_path: Option<PathBuf>,
    /// Bounded list of visible accessibility identifiers.
    pub visible_ids: Vec<String>,
    /// Optional `.ips` crash or jetsam summary when a recent crash report was found.
    pub crash_summary: Option<IpsCrashSummary>,
    /// Bounded tail of simulator system log lines.
    pub simulator_log_tail: Vec<String>,
    /// Optional failure video recording path when `record_video_on_failure` is enabled.
    pub video_path: Option<PathBuf>,
}

impl IosFailureDiagnosticBundle {
    /// Format a concise multi-line diagnostic summary for error reports and logs.
    #[must_use]
    pub fn format_summary(&self) -> String {
        let mut lines = vec![format!("iOS failure diagnostics: {}", self.reason)];
        if let Some(crash) = &self.crash_summary {
            lines.push(format!("crash_summary: {}", crash.summary_line));
        }
        if !self.visible_ids.is_empty() {
            lines.push(format!("visible_ids: {}", self.visible_ids.join(", ")));
        }
        if let Some(path) = &self.screenshot_path {
            lines.push(format!("screenshot: {}", path.display()));
        }
        if let Some(path) = &self.control_tree_path {
            lines.push(format!("control_tree: {}", path.display()));
        }
        if !self.simulator_log_tail.is_empty() {
            lines.push(format!(
                "simulator_log_lines: {}",
                self.simulator_log_tail.len()
            ));
        }
        lines.join("\n")
    }

    /// Write `failure.json` and `diagnostic_tail.txt` into `dir`.
    ///
    /// # Errors
    /// Returns an error when the directory or files cannot be written.
    pub fn write_to_dir(&self, dir: &Path) -> Result<PathBuf, TaskError> {
        fs::create_dir_all(dir).map_err(TaskError::operation)?;
        let json_path = dir.join("failure.json");
        let payload = serde_json::to_string_pretty(self).map_err(TaskError::operation)?;
        fs::write(&json_path, payload).map_err(TaskError::operation)?;
        let mut tail = Vec::new();
        tail.push(self.format_summary());
        if !self.simulator_log_tail.is_empty() {
            tail.push(String::new());
            tail.extend(self.simulator_log_tail.iter().cloned());
        }
        fs::write(dir.join("diagnostic_tail.txt"), tail.join("\n"))
            .map_err(TaskError::operation)?;
        Ok(json_path)
    }
}

fn capture_bounded_simulator_log(
    udid: &str,
    developer_dir: Option<&Path>,
    window: &str,
    max_bytes: usize,
    timeout: Duration,
) -> Vec<String> {
    if max_bytes == 0 || timeout.is_zero() {
        return Vec::new();
    }
    let mut cmd = std::process::Command::new("xcrun");
    if let Some(dir) = developer_dir {
        cmd.env("DEVELOPER_DIR", dir);
    }
    let Ok(mut child) = cmd
        .args([
            "simctl", "spawn", udid, "log", "show", "--last", window, "--style", "compact",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return Vec::new();
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Vec::new();
    };
    let limit = u64::try_from(max_bytes).unwrap_or(u64::MAX);
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.take(limit).read_to_end(&mut buf);
        buf
    });

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }

    let bytes = reader.join().unwrap_or_default();
    String::from_utf8_lossy(&bytes)
        .lines()
        .map(ToOwned::to_owned)
        .collect()
}

/// One dropped synthetic touch detected in iOS simulator `backboardd` logs.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DroppedTouchEvent {
    /// Matched `backboardd` diagnostic pattern.
    pub pattern: String,
    /// Original log line containing the dropped-touch signal.
    pub raw_line: String,
}

/// Detector for silent iOS simulator dropped taps reported by `backboardd`.
pub struct BackboarddTouchWatch;

impl BackboarddTouchWatch {
    /// Inspect one `backboardd` log line for a cancelled or dropped synthetic touch.
    #[must_use]
    pub fn detect_dropped_touch(line: &str) -> Option<DroppedTouchEvent> {
        let trimmed = line.trim();
        if trimmed.contains("unknown senderID") {
            return Some(DroppedTouchEvent {
                pattern: "unknown senderID".to_owned(),
                raw_line: trimmed.to_owned(),
            });
        }
        if trimmed.contains("digitizer did disappear") && trimmed.contains("[pathIndex") {
            return Some(DroppedTouchEvent {
                pattern: "digitizer did disappear [pathIndex]".to_owned(),
                raw_line: trimmed.to_owned(),
            });
        }
        None
    }

    /// Scan a multi-line `backboardd` log slice and return all dropped-touch events.
    #[must_use]
    pub fn scan_log_slice(log: &str) -> Vec<DroppedTouchEvent> {
        log.lines().filter_map(Self::detect_dropped_touch).collect()
    }

    /// Return `true` when any line in `log` indicates a dropped synthetic touch.
    #[must_use]
    pub fn has_dropped_touch(log: &str) -> bool {
        log.lines()
            .any(|line| Self::detect_dropped_touch(line).is_some())
    }
}

/// Bounded stack sample and process-list snapshot captured before restarting a stalled runner.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IosStallDiagnostics {
    /// Process identifier sampled.
    pub pid: u32,
    /// Bounded output from `sample <pid> <seconds>`.
    pub sample_output: String,
    /// Bounded output from `ps -eo pid,ppid,stat,comm`.
    pub process_list: String,
}

impl IosStallDiagnostics {
    /// Format a concise summary of the captured stall diagnostics.
    #[must_use]
    pub fn format_summary(&self) -> String {
        format!(
            "iOS stall diagnostics (pid={}): sample_bytes={}, process_list_lines={}",
            self.pid,
            self.sample_output.len(),
            self.process_list.lines().count()
        )
    }
}

/// Capture bounded `sample <pid> <seconds>` and `ps` output under `timeout` and `max_bytes`.
#[must_use]
pub fn capture_stall_diagnostics(
    pid: u32,
    sample_seconds: u32,
    timeout: Duration,
    max_bytes: usize,
) -> IosStallDiagnostics {
    let started = Instant::now();
    let sample_args = [pid.to_string(), sample_seconds.max(1).to_string()];
    let sample_output = run_bounded_command_text("sample", &sample_args, timeout, max_bytes);
    let remaining = timeout.saturating_sub(started.elapsed());
    let ps_args = ["-eo", "pid,ppid,stat,comm"];
    let process_list = run_bounded_command_text("ps", &ps_args, remaining, max_bytes);
    IosStallDiagnostics {
        pid,
        sample_output,
        process_list,
    }
}

fn run_bounded_command_text<S: AsRef<std::ffi::OsStr>>(
    program: &str,
    args: &[S],
    timeout: Duration,
    max_bytes: usize,
) -> String {
    if max_bytes == 0 || timeout.is_zero() {
        return String::new();
    }
    let Ok(mut child) = std::process::Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return String::new();
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return String::new();
    };
    let limit = u64::try_from(max_bytes).unwrap_or(u64::MAX);
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.take(limit).read_to_end(&mut buf);
        buf
    });

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }

    let bytes = reader.join().unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}
