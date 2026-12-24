//! Read Android and iOS window reports and control trees for the shared inspection contract.

use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read},
    path::Path,
};

use foundation_inspect::window::{
    Bounds, Capture, CaptureScope, CoordinateSpace, ReportedElement, WindowFacts, WindowReport,
    WindowSource,
};
use serde_json::{Map, Value};

/// Read the text that an `XCTest` observation attached.
///
/// # Errors
/// Returns the file read error.
pub fn read_text_attachment(path: impl AsRef<Path>) -> io::Result<String> {
    std::fs::read_to_string(path)
}

/// Read one pixel from a Portable Network Graphics (PNG) capture.
///
/// # Errors
/// Returns a decode error or an out-of-range pixel position.
pub fn sample_png_pixel(png: &[u8], x: u32, y: u32) -> io::Result<[u8; 3]> {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .map_err(io::Error::other)?
        .to_rgb8();
    if x >= image.width() || y >= image.height() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the sample position lies outside the capture",
        ));
    }
    Ok(image.get_pixel(x, y).0)
}

/// Sample the middle of the left border of an element in a screen capture.
///
/// The bounds contain the left, top, right, and bottom edges in pixels.
///
/// # Errors
/// Returns an error for invalid bounds, an inset outside the element, or an unreadable pixel.
pub fn sample_left_border(png: &[u8], bounds: [i32; 4], inset: u32) -> io::Result<[u8; 3]> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "The border sample lies outside the element",
        )
    };
    let [left, top, right, bottom] = bounds;
    let x = left.checked_add_unsigned(inset).ok_or_else(invalid)?;
    if top >= bottom || x >= right {
        return Err(invalid());
    }
    let x = u32::try_from(x).map_err(|_| invalid())?;
    let y = u32::try_from(i32::midpoint(top, bottom)).map_err(|_| invalid())?;
    sample_png_pixel(png, x, y)
}

/// Return the first value whose expected color matches within the tolerance.
///
/// The caller supplies the expected colors and their classification values.
#[must_use]
pub fn classify_color<T: Copy>(
    actual: [u8; 3],
    expected: &[(T, [u8; 3])],
    tolerance: u8,
) -> Option<T> {
    expected
        .iter()
        .find(|(_, color)| {
            actual
                .iter()
                .zip(color)
                .all(|(actual, expected)| actual.abs_diff(*expected) <= tolerance)
        })
        .map(|(value, _)| *value)
}

/// Match a sampled color with the standard tolerance of 32 levels per channel.
#[must_use]
pub fn classify_border_color<T: Copy>(actual: [u8; 3], expected: &[(T, [u8; 3])]) -> Option<T> {
    classify_color(actual, expected, 32)
}

/// The platform that produced the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// Android accessibility with an optional display capture.
    Android,
    /// `XCTest` with an optional capture of its selected window.
    Ios,
}

impl Device {
    /// Return the lowercase platform name used in JavaScript Object Notation (JSON) reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
        }
    }

    /// Parse a platform name from a JSON report.
    ///
    /// # Errors
    /// Returns an invalid-data error when the name is neither `"android"` nor `"ios"`.
    pub fn from_str_name(value: &str) -> io::Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "android" => Ok(Self::Android),
            "ios" => Ok(Self::Ios),
            _ => Err(invalid_data("unknown mobile device platform")),
        }
    }

    /// Return the window coordinate space for this mobile platform.
    #[must_use]
    pub const fn window_coordinate_space(self) -> CoordinateSpace {
        match self {
            Self::Android => CoordinateSpace::WindowPixels,
            Self::Ios => CoordinateSpace::WindowPoints,
        }
    }

    /// Read a window report and an optional capture from the selected platform.
    ///
    /// # Errors
    /// Returns an error for an invalid report, missing window identity, or invalid capture.
    pub fn read_window(
        self,
        target: impl Into<String>,
        requested: &[&str],
        report: impl Read,
        capture: Option<&mut dyn Read>,
    ) -> io::Result<WindowFacts> {
        let report: WindowReport = serde_json::from_reader(report)?;
        if report.window.trim().is_empty() {
            return Err(invalid_data("missing window identity"));
        }
        let (source, coordinates, scope) = match self {
            Self::Android => (
                WindowSource::Android,
                CoordinateSpace::ScreenPixels,
                CaptureScope::FullDisplay,
            ),
            Self::Ios => (
                WindowSource::Ios,
                CoordinateSpace::ScreenPoints,
                CaptureScope::SelectedWindow,
            ),
        };
        let capture = capture
            .map(|reader| Capture::read_png_header(reader, scope))
            .transpose()?;
        Ok(WindowFacts::from_report(
            source,
            target,
            coordinates,
            report,
            requested,
            capture,
        ))
    }
}

