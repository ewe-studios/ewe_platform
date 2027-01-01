//! Shared live-host DSL for `Sidebar` mobile acceptance tests.

use super::live_protocol::{Check, Input, LiveSidebarPanel};

pub struct SidebarSteps<'a, P: LiveSidebarPanel> {
    panel: &'a mut P,
}

impl<'a, P: LiveSidebarPanel> SidebarSteps<'a, P> {
    pub fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub async fn tap(&mut self, id: &'static str) {
        self.panel.act(Input::Tap(id)).await;
    }

    pub async fn tap_backdrop(&mut self) {
        self.panel.act(Input::TapBackdrop).await;
    }

    pub async fn toggle_theme(&mut self) {
        self.panel.act(Input::ToggleTheme).await;
    }

    pub async fn expect_visible(&mut self, id: &'static str) {
        self.panel.verify(Check::Visible(id)).await;
    }

    pub async fn expect_absent(&mut self, id: &'static str) {
        self.panel.verify(Check::Absent(id)).await;
    }

    pub async fn expect_text(&mut self, id: &'static str, expected: &'static str) {
        self.panel.verify(Check::Text(id, expected)).await;
    }

    pub async fn expect_theme_dark(&mut self, expected: bool) {
        self.panel.verify(Check::ThemeDark(expected)).await;
    }
}
