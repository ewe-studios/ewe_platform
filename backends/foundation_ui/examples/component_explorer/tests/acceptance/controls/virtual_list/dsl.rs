//! Provide domain steps for the `VirtualList` acceptance specification.

use super::protocol::{Input, Rect, VirtualListPanel};

pub(super) struct VirtualListSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: VirtualListPanel> VirtualListSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_before_layout(&mut self) {
        assert!(
            self.panel.act(Input::OpenBeforeLayout).await,
            "Open VirtualList"
        );
    }

    pub(super) async fn settle(&mut self) {
        assert!(self.panel.act(Input::SettleLayout).await, "Settle layout");
    }

    pub(super) async fn open(&mut self) {
        self.open_before_layout().await;
        self.settle().await;
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn wheel(&mut self, name: &'static str, dx: f32, dy: f32) {
        assert!(
            self.panel.act(Input::Wheel(name, dx, dy)).await,
            "Wheel {name}"
        );
    }

    pub(super) async fn scroll_right_end(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ScrollRightEnd(name)).await,
            "Scroll {name} horizontally"
        );
    }

    pub(super) async fn scroll_bottom_end(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ScrollToEnd(name)).await,
            "Scroll {name} to bottom"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn text(&mut self, name: &str) -> String {
        self.panel
            .text(name)
            .await
            .unwrap_or_else(|| panic!("Text on {name}"))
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
}
