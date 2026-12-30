//! Shared Android acceptance driver for Component Explorer specifications.
//!
//! Supports both [`VisualRenderMode::OnDevice`] (local on-device Rust/JNI frames) and
//! [`VisualRenderMode::ServerRendered`] (loopback HTTP server reachable from the emulator
//! at `10.0.2.2:<port>`).

use std::{
    collections::HashMap,
    env,
    path::Path,
    sync::{Mutex, MutexGuard, OnceLock},
    thread,
    time::{Duration, Instant},
};

use foundation_ui_native::inspect::visual::{
    AndroidBounds, AndroidUiConfig, AndroidUiDriver, AndroidUiHierarchy, AndroidUiNode,
    VisualRenderMode,
};

use crate::browser::{serve_loopback, Loopback};

static ANDROID_DEVICE_LOCK: Mutex<()> = Mutex::new(());
static LAUNCHER_ACTIVITY_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn cached_launcher_activity(ui: &AndroidUiDriver, package: &str) -> Result<String, String> {
    let cache = LAUNCHER_ACTIVITY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(component) = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(package)
        .cloned()
    {
        return Ok(component);
    }
    let resolved = ui.resolve_launcher_activity(package)?;
    cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(package.to_string(), resolved.clone());
    Ok(resolved)
}

/// Configuration for [`AndroidExplorerDriver`].
///
/// All package names, host addresses, and settle durations are configurable fields
/// with documented defaults.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AndroidExplorerConfig {
    /// Underlying reusable Android UI automation configuration.
    pub ui: AndroidUiConfig,
    /// Android package name used in [`VisualRenderMode::OnDevice`] mode.
    pub on_device_package: String,
    /// Android package name used in [`VisualRenderMode::ServerRendered`] mode.
    pub server_rendered_package: String,
    /// Host address reachable from the Android emulator for loopback servers (default: `10.0.2.2`).
    pub emulator_host_address: String,
    /// Initial route passed via `index_path` intent extra in server-rendered mode.
    pub index_path: String,
    /// Optional comma-separated `server_actions` override passed to the activity.
    pub server_actions: Option<String>,
    /// Pause after launching the activity before polling the catalog (default: 500 milliseconds).
    pub post_launch_settle: Duration,
    /// Pause after typing a catalog search query before tapping the result (default: 400 milliseconds).
    pub search_settle: Duration,
}

impl Default for AndroidExplorerConfig {
    fn default() -> Self {
        Self {
            ui: AndroidUiConfig::default(),
            on_device_package: "io.ewe.examples.componentexplorer.local".to_string(),
            server_rendered_package: "io.ewe.examples.componentexplorer".to_string(),
            emulator_host_address: "10.0.2.2".to_string(),
            index_path: "/catalog/frame".to_string(),
            server_actions: None,
            post_launch_settle: Duration::from_millis(500),
            search_settle: Duration::from_millis(400),
        }
    }
}

impl AndroidExplorerConfig {
    /// Build explorer configuration from environment variables (`EWE_ANDROID_SERIAL`,
    /// `ANDROID_HOME`, `EWE_ANDROID_LOCAL_PACKAGE`, `EWE_ANDROID_SERVER_PACKAGE`).
    #[must_use]
    pub fn from_env() -> Self {
        let mut config = Self {
            ui: AndroidUiConfig::from_env(),
            ..Self::default()
        };
        if let Ok(local_pkg) = env::var("EWE_ANDROID_LOCAL_PACKAGE") {
            let trimmed = local_pkg.trim();
            if !trimmed.is_empty() {
                config.on_device_package = trimmed.to_string();
            }
        }
        if let Ok(server_pkg) = env::var("EWE_ANDROID_SERVER_PACKAGE") {
            let trimmed = server_pkg.trim();
            if !trimmed.is_empty() {
                config.server_rendered_package = trimmed.to_string();
            }
        }
        config
    }

    /// Return the Android package name for the requested render mode.
    #[must_use]
    pub fn package_for(&self, mode: VisualRenderMode) -> &str {
        match mode {
            VisualRenderMode::OnDevice => &self.on_device_package,
            VisualRenderMode::ServerRendered => &self.server_rendered_package,
        }
    }
}

/// Live Android acceptance driver for Component Explorer controls.
///
/// Serializes access to the target Android device across tests, manages the optional
/// loopback server for [`VisualRenderMode::ServerRendered`], and exposes clean element
/// operations keyed by element `id`.
#[allow(
    dead_code,
    reason = "Shared driver exposes the full primitive surface for all control specifications"
)]
pub(crate) struct AndroidExplorerDriver {
    ui: AndroidUiDriver,
    mode: VisualRenderMode,
    package: String,
    config: AndroidExplorerConfig,
    server: Option<Loopback>,
    _device_lock: MutexGuard<'static, ()>,
}

