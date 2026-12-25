//! Provide domain steps for the `Label` acceptance specification.

use super::protocol::{Input, LabelPanel, Rect};

pub(super) struct LabelSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: LabelPanel> LabelSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenLabel).await, "Open Label");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn search(&mut self, query: &'static str) {
        assert!(
            self.panel.act(Input::TypeQuery(query)).await,
            "Type query {query}"
        );
    }

    pub(super) async fn clear_with_escape(&mut self) {
        assert!(
            self.panel.act(Input::ClearQueryWithEscape).await,
            "Clear query with Escape"
        );
    }

    pub(super) async fn redraw(&mut self) {
        assert!(self.panel.act(Input::Redraw).await, "Redraw Label");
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

    pub(super) async fn expect_checked(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.checked(name).await,
            Some(expected),
            "Checked state on {name}"
        );
    }

    pub(super) async fn expect_highlights(&mut self, name: &str, expected: &[&str]) {
        let actual = self.panel.bold_spans(name).await.unwrap_or_default();
        let expected: Vec<String> = expected.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(actual, expected, "Highlighted spans on {name}");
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

    pub(super) async fn expect_accessible_contains(&mut self, snippet: &str, present: bool) {
        let tree = self
            .panel
            .accessibility_tree()
            .await
            .unwrap_or_default();
        assert_eq!(
            tree.contains(snippet),
            present,
            "Accessibility tree contains `{snippet}` should be {present}"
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
