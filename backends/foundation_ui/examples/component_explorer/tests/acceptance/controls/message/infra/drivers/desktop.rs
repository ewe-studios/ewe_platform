use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

use super::super::super::protocol::{Input, MessagePanel};
use crate::{simulated_message_samples, type_into};

pub(crate) struct DesktopMessage(HeadlessDesktop);

impl DesktopMessage {
    pub(crate) async fn open(server: bool) -> Self {
        Self(simulated_message_samples::open(server).await)
    }
}

impl MessagePanel for DesktopMessage {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        ready(match input {
            Input::OpenMessage => self.0.enter_named("Message"),
            Input::EditReplyDraft(text) => {
                type_into(&mut self.0, "message-sample-draft", text);
                true
            }
            Input::RetryAttachment => self.0.enter_named("message-retry-file"),
        })
    }

    fn draft(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.draft_value("message-sample-draft"))
    }
}
