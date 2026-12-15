#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenConversation,
    ReadEarlierNotes,
    StartResponse,
    ReadNextChunk,
}

pub(super) trait MessageScrollerPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn sample_response(&mut self) -> Option<String>;
}
