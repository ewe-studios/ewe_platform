//! Shared Android acceptance driver for Component Explorer specifications.
//!
//! Supports both [`VisualRenderMode::OnDevice`] (local on-device Rust/JNI frames) and
//! [`VisualRenderMode::ServerRendered`] (loopback HTTP server reachable from the emulator
//! at `10.0.2.2:<port>`).

use std::{
    collections::{HashMap, HashSet},
    env,
    path::Path,
    sync::{Mutex, MutexGuard, OnceLock, PoisonError},
    thread,
    time::{Duration, Instant},
};

use foundation_ui_native::inspect::visual::{
    encode_adb_input_text, AndroidBounds, AndroidUiConfig, AndroidUiDriver, AndroidUiHierarchy,
    AndroidUiNode, VisualRenderMode,
};

use crate::browser::{serve_loopback, Loopback};

type VerifiedPackageSet = HashSet<(Option<String>, String)>;

static ANDROID_DEVICE_LOCK: Mutex<()> = Mutex::new(());
static LAUNCHER_ACTIVITY_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
static VERIFIED_PACKAGES: OnceLock<Mutex<VerifiedPackageSet>> = OnceLock::new();
static ANDROID_SESSION_POOL: OnceLock<Mutex<Option<PooledAndroidSession>>> = OnceLock::new();

struct PooledAndroidSession {
    ui: AndroidUiDriver,
    mode: VisualRenderMode,
    package: String,
    index_path: String,
    server_actions: Option<String>,
    endpoint: Option<String>,
    server: Option<Loopback>,
}

impl PooledAndroidSession {
    fn shutdown(mut self) {
        let _ = self.ui.force_stop(&self.package);
        let _ = self.server.take();
        self.ui.shutdown_session();
    }
}

#[cfg(unix)]
extern "C" fn drain_android_session_pool_at_exit() {
    if let Some(pool) = ANDROID_SESSION_POOL.get() {
        if let Some(session) = pool.lock().unwrap_or_else(PoisonError::into_inner).take() {
            session.shutdown();
        }
    }
}

#[cfg(unix)]
extern "C" {
    fn atexit(cb: extern "C" fn()) -> std::ffi::c_int;
}

fn android_session_pool() -> &'static Mutex<Option<PooledAndroidSession>> {
    ANDROID_SESSION_POOL.get_or_init(|| {
        #[cfg(unix)]
        {
            // SAFETY: `drain_android_session_pool_at_exit` is a static `extern "C"` function
            // that cleanly stops any idle pooled Android session on process exit.
            unsafe {
                let _ = atexit(drain_android_session_pool_at_exit);
            }
        }
        Mutex::new(None)
    })
}

fn take_pooled_session() -> Option<PooledAndroidSession> {
    android_session_pool()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
}

