//! Requests and measurements for native desktop window inspection.

use std::{collections::BTreeMap, path::PathBuf};

use serde::{Deserialize, Serialize};

#[cfg(all(feature = "gpui-inspection", feature = "inspection-driver"))]
pub mod driver;
#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod inspector;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod process;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub use inspector::{WindowCapture, WindowInspector};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub use process::{CurrentApplicationInspector, DesktopApplication, DesktopError};

/// An accessibility role supported by all desktop observers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementRole {
    /// A visible text element.
    Text,
    /// An image with an accessible name.
    Image,
    /// An editable text field.
    TextField,
    /// A push button.
    Button,
    /// A checkbox with an accessible checked state.
    Checkbox,
    /// One option in a radio group.
    RadioButton,
}

/// A checkbox or radio value reported by the host accessibility service.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckboxState {
    /// No items are selected.
    Unchecked,
    /// Every item is selected.
    Checked,
    /// Some, but not all, items are selected.
    Indeterminate,
}

/// Compare a sampled border pixel with any of the accepted colors.
#[derive(Clone, Debug, Serialize)]
pub struct BorderSample {
    /// Accepted colors as red, green, and blue channels.
    pub colors: Vec<[u8; 3]>,
    /// Maximum difference in any color channel.
    pub tolerance: u8,
}

/// Find an element by its application-defined identifier and role.
#[derive(Clone, Debug, Serialize)]
pub struct ElementSelector {
    /// The accessibility identifier.
    pub id: String,
    /// The role to match.
    pub role: ElementRole,
    /// Require the accessibility service to report nonempty bounds.
    pub require_bounds: bool,
    /// Require this color at the left edge of the element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<BorderSample>,
}

/// Select every visible element with this identifier prefix and role.
#[derive(Clone, Debug, Serialize)]
pub struct ElementCollection {
    /// Case-sensitive prefix of the accessibility identifier.
    pub id_prefix: String,
    /// The role to match.
    pub role: ElementRole,
}

impl ElementCollection {
    /// Check the identifier and role of a visible element.
    #[must_use]
    pub fn matches(&self, id: &str, role: ElementRole) -> bool {
        !id.is_empty() && self.role == role && id.starts_with(&self.id_prefix)
    }
}

/// One input action before an observation.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WindowStep {
    /// Click the center of a named element.
    Press {
        /// The accessibility identifier.
        id: String,
    },
    /// Turn the mouse wheel at a named element. Positive notches scroll down.
    Scroll {
        /// The identifier of the element under the pointer.
        id: String,
        /// Signed number of wheel notches.
        notches: i16,
    },
    /// Type text with the keyboard.
    TypeText {
        /// The text to type.
        text: String,
    },
}

/// Wait for a required element to show different text.
#[derive(Clone, Debug, Serialize)]
pub struct TextChange {
    /// The identifier of the required element.
    pub id: String,
    /// The text seen in the preceding observation.
    pub previous: String,
}

/// Compare one captured pixel with any of the accepted colors.
#[derive(Clone, Debug, Serialize)]
pub struct PixelSample {
    /// Horizontal position as a percentage of the image width, from 0 to 99.
    pub x_percent: u8,
    /// Vertical position as a percentage of the image height, from 0 to 99.
    pub y_percent: u8,
    /// Accepted colors as red, green, and blue channels.
    pub colors: Vec<[u8; 3]>,
    /// Maximum difference in any color channel.
    pub tolerance: u8,
}

/// Observations to collect from one window.
#[derive(Clone, Debug, Serialize)]
pub struct WindowRequest {
    /// Restrict the observation to this native identifier when supplied.
    pub window: Option<u64>,
    /// Named elements that must have visible text or an accessible image name.
    pub required: Vec<ElementSelector>,
    /// Include all visible matches in the result. An empty collection is valid.
    pub collect: Vec<ElementCollection>,
    /// Named elements that must be absent from the accessibility tree.
    pub absent: Vec<ElementSelector>,
    /// An optional text change to wait for on the selected window.
    pub text_change: Option<TextChange>,
    /// Write a Portable Network Graphics (PNG) capture to this path.
    pub capture: Option<PathBuf>,
    /// Conditions to check against pixels in the same window capture.
    pub pixels: Vec<PixelSample>,
    /// Input actions to run before the observation starts.
    pub steps: Vec<WindowStep>,
    /// Maximum observation time in milliseconds. The default is eight seconds.
    pub timeout_millis: u64,
}

impl Default for WindowRequest {
    fn default() -> Self {
        Self {
            window: None,
            required: Vec::new(),
            collect: Vec::new(),
            absent: Vec::new(),
            text_change: None,
            capture: None,
            pixels: Vec::new(),
            steps: Vec::new(),
            timeout_millis: 8_000,
        }
    }
}

/// Element bounds as reported by the host accessibility service.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct ElementBounds {
    /// Left coordinate.
    pub x: f64,
    /// Top coordinate.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// Values read from the host accessibility tree.
#[derive(Clone, Debug, Deserialize)]
pub struct ElementObservation {
    /// The matched accessibility role. Older saved observations omit it.
    #[serde(default)]
    pub role: Option<ElementRole>,
    /// Displayed text or the accessible image name.
    pub text: String,
    /// Bounds when available.
    pub bounds: Option<ElementBounds>,
    /// The sampled left-edge border color when requested.
    #[serde(default)]
    pub border: Option<[u8; 3]>,
    /// The checkbox or radio state reported by the host accessibility service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<CheckboxState>,
    /// The host reports whether the control accepts input. Older observers omit this value.
    #[serde(default)]
    pub enabled: Option<bool>,
}

/// Measurements from one native window.
#[derive(Debug, Deserialize)]
pub struct WindowObservation {
    /// Native window identifier.
    pub window: u64,
    /// The window rectangle in the same coordinate system as its elements.
    #[serde(default)]
    pub window_bounds: Option<ElementBounds>,
    /// Measurements indexed by the requested element identifier.
    pub elements: BTreeMap<String, ElementObservation>,
}
