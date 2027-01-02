//! Define shared `LayoutDirection` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `LayoutDirection` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap or click a named element identifier.
    Click(&'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `LayoutDirection` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `LayoutDirection` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveLayoutDirectionPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