/// Control action supported by a mobile device host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MobileActionKind {
    /// Tap or click the control.
    Click,
    /// Enter text into an editable control.
    TypeText,
    /// Scroll a scrollable container.
    Scroll,
    /// Toggle a switch, checkbox, or binary control.
    Toggle,
    /// Run the default accessibility activation action.
    Activate,
}

impl MobileActionKind {
    /// Return the canonical kebab-case action name for JSON reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::TypeText => "type-text",
            Self::Scroll => "scroll",
            Self::Toggle => "toggle",
            Self::Activate => "activate",
        }
    }

    /// Parse a mobile action name from a JSON string.
    ///
    /// # Errors
    /// Returns an invalid-data error when the action name is unknown.
    pub fn from_str_name(value: &str) -> io::Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "click" | "tap" => Ok(Self::Click),
            "type-text" | "type_text" | "type" => Ok(Self::TypeText),
            "scroll" => Ok(Self::Scroll),
            "toggle" => Ok(Self::Toggle),
            "activate" => Ok(Self::Activate),
            _ => Err(invalid_data("unknown mobile action kind")),
        }
    }

    /// Encode this action kind as a JSON string value.
    #[must_use]
    pub fn to_json_value(self) -> Value {
        Value::String(self.as_str().to_owned())
    }
}

/// One discovered control node emitted by a Swift (`mobile/ios`) or Kotlin (`mobile/android`) host.
#[derive(Clone, Debug, PartialEq)]
pub struct MobileControlNode {
    /// Stable node identifier within the control tree report.
    pub id: String,
    /// Parent node identifier when this node is not a root.
    pub parent_id: Option<String>,
    /// Author-assigned identifier (`accessibilityIdentifier` on iOS or `testTag` on Android).
    pub author_id: Option<String>,
    /// Computed accessible label reported by the mobile accessibility tree.
    pub accessible_label: Option<String>,
    /// Platform or canonical role name for this control.
    pub role: String,
    /// Whether the control accepts user input.
    pub enabled: Option<bool>,
    /// Whether the control is selected.
    pub selected: Option<bool>,
    /// Whether a binary control is checked.
    pub checked: Option<bool>,
    /// Whether a collapsible control is expanded.
    pub expanded: Option<bool>,
    /// Whether the control holds accessibility or input focus.
    pub focused: Option<bool>,
    /// Whether the control is hidden from the visible hierarchy.
    pub hidden: bool,
    /// Whether this control holds private or secret user input.
    pub sensitive: bool,
    /// Non-sensitive control value when reported by the host.
    pub value: Option<String>,
    /// Whether a sensitive control value was redacted during parsing or sanitization.
    pub redacted_value: bool,
    /// Accessibility bounds in the host coordinate space.
    pub bounds: Option<Bounds>,
    /// Actions that this control accepts.
    pub supported_actions: Vec<MobileActionKind>,
}

impl MobileControlNode {
    /// Redact private values on sensitive or password-like controls.
    pub fn redact_sensitive(&mut self) {
        if self.sensitive || is_sensitive_role(&self.role) {
            self.sensitive = true;
            self.value = None;
            self.redacted_value = true;
        }
    }

