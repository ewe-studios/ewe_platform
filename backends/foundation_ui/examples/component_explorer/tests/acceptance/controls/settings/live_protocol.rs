//! Define shared `Settings` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `Settings` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap or click a named element identifier.
    Click(&'static str),
    /// Replace the text inside a named input element.
    Type(&'static str, &'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `Settings` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active tree.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `Settings` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveSettingsPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
