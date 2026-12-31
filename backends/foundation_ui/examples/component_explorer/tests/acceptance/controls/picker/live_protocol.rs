//! Define shared `Picker` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one showcase card in the `Picker` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PickerCard {
    OpenFile,
    OpenFiles,
    OpenFolder,
    SaveFile,
    OpenImage,
    Color,
    Font,
    Dropdown,
    Notifications,
}

impl PickerCard {
    pub(super) const ALL: [Self; 9] = [
        Self::OpenFile,
        Self::OpenFiles,
        Self::OpenFolder,
        Self::SaveFile,
        Self::OpenImage,
        Self::Color,
        Self::Font,
        Self::Dropdown,
        Self::Notifications,
    ];

    /// Return the card container identifier.
    pub(super) const fn card_id(self) -> &'static str {
        match self {
            Self::OpenFile => "picker-card-open-file",
            Self::OpenFiles => "picker-card-open-files",
            Self::OpenFolder => "picker-card-open-folder",
            Self::SaveFile => "picker-card-save-file",
            Self::OpenImage => "picker-card-open-image",
            Self::Color => "picker-card-color",
            Self::Font => "picker-card-font",
            Self::Dropdown => "picker-card-dropdown",
            Self::Notifications => "picker-card-notifications",
        }
    }

    /// Return the title element identifier and expected text.
    pub(super) const fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::OpenFile => ("picker-card-open-file-title", "Open File"),
            Self::OpenFiles => ("picker-card-open-files-title", "Open Multiple Files"),
            Self::OpenFolder => ("picker-card-open-folder-title", "Select Folder"),
            Self::SaveFile => ("picker-card-save-file-title", "Save File"),
            Self::OpenImage => ("picker-card-open-image-title", "Image Picker"),
            Self::Color => ("picker-card-color-title", "Native Color Panel"),
            Self::Font => ("picker-card-font-title", "Native Font Panel"),
            Self::Dropdown => ("picker-card-dropdown-title", "Native Dropdown Menu"),
            Self::Notifications => ("picker-card-notifications-title", "System Notifications"),
        }
    }

    /// Return the primary trigger button identifier for this card.
    pub(super) const fn trigger_id(self) -> &'static str {
        match self {
            Self::OpenFile => "picker-open-file",
            Self::OpenFiles => "picker-open-files",
            Self::OpenFolder => "picker-open-folder",
            Self::SaveFile => "picker-save-file",
            Self::OpenImage => "picker-open-image",
            Self::Color => "picker-color",
            Self::Font => "picker-font",
            Self::Dropdown => "picker-dropdown-trigger",
            Self::Notifications => "picker-notif-permission",
        }
    }

    /// Return the default value element identifier and initial text.
    pub(super) const fn default_value(self) -> (&'static str, &'static str) {
        match self {
            Self::OpenFile => ("picker-open-file-value", "No file selected"),
            Self::OpenFiles => ("picker-open-files-value", "No files selected"),
            Self::OpenFolder => ("picker-open-folder-value", "No folder selected"),
            Self::SaveFile => ("picker-save-file-value", "No destination chosen"),
            Self::OpenImage => ("picker-open-image-value", "No image selected"),
            Self::Color => ("picker-color-value", "#2457C5"),
            Self::Font => ("picker-font-value", "SF Pro 14pt"),
            Self::Dropdown => ("picker-dropdown-value", "Selected: macOS AppKit"),
            Self::Notifications => ("picker-notif-permission-value", "Permission: Not requested"),
        }
    }
}

/// Describe one user action on the live `Picker` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    Tap(&'static str),
    SelectOption(&'static str),
    DismissDropdown,
    ToggleTheme,
}

/// Describe one expected observable state of the live `Picker` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    TextEquals(&'static str, &'static str),
    IsDark(bool),
}

/// Drive a mounted `Picker` Explorer panel on one live host.
pub(super) trait LivePickerPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