    /// Parse one mobile control node from a JSON object.
    ///
    /// # Errors
    /// Returns an invalid-data error when required fields are missing or have wrong types.
    pub fn from_json_value(value: &Value) -> io::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| invalid_data("mobile control node must be a JSON object"))?;

        let id = required_non_empty_string(obj, "id")?;
        let parent_id = optional_non_empty_string(obj, "parent_id")?;
        let author_id = optional_non_empty_string(obj, "author_id")?
            .or(optional_non_empty_string(obj, "test_tag")?);
        let accessible_label = optional_string(obj, "accessible_label")?;
        let role = required_non_empty_string(obj, "role")?;

        let enabled = optional_bool(obj, "enabled")?;
        let selected = optional_bool(obj, "selected")?;
        let checked = optional_bool(obj, "checked")?;
        let expanded = optional_bool(obj, "expanded")?;
        let focused = optional_bool(obj, "focused")?;
        let hidden = optional_bool(obj, "hidden")?.unwrap_or(false);
        let sensitive = optional_bool(obj, "sensitive")?.unwrap_or(false);
        let value_field = optional_string(obj, "value")?;
        let redacted_value = optional_bool(obj, "redacted_value")?.unwrap_or(false);
        let bounds = optional_bounds(obj, "bounds")?;
        let supported_actions = optional_actions(obj, "supported_actions")?;

        let mut node = Self {
            id,
            parent_id,
            author_id,
            accessible_label,
            role,
            enabled,
            selected,
            checked,
            expanded,
            focused,
            hidden,
            sensitive,
            value: value_field,
            redacted_value,
            bounds,
            supported_actions,
        };
        node.redact_sensitive();
        Ok(node)
    }

    /// Encode this control node as a JSON object.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        obj.insert("id".to_owned(), Value::String(self.id.clone()));
        if let Some(parent_id) = &self.parent_id {
            obj.insert("parent_id".to_owned(), Value::String(parent_id.clone()));
        }
        if let Some(author_id) = &self.author_id {
            obj.insert("author_id".to_owned(), Value::String(author_id.clone()));
        }
        if let Some(accessible_label) = &self.accessible_label {
            obj.insert(
                "accessible_label".to_owned(),
                Value::String(accessible_label.clone()),
            );
        }
        obj.insert("role".to_owned(), Value::String(self.role.clone()));
        insert_optional_bool(&mut obj, "enabled", self.enabled);
        insert_optional_bool(&mut obj, "selected", self.selected);
        insert_optional_bool(&mut obj, "checked", self.checked);
        insert_optional_bool(&mut obj, "expanded", self.expanded);
        insert_optional_bool(&mut obj, "focused", self.focused);
        if self.hidden {
            obj.insert("hidden".to_owned(), Value::Bool(true));
        }
        if self.sensitive {
            obj.insert("sensitive".to_owned(), Value::Bool(true));
        }
        if !self.sensitive {
            if let Some(value) = &self.value {
                obj.insert("value".to_owned(), Value::String(value.clone()));
            }
        }
        if self.redacted_value {
            obj.insert("redacted_value".to_owned(), Value::Bool(true));
        }
        if let Some(bounds) = self.bounds {
            obj.insert("bounds".to_owned(), bounds_to_json(bounds));
        }
        if !self.supported_actions.is_empty() {
            obj.insert(
                "supported_actions".to_owned(),
                Value::Array(
                    self.supported_actions
                        .iter()
                        .copied()
                        .map(MobileActionKind::to_json_value)
                        .collect(),
                ),
            );
        }
        Value::Object(obj)
    }
}

/// Complete mobile control hierarchy emitted by an iOS or Android device host.
#[derive(Clone, Debug, PartialEq)]
pub struct MobileControlTree {
    /// Mobile platform that produced this hierarchy.
    pub device: Device,
    /// Native window, scene, or activity identifier.
    pub window: String,
    /// Coordinate scale factor reported by the device display.
    pub scale_factor: f64,
    /// Discovered descendant controls in tree order.
    pub nodes: Vec<MobileControlNode>,
    /// Optional focus order as node identifiers.
    pub focus_order: Vec<String>,
}

impl MobileControlTree {
    /// Parse, redact, and validate a mobile control tree from a JSON string.
    ///
    /// # Errors
    /// Returns an invalid-data error when the JSON is malformed or fails validation.
    pub fn from_json_str(input: &str) -> io::Result<Self> {
        let value: Value = serde_json::from_str(input).map_err(io::Error::other)?;
        Self::from_json_value(&value)
    }

