#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    SearchCatalog(&'static str),
    OpenClipboard,
    EditCopyText(&'static str),
    CopyCurrentText,
}

pub(super) trait ClipboardPanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn clipboard_text(&mut self) -> Option<String>;
    async fn field_value(&mut self) -> Option<String>;
    async fn confirmation(&mut self) -> Option<String>;
}
