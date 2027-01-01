//! Define shared `Progress` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `Progress` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Click or tap one named control on the panel.
    Click(&'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `Progress` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent or hidden from the rendered tree.
    Absent(&'static str),
    /// Verify a named element displays exact trimmed text.
    Text(&'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `Progress` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveProgressPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