    /// Parse, redact, and validate a mobile control tree from a byte reader.
    ///
    /// # Errors
    /// Returns an error when reading fails, the JSON is malformed, or validation fails.
    pub fn from_reader(reader: impl Read) -> io::Result<Self> {
        let value: Value = serde_json::from_reader(reader).map_err(io::Error::other)?;
        Self::from_json_value(&value)
    }

    /// Parse, redact, and validate a mobile control tree from a parsed JSON value.
    ///
    /// # Errors
    /// Returns an invalid-data error when required fields are missing or invalid.
    pub fn from_json_value(value: &Value) -> io::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| invalid_data("mobile control tree must be a JSON object"))?;

        let device_name = required_non_empty_string(obj, "device")?;
        let device = Device::from_str_name(&device_name)?;
        let window = required_non_empty_string(obj, "window")?;
        let scale_factor = optional_f64(obj, "scale_factor")?.unwrap_or(1.0);

        let raw_nodes = obj
            .get("nodes")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid_data("mobile control tree requires a nodes array"))?;
        let mut nodes = Vec::with_capacity(raw_nodes.len());
        for raw_node in raw_nodes {
            nodes.push(MobileControlNode::from_json_value(raw_node)?);
        }

        let focus_order = optional_string_array(obj, "focus_order")?;

        let mut tree = Self {
            device,
            window,
            scale_factor,
            nodes,
            focus_order,
        };
        tree.redact_sensitive();
        tree.validate()?;
        Ok(tree)
    }

    /// Redact private values across every node in this tree.
    pub fn redact_sensitive(&mut self) {
        for node in &mut self.nodes {
            node.redact_sensitive();
        }
    }

    /// Validate tree structure, identifiers, parent links, bounds, and focus references.
    ///
    /// # Errors
    /// Returns an invalid-data error when any invariant is violated.
    pub fn validate(&self) -> io::Result<()> {
        if self.window.trim().is_empty() {
            return Err(invalid_data("missing window identity"));
        }
        if !self.scale_factor.is_finite() || self.scale_factor <= 0.0 {
            return Err(invalid_data("scale_factor must be finite and positive"));
        }

        let mut parents: BTreeMap<&str, Option<&str>> = BTreeMap::new();
        for node in &self.nodes {
            if node.id.trim().is_empty() {
                return Err(invalid_data("control node id must not be empty"));
            }
            if node.role.trim().is_empty() {
                return Err(invalid_data("control node role must not be empty"));
            }
            if let Some(bounds) = node.bounds {
                validate_bounds(bounds)?;
            }
            if parents
                .insert(node.id.as_str(), node.parent_id.as_deref())
                .is_some()
            {
                return Err(invalid_data("duplicate control node id"));
            }
        }

        for node in &self.nodes {
            if let Some(parent_id) = node.parent_id.as_deref() {
                if parent_id == node.id {
                    return Err(invalid_data("control node cannot be its own parent"));
                }
                if !parents.contains_key(parent_id) {
                    return Err(invalid_data("control node parent_id does not exist"));
                }
            }
            let mut visited = BTreeSet::new();
            let mut cursor = Some(node.id.as_str());
            while let Some(current) = cursor {
                if !visited.insert(current) {
                    return Err(invalid_data("control tree contains a parent cycle"));
                }
                cursor = parents.get(current).copied().flatten();
            }
        }

        for focus_id in &self.focus_order {
            if !parents.contains_key(focus_id.as_str()) {
                return Err(invalid_data("focus_order references unknown control id"));
            }
        }

        Ok(())
    }

    /// Return the window coordinate space for this tree's mobile platform.
    #[must_use]
    pub const fn coordinate_space(&self) -> CoordinateSpace {
        self.device.window_coordinate_space()
    }

    /// Convert visible nodes in this tree into a shared [`WindowReport`].
    #[must_use]
    pub fn to_window_report(&self) -> WindowReport {
        let mut elements = BTreeMap::new();
        for node in &self.nodes {
            if node.hidden {
                continue;
            }
            let key = node.author_id.as_deref().unwrap_or(&node.id).to_owned();
            let text = node.accessible_label.clone().unwrap_or_default();
            elements.insert(
                key,
                ReportedElement {
                    text,
                    bounds: node.bounds,
                },
            );
        }
        WindowReport {
            window: self.window.clone(),
            elements,
        }
    }

    /// Encode this control tree as a JSON object.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        obj.insert(
            "device".to_owned(),
            Value::String(self.device.as_str().to_owned()),
        );
        obj.insert("window".to_owned(), Value::String(self.window.clone()));
        obj.insert(
            "scale_factor".to_owned(),
            serde_json::json!(self.scale_factor),
        );
        obj.insert(
            "nodes".to_owned(),
            Value::Array(
                self.nodes
                    .iter()
                    .map(MobileControlNode::to_json_value)
                    .collect(),
            ),
        );
        if !self.focus_order.is_empty() {
            obj.insert(
                "focus_order".to_owned(),
                Value::Array(
                    self.focus_order
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        Value::Object(obj)
    }

    /// Serialize this control tree into a JSON string.
    ///
    /// # Errors
    /// Returns an error if serialization fails.
    pub fn to_json_string(&self) -> io::Result<String> {
        serde_json::to_string(&self.to_json_value()).map_err(io::Error::other)
    }
}

/// Measured outcome returned by a mobile device host after executing one control action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileActionResult {
    /// Action kind executed by the mobile host.
    pub action: MobileActionKind,
    /// Identifier of the target control that received input.
    pub target_id: String,
    /// Number of host input events delivered.
    pub delivered_event_count: u32,
    /// Optional summary of the observed state change.
    pub observed_change: Option<String>,
    /// Whether the host kept the foreground application state unchanged.
    pub foreground_preserved: bool,
}

