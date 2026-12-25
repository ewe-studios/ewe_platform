//! Provide domain steps for the `Welcome` acceptance specification.

use super::protocol::{Input, Rect, WelcomePanel};

pub(super) struct WelcomeSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: WelcomePanel> WelcomeSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenWelcome).await, "Open Welcome");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn scroll_to(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ScrollTo(name)).await,
            "Scroll to {name}"
        );
    }

    pub(super) async fn scroll_top(&mut self) {
        assert!(self.panel.act(Input::ScrollTop).await, "Scroll to top");
    }

    pub(super) async fn select_and_copy(
        &mut self,
        node: &'static str,
        start_phrase: &'static str,
        end_phrase: &'static str,
    ) -> String {
        assert!(
            self.panel
                .act(Input::SelectSubstring(node, start_phrase, end_phrase))
                .await,
            "Select `{start_phrase}`..`{end_phrase}` inside {node}"
        );
        assert!(self.panel.act(Input::CopySelection).await, "Copy selection");
        self.panel
            .clipboard()
            .await
            .expect("Clipboard text after copy")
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

    pub(super) async fn scroll_offset(&mut self, name: &str) -> f32 {
        self.panel
            .scroll_offset(name)
            .await
            .unwrap_or_else(|| panic!("Scroll offset on {name}"))
    }
}