fn return_pooled_session(session: PooledAndroidSession) {
    let previous = android_session_pool()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .replace(session);
    if let Some(old) = previous {
        old.shutdown();
    }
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

fn ensure_package_verified(
    ui: &AndroidUiDriver,
    serial: Option<&str>,
    package: &str,
    mode: VisualRenderMode,
) -> Result<(), String> {
    let key = (serial.map(ToOwned::to_owned), package.to_owned());
    let cache = VERIFIED_PACKAGES.get_or_init(|| Mutex::new(HashSet::new()));
    if cache
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(&key)
    {
        return Ok(());
    }
    if !ui.is_device_ready() {
        return Err(format!(
            "No ready Android device found for serial {serial:?}"
        ));
    }
    if !ui.is_package_installed(package)? {
        return Err(format!(
            "Android package {package:?} for render mode {} is not installed on the target device",
            mode.slug()
        ));
    }
    cache
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(key);
    Ok(())
}

fn cached_launcher_activity(ui: &AndroidUiDriver, package: &str) -> Result<String, String> {
    let cache = LAUNCHER_ACTIVITY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(component) = cache
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(package)
        .cloned()
    {
        return Ok(component);
    }
    let resolved = ui.resolve_launcher_activity(package)?;
    cache
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(package.to_string(), resolved.clone());
    Ok(resolved)
}

fn start_explorer_server(config: &AndroidExplorerConfig) -> Result<(Loopback, String), String> {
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
    Ok((loopback, endpoint))
}

fn build_launch_extras(
    mode: VisualRenderMode,
    endpoint: Option<&str>,
    config: &AndroidExplorerConfig,
) -> Vec<(String, String)> {
    match mode {
        VisualRenderMode::OnDevice => Vec::new(),
        VisualRenderMode::ServerRendered => {
            let mut extras = Vec::new();
            if let Some(url) = endpoint {
                extras.push(("server".to_string(), url.to_string()));
            }
            extras.push(("index_path".to_string(), config.index_path.clone()));
            if let Some(actions) = &config.server_actions {
                extras.push(("server_actions".to_string(), actions.clone()));
            }
            extras
        }
    }
}

fn force_stop_and_wait(ui: &AndroidUiDriver, package: &str) -> Result<(), String> {
    ui.force_stop(package)?;
    let stop_deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < stop_deadline {
        let still_running = ui
            .shell(&["pidof", package])
            .is_ok_and(|output| !output.trim().is_empty());
        if !still_running {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    Ok(())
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
    /// Reuse one persistent `adb shell`, animation override, loopback server, and warm activity
    /// restart across tests in the same process (default: `true`).
    pub reuse_session: bool,
    /// Pause after launching the activity before polling the catalog (default: 150 milliseconds).
    pub post_launch_settle: Duration,
    /// Pause after typing a catalog search query before reading results (default: 200 milliseconds).
    pub search_settle: Duration,
}

impl Default for AndroidExplorerConfig {
    fn default() -> Self {
        Self {
            ui: AndroidUiConfig::default()
                .with_settle_stable_dumps(1)
                .with_settle_interval(Duration::from_millis(100)),
            on_device_package: "io.ewe.examples.componentexplorer.local".to_string(),
            server_rendered_package: "io.ewe.examples.componentexplorer".to_string(),
            emulator_host_address: "10.0.2.2".to_string(),
            index_path: "/catalog/frame".to_string(),
            server_actions: None,
            reuse_session: true,
            post_launch_settle: Duration::from_millis(150),
            search_settle: Duration::from_millis(200),
        }
    }
}

impl AndroidExplorerConfig {
    /// Build explorer configuration from environment variables (`EWE_ANDROID_SERIAL`,
    /// `ANDROID_HOME`, `EWE_ANDROID_LOCAL_PACKAGE`, `EWE_ANDROID_SERVER_PACKAGE`,
    /// `EWE_ANDROID_REUSE_SESSION`).
    #[must_use]
    pub fn from_env() -> Self {
        let mut config = Self {
            ui: AndroidUiConfig::from_env()
                .with_settle_stable_dumps(1)
                .with_settle_interval(Duration::from_millis(100)),
            reuse_session: env_flag_enabled("EWE_ANDROID_REUSE_SESSION", true),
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
/// Serializes access to the target Android device across tests, pools the persistent `adb shell`,
/// animation scale override, and loopback server across tests in the same process, and caches
/// hierarchy dumps between UI mutations using [`AndroidUiDriver::action_epoch`].
#[allow(
    dead_code,
    reason = "Shared driver exposes the full primitive surface for all control specifications"
)]
pub(crate) struct AndroidExplorerDriver {
    ui: Option<AndroidUiDriver>,
    mode: VisualRenderMode,
    package: String,
    config: AndroidExplorerConfig,
    endpoint: Option<String>,
    server: Option<Loopback>,
    cached_hierarchy: Mutex<Option<(u64, AndroidUiHierarchy)>>,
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
    /// Reuses a healthy pooled session and performs a warm activity clear-task restart when
    /// `config.reuse_session` is enabled, falling back to `force_stop` and a cold launch only
    /// when the package changes or warm restart fails.
    ///
    /// # Errors
    /// Returns an error when the device is unavailable, the package is missing, or launch fails.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn launch_with_config(
        mode: VisualRenderMode,
        config: AndroidExplorerConfig,
    ) -> Result<Self, String> {
        let device_lock = ANDROID_DEVICE_LOCK
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let package = config.package_for(mode).to_string();

        let (ui, server, endpoint, reused_same_package) = if config.reuse_session {
            if let Some(mut pooled) = take_pooled_session() {
                let compatible_ui =
                    pooled.ui.config() == &config.ui && pooled.ui.is_session_healthy();
                if compatible_ui {
                    let same_package = pooled.package == package && pooled.mode == mode;
                    let same_server = same_package
                        && pooled.index_path == config.index_path
                        && pooled.server_actions == config.server_actions
                        && (mode == VisualRenderMode::OnDevice || pooled.server.is_some());
                    if same_server {
                        (
                            pooled.ui,
                            pooled.server.take(),
                            pooled.endpoint.take(),
                            true,
                        )
                    } else {
                        // Package or server configuration changed: stop previous app and server,
                        // but keep the healthy persistent adb shell and animation override.
                        let _ = pooled.ui.force_stop(&pooled.package);
                        let _ = pooled.server.take();
                        let (srv, ep) = match mode {
                            VisualRenderMode::OnDevice => (None, None),
                            VisualRenderMode::ServerRendered => {
                                let (s, e) = start_explorer_server(&config)?;
                                (Some(s), Some(e))
                            }
                        };
                        (pooled.ui, srv, ep, false)
                    }
                } else {
                    pooled.shutdown();
                    let fresh_ui = AndroidUiDriver::new(config.ui.clone());
                    let (srv, ep) = match mode {
                        VisualRenderMode::OnDevice => (None, None),
                        VisualRenderMode::ServerRendered => {
                            let (s, e) = start_explorer_server(&config)?;
                            (Some(s), Some(e))
                        }
                    };
                    (fresh_ui, srv, ep, false)
                }
            } else {
                let fresh_ui = AndroidUiDriver::new(config.ui.clone());
                let (srv, ep) = match mode {
                    VisualRenderMode::OnDevice => (None, None),
                    VisualRenderMode::ServerRendered => {
                        let (s, e) = start_explorer_server(&config)?;
                        (Some(s), Some(e))
                    }
                };
                (fresh_ui, srv, ep, false)
            }
        } else {
            if let Some(pooled) = take_pooled_session() {
                pooled.shutdown();
            }
            let fresh_ui = AndroidUiDriver::new(config.ui.clone());
            let (srv, ep) = match mode {
                VisualRenderMode::OnDevice => (None, None),
                VisualRenderMode::ServerRendered => {
                    let (s, e) = start_explorer_server(&config)?;
                    (Some(s), Some(e))
                }
            };
            (fresh_ui, srv, ep, false)
        };

        ensure_package_verified(&ui, config.ui.serial.as_deref(), &package, mode)?;
        let _ = ui.disable_system_animations();

        let extras = build_launch_extras(mode, endpoint.as_deref(), &config);
        let extra_refs: Vec<(&str, &str)> = extras
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let component = cached_launcher_activity(&ui, &package)?;

        let launched_warm =
            reused_same_package && ui.launch_component_warm(&component, &extra_refs).is_ok();
        if !launched_warm {
            force_stop_and_wait(&ui, &package)?;
            ui.launch_component(&component, &extra_refs)?;
        }
        thread::sleep(config.post_launch_settle);

        let driver = Self {
            ui: Some(ui),
            mode,
            package,
            config,
            endpoint,
            server,
            cached_hierarchy: Mutex::new(None),
            _device_lock: device_lock,
        };

        driver.wait_for("Component Explorer catalog ready", |hierarchy| {
            let ready = hierarchy.by_id("mobile-catalog-search").is_some()
                || hierarchy.by_id("component-search").is_some()
                || hierarchy.by_text("Components").is_some()
                || hierarchy.by_text("Find a component").is_some()
                || hierarchy.by_text("Search components").is_some();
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
    pub(crate) fn ui(&self) -> &AndroidUiDriver {
        self.ui
            .as_ref()
            .expect("Active AndroidUiDriver must exist before close")
    }

    fn cached_hierarchy_if_fresh(&self) -> Option<AndroidUiHierarchy> {
        let epoch = self.ui().action_epoch();
        let guard = self
            .cached_hierarchy
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        guard
            .as_ref()
            .filter(|(cached_epoch, _)| *cached_epoch == epoch)
            .map(|(_, hierarchy)| hierarchy.clone())
    }

    fn store_cached_hierarchy(&self, epoch: u64, hierarchy: &AndroidUiHierarchy) {
        if epoch == self.ui().action_epoch() {
            *self
                .cached_hierarchy
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some((epoch, hierarchy.clone()));
        }
    }

    fn invalidate_cache(&self) {
        *self
            .cached_hierarchy
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
    }

    fn current_hierarchy(&self) -> Result<AndroidUiHierarchy, String> {
        if let Some(cached) = self.cached_hierarchy_if_fresh() {
            return Ok(cached);
        }
        self.dump_hierarchy()
    }

    /// Open a named component panel from the Component Explorer catalog.
    ///
    /// If the target panel is already open, returns immediately. If another detail panel is open,
    /// taps `mobile-detail-back` to return to the catalog first. Filters the catalog using the
    /// search input, scrolls through matching cards if needed, taps the exact match, and waits
    /// for `panel-title` or `panel-content` to appear.
    ///
    /// # Errors
    /// Returns an error when the search field, component card, or panel title does not appear.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn open_component(&mut self, name: &str) -> Result<(), String> {
        let initial = self.current_hierarchy()?;
        if let Some(back_node) = initial
            .by_id("mobile-detail-back")
            .filter(|node| self.ui().is_node_in_viewport(node, &initial))
        {
            let already_target = initial
                .by_id("panel-title")
                .is_some_and(|node| node.effective_text() == name);
            if already_target {
                return Ok(());
            }
            let (bx, by) = back_node.bounds.center();
            self.ui().tap_point(bx, by)?;
            self.invalidate_cache();
        }

        let find_search = |hierarchy: &AndroidUiHierarchy| {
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
        };

        let search_node = self.wait_for("catalog search input", find_search)?;
        let (sx, sy) = search_node.bounds.center();
        let needs_clear = !matches!(
            search_node.text.as_str(),
            "" | "Find a component" | "Search components" | "Search stories"
        );
        if needs_clear {
            let cleared_with_button = self
                .cached_hierarchy_if_fresh()
                .and_then(|hierarchy| hierarchy.by_text("Clear search").cloned())
                .is_some_and(|clear_btn| {
                    let (cx, cy) = clear_btn.bounds.center();
                    self.ui().tap_point(cx, cy).is_ok()
                });
            self.ui().tap_point(sx, sy)?;
            if !cleared_with_button {
                thread::sleep(Duration::from_millis(80));
                self.ui()
                    .clear_focused_text(search_node.text.chars().count())?;
            }
            self.ui().input_text(name)?;
            let _ = self.ui().press_key("KEYCODE_ENTER");
        } else {
            let encoded = encode_adb_input_text(name);
            let compound = format!(
                "input tap {sx} {sy} && sleep 0.1 && input text {encoded} && input keyevent KEYCODE_ENTER"
            );
            self.invalidate_cache();
            self.ui().shell(&[&compound])?;
            // Advance action_epoch via press_key/input_text? Compound bypassed bump; invalidate cache
            // and let dump_hierarchy refresh cleanly.
            self.invalidate_cache();
        }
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

        let ui = self.ui();
        let find_card = |hierarchy: &AndroidUiHierarchy| {
            hierarchy
                .by_id(&mobile_item_exact)
                .or_else(|| hierarchy.by_id(&mobile_item_slug))
                .or_else(|| hierarchy.by_id(&mobile_item_kebab))
                .or_else(|| hierarchy.by_id(name))
                .filter(|node| ui.is_node_in_viewport(node, hierarchy))
                .or_else(|| {
                    hierarchy.nodes.iter().find(|node| {
                        ui.is_node_in_viewport(node, hierarchy)
                            && node.class_name != "android.widget.EditText"
                            && node.text == name
                    })
                })
                .cloned()
        };

        let mut card = None;
        let mut last_fp = None;
        if let Ok(hierarchy) = self.dump_hierarchy() {
            if let Some(found) = find_card(&hierarchy) {
                card = Some(found);
            } else {
                last_fp = Some(hierarchy.fingerprint());
            }
        }

        if card.is_none() {
            let max_steps = self.ui().config().max_scroll_steps;
            let pause = self
                .ui()
                .config()
                .poll_initial_interval
                .min(self.ui().config().poll_interval);
            for _ in 0..max_steps {
                let _ = self.ui().scroll_down(Some(&self.package));
                thread::sleep(pause);
                if let Ok(hierarchy) = self.dump_hierarchy() {
                    if let Some(found) = find_card(&hierarchy) {
                        card = Some(found);
                        break;
                    }
                    let fp = hierarchy.fingerprint();
                    if last_fp == Some(fp) {
                        break;
                    }
                    last_fp = Some(fp);
                }
            }
        }

        let card = match card {
            Some(found) => found,
            None => self.wait_for(&format!("catalog card {name:?}"), find_card)?,
        };
        let (cx, cy) = card.bounds.center();
        self.ui().tap_point(cx, cy)?;
        self.invalidate_cache();

        self.wait_for(&format!("panel {name:?} opened"), |hierarchy| {
            let title_matches = hierarchy
                .by_id("panel-title")
                .is_some_and(|node| node.effective_text() == name);
            let content_ready = hierarchy.by_id("panel-content").is_some()
                || hierarchy.by_id("component-panel").is_some();
            (title_matches || content_ready).then_some(())
        })?;
        Ok(())
    }

    /// Tap an element by its `id`, scrolling it into view if necessary.
    pub(crate) fn tap(&self, id: &str) -> Result<AndroidUiNode, String> {
        if let Some(hierarchy) = self.cached_hierarchy_if_fresh() {
            if let Some(node) = hierarchy
                .by_id(id)
                .filter(|node| self.ui().is_node_in_viewport(node, &hierarchy))
                .cloned()
            {
                let (x, y) = node.bounds.center();
                self.ui().tap_point(x, y)?;
                self.invalidate_cache();
                return Ok(node);
            }
        }
        self.invalidate_cache();
        self.ui().tap_id(Some(&self.package), id)
    }

    /// Tap an element matching exact visible `text` or `content-desc`.
    pub(crate) fn tap_text(&self, text: &str) -> Result<AndroidUiNode, String> {
        if let Some(hierarchy) = self.cached_hierarchy_if_fresh() {
            if let Some(node) = hierarchy
                .by_text(text)
                .filter(|node| self.ui().is_node_in_viewport(node, &hierarchy))
                .cloned()
            {
                let (x, y) = node.bounds.center();
                self.ui().tap_point(x, y)?;
                self.invalidate_cache();
                return Ok(node);
            }
        }
        self.invalidate_cache();
        self.ui().tap_text(Some(&self.package), text)
    }

    /// Tap an element by `id`, clear any existing value, and type `text`.
    pub(crate) fn type_text(&self, id: &str, text: &str) -> Result<(), String> {
        self.invalidate_cache();
        self.ui().type_into_id(Some(&self.package), id, text)
    }

    /// Tap an element by `id` and clear its text.
    pub(crate) fn clear_text(&self, id: &str) -> Result<(), String> {
        self.invalidate_cache();
        self.ui().clear_text_by_id(Some(&self.package), id)
    }

    /// Send an Android key event such as `KEYCODE_ENTER` or `KEYCODE_TAB`.
    pub(crate) fn press_key(&self, keycode: &str) -> Result<(), String> {
        self.invalidate_cache();
        self.ui().press_key(keycode)
    }

    /// Press the Android system Back button (`KEYCODE_BACK`).
    pub(crate) fn press_back(&self) -> Result<(), String> {
        self.invalidate_cache();
        self.ui().press_back()
    }

    /// Scroll vertically until element `id` is visible inside the viewport.
    pub(crate) fn scroll_to(&self, id: &str) -> Result<AndroidUiNode, String> {
        self.scroll_until_visible(id)
    }

    /// Scroll vertically until element `id` is visible inside the viewport, stopping early when
    /// scroll stalls.
    pub(crate) fn scroll_until_visible(&self, id: &str) -> Result<AndroidUiNode, String> {
        if let Some(hierarchy) = self.cached_hierarchy_if_fresh() {
            if let Some(node) = hierarchy
                .by_id(id)
                .filter(|node| self.ui().is_node_in_viewport(node, &hierarchy))
                .cloned()
            {
                return Ok(node);
            }
        }
        self.invalidate_cache();
        self.ui().scroll_until_visible(Some(&self.package), id)
    }

    /// Scroll down one page within the active viewport.
    pub(crate) fn scroll_down(&self) -> Result<(), String> {
        self.invalidate_cache();
        self.ui().scroll_down(Some(&self.package))
    }

    /// Scroll up one page within the active viewport.
    pub(crate) fn scroll_up(&self) -> Result<(), String> {
        self.invalidate_cache();
        self.ui().scroll_up(Some(&self.package))
    }

    /// Dump and parse a fresh UI hierarchy for the active package and update the cache.
    pub(crate) fn dump_hierarchy(&self) -> Result<AndroidUiHierarchy, String> {
        let epoch = self.ui().action_epoch();
        let hierarchy = self.ui().dump_hierarchy(Some(&self.package))?;
        self.store_cached_hierarchy(epoch, &hierarchy);
        Ok(hierarchy)
    }

    /// Read the node matching `id`, if present.
    pub(crate) fn node(&self, id: &str) -> Result<Option<AndroidUiNode>, String> {
        Ok(self.current_hierarchy()?.by_id(id).cloned())
    }

    /// Read effective text for element `id`, if present.
    pub(crate) fn text(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.node(id)?.map(|node| node.effective_text().to_string()))
    }

    /// Read the `checked` flag for element `id`, if present.
    pub(crate) fn is_checked(&self, id: &str) -> Result<Option<bool>, String> {
        Ok(self.node(id)?.map(|node| node.checked))
    }

    /// Read the disabled state (`!enabled`) for element `id`, if present.
    pub(crate) fn is_disabled(&self, id: &str) -> Result<Option<bool>, String> {
        Ok(self.node(id)?.map(|node| node.is_disabled()))
    }

    /// Read the `selected` flag for element `id`, if present.
    pub(crate) fn is_selected(&self, id: &str) -> Result<Option<bool>, String> {
        Ok(self.node(id)?.map(|node| node.selected))
    }

    /// Return true when element `id` is present and has non-empty bounds.
    pub(crate) fn is_visible(&self, id: &str) -> Result<bool, String> {
        Ok(self.node(id)?.is_some_and(|node| node.is_visible()))
    }

    /// Read the screen-pixel bounds for element `id`, if present.
    pub(crate) fn bounds(&self, id: &str) -> Result<Option<AndroidBounds>, String> {
        Ok(self.node(id)?.map(|node| node.bounds))
    }

    /// Poll the UI hierarchy until `predicate` returns `Some(value)`.
    pub(crate) fn wait_for<T>(
        &self,
        description: &str,
        mut predicate: impl FnMut(&AndroidUiHierarchy) -> Option<T>,
    ) -> Result<T, String> {
        if let Some(cached) = self.cached_hierarchy_if_fresh() {
            if let Some(value) = predicate(&cached) {
                return Ok(value);
            }
        }
        let mut matched_snapshot: Option<(u64, AndroidUiHierarchy)> = None;
        let epoch_before = self.ui().action_epoch();
        let result = self
            .ui()
            .wait_for(Some(&self.package), description, |hierarchy| {
                let value = predicate(hierarchy)?;
                matched_snapshot = Some((epoch_before, hierarchy.clone()));
                Some(value)
            })?;
        if let Some((epoch, hierarchy)) = matched_snapshot {
            self.store_cached_hierarchy(epoch, &hierarchy);
        }
        Ok(result)
    }

    /// Wait for element `id` to appear in the hierarchy.
    pub(crate) fn wait_for_id(&self, id: &str) -> Result<AndroidUiNode, String> {
        self.wait_for(&format!("element id {id:?}"), |hierarchy| {
            hierarchy.by_id(id).cloned()
        })
    }

    /// Wait for element `id` to disappear from the hierarchy.
    pub(crate) fn wait_for_id_absent(&self, id: &str) -> Result<(), String> {
        self.wait_for(&format!("element id {id:?} absent"), |hierarchy| {
            hierarchy.by_id(id).is_none().then_some(())
        })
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

    /// Wait until the UI settles after a mutation and cache the resulting hierarchy.
    pub(crate) fn wait_for_settled(&self) -> Result<AndroidUiHierarchy, String> {
        if let Some(cached) = self.cached_hierarchy_if_fresh() {
            return Ok(cached);
        }
        let settle_pause = self.ui().config().settle_interval;
        if !settle_pause.is_zero() {
            thread::sleep(settle_pause);
        }
        let epoch = self.ui().action_epoch();
        let settled = self.ui().wait_for_settled(Some(&self.package))?;
        self.store_cached_hierarchy(epoch, &settled);
        Ok(settled)
    }

    /// Capture the full Android display as PNG bytes.
    pub(crate) fn capture_screenshot(&self) -> Result<Vec<u8>, String> {
        self.ui().capture_screenshot()
    }

    /// Capture the full Android display and save it to `path`.
    pub(crate) fn capture_screenshot_to(&self, path: &Path) -> Result<(), String> {
        self.ui().capture_screenshot_to(path)
    }

    /// Return the healthy session to the pool when `reuse_session` is enabled, or force-stop
    /// the application and shut down any loopback server otherwise.
    pub(crate) fn close(mut self) -> Result<(), String> {
        let Some(ui) = self.ui.take() else {
            return Ok(());
        };
        if self.config.reuse_session && ui.is_session_healthy() {
            return_pooled_session(PooledAndroidSession {
                ui,
                mode: self.mode,
                package: std::mem::take(&mut self.package),
                index_path: std::mem::take(&mut self.config.index_path),
                server_actions: self.config.server_actions.take(),
                endpoint: self.endpoint.take(),
                server: self.server.take(),
            });
            return Ok(());
        }
        let stop_result = ui.force_stop(&self.package);
        let _ = self.server.take();
        ui.shutdown_session();
        stop_result
    }
}

impl Drop for AndroidExplorerDriver {
    fn drop(&mut self) {
        let Some(ui) = self.ui.take() else {
            return;
        };
        if self.config.reuse_session && ui.is_session_healthy() {
            return_pooled_session(PooledAndroidSession {
                ui,
                mode: self.mode,
                package: std::mem::take(&mut self.package),
                index_path: std::mem::take(&mut self.config.index_path),
                server_actions: self.config.server_actions.take(),
                endpoint: self.endpoint.take(),
                server: self.server.take(),
            });
            return;
        }
        let _ = ui.force_stop(&self.package);
        let _ = self.server.take();
        ui.shutdown_session();
    }
}
