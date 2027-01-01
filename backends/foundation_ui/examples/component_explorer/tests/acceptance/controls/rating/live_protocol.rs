//! Define shared `Rating` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `Rating` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap an interactive control by its element identifier.
    Tap(&'static str),
    /// Attempt to tap a disabled control by its element identifier.
    TryTapDisabled(&'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `Rating` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active tree.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify a named star radio has the expected checked state.
    Checked(&'static str, bool),
    /// Verify a named star radio is disabled.
    Disabled(&'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `Rating` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveRatingPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
