//! Provide domain steps for the `Icon` acceptance specification.

use super::protocol::{IconPanel, Input, Rect};

pub(super) struct IconSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: IconPanel> IconSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenIcon).await, "Open Icon");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn press_on(&mut self, name: &'static str, key: &'static str) {
        assert!(
            self.panel.act(Input::FocusAndPressKey(name, key)).await,
            "Press `{key}` on {name}"
        );
    }

    pub(super) async fn press_key(&mut self, key: &'static str) {
        assert!(self.panel.act(Input::PressKey(key)).await, "Press `{key}`");
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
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

    pub(super) async fn expect_color(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.color(name).await.as_deref(),
            Some(expected),
            "Color on {name}"
        );
    }

    pub(super) async fn mark_points(&mut self, plot: &str, mark: &str) -> Vec<[f32; 2]> {
        self.panel
            .mark_points(plot, mark)
            .await
            .unwrap_or_else(|| panic!("Mark `{mark}` on `{plot}`"))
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
