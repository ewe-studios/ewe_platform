use super::protocol::{Input, MessagePanel};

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

    pub(super) async fn given_the_edited_draft(&mut self, expected: &str) -> String {
        self.read_edited_draft(expected).await
    }

    pub(super) async fn then_the_draft_ends_with(&mut self, expected: &str) {
        self.read_edited_draft(expected).await;
    }

    async fn read_edited_draft(&mut self, expected: &str) -> String {
        let draft = self.0.draft().await.expect("Read the edited reply draft");
        assert!(draft.ends_with(expected), "Edited reply draft: {draft:?}");
        draft
    }

    pub(super) async fn then_the_draft_is(&mut self, expected: &str) {
        assert_eq!(self.0.draft().await.as_deref(), Some(expected));
    }
}
