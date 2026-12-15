#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenMessage,
    EditReplyDraft(&'static str),
    RetryAttachment,
}

pub(super) trait MessagePanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn draft(&mut self) -> Option<String>;
}