impl MobileActionResult {
    /// Parse a mobile action result from a JSON string.
    ///
    /// # Errors
    /// Returns an invalid-data error when the JSON is malformed or missing required fields.
    pub fn from_json_str(input: &str) -> io::Result<Self> {
        let value: Value = serde_json::from_str(input).map_err(io::Error::other)?;
        Self::from_json_value(&value)
    }

    /// Parse a mobile action result from a JSON object.
    ///
    /// # Errors
    /// Returns an invalid-data error when required fields are missing or have wrong types.
    pub fn from_json_value(value: &Value) -> io::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| invalid_data("mobile action result must be a JSON object"))?;
        let action_name = required_non_empty_string(obj, "action")?;
        let action = MobileActionKind::from_str_name(&action_name)?;
        let target_id = required_non_empty_string(obj, "target_id")?;
        let raw_count = obj
            .get("delivered_event_count")
            .and_then(Value::as_u64)
            .ok_or_else(|| {
                invalid_data("mobile action result requires delivered_event_count integer")
            })?;
        let delivered_event_count = u32::try_from(raw_count)
            .map_err(|_| invalid_data("delivered_event_count exceeds u32 range"))?;
        let observed_change = optional_string(obj, "observed_change")?;
        let foreground_preserved = optional_bool(obj, "foreground_preserved")?.unwrap_or(true);
        Ok(Self {
            action,
            target_id,
            delivered_event_count,
            observed_change,
            foreground_preserved,
        })
    }

    /// Encode this action result as a JSON object.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        obj.insert("action".to_owned(), self.action.to_json_value());
        obj.insert(
            "target_id".to_owned(),
            Value::String(self.target_id.clone()),
        );
        obj.insert(
            "delivered_event_count".to_owned(),
            serde_json::json!(self.delivered_event_count),
        );
        if let Some(observed_change) = &self.observed_change {
            obj.insert(
                "observed_change".to_owned(),
                Value::String(observed_change.clone()),
            );
        }
        obj.insert(
            "foreground_preserved".to_owned(),
            Value::Bool(self.foreground_preserved),
        );
        Value::Object(obj)
    }

    /// Serialize this action result into a JSON string.
    ///
    /// # Errors
    /// Returns an error if serialization fails.
    pub fn to_json_string(&self) -> io::Result<String> {
        serde_json::to_string(&self.to_json_value()).map_err(io::Error::other)
    }
}

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub(crate) fn is_sensitive_role(role: &str) -> bool {
    matches!(
        role.trim().to_ascii_lowercase().as_str(),
        "password"
            | "secure-text-field"
            | "secure_text_field"
            | "secure-text-input"
            | "xcuielementtypesecuretextfield"
    )
}

