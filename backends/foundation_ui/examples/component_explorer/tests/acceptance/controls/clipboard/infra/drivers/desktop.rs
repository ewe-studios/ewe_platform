use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

use super::super::super::protocol::{ClipboardPanel, Input};
use crate::{simulated_message_samples, type_into};

pub(crate) struct DesktopClipboard(HeadlessDesktop);

impl DesktopClipboard {
    pub(crate) async fn open(server: bool) -> Self {
        Self(simulated_message_samples::open(server).await)
    }
}

impl ClipboardPanel for DesktopClipboard {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        match input {
            Input::SearchCatalog(text) => type_into(&mut self.0, "component-search", text),
            Input::OpenClipboard => return ready(self.0.enter_named("Clipboard")),
            Input::EditCopyText(text) => type_into(&mut self.0, "clipboard-input", text),
            Input::CopyCurrentText => return ready(self.0.enter_named("clipboard-copy")),
        }
        ready(true)
    }

    fn clipboard_text(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.clipboard_text())
    }

    fn field_value(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_value("clipboard-input"))
    }

    fn confirmation(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("clipboard-confirmation"))
    }
}
