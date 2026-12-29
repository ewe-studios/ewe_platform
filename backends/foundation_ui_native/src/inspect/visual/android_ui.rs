//! Reusable Android user interface (UI) automation driver over Android Debug Bridge (`adb`).
//!
//! This module provides hierarchy parsing (`uiautomator dump`), element queries by
//! identifier (`resource-id` / Compose `testTag`), touch and keyboard input, scroll-to-element,
//! settled-state waiting, and screenshot capture for any Android application under test.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use super::{
    crop_png,
    mobile::{run_command_with_timeout, AndroidVisualDriver},
    VisualCrop,
};

/// Configuration for [`AndroidUiDriver`].
///
/// Every timeout, poll interval, and gesture limit is configurable with documented defaults.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidUiConfig {
    /// Optional device serial passed to `adb -s <serial>`.
    pub serial: Option<String>,
    /// Path to the `adb` executable.
    pub adb_bin: PathBuf,
    /// Maximum duration for one `adb` command (default: 15 seconds, matching `AndroidVisualDriver`).
    pub command_timeout: Duration,
    /// Maximum duration to wait for an element or UI state predicate (default: 15 seconds).
    pub wait_timeout: Duration,
    /// Pause between `uiautomator dump` polls while waiting (default: 250 milliseconds).
    pub poll_interval: Duration,
    /// Pause between consecutive hierarchy dumps while waiting for a settled UI (default: 250 milliseconds).
    pub settle_interval: Duration,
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
}

impl Default for AndroidUiConfig {
    fn default() -> Self {
        Self {
            serial: None,
            adb_bin: PathBuf::from("adb"),
            command_timeout: Duration::from_secs(15),
            wait_timeout: Duration::from_secs(15),
            poll_interval: Duration::from_millis(250),
            settle_interval: Duration::from_millis(250),
            settle_stable_dumps: 2,
            max_scroll_steps: 10,
            scroll_duration_ms: 300,
            dump_remote_path: "/data/local/tmp/ewe-ui-hierarchy.xml".to_string(),
            clear_text_max_deletes: 64,
            fallback_viewport_width: 1080,
            fallback_viewport_height: 2400,
        }
    }
}

