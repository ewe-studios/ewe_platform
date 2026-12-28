//! Provide domain steps for the Dock acceptance specification.

use super::protocol::{DockPanel, DropTarget, Input, Rect};

pub(super) struct DockSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: DockPanel> DockSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenDock).await, "Open Dock");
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

    pub(super) async fn enabled(&mut self, name: &str) -> Option<bool> {
        self.panel.enabled(name).await
    }

    pub(super) async fn checked(&mut self, name: &str) -> Option<bool> {
        self.panel.checked(name).await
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

    pub(super) async fn image_source(&mut self, name: &str) -> Option<String> {
        self.panel.image_source(name).await
    }

    pub(super) async fn drag_panel(
        &mut self,
        tab: &'static str,
        group: &'static str,
        target: DropTarget,
    ) {
        assert!(
            self.panel
                .act(Input::DragPanelToGroup { tab, group, target })
                .await,
            "Drag {tab} onto {group}"
        );
    }

    pub(super) async fn drag_divider(&mut self, name: &'static str, dx: f32, dy: f32) {
        assert!(
            self.panel.act(Input::DragDivider { name, dx, dy }).await,
            "Drag divider {name}"
        );
    }

    pub(super) async fn quads(&mut self) -> Vec<Rect> {
        self.panel.painted_quads().await
    }
}
