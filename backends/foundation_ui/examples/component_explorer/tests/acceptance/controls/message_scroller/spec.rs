use super::{
    dsl::MessageScroller,
    protocol::{Input::*, MessageScrollerPanel},
};

const FIRST_CHUNK: &str = "The sample response";
const COMPLETE_RESPONSE: &str = "The sample response is ready.";

pub(super) struct MessageScrollerSpec<'a, D> {
    scroller: MessageScroller<'a, D>,
}

impl<'a, D: MessageScrollerPanel> MessageScrollerSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            scroller: MessageScroller::new(panel),
        }
    }

    pub(super) async fn starting_the_response_shows_the_first_chunk(&mut self) {
        self.scroller
            .given(&[OpenConversation, ReadEarlierNotes])
            .await;
        self.scroller.when(StartResponse).await;
        self.scroller.then_the_response_is(FIRST_CHUNK).await;
    }

    pub(super) async fn reading_the_next_chunk_updates_the_sample_response(&mut self) {
        self.scroller
            .given(&[OpenConversation, ReadEarlierNotes, StartResponse])
            .await;
        self.scroller.given_the_first_chunk_is(FIRST_CHUNK).await;
        self.scroller.when(ReadNextChunk).await;
        self.scroller.then_the_response_is(COMPLETE_RESPONSE).await;
    }
}
