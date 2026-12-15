use super::protocol::{Input, MessageScrollerPanel};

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

    pub(super) async fn given_the_first_chunk_is(&mut self, expected: &str) {
        self.then_the_response_is(expected).await;
    }

    pub(super) async fn then_the_response_is(&mut self, expected: &str) {
        assert_eq!(self.0.sample_response().await.as_deref(), Some(expected));
    }
}
