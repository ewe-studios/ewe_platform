//! Define shared `Shell` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Describe one user action on the live `Shell` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Click(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Shell` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    ElementVisible(&'static str),
    ElementHiddenOrAbsent(&'static str),
    TextEquals(&'static str, &'static str),
    Enabled(&'static str, bool),
    IsDark(bool),
}

/// Drive a mounted `Shell` Explorer panel on one live host.
pub(super) trait LiveShellPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
