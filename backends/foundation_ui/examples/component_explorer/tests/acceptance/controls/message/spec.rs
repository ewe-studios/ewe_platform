use super::{
    dsl::Message,
    protocol::{Input::*, MessagePanel},
};

pub(super) struct MessageSpec<'a, D> {
    message: Message<'a, D>,
}

impl<'a, D: MessagePanel> MessageSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            message: Message::new(panel),
        }
    }

    pub(super) async fn open_message(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message
            .then_text("msg-align-alice-sender", "Alice")
            .await;
        self.message
            .then_text("msg-align-alice-time", "10:24 AM")
            .await;
        self.message
            .then_text("msg-align-alice-bubble-text", "Can you review this?")
            .await;
        self.message
            .then_text("msg-align-alice-footer", "Read")
            .await;

        self.message.then_text("msg-align-you-sender", "You").await;
        self.message
            .then_text("msg-align-you-time", "10:25 AM")
            .await;
        self.message
            .then_text(
                "msg-align-you-bubble-text",
                "Sure — I will send notes shortly.",
            )
            .await;
        self.message
            .then_text("msg-align-you-footer", "Delivered")
            .await;

        let alice = self.message.then_bounds("msg-align-alice-bubble").await;
        let you = self.message.then_bounds("msg-align-you-bubble").await;
        assert!(alice.left < you.left);
    }

    pub(super) async fn compare_the_sender_slots(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message
            .then_present("msg-avatar-alice-img", true)
            .await;
        self.message.then_text("msg-avatar-jordan-img", "JP").await;
        let alice = self.message.then_bounds("msg-avatar-alice-bubble").await;
        let jordan = self.message.then_bounds("msg-avatar-jordan-bubble").await;
        let empty = self.message.then_bounds("msg-avatar-empty-bubble").await;
        assert!((alice.left - jordan.left).abs() <= 1.0);
        assert!((jordan.left - empty.left).abs() <= 1.0);
        self.message
            .then_present("msg-avatar-empty-slot", true)
            .await;
    }

    pub(super) async fn read_the_support_message(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message.then_text("msg-hf-support-avatar", "ST").await;
        self.message
            .then_text("msg-hf-support-sender", "Support")
            .await;
        self.message
            .then_text("msg-hf-support-time", "10:42 AM")
            .await;
        self.message
            .then_text(
                "msg-hf-support-bubble-text",
                "Your issue has been assigned to the team.",
            )
            .await;
        self.message
            .then_text("msg-hf-support-footer", "Read by 3 people")
            .await;
        self.message
            .then_text("msg-hf-you-header", "You · Just now")
            .await;
        self.message
            .then_text("msg-hf-you-bubble-text", "Thank you for the quick update.")
            .await;
        self.message
            .then_text("msg-hf-you-footer", "Delivered")
            .await;
    }

    pub(super) async fn tab_copy_to_like(&mut self) {
        if !self.message.supports_keyboard_tab_focus() {
            self.message.given(&[OpenMessage]).await;
            self.message.then_present("msg-action-copy", true).await;
            self.message.then_present("msg-action-like", true).await;
            self.message.then_no_links_and_no_errors().await;
            return;
        }
        self.message
            .given(&[OpenMessage, Focus("msg-action-copy")])
            .await;
        self.message.then_focused("msg-action-copy").await;
        self.message.when(PressKey("tab")).await;
        self.message.then_focused("msg-action-like").await;
        self.message.then_no_links_and_no_errors().await;
    }

    pub(super) async fn tab_like_to_save(&mut self) {
        if !self.message.supports_keyboard_tab_focus() {
            self.message.given(&[OpenMessage]).await;
            self.message.then_present("msg-action-like", true).await;
            self.message.then_present("msg-action-save", true).await;
            return;
        }
        self.message
            .given(&[OpenMessage, Focus("msg-action-like")])
            .await;
        self.message.when(PressKey("tab")).await;
        self.message.then_focused("msg-action-save").await;
    }

    pub(super) async fn tab_save_to_retry(&mut self) {
        if !self.message.supports_keyboard_tab_focus() {
            self.message.given(&[OpenMessage]).await;
            self.message.then_present("msg-action-save", true).await;
            self.message.then_present("msg-action-retry", true).await;
            return;
        }
        self.message
            .given(&[OpenMessage, Focus("msg-action-save")])
            .await;
        self.message.when(PressKey("tab")).await;
        self.message.then_focused("msg-action-retry").await;
    }

    pub(super) async fn enter_on_copy_message(&mut self) {
        self.enter_action_keeps_clipboard("msg-action-copy").await;
    }

    pub(super) async fn enter_on_like_message(&mut self) {
        self.enter_action_keeps_clipboard("msg-action-like").await;
    }

    pub(super) async fn enter_on_save_message(&mut self) {
        self.enter_action_keeps_clipboard("msg-action-save").await;
    }

    async fn enter_action_keeps_clipboard(&mut self, control: &'static str) {
        self.message
            .given(&[OpenMessage, SeedClipboard("Private note"), Focus(control)])
            .await;
        let before = self.message.action_count().await;
        self.message.when(PressKey("enter")).await;
        self.message.then_clipboard("Private note").await;
        assert_eq!(self.message.action_count().await, before);
        self.message
            .then_text(
                "msg-actions-install-bubble-text",
                "The install failure is coming from the workspace package.",
            )
            .await;
        self.message
            .then_text("msg-failed-status", "Failed to send")
            .await;
        self.message.then_text("msg-action-retry", "Retry").await;
        self.message.then_no_links_and_no_errors().await;
    }

    pub(super) async fn inspect_its_footer(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message
            .then_text(
                "msg-actions-failed-bubble-text",
                "The response could not be sent.",
            )
            .await;
        self.message
            .then_text("msg-failed-status", "Failed to send")
            .await;
        self.message.then_text("msg-action-retry", "Retry").await;
        self.message
            .then_present("message-sample-draft", false)
            .await;
        self.message.then_present("message-retry-file", false).await;
        self.message
            .then_present("message-sample-reset", false)
            .await;
    }

    pub(super) async fn read_the_two_messages(&mut self) {
        self.message.given(&[OpenMessage]).await;
        let preview = self.message.then_bounds("msg-att-cover-img").await;
        let question = self.message.then_bounds("msg-att-question-bubble").await;
        assert!(preview.bottom() <= question.top);
        self.message
            .then_text(
                "msg-att-question-bubble-text",
                "Can you use this image on the cover?",
            )
            .await;
        self.message
            .then_text(
                "msg-att-reply-bubble-text",
                "Done. Here is the updated report.",
            )
            .await;
        self.message.then_text("msg-att-alice-avatar", "AL").await;
        self.message
            .then_text("msg-att-file-title", "sales-dashboard.pdf")
            .await;
        self.message
            .then_text("msg-att-file-meta", "PDF · 2.4 MB")
            .await;
        self.message.then_text("msg-att-open", "Open").await;
    }

    pub(super) async fn press_enter_on_open(&mut self) {
        self.message
            .given(&[OpenMessage, Focus("msg-att-open")])
            .await;
        let before = self.message.action_count().await;
        self.message.when(PressKey("enter")).await;
        assert_eq!(self.message.action_count().await, before);
        self.message
            .then_text("msg-att-file-title", "sales-dashboard.pdf")
            .await;
        self.message.then_no_links_and_no_errors().await;
    }

    pub(super) async fn read_the_assistant_response(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message
            .then_text("msg-multi-sender", "Assistant")
            .await;
        self.message.then_text("msg-multi-time", "Just now").await;
        self.message
            .then_text(
                "msg-multi-bubble-1-text",
                "I reviewed the upload and message rendering paths.",
            )
            .await;
        self.message
            .then_text(
                "msg-multi-bubble-2-text",
                "Keep lifecycle state on the attachment, preserve the sender's alignment, and expose every action as an existing semantic Button.",
            )
            .await;
        self.message.then_text("msg-multi-like", "👍 2").await;
        self.message
            .then_text("msg-multi-footer", "Response complete")
            .await;
    }

    pub(super) async fn press_enter_on_like_this_response(&mut self) {
        self.message
            .given(&[OpenMessage, Focus("msg-multi-like")])
            .await;
        let before = self.message.action_count().await;
        self.message.when(PressKey("enter")).await;
        assert_eq!(self.message.action_count().await, before);
        self.message.then_text("msg-multi-like", "👍 2").await;
        self.message
            .then_text("msg-multi-footer", "Response complete")
            .await;
    }

    pub(super) async fn read_group_and_custom_style(&mut self) {
        self.message.given(&[OpenMessage]).await;
        let b1 = self.message.then_bounds("msg-group-1-bubble").await;
        let b2 = self.message.then_bounds("msg-group-2-bubble").await;
        assert!(b1.bottom() <= b2.top);
        self.message
            .then_text("msg-group-1-bubble-text", "I attached the draft.")
            .await;
        self.message
            .then_text(
                "msg-group-2-bubble-text",
                "The second page needs attention.",
            )
            .await;

        self.message.then_text("msg-custom-header", "System").await;
        self.message
            .then_text("msg-custom-body", "The conversation has been archived.")
            .await;
        self.message
            .then_text("msg-custom-footer", "Just now")
            .await;

        self.message.then_text("msg-ghost-sender", "System").await;
        self.message.then_text("msg-ghost-time", "Just now").await;
        self.message
            .then_text(
                "msg-ghost-bubble-text",
                "The conversation has been archived.",
            )
            .await;
        self.message
            .then_text("msg-ghost-footer", "No further action required")
            .await;
    }

    pub(super) async fn compare_the_visible_headings_and_descriptions(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message.then_text("panel-title", "Message").await;
        self.message
            .then_text(
                "panel-description",
                "Compose sender identity, metadata, rich content, and message actions.",
            )
            .await;
        let expected = [
            (
                1,
                "Alignment",
                "The message owns alignment for all of its named slots.",
            ),
            (
                2,
                "Avatar",
                "Use sender avatars, initials, or an empty slot to preserve alignment.",
            ),
            (
                3,
                "Header and footer",
                "Compose sender metadata, timestamps, and delivery status explicitly.",
            ),
            (
                4,
                "Actions",
                "Keep copy, feedback, and retry actions keyboard-accessible.",
            ),
            (
                5,
                "Attachment",
                "Mix image previews, file attachments, and text within one message.",
            ),
            (
                6,
                "Multiple bubbles",
                "A message can hold multiple surfaces, reactions, and long-form text.",
            ),
            (
                7,
                "Group",
                "Group consecutive messages while keeping each row composable.",
            ),
            (
                8,
                "Custom style",
                "Every structural part accepts GPUI style refinements.",
            ),
            (
                9,
                "Ghost surface",
                "Typed ghost bubbles automatically remove metadata insets.",
            ),
            (
                10,
                "iMessage",
                "Cross-platform iMessage bubbles with grouped tail corners and delivery footers.",
            ),
            (
                11,
                "Android Messages",
                "Cross-platform Material 3 bubbles with grouped inner corners and tonal surfaces.",
            ),
        ];
        for (idx, heading, caption) in expected {
            self.message
                .then_text(&format!("message-heading-{idx}"), heading)
                .await;
            self.message
                .then_text(&format!("message-caption-{idx}"), caption)
                .await;
        }
    }

    pub(super) async fn activate_its_retry_action(&mut self) {
        if self.message.supports_keyboard_tab_focus() {
            self.message
                .given(&[OpenMessage, Focus("msg-action-retry")])
                .await;
            self.message.when(PressKey("enter")).await;
        } else {
            self.message.given(&[OpenMessage]).await;
            self.message.when(Click("msg-action-retry")).await;
        }
        self.message
            .then_text("msg-failed-status", "Delivered")
            .await;
        self.message
            .then_text("msg-actions-failed-bubble-text", "The response was sent.")
            .await;
        self.message.then_present("msg-action-retry", false).await;
        self.message
            .then_text("msg-att-file-title", "sales-dashboard.pdf")
            .await;
        self.message.then_no_links_and_no_errors().await;
    }

    pub(super) async fn click_its_retry_action(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message
            .then_text("msg-failed-status", "Failed to send")
            .await;
        self.message.then_text("msg-action-retry", "Retry").await;
        self.message.when(Click("msg-action-retry")).await;
        self.message
            .then_text("msg-failed-status", "Delivered")
            .await;
        self.message
            .then_text("msg-actions-failed-bubble-text", "The response was sent.")
            .await;
        self.message.then_present("msg-action-retry", false).await;
        self.message
            .then_text("msg-att-file-title", "sales-dashboard.pdf")
            .await;
        self.message.then_no_links_and_no_errors().await;
    }

    pub(super) async fn action_tooltips_show_on_hover(&mut self) {
        self.message.given(&[OpenMessage]).await;
        for (target, tip, expected) in [
            ("msg-action-copy", "msg-action-copy-tip", "Copy message"),
            ("msg-action-like", "msg-action-like-tip", "Like message"),
            ("msg-action-save", "msg-action-save-tip", "Save message"),
            ("msg-multi-like", "msg-multi-like-tip", "Like this response"),
        ] {
            if self.message.supports_hover() {
                self.message.when(Hover(target)).await;
                self.message.then_text(tip, expected).await;
            } else {
                self.message.then_present(target, true).await;
            }
        }
    }

    pub(super) async fn read_imessage_bubbles(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message
            .then_text("msg-imsg-in-1-sender", "Alice")
            .await;
        self.message
            .then_text("msg-imsg-in-1-time", "10:30 AM")
            .await;
        self.message
            .then_text(
                "msg-imsg-in-1-bubble-text",
                "Are we still on for the design review?",
            )
            .await;
        self.message
            .then_text(
                "msg-imsg-in-2-bubble-text",
                "I updated the light and dark tokens.",
            )
            .await;
        self.message
            .then_text(
                "msg-imsg-in-3-bubble-text",
                "Let me know once you see the build.",
            )
            .await;
        self.message.then_text("msg-imsg-in-3-avatar", "AL").await;
        self.message
            .then_text("msg-imsg-out-1-bubble-text", "Yes, joining in two minutes.")
            .await;
        self.message
            .then_text(
                "msg-imsg-out-2-bubble-text",
                "The new color sheet looks great.",
            )
            .await;
        self.message
            .then_text("msg-imsg-out-footer", "Read 10:32 AM")
            .await;

        let in1 = self.message.then_bounds("msg-imsg-in-1-bubble").await;
        let in2 = self.message.then_bounds("msg-imsg-in-2-bubble").await;
        let in3 = self.message.then_bounds("msg-imsg-in-3-bubble").await;
        let out1 = self.message.then_bounds("msg-imsg-out-1-bubble").await;
        let out2 = self.message.then_bounds("msg-imsg-out-2-bubble").await;
        assert!(in1.bottom() <= in2.top);
        assert!(in2.bottom() <= in3.top);
        assert!(out1.bottom() <= out2.top);
        assert!(in1.left < out1.left);
    }

    pub(super) async fn read_android_messages_bubbles(&mut self) {
        self.message.given(&[OpenMessage]).await;
        self.message.then_text("msg-m3-in-1-sender", "Jordan").await;
        self.message.then_text("msg-m3-in-1-time", "11:04 AM").await;
        self.message
            .then_text(
                "msg-m3-in-1-bubble-text",
                "Android build passed all parity checks.",
            )
            .await;
        self.message
            .then_text(
                "msg-m3-in-2-bubble-text",
                "Grouped bubbles keep 4px inner corners.",
            )
            .await;
        self.message
            .then_text("msg-m3-in-3-bubble-text", "Ready for final sign-off.")
            .await;
        self.message.then_text("msg-m3-in-3-avatar", "JP").await;
        self.message
            .then_text(
                "msg-m3-out-1-bubble-text",
                "Confirmed on desktop, web, iOS, and Android.",
            )
            .await;
        self.message
            .then_text("msg-m3-out-footer", "RCS · Delivered")
            .await;

        let in1 = self.message.then_bounds("msg-m3-in-1-bubble").await;
        let in2 = self.message.then_bounds("msg-m3-in-2-bubble").await;
        let in3 = self.message.then_bounds("msg-m3-in-3-bubble").await;
        let out1 = self.message.then_bounds("msg-m3-out-1-bubble").await;
        assert!(in1.bottom() <= in2.top);
        assert!(in2.bottom() <= in3.top);
        assert!(in1.left < out1.left);
    }
}
