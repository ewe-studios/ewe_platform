//! Provide domain steps for the `LayoutDirection` acceptance specification.

use super::protocol::{Input, LayoutDirectionPanel, Rect};

pub(super) struct LayoutDirectionSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: LayoutDirectionPanel> LayoutDirectionSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::OpenLayoutDirection).await,
            "Open LayoutDirection"
        );
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn invoke_without_focus(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Invoke(name)).await, "Invoke {name}");
    }

    pub(super) async fn replace_text(&mut self, name: &'static str, text: &'static str) {
        assert!(
            self.panel.act(Input::TypeReplace(name, text)).await,
            "Replace {name} with {text}"
        );
    }

    pub(super) async fn move_slider(&mut self, name: &'static str, fraction: f32) {
        assert!(
            self.panel.act(Input::SetSlider(name, fraction)).await,
            "Set slider {name} to {fraction}"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_value(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.value(name).await.as_deref(),
            Some(expected),
            "Value on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Placeholder on {name}"
        );
    }

    pub(super) async fn expect_selected(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.selected(name).await,
            Some(expected),
            "Selected state on {name}"
        );
    }

    pub(super) async fn expect_checked(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.checked(name).await,
            Some(expected),
            "Checked state on {name}"
        );
    }

    pub(super) async fn expect_focused(&mut self, name: &str) {
        assert!(self.panel.focused(name).await, "Focus stays on {name}");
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
}
