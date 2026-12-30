//! Explorer-specific iOS Simulator acceptance driver supporting both
//! `VisualRenderMode::OnDevice` and `VisualRenderMode::ServerRendered`.

use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    sync::{Condvar, Mutex, OnceLock, PoisonError},
};

use foundation_context::Ctx;
use foundation_tasks::{TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_ui_native::{
    infrastructure::testing::ios::{
        IosAcceptanceBridge, IosDriverConfig, IosElementState, IosRelaunchConfig,
    },
    inspect::visual::VisualRenderMode,
    tasks::NativeBuildEnv,
};

use crate::browser::{serve_loopback, Loopback};

const DEFAULT_IOS_UDID: &str = "3EB9B00E-CB1F-43CE-9112-87F089994590";
const DEFAULT_DEVELOPER_DIR: &str = "/Applications/Xcode.app/Contents/Developer";
const DEFAULT_LOCAL_BUNDLE_ID: &str = "io.ewe.examples.componentexplorer.local";
const EXPLORER_SCHEME: &str = "component_explorer";
const EXPLORER_TEST_ID: &str = "LanguageUITests/ExplorerUITests/testExplorerCommandLoop";

struct PooledIosBridge {
    udid: String,
    in_process_endpoint: Option<String>,
    bridge: IosAcceptanceBridge,
}

struct SimulatorGate {
    busy: Mutex<bool>,
    ready: Condvar,
}

impl SimulatorGate {
    const fn new() -> Self {
        Self {
            busy: Mutex::new(false),
            ready: Condvar::new(),
        }
    }

    fn acquire(&'static self) -> SimulatorLease {
        let mut busy = self.busy.lock().unwrap_or_else(PoisonError::into_inner);
        while *busy {
            busy = self
                .ready
                .wait(busy)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *busy = true;
        SimulatorLease(self)
    }
}

struct SimulatorLease(&'static SimulatorGate);

impl Drop for SimulatorLease {
    fn drop(&mut self) {
        let mut busy = self.0.busy.lock().unwrap_or_else(PoisonError::into_inner);
        *busy = false;
        self.0.ready.notify_one();
    }
}

static IOS_SIMULATOR_GATE: SimulatorGate = SimulatorGate::new();
static IOS_BRIDGE_POOL: OnceLock<Mutex<Option<PooledIosBridge>>> = OnceLock::new();

#[cfg(unix)]
extern "C" fn drain_ios_bridge_pool_at_exit() {
    if let Some(pool) = IOS_BRIDGE_POOL.get() {
        let _ = pool.lock().unwrap_or_else(PoisonError::into_inner).take();
    }
}

#[cfg(unix)]
extern "C" {
    fn atexit(cb: extern "C" fn()) -> std::ffi::c_int;
}

fn ios_bridge_pool() -> &'static Mutex<Option<PooledIosBridge>> {
    IOS_BRIDGE_POOL.get_or_init(|| {
        #[cfg(unix)]
        {
            // SAFETY: `drain_ios_bridge_pool_at_exit` is a static `extern "C"` function that
            // only drops any idle pooled bridge stored in `IOS_BRIDGE_POOL`.
            unsafe {
                let _ = atexit(drain_ios_bridge_pool_at_exit);
            }
        }
        Mutex::new(None)
    })
}

fn take_pooled_bridge() -> Option<PooledIosBridge> {
    ios_bridge_pool()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
}

fn return_pooled_bridge(entry: PooledIosBridge) {
    *ios_bridge_pool()
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(entry);
}

fn env_flag_enabled(name: &str, default: bool) -> bool {
    match env::var(name) {
        Ok(value) => !matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "no" | "off"
        ),
        Err(_) => default,
    }
}

/// Shared live iOS acceptance driver for `component_explorer` control specs.
///
/// Component owners write only thin `controls/<name>/ios.rs` glue calling this
/// driver; zero per-component Swift code is required.
pub(crate) struct IosExplorerDriver {
    bridge: Option<IosAcceptanceBridge>,
    udid: String,
    in_process_endpoint: Option<String>,
    reuse_session: bool,
    _server: Option<Loopback>,
    _simulator_lease: SimulatorLease,
}

impl Drop for IosExplorerDriver {
    fn drop(&mut self) {
        if !self.reuse_session {
            return;
        }
        let Some(bridge) = self.bridge.take() else {
            return;
        };
        if bridge.has_transport_failure() {
            return;
        }
        return_pooled_bridge(PooledIosBridge {
            udid: std::mem::take(&mut self.udid),
            in_process_endpoint: self.in_process_endpoint.take(),
            bridge,
        });
    }
}

impl IosExplorerDriver {
    /// Start a live iOS Explorer session using environment defaults for `render_mode`.
    ///
    /// # Errors
    /// Returns a typed error when the simulator is not booted, the on-device
    /// bundle is not installed (for `OnDevice`), or `xcodebuild test` fails.
    pub(crate) async fn start(render_mode: VisualRenderMode) -> Result<Self, TaskError> {
        let config = Self::default_config(render_mode);
        Self::start_with_config(config).await
    }

    /// Build the default `IosDriverConfig` for `component_explorer`.
    #[must_use]
    pub(crate) fn default_config(render_mode: VisualRenderMode) -> IosDriverConfig {
        let udid = env::var("EWE_IOS_UDID").unwrap_or_else(|_| DEFAULT_IOS_UDID.to_owned());
        let developer_dir = env::var_os("DEVELOPER_DIR")
            .map_or_else(|| PathBuf::from(DEFAULT_DEVELOPER_DIR), PathBuf::from);
        let workspace = workspace_root();
        let derived_data = env::var_os("EWE_EXPLORER_IOS_DERIVED_DATA").map_or_else(
            || workspace.join(".artefacts/component-explorer-ios"),
            PathBuf::from,
        );
        let result_bundles = workspace.join(".artefacts/component-explorer-ios/results");
        let local_bundle = env::var("EWE_EXPLORER_IOS_LOCAL_APP")
            .unwrap_or_else(|_| DEFAULT_LOCAL_BUNDLE_ID.to_owned());

        let mut config = IosDriverConfig::default()
            .with_udid(udid)
            .with_developer_dir(developer_dir)
            .with_render_mode(render_mode)
            .with_local_bundle_id(local_bundle)
            .with_derived_data_dir(derived_data)
            .with_result_bundle_dir(result_bundles)
            .with_reuse_prebuilt_xctestrun(env_flag_enabled("EWE_IOS_REUSE_XCTESTRUN", true))
            .with_reuse_session(env_flag_enabled("EWE_IOS_REUSE_SESSION", true));

        if let Ok(in_process) = env::var("EWE_IOS_IN_PROCESS_URL") {
            let trimmed = in_process.trim();
            if !trimmed.is_empty() {
                config = config.with_in_process_endpoint(trimmed);
            }
        }
        if let Ok(server_app) = env::var("EWE_EXPLORER_IOS_SERVER_APP") {
            if !server_app.is_empty() {
                config = config.with_server_bundle_id(server_app);
            }
        }
        if let Some(shots) = env::var_os("EWE_EXPLORER_IOS_CAPTURES") {
            config = config.with_screenshot_dir(PathBuf::from(shots));
        }
        config
    }

    /// Start a live iOS Explorer session with an explicit `IosDriverConfig`.
    ///
    /// Reuses a healthy persistent `ExplorerUITests` runner via `relaunch` when
    /// `config.reuse_session` is enabled, avoiding repeated `xcodebuild` cold starts.
    ///
    /// # Errors
    /// Returns an error when prerequisites fail or the simulator runner fails.
    pub(crate) async fn start_with_config(config: IosDriverConfig) -> Result<Self, TaskError> {
        let simulator_lease = IOS_SIMULATOR_GATE.acquire();
        let reuse_session = config.reuse_session;
        let udid = config.udid.clone();
        let in_process_endpoint = config.in_process_endpoint.clone();
        let screenshot_dir = config.screenshot_dir.clone();
        let ctx = task_context();
        let project = explorer_xcodeproj();
        if !project.is_dir() {
            return Err(TaskError::operation(format!(
                "Missing iOS Xcode project at {}",
                project.display()
            )));
        }

        let (server, endpoint) = match config.render_mode {
            VisualRenderMode::ServerRendered => {
                let host_ctx = foundation_core::env::try_host()
                    .map_err(|error| TaskError::operation(format!("Host env failed: {error}")))?;
                host_ctx.store(component_explorer::CalendarToday(
                    foundation_ui::components::fields::CalendarDate::new(2026, 12, 16)
                        .expect("Valid deterministic acceptance test date"),
                ));
                let app = component_explorer::server::app(host_ctx).map_err(|error| {
                    TaskError::operation(format!("Explorer app failed: {error}"))
                })?;
                let (loopback, addr) = serve_loopback(app);
                (Some(loopback), Some(format!("http://{addr}")))
            }
            VisualRenderMode::OnDevice => {
                let bundle_id = config.local_bundle_id.as_deref().ok_or_else(|| {
                    TaskError::operation("OnDevice mode requires local_bundle_id")
                })?;
                ensure_app_installed(&config, bundle_id)?;
                (None, None)
            }
        };

        if reuse_session {
            if let Some(mut pooled) = take_pooled_bridge() {
                let compatible =
                    pooled.udid == udid && pooled.in_process_endpoint == in_process_endpoint;
                if compatible {
                    let healthy = pooled.bridge.health_check().await.unwrap_or(false);
                    if healthy {
                        let relaunch = IosRelaunchConfig {
                            render_mode: config.render_mode.slug().to_owned(),
                            server_endpoint: endpoint.clone(),
                            index_path: config.index_path.clone(),
                            server_actions: config.server_actions.clone(),
                            local_bundle_id: config.local_bundle_id.clone(),
                            server_bundle_id: config.server_bundle_id.clone(),
                        };
                        if pooled.bridge.relaunch(relaunch).await.is_ok() {
                            pooled.bridge.set_screenshot_dir(screenshot_dir);
                            return Ok(Self {
                                bridge: Some(pooled.bridge),
                                udid,
                                in_process_endpoint,
                                reuse_session,
                                _server: server,
                                _simulator_lease: simulator_lease,
                            });
                        }
                    }
                }
                let _ = pooled.bridge.finish().await;
            }
        }

        let bridge = IosAcceptanceBridge::launch(
            ctx,
            &project,
            EXPLORER_SCHEME,
            EXPLORER_TEST_ID,
            config,
            endpoint.as_deref(),
        )
        .await?;

        Ok(Self {
            bridge: Some(bridge),
            udid,
            in_process_endpoint,
            reuse_session,
            _server: server,
            _simulator_lease: simulator_lease,
        })
    }

    fn bridge_mut(&mut self) -> &mut IosAcceptanceBridge {
        self.bridge.as_mut().expect("active iOS acceptance bridge")
    }

    /// Open a component panel by its catalog title (for example `"Combobox"`).
    ///
    /// # Errors
    /// Returns an error when catalog navigation or panel opening fails.
    pub(crate) async fn open_panel(&mut self, title: &str) -> Result<(), TaskError> {
        self.bridge_mut().open_panel(title).await
    }

    /// Tap `panel-back` and return to the catalog screen.
    ///
    /// # Errors
    /// Returns an error when the back button is missing or navigation fails.
    #[allow(dead_code)]
    pub(crate) async fn go_back(&mut self) -> Result<(), TaskError> {
        self.bridge_mut().go_back().await
    }

    /// Tap an element by its accessibility identifier.
    ///
    /// # Errors
    /// Returns an error when the element cannot be found or tapped.
    pub(crate) async fn tap(&mut self, id: &str) -> Result<(), TaskError> {
        self.bridge_mut().tap(id).await
    }

    /// Focus a text field by `id` and type `text`.
    ///
    /// # Errors
    /// Returns an error when the element cannot be found or typed into.
    pub(crate) async fn type_text(&mut self, id: &str, text: &str) -> Result<(), TaskError> {
        self.bridge_mut().type_text(id, text).await
    }

    /// Clear text from the field with `id`.
    ///
    /// # Errors
    /// Returns an error when the field cannot be found or cleared.
    #[allow(dead_code)]
    pub(crate) async fn clear_text(&mut self, id: &str) -> Result<(), TaskError> {
        self.bridge_mut().clear_text(id).await
    }

    /// Dispatch a named keyboard key event.
    ///
    /// # Errors
    /// Returns an error when the key event fails.
    #[allow(dead_code)]
    pub(crate) async fn press_key(&mut self, key: &str) -> Result<(), TaskError> {
        self.bridge_mut().press_key(key).await
    }

    /// Scroll a scroll view in `direction` (`up`, `down`, `left`, `right`).
    ///
    /// # Errors
    /// Returns an error when the scroll gesture fails.
    #[allow(dead_code)]
    pub(crate) async fn scroll(
        &mut self,
        direction: &str,
        id: Option<&str>,
    ) -> Result<(), TaskError> {
        self.bridge_mut().scroll(direction, id).await
    }

    /// Read one element's state by accessibility identifier.
    ///
    /// # Errors
    /// Returns an error when the runner query fails.
    #[allow(dead_code)]
    pub(crate) async fn read_element(&mut self, id: &str) -> Result<IosElementState, TaskError> {
        self.bridge_mut().read_element(id).await
    }

    /// Read multiple elements' states in one round-trip.
    ///
    /// # Errors
    /// Returns an error when the runner query fails.
    #[allow(dead_code)]
    pub(crate) async fn read_elements(
        &mut self,
        ids: &[&str],
    ) -> Result<Vec<IosElementState>, TaskError> {
        self.bridge_mut().read_elements(ids).await
    }

    /// Wait for the configured settle delay inside the simulator runner.
    ///
    /// # Errors
    /// Returns an error when the runner fails.
    #[allow(dead_code)]
    pub(crate) async fn wait_settled(&mut self) -> Result<(), TaskError> {
        self.bridge_mut().wait_settled().await
    }

    /// Poll one element until `predicate` returns `true` or the settle timeout expires.
    ///
    /// # Errors
    /// Returns an error on runner failure or timeout.
    pub(crate) async fn wait_for_element(
        &mut self,
        id: &str,
        description: &str,
        predicate: impl FnMut(&IosElementState) -> bool,
    ) -> Result<IosElementState, TaskError> {
        self.bridge_mut()
            .wait_for_element(id, description, predicate)
            .await
    }

    /// Poll a batch of elements until `predicate` returns `true` or the settle timeout expires.
    ///
    /// # Errors
    /// Returns an error on runner failure or timeout.
    pub(crate) async fn wait_for_elements(
        &mut self,
        ids: &[&str],
        description: &str,
        predicate: impl FnMut(&[IosElementState]) -> bool,
    ) -> Result<Vec<IosElementState>, TaskError> {
        self.bridge_mut()
            .wait_for_elements(ids, description, predicate)
            .await
    }

    /// Wait until `ids` stabilize across consecutive polls or the settle cap expires.
    ///
    /// # Errors
    /// Returns an error when the runner fails.
    #[allow(dead_code)]
    pub(crate) async fn wait_until_settled(
        &mut self,
        ids: &[&str],
    ) -> Result<Vec<IosElementState>, TaskError> {
        self.bridge_mut().wait_until_settled(ids).await
    }

    /// Scroll in `direction` until element `id` is visible on screen.
    ///
    /// # Errors
    /// Returns an error with active accessibility ID diagnostics when the element is not found.
    #[allow(dead_code)]
    pub(crate) async fn scroll_until_visible(
        &mut self,
        id: &str,
        direction: &str,
    ) -> Result<IosElementState, TaskError> {
        self.bridge_mut().scroll_until_visible(id, direction).await
    }

    /// Capture a PNG screenshot from the simulator.
    ///
    /// # Errors
    /// Returns an error when screenshot capture fails.
    #[allow(dead_code)]
    pub(crate) async fn capture_screenshot(&mut self, name: &str) -> Result<Vec<u8>, TaskError> {
        self.bridge_mut().capture_screenshot(name).await
    }

    /// Return a healthy `ExplorerUITests` runner to the session pool when `reuse_session` is
    /// enabled, or stop the runner cleanly otherwise.
    ///
    /// # Errors
    /// Returns an error when the simulator runner reports a failure.
    pub(crate) async fn finish(mut self) -> TaskResult {
        let Some(mut bridge) = self.bridge.take() else {
            return Ok(());
        };
        if self.reuse_session
            && !bridge.has_transport_failure()
            && bridge.health_check().await.unwrap_or(false)
        {
            return_pooled_bridge(PooledIosBridge {
                udid: std::mem::take(&mut self.udid),
                in_process_endpoint: self.in_process_endpoint.take(),
                bridge,
            });
            return Ok(());
        }
        bridge.finish().await
    }
}

fn explorer_xcodeproj() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("ios/component_explorer.xcodeproj")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .to_path_buf()
}

fn task_context() -> TaskContext {
    let root = Ctx::host();
    foundation_core::env::install(&root, foundation_core::env::system)
        .expect("install native task effects");
    root.store(TaskEnv::native(&root));
    root.store(NativeBuildEnv::from_workspace());
    TaskContext::new(root)
}

fn ensure_app_installed(config: &IosDriverConfig, bundle_id: &str) -> Result<(), TaskError> {
    let mut cmd = Command::new("xcrun");
    if let Some(dir) = &config.developer_dir {
        cmd.env("DEVELOPER_DIR", dir);
    }
    let output = cmd
        .args([
            "simctl",
            "get_app_container",
            &config.udid,
            bundle_id,
            "app",
        ])
        .output()
        .map_err(TaskError::operation)?;
    if !output.status.success() {
        return Err(TaskError::operation(format!(
            "OnDevice iOS app '{bundle_id}' is not installed on simulator '{}'. \
             Build and install the local on-device app first, or set EWE_EXPLORER_IOS_LOCAL_APP.",
            config.udid
        )));
    }
    Ok(())
}
