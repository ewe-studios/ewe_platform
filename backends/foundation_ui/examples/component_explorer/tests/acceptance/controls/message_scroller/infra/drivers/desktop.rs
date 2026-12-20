use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

use super::super::super::protocol::{Input, MessageScrollerPanel};
use crate::simulated_message_samples::{open, read_earlier_notes};

pub(crate) struct DesktopMessageScroller(HeadlessDesktop);

impl DesktopMessageScroller {
    pub(crate) async fn open(server: bool) -> Self {
        Self(open(server).await)
    }
}

impl MessageScrollerPanel for DesktopMessageScroller {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        ready(match input {
            Input::OpenConversation => self.0.enter_named("MessageScroller"),
            Input::ReadEarlierNotes => {
                read_earlier_notes(&mut self.0);
                true
            }
            Input::StartResponse => self.0.enter_named("message-scroller-start"),
            Input::ReadNextChunk => self.0.enter_named("message-scroller-continue"),
        })
    }

    fn sample_response(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("message-scroller-reply"))
    }
}
