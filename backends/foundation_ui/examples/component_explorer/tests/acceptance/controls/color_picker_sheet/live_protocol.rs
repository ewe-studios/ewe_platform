//! Define shared `ColorPickerSheet` live mobile acceptance actions, checks, and panel trait.

use std::future::Future;

/// Identify one live mobile input action on the `ColorPickerSheet` Explorer section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap a named element identifier.
    Tap(&'static str),
    /// Dismiss the active popover sheet.
    DismissPopup,
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live mobile observation on the `ColorPickerSheet` Explorer section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active view hierarchy.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `ColorPickerSheet` section on a live mobile host (Android or iOS).
pub(super) trait LiveColorPickerSheetPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
