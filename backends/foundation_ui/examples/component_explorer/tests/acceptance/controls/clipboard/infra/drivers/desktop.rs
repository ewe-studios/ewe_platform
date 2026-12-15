use foundation_ui_native::desktop::HeadlessDesktop;

use super::super::super::protocol::{ClipboardPanel, Input};
use crate::{simulated_message_samples, type_into};

pub(crate) struct DesktopClipboard(HeadlessDesktop);

impl DesktopClipboard {
    pub(crate) async fn open(server: bool) -> Self {
        Self(simulated_message_samples::open(server).await)
    }
}

impl ClipboardPanel for DesktopClipboard {
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::SearchCatalog(text) => type_into(&mut self.0, "component-search", text),
            Input::OpenClipboard => return self.0.enter_named("Clipboard"),
            Input::EditCopyText(text) => type_into(&mut self.0, "clipboard-input", text),
            Input::CopyCurrentText => return self.0.enter_named("clipboard-copy"),
        }
        true
    }

    async fn clipboard_text(&mut self) -> Option<String> {
        self.0.clipboard_text()
    }

    async fn field_value(&mut self) -> Option<String> {
        self.0.named_value("clipboard-input")
    }

    async fn confirmation(&mut self) -> Option<String> {
        self.0.named_text("clipboard-confirmation")
    }
}
