//! Provide domain steps for the `Marker` acceptance specification.

use super::protocol::{Input, MarkerPanel, Rect, Sweep};

pub(super) struct MarkerSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: MarkerPanel> MarkerSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenMarker).await, "Open Marker");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn set_reduced_motion(&mut self, reduced: bool) {
        assert!(
            self.panel.act(Input::SetReducedMotion(reduced)).await,
            "Set reduced motion to {reduced}"
        );
    }

    pub(super) async fn advance_ms(&mut self, ms: u64) {
        assert!(
            self.panel.act(Input::AdvanceMs(ms)).await,
            "Advance animation by {ms} ms"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_color(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.color(name).await.as_deref(),
            Some(expected),
            "Color on {name}"
        );
    }

    pub(super) async fn expect_icon_suffix(&mut self, name: &str, suffix: &str) {
        let src = self
            .panel
            .image_source(name)
            .await
            .unwrap_or_else(|| panic!("Icon source on {name}"));
        assert!(
            src.ends_with(suffix),
            "Expected icon {name} source `{src}` to end with `{suffix}`"
        );
    }

    pub(super) async fn sweep(&mut self, name: &str) -> Option<Sweep> {
        self.panel.sweep(name).await
    }

    pub(super) async fn take_links(&mut self) -> Vec<String> {
        self.panel.take_link_requests().await
    }

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }
}
