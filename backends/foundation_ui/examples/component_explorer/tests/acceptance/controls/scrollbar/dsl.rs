//! Provide domain steps for the `Scrollbar` acceptance specification.

use super::protocol::{Axis, Input, Rect, ScrollbarPanel};

pub(super) struct ScrollbarSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ScrollbarPanel> ScrollbarSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenScrollbar).await, "Open Scrollbar");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn hover(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Hover(name)).await, "Hover {name}");
    }

    pub(super) async fn scroll_bottom(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ScrollToEnd(name)).await,
            "Scroll {name} to bottom"
        );
    }

    pub(super) async fn scroll_right_end(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ScrollRightEnd(name)).await,
            "Scroll {name} horizontally"
        );
    }

    pub(super) async fn wheel(&mut self, name: &'static str, dx: f32, dy: f32) {
        assert!(
            self.panel.act(Input::Wheel(name, dx, dy)).await,
            "Wheel {name}"
        );
    }

    pub(super) async fn drag_thumb(&mut self, viewport: &'static str, axis: Axis, delta: f32) {
        assert!(
            self.panel
                .act(Input::DragThumb(viewport, axis, delta))
                .await,
            "Drag thumb on {viewport}"
        );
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

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn checked(&mut self, name: &str) -> Option<bool> {
        self.panel.checked_flag(name).await
    }

    pub(super) async fn vertical_offset(&mut self, name: &str) -> f32 {
        self.panel.vertical_offset(name).await
    }

    pub(super) async fn row_left(&mut self, name: &str) -> Option<f32> {
        self.panel.row_left(name).await
    }

    pub(super) async fn track_edge(&mut self, viewport: &str, axis: Axis) -> Option<Rect> {
        self.panel.track_edge(viewport, axis).await
    }
}
