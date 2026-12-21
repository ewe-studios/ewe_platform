use super::{
    dsl::Message,
    protocol::{Input::*, MessagePanel},
};

const EDIT: &str = "sample";

pub(super) struct MessageSpec<'a, D> {
    message: Message<'a, D>,
}

impl<'a, D: MessagePanel> MessageSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            message: Message::new(panel),
        }
    }

    pub(super) async fn typing_updates_the_reply_draft(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message.when(EditReplyDraft(EDIT)).await;
        self.message.then_the_draft_ends_with(EDIT).await;
    }

    pub(super) async fn pressing_enter_on_retry_preserves_the_edited_draft(&mut self) {
        self.message
            .given(&[OpenMessage, EditReplyDraft(EDIT)])
            .await;
        let draft = self.message.given_the_edited_draft(EDIT).await;
        self.message.when(RetryAttachment).await;
        self.message.then_the_draft_is(&draft).await;
    }
}
