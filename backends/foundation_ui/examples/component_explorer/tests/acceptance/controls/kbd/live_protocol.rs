//! Define shared `Kbd` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `Kbd` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `Kbd` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element displays exact platform-invariant text.
    Text(&'static str, &'static str),
    /// Verify a named keycap displays the Apple or non-Apple shortcut text for the host.
    KeycapText(&'static str, &'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `Kbd` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveKbdPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
