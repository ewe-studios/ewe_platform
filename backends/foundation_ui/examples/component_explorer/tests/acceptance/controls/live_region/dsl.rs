//! Provide domain steps for the `LiveRegion` acceptance specification.

use super::protocol::{Input, LiveRegionPanel, Priority, Rect};

pub(super) struct LiveRegionSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: LiveRegionPanel> LiveRegionSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::OpenLiveRegion).await,
            "Open LiveRegion"
        );
    }

    pub(super) async fn focus(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Focus(name)).await, "Focus {name}");
    }

    pub(super) async fn activate_keyboard(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ActivateKeyboard(name)).await,
            "Activate {name} with keyboard"
        );
    }

    pub(super) async fn activate_pointer(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ActivatePointer(name)).await,
            "Activate {name} with pointer"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_focused(&mut self, name: &str) {
        assert!(self.panel.focused(name).await, "Focus remains on {name}");
    }

    pub(super) async fn expect_priority(&mut self, name: &str, expected: Priority) {
        assert_eq!(
            self.panel.priority(name).await,
            Some(expected),
            "Priority on {name}"
        );
    }

    pub(super) async fn expect_no_icon(&mut self, name: &str) {
        assert!(
            self.panel.image_source(name).await.is_none(),
            "{name} has no image icon"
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
}