fn required_non_empty_string(obj: &Map<String, Value>, key: &str) -> io::Result<String> {
    let value = obj
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid_data("missing or non-string required field"))?;
    if value.trim().is_empty() {
        return Err(invalid_data("required string field must not be empty"));
    }
    Ok(value.to_owned())
}

fn optional_string(obj: &Map<String, Value>, key: &str) -> io::Result<Option<String>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(invalid_data("expected string for optional field")),
    }
}

fn optional_non_empty_string(obj: &Map<String, Value>, key: &str) -> io::Result<Option<String>> {
    match optional_string(obj, key)? {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => Ok(Some(value)),
    }
}

fn optional_bool(obj: &Map<String, Value>, key: &str) -> io::Result<Option<bool>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(invalid_data("expected boolean for optional field")),
    }
}

fn optional_f64(obj: &Map<String, Value>, key: &str) -> io::Result<Option<f64>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(value)) => value
            .as_f64()
            .map(Some)
            .ok_or_else(|| invalid_data("expected finite number")),
        Some(_) => Err(invalid_data("expected number for optional field")),
    }
}

fn optional_bounds(obj: &Map<String, Value>, key: &str) -> io::Result<Option<Bounds>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(bounds_obj)) => {
            let x = required_f64(bounds_obj, "x")?;
            let y = required_f64(bounds_obj, "y")?;
            let width = required_f64(bounds_obj, "width")?;
            let height = required_f64(bounds_obj, "height")?;
            let bounds = Bounds {
                x,
                y,
                width,
                height,
            };
            validate_bounds(bounds)?;
            Ok(Some(bounds))
        }
        Some(_) => Err(invalid_data("expected object for bounds field")),
    }
}

fn required_f64(obj: &Map<String, Value>, key: &str) -> io::Result<f64> {
    obj.get(key)
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid_data("expected finite number in bounds"))
}

fn validate_bounds(bounds: Bounds) -> io::Result<()> {
    if !bounds.x.is_finite()
        || !bounds.y.is_finite()
        || !bounds.width.is_finite()
        || !bounds.height.is_finite()
    {
        return Err(invalid_data("bounds values must be finite"));
    }
    if bounds.width < 0.0 || bounds.height < 0.0 {
        return Err(invalid_data("bounds width and height must be non-negative"));
    }
    Ok(())
}

fn optional_actions(obj: &Map<String, Value>, key: &str) -> io::Result<Vec<MobileActionKind>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            let mut actions = Vec::with_capacity(items.len());
            for item in items {
                let name = item
                    .as_str()
                    .ok_or_else(|| invalid_data("action entry must be a string"))?;
                actions.push(MobileActionKind::from_str_name(name)?);
            }
            Ok(actions)
        }
        Some(_) => Err(invalid_data("expected array for supported_actions")),
    }
}

fn optional_string_array(obj: &Map<String, Value>, key: &str) -> io::Result<Vec<String>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            let mut values = Vec::with_capacity(items.len());
            for item in items {
                let text = item
                    .as_str()
                    .ok_or_else(|| invalid_data("array entry must be a string"))?;
                if text.trim().is_empty() {
                    return Err(invalid_data("array string entry must not be empty"));
                }
                values.push(text.to_owned());
            }
            Ok(values)
        }
        Some(_) => Err(invalid_data("expected array of strings")),
    }
}

fn insert_optional_bool(obj: &mut Map<String, Value>, key: &str, value: Option<bool>) {
    if let Some(flag) = value {
        obj.insert(key.to_owned(), Value::Bool(flag));
    }
}

fn bounds_to_json(bounds: Bounds) -> Value {
    serde_json::json!({
        "x": bounds.x,
        "y": bounds.y,
        "width": bounds.width,
        "height": bounds.height,
    })
}
