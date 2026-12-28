//! Define the `InputGroup` acceptance scenarios shared across desktop modes.

use super::{
    dsl::InputGroupSteps,
    protocol::{Input, InputGroupPanel},
};

pub(super) struct InputGroupSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: InputGroupPanel> InputGroupSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_and_search_counts(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;
        s.expect_text("input-group-default-count", "12 results")
            .await;
        let def = s.bounds("input-group-default").await;
        let align = s.bounds("input-group-alignment").await;
        let icons = s.bounds("input-group-icons").await;
        let text = s.bounds("input-group-text").await;
        let buttons = s.bounds("input-group-buttons").await;
        assert!(def.top < align.top);
        assert!(align.top < icons.top);
        assert!(icons.top < text.top);
        assert!(text.top < buttons.top);
        assert_eq!(
            s.panel
                .image_source("input-group-default-search-icon")
                .await
                .as_deref(),
            Some("/explorer-media/search.svg")
        );

        s.act(Input::TypeInto("input-group-default-search", "button"))
            .await;
        s.expect_text("input-group-default-count", "1 results")
            .await;
        s.act(Input::TypeInto("input-group-default-search", ""))
            .await;
        s.expect_text("input-group-default-count", "12 results")
            .await;
    }

    pub(super) async fn text_additions_and_buttons(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;
        s.expect_text("input-group-text-https", "https://").await;
        s.expect_draft("input-group-text-website", "gpui-kit.com")
            .await;
        s.expect_text("input-group-text-dollar", "$").await;
        s.expect_text("input-group-text-usd", "USD").await;
        s.expect_text("input-group-text-prefix", "https://").await;
        s.expect_draft("input-group-text-domain", "example").await;
        s.expect_text("input-group-text-suffix", ".com").await;
        s.expect_text("input-group-text-company", "@company.com")
            .await;

        s.act(Input::Click("input-group-text-favorite")).await;
        s.expect_draft("input-group-buttons-url", "https://gpui-kit.com")
            .await;
        s.expect_enabled("input-group-buttons-url", true).await;

        assert_eq!(
            s.panel
                .image_source("input-group-buttons-copy-icon")
                .await
                .as_deref(),
            Some("/explorer-media/copy.svg")
        );
        s.act(Input::Click("input-group-buttons-copy")).await;
        assert_eq!(
            s.panel.clipboard().await.as_deref(),
            Some("https://gpui-kit.com")
        );
        assert_eq!(
            s.panel
                .image_source("input-group-buttons-copy-icon")
                .await
                .as_deref(),
            Some("/explorer-media/check.svg")
        );

        s.act(Input::Click("input-group-buttons-select-all")).await;
        assert_eq!(
            s.panel.focused().await.as_deref(),
            Some("input-group-buttons-url")
        );

        assert_eq!(
            s.panel
                .image_source("input-group-buttons-toggle-password-icon")
                .await
                .as_deref(),
            Some("/explorer-media/eye.svg")
        );
        s.act(Input::Click("input-group-buttons-toggle-password"))
            .await;
        assert_eq!(
            s.panel
                .image_source("input-group-buttons-toggle-password-icon")
                .await
                .as_deref(),
            Some("/explorer-media/eye-off.svg")
        );
    }

    pub(super) async fn dropdown_menus_and_popover(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;
        s.expect_draft("input-group-menu-filename", "notes.txt")
            .await;

        s.act(Input::Click("input-group-menu-file-trigger")).await;
        s.expect_present("input-group-menu-file-popup", true).await;
        s.act(Input::Click("input-group-menu-file-clear")).await;
        s.expect_present("input-group-menu-file-popup", false)
            .await;
        s.expect_draft("input-group-menu-filename", "").await;

        s.act(Input::Click("input-group-menu-file-trigger")).await;
        s.act(Input::Click("input-group-menu-file-reset")).await;
        s.expect_draft("input-group-menu-filename", "notes.txt")
            .await;

        s.act(Input::Click("input-group-menu-scope-trigger")).await;
        s.expect_present("input-group-menu-scope-popup", true)
            .await;
        s.act(Input::Click("input-group-menu-scope-1")).await;
        s.expect_text("input-group-menu-scope-trigger-label", "Blog posts")
            .await;

        s.act(Input::Click("input-group-menu-country-trigger"))
            .await;
        s.expect_present("input-group-menu-country-popup", true)
            .await;
        s.act(Input::Click("input-group-menu-country-2")).await;
        s.expect_text("input-group-menu-country-trigger-label", "+46")
            .await;

        s.act(Input::Click("input-group-popover-trigger")).await;
        s.expect_present("input-group-popover-panel", true).await;
        s.expect_text("input-group-popover-title", "Address details")
            .await;
        s.expect_text("input-group-popover-address", "https://gpui-kit.com")
            .await;
        s.act(Input::TypeInto("input-group-popover-host", "example.org"))
            .await;
        s.expect_text("input-group-popover-address", "https://example.org")
            .await;
    }

    pub(super) async fn labels_actions_and_shortcut(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;
        s.act(Input::Click("input-group-labeled-at")).await;
        assert_eq!(
            s.panel.focused().await.as_deref(),
            Some("input-group-labeled-username")
        );

        s.expect_draft("input-group-actions-project", "Input Group")
            .await;
        s.act(Input::Click("input-group-actions-clear")).await;
        s.expect_draft("input-group-actions-project", "").await;
        s.act(Input::Click("input-group-actions-reset")).await;
        s.expect_draft("input-group-actions-project", "Input Group")
            .await;
        s.act(Input::Click("input-group-actions-copy")).await;
        assert_eq!(
            s.panel.clipboard().await.as_deref(),
            Some("Input Group")
        );

        s.act(Input::Submit("input-group-shortcut-search", "Calendar"))
            .await;
        s.expect_text(
            "input-group-shortcut-result",
            "Submitted search: Calendar",
        )
        .await;
        s.expect_text("input-group-loading-status", "Please wait…")
            .await;
    }

    pub(super) async fn validation_disabled_and_spinners(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "input-group-validation-email-message",
            "Validation comes from the application's field value.",
        )
        .await;
        s.act(Input::TypeInto("input-group-validation-email", "bad"))
            .await;
        s.expect_text(
            "input-group-validation-email-message",
            "Enter an email address such as you@example.com.",
        )
        .await;
        let invalid_border = s
            .panel
            .border_color("input-group-validation-email-group")
            .await
            .expect("Invalid border");
        assert!(invalid_border[0] > 0.7 && invalid_border[1] < 0.45);

        s.act(Input::TypeInto(
            "input-group-validation-email",
            "ada@example.com",
        ))
        .await;
        s.expect_text(
            "input-group-validation-email-message",
            "Validation comes from the application's field value.",
        )
        .await;

        s.expect_enabled("input-group-disabled-input", false).await;
        s.expect_draft("input-group-disabled-input", "Unavailable")
            .await;
        s.expect_enabled("input-group-disabled-search", false)
            .await;
        s.expect_enabled("input-group-disabled-invalid-input", false)
            .await;
        s.expect_draft(
            "input-group-disabled-invalid-input",
            "Invalid saved value",
        )
        .await;
        s.expect_text(
            "input-group-disabled-invalid-message",
            "The error remains visible while editing is unavailable.",
        )
        .await;
        s.expect_text("input-group-spinner-3-status", "Saving…")
            .await;
    }

    pub(super) async fn composers_form_chat_and_sizes(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;

        s.expect_text("input-group-ta-counter-footer", "120 characters left")
            .await;
        s.act(Input::TypeInto("input-group-ta-counter", "Hello"))
            .await;
        s.expect_text("input-group-ta-counter-footer", "115 characters left")
            .await;
        s.expect_enabled("input-group-ta-disabled", false).await;
        s.expect_enabled("input-group-ta-disabled-post", false)
            .await;

        s.expect_text("input-group-script-run-count", "Run count: 0")
            .await;
        s.act(Input::Click("input-group-script-run")).await;
        s.expect_text("input-group-script-run-count", "Run count: 1")
            .await;
        s.act(Input::Click("input-group-script-copy")).await;
        assert_eq!(
            s.panel.clipboard().await.as_deref(),
            Some("console.log('Hello, GPUI Kit!');")
        );

        s.expect_enabled("input-group-comment-cancel", false).await;
        s.expect_enabled("input-group-comment-post", false).await;
        s.act(Input::TypeInto("input-group-comment-editor", "Hello"))
            .await;
        s.expect_enabled("input-group-comment-cancel", true).await;
        s.expect_enabled("input-group-comment-post", true).await;
        s.expect_text("input-group-comment-count", "5 characters")
            .await;
        s.act(Input::Click("input-group-comment-post")).await;
        s.expect_text("input-group-comment-posted", "Posted: Hello")
            .await;

        s.expect_enabled("input-group-autogrow-submit", false).await;
        s.act(Input::TypeInto("input-group-autogrow-editor", "Hello"))
            .await;
        s.expect_enabled("input-group-autogrow-submit", true).await;
        s.act(Input::Click("input-group-autogrow-submit")).await;
        s.expect_text("input-group-autogrow-submitted", "Submitted: Hello")
            .await;

        s.act(Input::Click("input-group-contact-save")).await;
        s.expect_text(
            "input-group-contact-saved",
            "Saved: Ada Lovelace — ada@example.com",
        )
        .await;

        s.expect_text("input-group-chat-count", "0/280").await;
        s.expect_enabled("input-group-chat-send", false).await;
        let msg_280: &'static str = Box::leak("a".repeat(280).into_boxed_str());
        let msg_281: &'static str = Box::leak("a".repeat(281).into_boxed_str());
        s.act(Input::TypeInto("input-group-chat-editor", msg_280))
            .await;
        s.expect_text("input-group-chat-count", "280/280").await;
        s.expect_enabled("input-group-chat-send", true).await;
        s.act(Input::TypeInto("input-group-chat-editor", msg_281))
            .await;
        s.expect_text("input-group-chat-count", "281/280").await;
        s.expect_enabled("input-group-chat-send", false).await;

        s.act(Input::TypeInto("input-group-chat-editor", "Hello"))
            .await;
        s.act(Input::Click("input-group-chat-attach")).await;
        s.expect_present("input-group-chat-attachment", true).await;
        s.act(Input::Click("input-group-chat-send")).await;
        s.expect_text("input-group-chat-receipt", "Sent: Hello")
            .await;
        s.expect_present("input-group-chat-attachment", false).await;

        let xs = s.bounds("input-group-size-xs-group").await;
        let sm = s.bounds("input-group-size-sm-group").await;
        let md = s.bounds("input-group-size-md-group").await;
        let lg = s.bounds("input-group-size-lg-group").await;
        assert!(xs.height < sm.height);
        assert!(sm.height < md.height);
        assert!(md.height < lg.height);
    }

    pub(super) async fn headings_and_descriptions(&mut self) {
        let mut s = InputGroupSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "InputGroup").await;
        s.expect_text(
            "panel-description",
            "Compose inputs and textareas with icons, text, actions, and toolbars in one frame.",
        )
        .await;
        s.expect_text("input-group-default-heading", "Default")
            .await;
        s.expect_text("input-group-alignment-heading", "Alignment")
            .await;
        s.expect_text(
            "input-group-alignment-description",
            "Place addons before, after, above, or below the control.",
        )
        .await;
        s.expect_text("input-group-icons-heading", "Icons").await;
        s.expect_text("input-group-text-heading", "Text").await;
        s.expect_text("input-group-buttons-heading", "Buttons")
            .await;
        s.expect_text("input-group-sizes-heading", "Sizes").await;
    }
}