#[allow(
    dead_code,
    reason = "Shared driver exposes the full primitive surface for all control specifications"
)]
impl AndroidExplorerDriver {
    /// Launch Component Explorer on Android using environment defaults for `mode`.
    ///
    /// # Errors
    /// Returns an error when no Android device is ready, the mode package is not installed,
    /// the loopback server fails to start, or the catalog fails to load.
    pub(crate) fn launch(mode: VisualRenderMode) -> Result<Self, String> {
        Self::launch_with_config(mode, AndroidExplorerConfig::from_env())
    }

    /// Launch Component Explorer on Android with explicit configuration for `mode`.
    ///
    /// # Errors
    /// Returns an error when the device is unavailable, the package is missing, or launch fails.
    pub(crate) fn launch_with_config(
        mode: VisualRenderMode,
        config: AndroidExplorerConfig,
    ) -> Result<Self, String> {
        let device_lock = ANDROID_DEVICE_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ui = AndroidUiDriver::new(config.ui.clone());
        if !ui.is_device_ready() {
            return Err(format!(
                "No ready Android device found for serial {:?}",
                config.ui.serial
            ));
        }

        let package = config.package_for(mode).to_string();
        if !ui.is_package_installed(&package)? {
            return Err(format!(
                "Android package {package:?} for render mode {} is not installed on the target device",
                mode.slug()
            ));
        }

        ui.force_stop(&package)?;
        let stop_deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < stop_deadline {
            let still_running = ui
                .shell(&["pidof", &package])
                .map(|output| !output.trim().is_empty())
                .unwrap_or(false);
            if !still_running {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }

        let (server, extras) = match mode {
            VisualRenderMode::OnDevice => (None, Vec::new()),
            VisualRenderMode::ServerRendered => {
                let ctx = foundation_core::env::host();
                ctx.store(component_explorer::CalendarToday(
                    foundation_ui::components::fields::CalendarDate::new(2026, 12, 16)
                        .expect("Valid deterministic acceptance test date"),
                ));
                let app = component_explorer::server::app(ctx)
                    .map_err(|error| format!("Build component_explorer server app: {error}"))?;
                let (loopback, address) = serve_loopback(app);
                let endpoint = format!(
                    "http://{}:{}/",
                    config.emulator_host_address,
                    address.port()
                );
                let mut extras = vec![
                    ("server".to_string(), endpoint),
                    ("index_path".to_string(), config.index_path.clone()),
                ];
                if let Some(actions) = &config.server_actions {
                    extras.push(("server_actions".to_string(), actions.clone()));
                }
                (Some(loopback), extras)
            }
        };

        let extra_refs: Vec<(&str, &str)> = extras
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let component = cached_launcher_activity(&ui, &package)?;
        ui.launch_component(&component, &extra_refs)?;
        thread::sleep(config.post_launch_settle);

        let driver = Self {
            ui,
            mode,
            package,
            config,
            server,
            _device_lock: device_lock,
        };

        driver.wait_for("Component Explorer catalog ready", |hierarchy| {
            let ready = hierarchy.by_text("Components").is_some()
                || hierarchy.by_text("Find a component").is_some()
                || hierarchy.by_text("Search components").is_some()
                || hierarchy.by_id("component-search").is_some()
                || hierarchy.by_id("mobile-catalog-search").is_some();
            ready.then_some(())
        })?;

        Ok(driver)
    }

    /// Return the active [`VisualRenderMode`].
    #[must_use]
    pub(crate) const fn mode(&self) -> VisualRenderMode {
        self.mode
    }

    /// Return the targeted Android package name.
    #[must_use]
    pub(crate) fn package(&self) -> &str {
        &self.package
    }

    /// Return a reference to the underlying reusable [`AndroidUiDriver`].
    #[must_use]
    pub(crate) const fn ui(&self) -> &AndroidUiDriver {
        &self.ui
    }

    /// Open a named component panel from the Component Explorer catalog.
    ///
    /// Filters the catalog using the search input and taps the matching component card,
    /// then waits for `panel-title` to display `name`.
    ///
    /// # Errors
    /// Returns an error when the search field, component card, or panel title does not appear.
    pub(crate) fn open_component(&mut self, name: &str) -> Result<(), String> {
        let search_node = self.wait_for("catalog search input", |hierarchy| {
            hierarchy
                .by_id("mobile-catalog-search")
                .or_else(|| hierarchy.by_id("component-search"))
                .or_else(|| {
                    hierarchy
                        .by_class("android.widget.EditText")
                        .into_iter()
                        .find(|node| node.is_visible())
                })
                .cloned()
        })?;
        let (sx, sy) = search_node.bounds.center();
        self.ui.tap_point(sx, sy)?;
        thread::sleep(self.ui.config().poll_interval);
        if !matches!(
            search_node.text.as_str(),
            "" | "Find a component" | "Search components" | "Search stories"
        ) {
            self.ui
                .clear_focused_text(search_node.text.chars().count())?;
        }
        self.ui.input_text(name)?;
        let _ = self.ui.press_key("KEYCODE_ENTER");
        thread::sleep(self.config.search_settle);

        let mobile_item_exact = format!("mobile-item-{name}");
        let mobile_item_slug = format!("mobile-item-{}", name.to_lowercase().replace(' ', "-"));
        let mut kebab = String::new();
        for (idx, ch) in name.chars().enumerate() {
            if ch == ' ' {
                if !kebab.ends_with('-') {
                    kebab.push('-');
                }
            } else if ch.is_uppercase() {
                if idx > 0 && !kebab.ends_with('-') {
                    kebab.push('-');
                }
                for lower in ch.to_lowercase() {
                    kebab.push(lower);
                }
            } else {
                kebab.push(ch);
            }
        }
        let mobile_item_kebab = format!("mobile-item-{kebab}");

        let find_card = |hierarchy: &AndroidUiHierarchy| {
            hierarchy
                .by_id(&mobile_item_exact)
                .or_else(|| hierarchy.by_id(&mobile_item_slug))
                .or_else(|| hierarchy.by_id(&mobile_item_kebab))
                .or_else(|| hierarchy.by_id(name))
                .filter(|node| node.is_visible())
                .or_else(|| {
                    hierarchy.nodes.iter().find(|node| {
                        node.is_visible()
                            && node.class_name != "android.widget.EditText"
                            && node.text == name
                    })
                })
                .cloned()
        };

        let card = if let Some(found) = self
            .dump_hierarchy()
            .ok()
            .and_then(|hierarchy| find_card(&hierarchy))
        {
            found
        } else {
            let _ = self.ui.scroll_down(Some(&self.package));
            self.wait_for(&format!("catalog card {name:?}"), find_card)?
        };
        let (cx, cy) = card.bounds.center();
        self.ui.tap_point(cx, cy)?;

        self.wait_for(&format!("panel {name:?} opened"), |hierarchy| {
            let title_matches = hierarchy
                .by_id("panel-title")
                .is_some_and(|node| node.effective_text() == name);
            let content_ready = hierarchy.by_id("panel-content").is_some()
                || hierarchy.by_id("component-panel").is_some();
            (title_matches || content_ready).then_some(())
        })?;
        let _ = self.wait_for_settled()?;
        Ok(())
    }

    /// Tap an element by its `id`, scrolling it into view if necessary.
    pub(crate) fn tap(&self, id: &str) -> Result<AndroidUiNode, String> {
        self.ui.tap_id(Some(&self.package), id)
    }

    /// Tap an element matching exact visible `text` or `content-desc`.
    pub(crate) fn tap_text(&self, text: &str) -> Result<AndroidUiNode, String> {
        self.ui.tap_text(Some(&self.package), text)
    }

    /// Tap an element by `id`, clear any existing value, and type `text`.
    pub(crate) fn type_text(&self, id: &str, text: &str) -> Result<(), String> {
        self.ui.type_into_id(Some(&self.package), id, text)
    }

    /// Tap an element by `id` and clear its text.
    pub(crate) fn clear_text(&self, id: &str) -> Result<(), String> {
        self.ui.clear_text_by_id(Some(&self.package), id)
    }

    /// Send an Android key event such as `KEYCODE_ENTER` or `KEYCODE_TAB`.
    pub(crate) fn press_key(&self, keycode: &str) -> Result<(), String> {
        self.ui.press_key(keycode)
    }

    /// Press the Android system Back button (`KEYCODE_BACK`).
    pub(crate) fn press_back(&self) -> Result<(), String> {
        self.ui.press_back()
    }

    /// Scroll vertically until element `id` is visible.
    pub(crate) fn scroll_to(&self, id: &str) -> Result<AndroidUiNode, String> {
        self.ui.scroll_until_visible(Some(&self.package), id)
    }

    /// Scroll vertically until element `id` is visible, stopping early when scroll stalls.
    pub(crate) fn scroll_until_visible(&self, id: &str) -> Result<AndroidUiNode, String> {
        self.ui.scroll_until_visible(Some(&self.package), id)
    }

    /// Scroll down one page within the active viewport.
    pub(crate) fn scroll_down(&self) -> Result<(), String> {
        self.ui.scroll_down(Some(&self.package))
    }

    /// Scroll up one page within the active viewport.
    pub(crate) fn scroll_up(&self) -> Result<(), String> {
        self.ui.scroll_up(Some(&self.package))
    }

    /// Dump and parse the current package's UI hierarchy.
    pub(crate) fn dump_hierarchy(&self) -> Result<AndroidUiHierarchy, String> {
        self.ui.dump_hierarchy(Some(&self.package))
    }

    /// Read the node matching `id`, if present.
    pub(crate) fn node(&self, id: &str) -> Result<Option<AndroidUiNode>, String> {
        self.ui.read_node(Some(&self.package), id)
    }

    /// Read effective text for element `id`, if present.
    pub(crate) fn text(&self, id: &str) -> Result<Option<String>, String> {
        self.ui.read_text(Some(&self.package), id)
    }

    /// Read the `checked` flag for element `id`, if present.
    pub(crate) fn is_checked(&self, id: &str) -> Result<Option<bool>, String> {
        self.ui.is_checked(Some(&self.package), id)
    }

    /// Read the disabled state (`!enabled`) for element `id`, if present.
    pub(crate) fn is_disabled(&self, id: &str) -> Result<Option<bool>, String> {
        self.ui.is_disabled(Some(&self.package), id)
    }

    /// Read the `selected` flag for element `id`, if present.
    pub(crate) fn is_selected(&self, id: &str) -> Result<Option<bool>, String> {
        self.ui.is_selected(Some(&self.package), id)
    }

    /// Return true when element `id` is present and has non-empty bounds.
    pub(crate) fn is_visible(&self, id: &str) -> Result<bool, String> {
        self.ui.is_visible(Some(&self.package), id)
    }

    /// Read the screen-pixel bounds for element `id`, if present.
    pub(crate) fn bounds(&self, id: &str) -> Result<Option<AndroidBounds>, String> {
        self.ui.bounds(Some(&self.package), id)
    }

    /// Poll the UI hierarchy until `predicate` returns `Some(value)`.
    pub(crate) fn wait_for<T>(
        &self,
        description: &str,
        predicate: impl FnMut(&AndroidUiHierarchy) -> Option<T>,
    ) -> Result<T, String> {
        self.ui
            .wait_for(Some(&self.package), description, predicate)
    }

    /// Wait for element `id` to appear in the hierarchy.
    pub(crate) fn wait_for_id(&self, id: &str) -> Result<AndroidUiNode, String> {
        self.ui.wait_for_id(Some(&self.package), id)
    }

    /// Wait for element `id` to disappear from the hierarchy.
    pub(crate) fn wait_for_id_absent(&self, id: &str) -> Result<(), String> {
        self.ui.wait_for_id_absent(Some(&self.package), id)
    }

    /// Wait until element `id` reports `expected` effective text.
    pub(crate) fn wait_for_text(&self, id: &str, expected: &str) -> Result<(), String> {
        self.wait_for(
            &format!("element {id:?} text == {expected:?}"),
            |hierarchy| {
                hierarchy
                    .by_id(id)
                    .is_some_and(|node| node.effective_text().trim() == expected)
                    .then_some(())
            },
        )
    }

    /// Wait until consecutive UI hierarchy dumps stabilize.
    pub(crate) fn wait_for_settled(&self) -> Result<AndroidUiHierarchy, String> {
        self.ui.wait_for_settled(Some(&self.package))
    }

    /// Capture the full Android display as PNG bytes.
    pub(crate) fn capture_screenshot(&self) -> Result<Vec<u8>, String> {
        self.ui.capture_screenshot()
    }

    /// Capture the full Android display and save it to `path`.
    pub(crate) fn capture_screenshot_to(&self, path: &Path) -> Result<(), String> {
        self.ui.capture_screenshot_to(path)
    }

    /// Force-stop the application and shut down any loopback server.
    pub(crate) fn close(mut self) -> Result<(), String> {
        let stop_result = self.ui.force_stop(&self.package);
        let _ = self.server.take();
        stop_result
    }
}

impl Drop for AndroidExplorerDriver {
    fn drop(&mut self) {
        let _ = self.ui.force_stop(&self.package);
        let _ = self.server.take();
    }
}
