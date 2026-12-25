use super::protocol::{Input, NotificationPanel, Rect};

pub(super) struct Notification<'a, D>(&'a mut D);

impl<'a, D: NotificationPanel> Notification<'a, D> {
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

    pub(super) async fn then_focused(&mut self, expected: &str) {
        assert_eq!(self.0.focused().await.as_deref(), Some(expected));
    }

    pub(super) async fn then_text_count(&mut self, needle: &str, expected: usize) {
        assert_eq!(self.0.text_count(needle).await, expected, "{needle}");
    }

    pub(super) async fn then_fill_near(&mut self, name: &str, expected: [u8; 3]) {
        let actual = self
            .0
            .button_fill_rgb(name)
            .await
            .unwrap_or_else(|| panic!("Missing button fill for {name}"));
        for (a, e) in actual.into_iter().zip(expected) {
            assert!(
                a.abs_diff(e) <= 8,
                "{name} fill {actual:?} differs from expected {expected:?}"
            );
        }
    }

    pub(super) async fn then_link_requested(&mut self, expected: &str) {
        assert_eq!(self.0.link_requests().await, vec![expected.to_owned()]);
    }
}
