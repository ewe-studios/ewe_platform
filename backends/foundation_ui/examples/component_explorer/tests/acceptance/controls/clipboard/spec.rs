use super::{
    dsl::Clipboard,
    protocol::{ClipboardPanel, Input::*},
};

const SEARCH: &str = "clipboard";
const EDIT: &str = "sample";
const EDITED_TEXT: &str = "Project brief.pdfsample";

pub(super) struct ClipboardSpec<'a, D> {
    clipboard: Clipboard<'a, D>,
}

impl<'a, D: ClipboardPanel> ClipboardSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            clipboard: Clipboard::new(panel),
        }
    }

    pub(super) async fn filtering_to_the_clipboard_preview_does_not_copy(&mut self) {
        self.clipboard.when(SearchCatalog(SEARCH)).await;
        self.clipboard.then_clipboard_is_empty().await;
    }

    pub(super) async fn opening_the_clipboard_example_does_not_copy(&mut self) {
        self.clipboard.given(&[SearchCatalog(SEARCH)]).await;
        self.clipboard.when(OpenClipboard).await;
        self.clipboard.then_clipboard_is_empty().await;
    }

    pub(super) async fn editing_the_copy_field_does_not_copy(&mut self) {
        self.clipboard
            .given(&[SearchCatalog(SEARCH), OpenClipboard])
            .await;
        self.clipboard.when(EditCopyText(EDIT)).await;
        self.clipboard.then_field_contains(EDITED_TEXT).await;
        self.clipboard.then_clipboard_is_empty().await;
    }

    pub(super) async fn pressing_enter_on_copy_writes_and_confirms_the_edited_text(&mut self) {
        self.clipboard
            .given(&[SearchCatalog(SEARCH), OpenClipboard, EditCopyText(EDIT)])
            .await;
        let entered = self
            .clipboard
            .given_the_edited_value_with_an_empty_clipboard(EDITED_TEXT)
            .await;
        self.clipboard.when(CopyCurrentText).await;
        self.clipboard.then_clipboard_contains(&entered).await;
        self.clipboard
            .then_confirmation_says("Copied: Project brief.pdfsample")
            .await;
    }
}