impl AndroidUiConfig {
    /// Build configuration from environment variables (`EWE_ANDROID_SERIAL` and `ANDROID_HOME`).
    #[must_use]
    pub fn from_env() -> Self {
        let mut config = Self::default();
        if let Ok(serial) = env::var("EWE_ANDROID_SERIAL") {
            let trimmed = serial.trim();
            if !trimmed.is_empty() {
                config.serial = Some(trimmed.to_string());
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

    /// Override the poll interval between hierarchy dumps.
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
    /// Accessibility `content-desc` attribute on this node.
    pub content_desc: String,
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
                let node = AndroidUiNode {
                    id,
                    resource_id,
                    class_name: attr("class").to_string(),
                    package,
                    text: text.clone(),
                    descendant_text: String::new(),
                    content_desc: attr("content-desc").to_string(),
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
}

/// Reusable Android UI automation driver backed by `adb` and `uiautomator`.
#[derive(Clone, Debug)]
pub struct AndroidUiDriver {
    config: AndroidUiConfig,
}

impl AndroidUiDriver {
    /// Construct a new driver from explicit configuration.
    #[must_use]
    pub const fn new(config: AndroidUiConfig) -> Self {
        Self { config }
    }

    /// Return the active driver configuration.
    #[must_use]
    pub const fn config(&self) -> &AndroidUiConfig {
        &self.config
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
    /// Returns an error when `adb shell pm path` fails to run.
    pub fn is_package_installed(&self, package: &str) -> Result<bool, String> {
        let output = self.run_adb_raw(&["shell", "pm", "path", package])?;
        Ok(output.success && String::from_utf8_lossy(&output.stdout).contains("package:"))
    }

    /// Stop `package` so the next launch starts from a fresh process state.
    ///
    /// # Errors
    /// Returns an error when `adb shell am force-stop` fails.
    pub fn force_stop(&self, package: &str) -> Result<(), String> {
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
        let mut args = vec![
            "am",
            "start",
            "-W",
            "-n",
            component.as_str(),
            "-a",
            "android.intent.action.MAIN",
            "-c",
            "android.intent.category.LAUNCHER",
        ];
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
    /// # Errors
    /// Returns an error when `uiautomator dump`, file read, or XML parsing fails.
    pub fn dump_hierarchy(
        &self,
        package_filter: Option<&str>,
    ) -> Result<AndroidUiHierarchy, String> {
        let remote = self.config.dump_remote_path.as_str();
        let dump_out = self.shell(&["uiautomator", "dump", remote])?;
        if !dump_out.contains(remote) {
            return Err(format!("Unexpected uiautomator dump output: {dump_out:?}"));
        }
        let xml = self.shell(&["cat", remote])?;
        let _ = self.shell(&["rm", "-f", remote]);
        AndroidUiHierarchy::parse_xml(&xml, package_filter)
    }

    /// Poll the UI hierarchy until `predicate` returns `Some(value)` or `wait_timeout` expires.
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
        let mut last_ids: Vec<String> = Vec::new();
        let mut last_texts: Vec<String> = Vec::new();
        let mut last_error: Option<String>;

        loop {
            match self.dump_hierarchy(package_filter) {
                Ok(hierarchy) => {
                    if let Some(value) = predicate(&hierarchy) {
                        return Ok(value);
                    }
                    last_ids = hierarchy
                        .ids()
                        .into_iter()
                        .take(16)
                        .map(str::to_string)
                        .collect();
                    last_texts = hierarchy
                        .visible_texts()
                        .into_iter()
                        .take(16)
                        .map(str::to_string)
                        .collect();
                    last_error = None;
                }
                Err(error) => {
                    last_error = Some(error);
                }
            }

            if started.elapsed() >= self.config.wait_timeout {
                return Err(format!(
                    "Timed out after {}ms waiting for {description} (last_error={last_error:?}, visible_ids={last_ids:?}, visible_texts={last_texts:?})",
                    self.config.wait_timeout.as_millis()
                ));
            }
            thread::sleep(self.config.poll_interval);
        }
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

    /// Wait until consecutive hierarchy dumps stop changing, indicating a settled UI state.
    ///
    /// # Errors
    /// Returns an error when the hierarchy never stabilizes within `wait_timeout`.
    pub fn wait_for_settled(
        &self,
        package_filter: Option<&str>,
    ) -> Result<AndroidUiHierarchy, String> {
        let required = self.config.settle_stable_dumps.max(1);
        let started = Instant::now();
        let mut previous: Option<AndroidUiHierarchy> = None;
        let mut stable_count = 0usize;

        loop {
            if let Ok(current) = self.dump_hierarchy(package_filter) {
                if previous.as_ref() == Some(&current) {
                    stable_count += 1;
                } else {
                    stable_count = 1;
                    previous = Some(current);
                }
                if stable_count >= required {
                    if let Some(settled) = previous {
                        return Ok(settled);
                    }
                }
            }
            if started.elapsed() >= self.config.wait_timeout {
                if let Some(last) = previous {
                    return Ok(last);
                }
                return Err(format!(
                    "Timed out after {}ms waiting for settled Android UI",
                    self.config.wait_timeout.as_millis()
                ));
            }
            thread::sleep(self.config.settle_interval);
        }
    }

    /// Tap a screen pixel coordinate `(x, y)`.
    ///
    /// # Errors
    /// Returns an error when `adb shell input tap` fails.
    pub fn tap_point(&self, x: i32, y: i32) -> Result<(), String> {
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
    /// Searches the current screen first, then scrolls down up to `max_scroll_steps`, and
    /// finally scrolls back up if the target was above the current scroll offset.
    ///
    /// # Errors
    /// Returns an error when `id` is not found after scrolling.
    pub fn scroll_to_id(
        &self,
        package_filter: Option<&str>,
        id: &str,
    ) -> Result<AndroidUiNode, String> {
        if let Ok(hierarchy) = self.dump_hierarchy(package_filter) {
            if let Some(node) = hierarchy.by_id(id).filter(|node| node.is_visible()) {
                return Ok(node.clone());
            }
        }

        for _ in 0..self.config.max_scroll_steps {
            self.scroll_down(package_filter)?;
            thread::sleep(self.config.poll_interval);
            if let Ok(hierarchy) = self.dump_hierarchy(package_filter) {
                if let Some(node) = hierarchy.by_id(id).filter(|node| node.is_visible()) {
                    return Ok(node.clone());
                }
            }
        }

        for _ in 0..self.config.max_scroll_steps {
            self.scroll_up(package_filter)?;
            thread::sleep(self.config.poll_interval);
            if let Ok(hierarchy) = self.dump_hierarchy(package_filter) {
                if let Some(node) = hierarchy.by_id(id).filter(|node| node.is_visible()) {
                    return Ok(node.clone());
                }
            }
        }

        Err(format!(
            "Element id {id:?} was not found after scrolling ({} steps)",
            self.config.max_scroll_steps
        ))
    }

    /// Locate an element by `id` (scrolling if off-screen) and tap its center.
    ///
    /// # Errors
    /// Returns an error when the element is not found or the tap fails.
    pub fn tap_id(&self, package_filter: Option<&str>, id: &str) -> Result<AndroidUiNode, String> {
        let node = match self
            .dump_hierarchy(package_filter)
            .ok()
            .and_then(|hierarchy| hierarchy.by_id(id).filter(|n| n.is_visible()).cloned())
        {
            Some(visible) => visible,
            None => self.scroll_to_id(package_filter, id)?,
        };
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
        let encoded = encode_adb_input_text(text);
        self.shell(&["input", "text", &encoded]).map(|_| ())
    }

    /// Send a single Android key event (for example `KEYCODE_ENTER`, `KEYCODE_BACK`, `KEYCODE_TAB`).
    ///
    /// # Errors
    /// Returns an error when `adb shell input keyevent` fails.
    pub fn press_key(&self, keycode: &str) -> Result<(), String> {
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
        self.press_key("KEYCODE_MOVE_END")?;
        let mut args = vec!["input", "keyevent"];
        args.extend(std::iter::repeat_n("KEYCODE_DEL", count));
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
    /// # Errors
    /// Returns an error when `adb screencap` fails or returns invalid PNG bytes.
    pub fn capture_screenshot(&self) -> Result<Vec<u8>, String> {
        self.visual().capture_screen_png()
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

    /// Run an `adb shell` command and return its trimmed standard output.
    ///
    /// # Errors
    /// Returns an error when `adb` fails or exits with a non-zero status.
    pub fn shell(&self, args: &[&str]) -> Result<String, String> {
        let mut full_args = Vec::with_capacity(args.len() + 1);
        full_args.push("shell");
        full_args.extend_from_slice(args);
        let output = self.run_adb_raw(&full_args)?;
        if !output.success {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            return Err(format!(
                "adb shell {:?} failed: stderr={} stdout={}",
                args,
                stderr.trim(),
                stdout.trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    fn run_adb_raw(&self, args: &[&str]) -> Result<super::mobile::CommandResult, String> {
        let mut command = Command::new(&self.config.adb_bin);
        if let Some(serial) = &self.config.serial {
            command.args(["-s", serial.as_str()]);
        }
        command.args(args);
        run_command_with_timeout(&mut command, self.config.command_timeout)
    }

    fn vertical_swipe_coords(
        &self,
        package_filter: Option<&str>,
        scroll_down: bool,
    ) -> (i32, i32, i32) {
        let viewport = self
            .dump_hierarchy(package_filter)
            .ok()
            .and_then(|hierarchy| hierarchy.viewport_bounds())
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
