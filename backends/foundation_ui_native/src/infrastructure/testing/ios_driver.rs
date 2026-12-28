//! Reusable iOS Simulator acceptance bridge and command protocol.
//!
//! This module pairs a Rust `Mailbox<IosCommandResponse>` with the generic
//! Swift `ExplorerUITests` command loop so component tests write only thin
//! Rust bindings with zero per-component Swift code.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use base64::Engine as _;
use foundation_tasks::{TaskContext, TaskError, TaskResult};
use serde::{Deserialize, Serialize};

use super::ios::{AttachmentExport, Mailbox, TestSession};
use crate::{
    inspect::visual::{IosVisualDriver, VisualRenderMode},
    tasks::device::ios::Simulator,
};

static RESULT_BUNDLE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Configurable limits, timeouts, and targeting for an iOS acceptance session.
///
/// Defaults follow established host runner baselines (15s per command, 10s UI
/// settle timeout, 100ms poll interval, and 1 MiB response cap).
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
    /// Interval between polling attempts in both Swift and Rust wait loops.
    pub poll_interval: Duration,
    /// Maximum wait for one `XCTest` element lookup or `simctl` command.
    pub command_timeout: Duration,
    /// Maximum wait for an observation predicate in `wait_until`.
    pub settle_timeout: Duration,
    /// Delay used by `wait_settled` after a UI transition.
    pub settle_delay: Duration,
    /// Maximum wait for the iOS application to reach its initial ready state.
    pub launch_timeout: Duration,
    /// Maximum scroll gestures performed while searching for an off-screen element.
    pub max_scroll_attempts: usize,
    /// Maximum JSON observation payload size accepted by `Mailbox`.
    pub max_response_bytes: usize,
    /// Optional `xcodebuild` derived data directory.
    pub derived_data_dir: Option<PathBuf>,
    /// Optional directory where `.xcresult` bundles are stored.
    pub result_bundle_dir: Option<PathBuf>,
    /// Optional directory where screenshots are written when captured.
    pub screenshot_dir: Option<PathBuf>,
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
            poll_interval: Duration::from_millis(100),
            command_timeout: Duration::from_secs(15),
            settle_timeout: Duration::from_secs(10),
            settle_delay: Duration::from_millis(250),
            launch_timeout: Duration::from_secs(30),
            max_scroll_attempts: 6,
            max_response_bytes: 1024 * 1024,
            derived_data_dir: None,
            result_bundle_dir: None,
            screenshot_dir: None,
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

    /// Set the polling interval for wait loops.
    #[must_use]
    pub const fn with_poll_interval(mut self, poll_interval: Duration) -> Self {
        self.poll_interval = poll_interval;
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
}

/// Generic command dispatched from Rust to `ExplorerUITests.swift`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IosCommand {
    /// Wait for the launched app to report initial readiness.
    Launch,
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
            Self::Launch => "launch".to_owned(),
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

/// Reusable Rust bridge driving one live `ExplorerUITests` session on iOS Simulator.
pub struct IosAcceptanceBridge {
    session: TestSession<IosCommandResponse>,
    config: IosDriverConfig,
    result_bundle: PathBuf,
}

impl IosAcceptanceBridge {
    /// Start `xcodebuild test` against `project` and wait for the app to launch.
    ///
    /// # Errors
    /// Returns an error when configuration is invalid, the simulator is not ready,
    /// `xcodebuild` fails to launch, or the initial `launch` handshake fails.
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

        let mailbox =
            Mailbox::<IosCommandResponse>::with_max_response_bytes(config.max_response_bytes);
        let mailbox_url = mailbox.address();

        let simulator = Simulator::new(ctx, config.xcode_destination());
        let mut command = simulator
            .test_command(
                project,
                scheme,
                test_identifier,
                &derived_data,
                &result_bundle,
            )?
            .env("TEST_RUNNER_EWE_EXPLORER_MAILBOX", mailbox_url)
            .env(
                "TEST_RUNNER_EWE_EXPLORER_RENDER_MODE",
                config.render_mode.slug(),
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

        let session = mailbox.start(simulator, command);
        let mut bridge = Self {
            session,
            config,
            result_bundle,
        };
        bridge.send(IosCommand::Launch).await?;
        Ok(bridge)
    }

