use super::protocol::{ClipboardPanel, Input};

pub(super) struct Clipboard<'a, D>(&'a mut D);

impl<'a, D: ClipboardPanel> Clipboard<'a, D> {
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

    pub(super) async fn then_clipboard_is_empty(&mut self) {
        assert_eq!(self.0.clipboard_text().await, None);
    }

    pub(super) async fn given_the_edited_value_with_an_empty_clipboard(
        &mut self,
        expected: &str,
    ) -> String {
        let entered = self.read_edited_value(expected).await;
        self.then_clipboard_is_empty().await;
        entered
    }

    pub(super) async fn then_field_contains(&mut self, expected: &str) {
        self.read_edited_value(expected).await;
    }

    async fn read_edited_value(&mut self, expected: &str) -> String {
        let entered = self
            .0
            .field_value()
            .await
            .expect("Read the edited copy field");
        assert_eq!(entered, expected);
        entered
    }

    pub(super) async fn then_clipboard_contains(&mut self, expected: &str) {
        assert_eq!(self.0.clipboard_text().await.as_deref(), Some(expected));
    }

    pub(super) async fn then_confirmation_says(&mut self, expected: &str) {
        assert_eq!(self.0.confirmation().await.as_deref(), Some(expected));
    }
}
