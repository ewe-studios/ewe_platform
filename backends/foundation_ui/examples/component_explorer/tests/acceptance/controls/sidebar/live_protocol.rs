//! Shared live-host protocol for `Sidebar` mobile acceptance tests.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub enum Input {
    Tap(&'static str),
    TapBackdrop,
    ToggleTheme,
}

#[derive(Clone, Copy, Debug)]
pub enum Check {
    Visible(&'static str),
    Absent(&'static str),
    Text(&'static str, &'static str),
    ThemeDark(bool),
}

pub trait LiveSidebarPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