    /// Return the active driver configuration.
    #[must_use]
    pub const fn config(&self) -> &IosDriverConfig {
        &self.config
    }

    /// Return the `.xcresult` bundle path for this session.
    #[must_use]
    pub fn result_bundle(&self) -> &Path {
        &self.result_bundle
    }

    /// Send one typed command and verify that the Swift runner reported success.
    ///
    /// # Errors
    /// Returns an error when the runner exits, times out, or returns `ok == false`.
    pub async fn send(&mut self, command: IosCommand) -> Result<IosCommandResponse, TaskError> {
        let encoded = command.encode();
        let response = self.session.request(&encoded).await?;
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
    /// # Errors
    /// Returns an error when the element cannot be found or tapped.
    pub async fn tap(&mut self, id: &str) -> Result<(), TaskError> {
        self.send(IosCommand::Tap { id: id.to_owned() }).await?;
        Ok(())
    }

    /// Focus the text field with `id` and type `text`.
    ///
    /// # Errors
    /// Returns an error when the text field cannot be found or edited.
    pub async fn type_text(&mut self, id: &str, text: &str) -> Result<(), TaskError> {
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
    /// # Errors
    /// Returns an error when the runner command fails.
    pub async fn read_elements(&mut self, ids: &[&str]) -> Result<Vec<IosElementState>, TaskError> {
        let response = self
            .send(IosCommand::Read {
                ids: ids.iter().map(|id| (*id).to_owned()).collect(),
            })
            .await?;
        Ok(response.elements)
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

    /// Poll one element until `predicate` returns `true` or `config.settle_timeout` expires.
    ///
    /// # Errors
    /// Returns an error when a runner command fails or the timeout expires.
    pub async fn wait_for_element(
        &mut self,
        id: &str,
        description: &str,
        mut predicate: impl FnMut(&IosElementState) -> bool,
    ) -> Result<IosElementState, TaskError> {
        let deadline = Instant::now() + self.config.settle_timeout;
        let poll = self.config.poll_interval;
        loop {
            let state = self.read_element(id).await?;
            if predicate(&state) {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                return Err(TaskError::operation(format!(
                    "Timed out after {}ms waiting for {description} (last state: {state:?})",
                    self.config.settle_timeout.as_millis()
                )));
            }
            blocking::unblock(move || std::thread::sleep(poll)).await;
        }
    }

    /// Poll a batch of elements until `predicate` returns `true` or `config.settle_timeout` expires.
    ///
    /// # Errors
    /// Returns an error when a runner command fails or the timeout expires.
    pub async fn wait_for_elements(
        &mut self,
        ids: &[&str],
        description: &str,
        mut predicate: impl FnMut(&[IosElementState]) -> bool,
    ) -> Result<Vec<IosElementState>, TaskError> {
        let deadline = Instant::now() + self.config.settle_timeout;
        let poll = self.config.poll_interval;
        loop {
            let states = self.read_elements(ids).await?;
            if predicate(&states) {
                return Ok(states);
            }
            if Instant::now() >= deadline {
                return Err(TaskError::operation(format!(
                    "Timed out after {}ms waiting for {description} (last states: {states:?})",
                    self.config.settle_timeout.as_millis()
                )));
            }
            blocking::unblock(move || std::thread::sleep(poll)).await;
        }
    }

    /// Capture a PNG screenshot from the simulator and optionally persist it to `config.screenshot_dir`.
    ///
    /// # Errors
    /// Returns an error when `simctl` capture or file persistence fails.
    pub async fn capture_screenshot(&mut self, name: &str) -> Result<Vec<u8>, TaskError> {
        let visual = self.config.visual_driver();
        let bytes = blocking::unblock(move || visual.capture_screen_png())
            .await
            .map_err(TaskError::operation)?;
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
        self.session.finish().await
    }

    /// Finish the simulator session and export matching attachments from `.xcresult`.
    ///
    /// # Errors
    /// Returns an error when the simulator runner or attachment export fails.
    pub async fn finish_with_attachments(self, directory: &Path, filter: &str) -> TaskResult {
        self.session
            .finish_with_attachments(Some(AttachmentExport {
                result_bundle: &self.result_bundle,
                directory,
                filter,
            }))
            .await
    }
}
