//! Explorer-specific iOS Simulator acceptance driver supporting both
//! `VisualRenderMode::OnDevice` and `VisualRenderMode::ServerRendered`.

use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

use foundation_context::Ctx;
use foundation_tasks::{TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_ui_native::{
    infrastructure::testing::ios::{IosAcceptanceBridge, IosDriverConfig, IosElementState},
    inspect::visual::VisualRenderMode,
    tasks::NativeBuildEnv,
};

use crate::browser::{serve_loopback, Loopback};

const DEFAULT_IOS_UDID: &str = "3EB9B00E-CB1F-43CE-9112-87F089994590";
const DEFAULT_DEVELOPER_DIR: &str = "/Applications/Xcode.app/Contents/Developer";
const DEFAULT_LOCAL_BUNDLE_ID: &str = "io.ewe.examples.componentexplorer.local";
const EXPLORER_SCHEME: &str = "component_explorer";
const EXPLORER_TEST_ID: &str = "LanguageUITests/ExplorerUITests/testExplorerCommandLoop";

/// Shared live iOS acceptance driver for `component_explorer` control specs.
///
/// Component owners write only thin `controls/<name>/ios.rs` glue calling this
/// driver; zero per-component Swift code is required.
pub(crate) struct IosExplorerDriver {
    bridge: IosAcceptanceBridge,
    _server: Option<Loopback>,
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
            .with_result_bundle_dir(result_bundles);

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
    /// # Errors
    /// Returns an error when prerequisites fail or the simulator runner fails.
    pub(crate) async fn start_with_config(config: IosDriverConfig) -> Result<Self, TaskError> {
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
            bridge,
            _server: server,
        })
    }

    /// Open a component panel by its catalog title (for example `"Combobox"`).
    ///
    /// # Errors
    /// Returns an error when catalog navigation or panel opening fails.
    pub(crate) async fn open_panel(&mut self, title: &str) -> Result<(), TaskError> {
        self.bridge.open_panel(title).await
    }

    /// Tap `panel-back` and return to the catalog screen.
    ///
    /// # Errors
    /// Returns an error when the back button is missing or navigation fails.
    #[allow(dead_code)]
    pub(crate) async fn go_back(&mut self) -> Result<(), TaskError> {
        self.bridge.go_back().await
    }

    /// Tap an element by its accessibility identifier.
    ///
    /// # Errors
    /// Returns an error when the element cannot be found or tapped.
    pub(crate) async fn tap(&mut self, id: &str) -> Result<(), TaskError> {
        self.bridge.tap(id).await
    }

    /// Focus a text field by `id` and type `text`.
    ///
    /// # Errors
    /// Returns an error when the element cannot be found or typed into.
    pub(crate) async fn type_text(&mut self, id: &str, text: &str) -> Result<(), TaskError> {
        self.bridge.type_text(id, text).await
    }

    /// Clear text from the field with `id`.
    ///
    /// # Errors
    /// Returns an error when the field cannot be found or cleared.
    #[allow(dead_code)]
    pub(crate) async fn clear_text(&mut self, id: &str) -> Result<(), TaskError> {
        self.bridge.clear_text(id).await
    }

    /// Dispatch a named keyboard key event.
    ///
    /// # Errors
    /// Returns an error when the key event fails.
    #[allow(dead_code)]
    pub(crate) async fn press_key(&mut self, key: &str) -> Result<(), TaskError> {
        self.bridge.press_key(key).await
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
        self.bridge.scroll(direction, id).await
    }

    /// Read one element's state by accessibility identifier.
    ///
    /// # Errors
    /// Returns an error when the runner query fails.
    #[allow(dead_code)]
    pub(crate) async fn read_element(&mut self, id: &str) -> Result<IosElementState, TaskError> {
        self.bridge.read_element(id).await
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
        self.bridge.read_elements(ids).await
    }

    /// Wait for the configured settle delay inside the simulator runner.
    ///
    /// # Errors
    /// Returns an error when the runner fails.
    #[allow(dead_code)]
    pub(crate) async fn wait_settled(&mut self) -> Result<(), TaskError> {
        self.bridge.wait_settled().await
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
        self.bridge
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
        self.bridge
            .wait_for_elements(ids, description, predicate)
            .await
    }

    /// Capture a PNG screenshot from the simulator.
    ///
    /// # Errors
    /// Returns an error when screenshot capture fails.
    #[allow(dead_code)]
    pub(crate) async fn capture_screenshot(&mut self, name: &str) -> Result<Vec<u8>, TaskError> {
        self.bridge.capture_screenshot(name).await
    }

    /// Stop the `ExplorerUITests` runner and close the loopback server if active.
    ///
    /// # Errors
    /// Returns an error when the simulator runner reports a failure.
    pub(crate) async fn finish(self) -> TaskResult {
        self.bridge.finish().await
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
