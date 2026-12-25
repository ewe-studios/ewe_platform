use super::protocol::{Input, MessagePanel, Rect};

pub(super) struct Message<'a, D>(&'a mut D);

impl<'a, D: MessagePanel> Message<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given(&mut self, setup: &[Input]) {
        for &input in setup {
            self.apply(input).await;
        }
    }

    pub(super) async fn when(&mut self, input: Input) {
        self.apply(input).await;
    }

    async fn apply(&mut self, input: Input) {
        assert!(self.0.act(input).await, "Apply {input:?}");
    }

    pub(super) async fn then_text(&mut self, name: &str, expected: &str) {
        assert_eq!(self.0.text(name).await.as_deref(), Some(expected), "{name}");
    }

    pub(super) async fn then_bounds(&mut self, name: &str) -> Rect {
        self.0
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn then_present(&mut self, name: &str, present: bool) {
        assert_eq!(self.0.has_node(name).await, present, "{name}");
    }

    pub(super) async fn then_image_ends_with(&mut self, name: &str, suffix: &str) {
        let path = self
            .0
            .image_end(name)
            .await
            .unwrap_or_else(|| panic!("Resolve image {name}"));
        assert!(path.ends_with(suffix), "{name} resolved to {path}");
    }

    pub(super) async fn then_focused(&mut self, expected: &str) {
        assert_eq!(
            self.0.focused().await.as_deref(),
            Some(expected),
            "Focused target"
        );
    }

    pub(super) async fn then_clipboard(&mut self, expected: &str) {
        assert_eq!(
            self.0.clipboard().await.as_deref(),
            Some(expected),
            "Clipboard"
        );
    }

    pub(super) async fn then_no_links_and_no_errors(&mut self) {
        assert_eq!(self.0.link_requests().await, Vec::<String>::new());
        assert_eq!(self.0.surface_error().await, None);
    }

    pub(super) async fn action_count(&mut self) -> usize {
        self.0.action_count().await
    }
}
