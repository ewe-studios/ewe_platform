//! Provide domain steps for the Resizable acceptance specification.

use super::protocol::{Input, Rect, ResizablePanel};

pub(super) struct ResizableSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ResizablePanel> ResizableSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenResizable).await, "Open Resizable");
    }

    pub(super) async fn act(&mut self, input: Input) -> bool {
        self.panel.act(input).await
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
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

    pub(super) async fn drag(&mut self, name: &'static str, dx: f32, dy: f32) {
        assert!(
            self.panel.act(Input::DragDivider { name, dx, dy }).await,
            "Drag divider {name}"
        );
    }

    pub(super) async fn quads(&mut self) -> Vec<Rect> {
        self.panel.painted_quads().await
    }
}
