//! Define shared `ColorPicker` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `ColorPicker` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap or click a named element identifier.
    Tap(&'static str),
    /// Focus a text input and enter text.
    Type(&'static str, &'static str),
    /// Dismiss the active popover or floating picker panel.
    DismissPopup,
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `ColorPicker` Explorer panel.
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

/// Drive the `ColorPicker` Explorer panel on a live host (Android or iOS).
pub(super) trait LiveColorPickerPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
