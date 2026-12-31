use super::protocol::{Input, MessageScrollerPanel, Rect};

pub(super) struct MessageScroller<'a, D>(&'a mut D);

impl<'a, D: MessageScrollerPanel> MessageScroller<'a, D> {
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

    pub(super) async fn then_enabled(&mut self, name: &str, expected: bool) {
        assert_eq!(self.0.enabled(name).await, Some(expected), "{name}");
    }

    pub(super) async fn then_present(&mut self, name: &str, expected: bool) {
        assert_eq!(self.0.has_node(name).await, expected, "{name}");
    }

    pub(super) async fn then_draft(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.0.draft(name).await.as_deref(),
            Some(expected),
            "{name}"
        );
    }

    pub(super) async fn then_bounds(&mut self, name: &str) -> Rect {
        self.0
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Missing bounds for {name}"))
    }

    pub(super) async fn then_visible_in(&mut self, item: &str, container: &str) {
        let item_rect = self.then_bounds(item).await;
        let box_rect = self.then_bounds(container).await;
        assert!(
            item_rect.bottom() > box_rect.top && item_rect.top < box_rect.bottom(),
            "{item} ({:?}..{:?}) not visible in {container} ({:?}..{:?})",
            item_rect.top,
            item_rect.bottom(),
            box_rect.top,
            box_rect.bottom()
        );
    }

    pub(super) async fn then_scroll_offset(&mut self, name: &str) -> f32 {
        self.0
            .scroll_offset(name)
            .await
            .unwrap_or_else(|| panic!("Missing scroll offset for {name}"))
    }

    pub(super) async fn then_text_count(&mut self, needle: &str, expected: usize) {
        assert_eq!(self.0.text_count(needle).await, expected, "{needle}");
    }

    pub(super) async fn then_has_scrollbar(&mut self, name: &str, expected: bool) {
        assert_eq!(self.0.has_scrollbar(name).await, expected, "{name}");
    }
}
