//! Headless native operating system picker trigger control.

use alloc::{borrow::Cow, format};

use foundation_ui_traits::{Html, HtmlText};

use crate::components::Button;

/// Base semantic class placed on every native picker trigger control.
pub const NATIVE_PICKER_CLASS: &str = "native-picker";

/// Semantic class placed on controls that open a single-file dialog.
pub const NATIVE_PICKER_OPEN_FILE_CLASS: &str = "native-picker-open-file";

/// Semantic class placed on controls that open a multi-file dialog.
pub const NATIVE_PICKER_OPEN_FILES_CLASS: &str = "native-picker-open-files";

/// Semantic class placed on controls that open a folder selection dialog.
pub const NATIVE_PICKER_OPEN_FOLDER_CLASS: &str = "native-picker-open-folder";

/// Semantic class placed on controls that open a save-file dialog.
pub const NATIVE_PICKER_SAVE_FILE_CLASS: &str = "native-picker-save-file";

/// Semantic class placed on controls that open an image file dialog.
pub const NATIVE_PICKER_OPEN_IMAGE_CLASS: &str = "native-picker-open-image";

/// Semantic class placed on controls that open a native color panel.
pub const NATIVE_PICKER_COLOR_CLASS: &str = "native-picker-color";

/// Semantic class placed on controls that open a native font panel.
pub const NATIVE_PICKER_FONT_CLASS: &str = "native-picker-font";

/// Semantic class placed on controls that request a native dropdown menu.
pub const NATIVE_DROPDOWN_CLASS: &str = "native-dropdown";

/// Operating system picker dialog or menu kind triggered by [`NativePicker`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativePickerKind {
    /// Open a native single-file chooser dialog.
    OpenFile,
    /// Open a native multi-file chooser dialog.
    OpenFiles,
    /// Open a native folder chooser dialog.
    OpenFolder,
    /// Open a native save-as file dialog.
    SaveFile,
    /// Open a native image chooser dialog filtered to common image formats.
    OpenImage,
    /// Open a native operating system color panel.
    ColorPanel,
    /// Open a native operating system font panel.
    FontPanel,
    /// Open a native operating system dropdown menu.
    Dropdown,
}

impl NativePickerKind {
    /// Return the semantic host class for this picker kind.
    #[must_use]
    pub const fn semantic_class(self) -> &'static str {
        match self {
            Self::OpenFile => NATIVE_PICKER_OPEN_FILE_CLASS,
            Self::OpenFiles => NATIVE_PICKER_OPEN_FILES_CLASS,
            Self::OpenFolder => NATIVE_PICKER_OPEN_FOLDER_CLASS,
            Self::SaveFile => NATIVE_PICKER_SAVE_FILE_CLASS,
            Self::OpenImage => NATIVE_PICKER_OPEN_IMAGE_CLASS,
            Self::ColorPanel => NATIVE_PICKER_COLOR_CLASS,
            Self::FontPanel => NATIVE_PICKER_FONT_CLASS,
            Self::Dropdown => NATIVE_DROPDOWN_CLASS,
        }
    }
}

/// Headless trigger button that invokes a native operating system picker on desktop hosts.
///
/// This control composes [`Button`] with semantic picker classes and adds no theme classes.
/// Desktop hosts intercept activation, show the matching native dialog, and deliver the
/// selected value back through the button action.
#[derive(Clone, Debug)]
pub struct NativePicker {
    id: Cow<'static, str>,
    label: HtmlText,
    kind: NativePickerKind,
    action: Cow<'static, str>,
    value: Option<HtmlText>,
    utility_classes: Option<Cow<'static, str>>,
    attach_state: bool,
}

impl NativePicker {
    /// Create a native picker trigger with a stable identifier, label, kind, and action.
    #[must_use]
    pub fn new(
        id: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        kind: NativePickerKind,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            action: action.into(),
            value: None,
            utility_classes: None,
            attach_state: false,
        }
    }

    /// Set the initial or fallback payload carried on the trigger button.
    ///
    /// Hosts may read this payload as a default filename, initial color, or initial font.
    #[must_use]
    pub fn with_value(mut self, value: impl Into<HtmlText>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Apply caller-owned utility classes to the rendered trigger button.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Include a signed state marker on the rendered trigger button for server-driven updates.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Return the configured picker kind.
    #[must_use]
    pub const fn kind(&self) -> NativePickerKind {
        self.kind
    }

    /// Render the trigger button with semantic native picker classes.
    #[must_use]
    pub fn render(&self, enabled: bool) -> Html {
        let kind_class = self.kind.semantic_class();
        let classes = match &self.utility_classes {
            Some(extra) if !extra.is_empty() => {
                format!("{NATIVE_PICKER_CLASS} {kind_class} {extra}")
            }
            _ => format!("{NATIVE_PICKER_CLASS} {kind_class}"),
        };
        let mut button = Button::new(self.id.clone(), self.label.clone(), self.action.clone())
            .with_utility_classes(classes);
        if let Some(value) = &self.value {
            button = button.with_value(value.clone());
        } else {
            button = button.with_value(self.id.clone());
        }
        if self.attach_state {
            button = button.with_action_state();
        }
        button.render(enabled)
    }
}
