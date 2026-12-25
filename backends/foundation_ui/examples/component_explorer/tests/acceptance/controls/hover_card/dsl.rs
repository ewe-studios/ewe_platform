use super::protocol::{HoverCardPanel, Input, Rect};

pub(super) struct HoverCard<'a, D>(&'a mut D);

impl<'a, D: HoverCardPanel> HoverCard<'a, D> {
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

    pub(super) async fn then_present(&mut self, name: &str, expected: bool) {
        assert_eq!(self.0.has_node(name).await, expected, "{name}");
    }

    pub(super) async fn then_bounds(&mut self, name: &str) -> Rect {
        self.0
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Missing bounds for {name}"))
    }

    pub(super) async fn then_scroll_offset(&mut self, name: &str) -> f32 {
        self.0
            .scroll_offset(name)
            .await
            .unwrap_or_else(|| panic!("Missing scroll offset for {name}"))
    }

    pub(super) async fn then_image_ends_with(&mut self, name: &str, suffix: &str) {
        let actual = self.0.image_end(name).await;
        assert!(
            actual.as_deref().is_some_and(|path| path.ends_with(suffix)),
            "{name} expected image suffix {suffix}, got {actual:?}"
        );
    }
}
