//! Define shared `Toolbar` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `Toolbar` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap or click a named element identifier.
    Click(&'static str),
    /// Focus a named input element and replace its text with the given value.
    TypeText(&'static str, &'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `Toolbar` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active tree.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify a named text input holds exact draft text.
    Draft(&'static str, &'static str),
    /// Verify a named toggle pressed state matches the expected boolean.
    Pressed(&'static str, bool),
    /// Verify a named control enabled state matches the expected boolean.
    Enabled(&'static str, bool),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `Toolbar` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveToolbarPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
