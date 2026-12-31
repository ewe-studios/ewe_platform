//! Define the Textarea acceptance scenarios shared across desktop modes.

use super::{
    dsl::TextareaSteps,
    protocol::{Input, SizeOption, TextareaPanel, TokenKindOption},
};

pub(super) struct TextareaSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: TextareaPanel> TextareaSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        s.expect_text("textarea-size", "Size: Medium").await;
        s.expect_text("textarea-notes-position", "0:0").await;
        let notes = s.bounds("textarea-notes").await;
        let no_wrap = s.bounds("textarea-no-wrap").await;
        let auto_grow = s.bounds("textarea-auto-grow").await;
        let spell = s.bounds("textarea-spell-check").await;
        let grow_no_wrap = s.bounds("textarea-auto-grow-no-wrap").await;
        let chat = s.bounds("textarea-chat").await;
        let composer = s.bounds("textarea-composer").await;
        let tokens = s.bounds("textarea-tokens").await;
        assert!(notes.top < no_wrap.top);
        assert!(no_wrap.top < auto_grow.top);
        assert!(auto_grow.top < spell.top);
        assert!(spell.top < grow_no_wrap.top);
        assert!(grow_no_wrap.top < chat.top);
        assert!(chat.top < composer.top);
        assert!(composer.top < tokens.top);
        assert!((notes.width - 560.0).abs() <= 2.0);
        assert!(notes.height >= 220.0);
        s.expect_present("textarea-tokens-status", false).await;
    }

    pub(super) async fn insert_and_replace(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        s.act(Input::ClickButton("textarea-notes-insert")).await;
        let inserted = s.panel.draft("textarea-notes").await.unwrap_or_default();
        assert!(inserted.starts_with("Hello 你好Hello 世界"));
        s.expect_text("textarea-notes-position", "0:8").await;

        s.act(Input::ClickButton("textarea-notes-replace")).await;
        s.expect_draft("textarea-notes", "Hello 你好").await;
        s.expect_text("textarea-notes-position", "0:8").await;
    }

    pub(super) async fn no_wrap_and_auto_grow(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        let no_wrap_before = s.bounds("textarea-no-wrap").await;
        s.act(Input::FocusField("textarea-no-wrap")).await;
        s.act(Input::TypeText("Extra single-line text")).await;
        let no_wrap_after = s.bounds("textarea-no-wrap").await;
        assert!((no_wrap_after.height - no_wrap_before.height).abs() <= 1.0);

        s.act(Input::FocusField("textarea-auto-grow")).await;
        s.act(Input::TypeText(" appended words")).await;
        let grow = s
            .panel
            .draft("textarea-auto-grow")
            .await
            .unwrap_or_default();
        assert!(grow.contains("appended words"));

        s.act(Input::FocusField("textarea-auto-grow-no-wrap")).await;
        s.act(Input::PressKey("enter")).await;
        s.act(Input::TypeText("second line")).await;
        let single_grow = s
            .panel
            .draft("textarea-auto-grow-no-wrap")
            .await
            .unwrap_or_default();
        assert!(single_grow.contains('\n'));
        assert!(single_grow.contains("second line"));
    }

    pub(super) async fn spell_check_suggestion(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        let initial = s
            .panel
            .draft("textarea-spell-check")
            .await
            .unwrap_or_default();
        assert!(initial.starts_with("Teh words this spell checker"));
        s.expect_present("textarea-spell-menu", false).await;

        s.act(Input::SecondaryClick("textarea-spell-check")).await;
        s.expect_present("textarea-spell-menu", true).await;
        s.expect_text("textarea-spell-suggestion-0", "the").await;
        s.act(Input::ClickButton("textarea-spell-suggestion-0"))
            .await;
        s.expect_present("textarea-spell-menu", false).await;
        let fixed = s
            .panel
            .draft("textarea-spell-check")
            .await
            .unwrap_or_default();
        assert!(fixed.starts_with("the words this spell checker"));
    }

    pub(super) async fn chat_enter_and_trim(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        s.expect_text("textarea-chat-count", "0").await;
        s.act(Input::FocusField("textarea-chat")).await;
        s.act(Input::TypeText("   ")).await;
        s.act(Input::PressKey("enter")).await;
        s.expect_text("textarea-chat-count", "0").await;

        s.act(Input::TypeText("  Line 1")).await;
        s.act(Input::PressKey("shift-enter")).await;
        s.act(Input::TypeText("Line 2  ")).await;
        s.act(Input::PressKey("enter")).await;
        s.expect_text("textarea-chat-count", "1").await;
        s.expect_text("textarea-chat-msg-0-text", "Line 1\nLine 2")
            .await;
        s.expect_draft("textarea-chat", "").await;
    }

    pub(super) async fn composer_paste_text_fallback(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        s.expect_present("textarea-composer-attachments", false)
            .await;
        s.act(Input::PasteText("textarea-composer", "Plain note"))
            .await;
        s.expect_draft("textarea-composer", "Plain note").await;
        s.expect_present("textarea-composer-attachments", false)
            .await;
    }

    pub(super) async fn tokens_workflow_save_restore_send_readonly_disabled(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        assert_eq!(
            s.panel
                .image_source("textarea-tokens-cmd-icon")
                .await
                .as_deref(),
            Some("/explorer-media/square-terminal.svg")
        );
        assert_eq!(
            s.panel
                .image_source("textarea-tokens-img-icon")
                .await
                .as_deref(),
            Some("/explorer-media/image.svg")
        );
        assert_eq!(
            s.panel
                .image_source("textarea-tokens-skill-icon")
                .await
                .as_deref(),
            Some("/explorer-media/sparkles.svg")
        );
        assert_eq!(
            s.panel
                .image_source("textarea-tokens-mention-icon")
                .await
                .as_deref(),
            Some("/explorer-media/at-sign.svg")
        );
        s.expect_enabled("textarea-tokens-restore", false).await;

        s.act(Input::ClickButton("textarea-tokens-save")).await;
        s.expect_enabled("textarea-tokens-restore", true).await;

        s.act(Input::InsertToken(TokenKindOption::Command)).await;
        let refs = s
            .panel
            .text("textarea-tokens-refs")
            .await
            .unwrap_or_default();
        assert_eq!(refs.matches("command:commit-pr").count(), 2);

        s.act(Input::ClickButton("textarea-tokens-restore")).await;
        let restored = s
            .panel
            .text("textarea-tokens-refs")
            .await
            .unwrap_or_default();
        assert_eq!(restored.matches("command:commit-pr").count(), 1);

        s.act(Input::TapTokenChip(0)).await;
        s.expect_text("textarea-tokens-status", "Would run /commit-pr")
            .await;

        s.act(Input::ClickButton("textarea-tokens-send")).await;
        let sent_status = s
            .panel
            .text("textarea-tokens-status")
            .await
            .unwrap_or_default();
        assert!(sent_status.contains("with 4 references"));
        assert!(sent_status.contains("\\n"));

        s.act(Input::ClickButton("textarea-tokens-readonly")).await;
        s.expect_checked("textarea-tokens-readonly", true).await;
        s.expect_enabled("textarea-tokens-cmd", false).await;

        s.act(Input::ClickButton("textarea-tokens-disabled")).await;
        s.expect_checked("textarea-tokens-disabled", true).await;
        s.expect_enabled("textarea-tokens", false).await;
        s.expect_enabled("textarea-tokens-send", false).await;
        s.expect_enabled("textarea-tokens-save", false).await;
    }

    pub(super) async fn size_menu_and_prompts(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        s.expect_placeholder("textarea-notes", "Enter text here...")
            .await;
        s.expect_placeholder("textarea-auto-grow", "Enter text here...")
            .await;
        s.expect_placeholder("textarea-auto-grow-no-wrap", "Enter text here...")
            .await;
        s.expect_placeholder(
            "textarea-composer",
            "Paste a screenshot here, it becomes an attachment above",
        )
        .await;

        s.act(Input::OpenSizeMenu).await;
        s.expect_present("textarea-size-menu", true).await;
        assert!(s.panel.menu_mark("textarea-size-medium").await.is_some());
        s.act(Input::SelectSize(SizeOption::Large)).await;
        s.expect_text("textarea-size", "Size: Large").await;
        s.act(Input::OpenSizeMenu).await;
        assert!(s.panel.menu_mark("textarea-size-large").await.is_some());
        assert!(s.panel.menu_mark("textarea-size-medium").await.is_none());
    }

    pub(super) async fn headings_and_descriptions(&mut self) {
        let mut s = TextareaSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "Textarea").await;
        s.expect_text("panel-description", "Input with multi-line mode.")
            .await;
        s.expect_text("textarea-notes-heading", "Textarea").await;
        s.expect_text("textarea-no-wrap-heading", "No Wrap").await;
        s.expect_text("textarea-auto-grow-heading", "Auto Grow")
            .await;
        s.expect_text("textarea-spell-check-heading", "Spell Check")
            .await;
        s.expect_text(
            "textarea-auto-grow-no-wrap-heading",
            "Auto Grow with No Wrap",
        )
        .await;
        s.expect_text("textarea-chat-heading", "Submit on Enter (Chat)")
            .await;
        s.expect_text("textarea-composer-heading", "Paste Images (Composer)")
            .await;
        s.expect_text(
            "textarea-composer-description",
            "Paste a screenshot, it lands as an attachment pill above.",
        )
        .await;
        s.expect_text("textarea-tokens-heading", "Atomic inline tokens")
            .await;
        s.expect_text(
            "textarea-tokens-description",
            "References keep their identity through selection, deletion and undo. Copy returns the underlying text.",
        )
        .await;
    }
}
