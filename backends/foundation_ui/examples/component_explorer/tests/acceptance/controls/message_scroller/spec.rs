use super::{
    dsl::MessageScroller,
    protocol::{Input::*, MessageScrollerPanel},
};

const STREAM_TEXT: &str = "The virtual list follows new content while you remain at the live edge. Scroll upward during this response and your reading position stays in place until you choose to return to the latest message.";
const EXPANDED_PART: &str = "Expanded details demonstrate how images, Markdown, and progressive content can change an existing row without replacing its identity.";

pub(super) struct MessageScrollerSpec<'a, D> {
    scroller: MessageScroller<'a, D>,
}

impl<'a, D: MessageScrollerPanel> MessageScrollerSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            scroller: MessageScroller::new(panel),
        }
    }

    pub(super) async fn open_message_scroller(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .then_text(
                "ms-conv-status",
                "Following tail: true · Scrolled up: false",
            )
            .await;
        self.scroller
            .then_text("message-scroller-conv-append", "Append")
            .await;
        self.scroller
            .then_text("message-scroller-conv-prepend", "Prepend history")
            .await;
        self.scroller
            .then_text("message-scroller-conv-unread", "Scroll to unread")
            .await;
        self.scroller.then_text("ms-conv-title", "New Chat").await;
        self.scroller
            .then_text("ms-conv-subtitle", "How can I help you today?")
            .await;

        let mut prev_top = 0.0_f32;
        for index in 1..=7 {
            let rect = self
                .scroller
                .then_bounds(&format!("ms-heading-{index}"))
                .await;
            assert!(rect.top > prev_top, "Heading {index} out of order");
            prev_top = rect.top;
        }

        let card = self.scroller.then_bounds("ms-conv-card").await;
        let send = self
            .scroller
            .then_bounds("message-scroller-conv-send")
            .await;
        assert!((send.width - 32.0).abs() <= 1.0);
        assert!((send.height - 32.0).abs() <= 1.0);
        assert!(send.right() <= card.right());
        assert!(send.bottom() <= card.bottom());
        let right_inset = card.right() - send.right();
        let bottom_inset = card.bottom() - send.bottom();
        assert!(right_inset >= 20.0 && bottom_inset >= 20.0);
        assert!(
            (right_inset - bottom_inset).abs() <= 2.0,
            "right={right_inset}, bottom={bottom_inset}"
        );
    }

    pub(super) async fn choose_append(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .when(Click("message-scroller-conv-append"))
            .await;
        self.scroller
            .then_text("ms-conv-msg-9-bubble-text", "New message 9")
            .await;
        self.scroller.then_text_count("New message 9", 1).await;
        self.scroller
            .then_text(
                "ms-conv-status",
                "Following tail: true · Scrolled up: false",
            )
            .await;
        self.scroller
            .then_visible_in("ms-conv-msg-9-bubble", "ms-conv-list")
            .await;
    }

    pub(super) async fn append_while_reading_history(&mut self) {
        self.scroller
            .given(&[OpenMessageScroller, ScrollTo("ms-conv-list", 0.0), Redraw])
            .await;
        self.scroller
            .then_text(
                "ms-conv-status",
                "Following tail: false · Scrolled up: true",
            )
            .await;
        let list = self.scroller.then_bounds("ms-conv-list").await;
        let before_msg2 = self.scroller.then_bounds("ms-conv-msg-2").await;
        let before_unread = self.scroller.then_bounds("ms-conv-unread-divider").await;
        let before_msg5 = self.scroller.then_bounds("ms-conv-msg-5").await;
        assert!(before_unread.bottom() <= before_msg5.top);

        self.scroller
            .when(Click("message-scroller-conv-append"))
            .await;
        self.scroller
            .then_text("ms-conv-msg-9-bubble-text", "New message 9")
            .await;
        let after_msg2 = self.scroller.then_bounds("ms-conv-msg-2").await;
        let after_unread = self.scroller.then_bounds("ms-conv-unread-divider").await;
        let after_msg5 = self.scroller.then_bounds("ms-conv-msg-5").await;
        assert!(((before_msg2.top - list.top) - (after_msg2.top - list.top)).abs() <= 1.0);
        assert!((before_msg2.height - after_msg2.height).abs() <= 1.0);
        assert!(after_unread.bottom() <= after_msg5.top);
    }

    pub(super) async fn choose_scroll_to_unread(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .when(Click("message-scroller-conv-unread"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-conv-unread-divider", "ms-conv-list")
            .await;
        self.scroller
            .then_visible_in("ms-conv-msg-5", "ms-conv-list")
            .await;
    }

    pub(super) async fn choose_prepend_history(&mut self) {
        self.scroller
            .given(&[OpenMessageScroller, ScrollTo("ms-conv-list", -40.0), Redraw])
            .await;
        let list = self.scroller.then_bounds("ms-conv-list").await;
        let before_first = self.scroller.then_bounds("ms-conv-msg-1-bubble").await;

        self.scroller
            .when(Click("message-scroller-conv-prepend"))
            .await;
        let after_first = self.scroller.then_bounds("ms-conv-msg-1-bubble").await;
        assert!(((before_first.top - list.top) - (after_first.top - list.top)).abs() <= 1.0);
        assert!((before_first.height - after_first.height).abs() <= 1.0);

        self.scroller.when(ScrollTo("ms-conv-list", 0.0)).await;
        for index in 1..=5 {
            let expected = format!("Earlier history {index}");
            if index % 2 == 1 {
                self.scroller
                    .then_text(&format!("ms-conv-earlier-{index}-bubble-text"), &expected)
                    .await;
            } else {
                self.scroller
                    .then_text(&format!("ms-conv-earlier-{index}-text"), &expected)
                    .await;
            }
        }
        let e5 = self.scroller.then_bounds("ms-conv-earlier-5").await;
        let m1 = self.scroller.then_bounds("ms-conv-msg-1-bubble").await;
        assert!(e5.bottom() <= m1.top);
        let unread = self.scroller.then_bounds("ms-conv-unread-divider").await;
        let m5 = self.scroller.then_bounds("ms-conv-msg-5").await;
        assert!(unread.bottom() <= m5.top);

        // Repeat after reset with half of the first row clipped above the viewport top.
        self.scroller
            .when(Click("message-scroller-conv-reset"))
            .await;
        let list = self.scroller.then_bounds("ms-conv-list").await;
        let full_row = self.scroller.then_bounds("ms-conv-msg-1-bubble").await;
        let current_offset = self.scroller.then_scroll_offset("ms-conv-list").await;
        let delta_to_clip = list.top - (full_row.top + full_row.height * 0.5);
        self.scroller
            .when(ScrollTo("ms-conv-list", current_offset + delta_to_clip))
            .await;
        self.scroller.when(Redraw).await;
        let clipped_before = self.scroller.then_bounds("ms-conv-msg-1-bubble").await;
        let next_before = self.scroller.then_bounds("ms-conv-msg-2-text").await;

        self.scroller
            .when(Click("message-scroller-conv-prepend"))
            .await;
        let clipped_after = self.scroller.then_bounds("ms-conv-msg-1-bubble").await;
        let next_after = self.scroller.then_bounds("ms-conv-msg-2-text").await;
        assert!((clipped_before.top - clipped_after.top).abs() <= 1.0);
        assert!((next_before.top - next_after.top).abs() <= 1.0);
    }

    pub(super) async fn send_a_nonempty_draft(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .then_text("ms-conv-subtitle", "How can I help you today?")
            .await;
        self.scroller
            .when(TypeInto("ms-conv-input", "  Hello team  "))
            .await;
        self.scroller
            .then_text("ms-conv-msg-9-bubble-text", "  Hello team  ")
            .await;
        self.scroller.then_text_count("Hello team", 1).await;
        self.scroller.then_draft("ms-conv-input", "").await;

        self.scroller.when(TypeInto("ms-conv-input", "   ")).await;
        self.scroller
            .then_present("ms-conv-msg-10-bubble", false)
            .await;
        self.scroller.then_draft("ms-conv-input", "   ").await;
    }

    pub(super) async fn press_send_icon(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .when(Hover("message-scroller-conv-send"))
            .await;
        self.scroller.then_text("ms-conv-send-tip", "Send").await;
        self.scroller
            .when(Hover("message-scroller-conv-reset"))
            .await;
        self.scroller
            .then_text("ms-conv-reset-tip", "Reset conversation")
            .await;

        self.scroller
            .when(TypeDraft("ms-conv-input", "Draft"))
            .await;
        self.scroller
            .when(Click("message-scroller-conv-send"))
            .await;
        self.scroller
            .then_text("ms-conv-msg-9-bubble-text", "Draft")
            .await;
        self.scroller.then_draft("ms-conv-input", "").await;
    }

    pub(super) async fn choose_reset_conversation(&mut self) {
        self.scroller
            .given(&[
                OpenMessageScroller,
                Click("message-scroller-conv-append"),
                TypeDraft("ms-conv-input", "Draft"),
            ])
            .await;
        self.scroller
            .when(Click("message-scroller-conv-reset"))
            .await;
        self.scroller
            .then_present("ms-conv-msg-9-bubble", false)
            .await;
        self.scroller
            .then_present("ms-conv-unread-divider", true)
            .await;
        self.scroller.then_draft("ms-conv-input", "Draft").await;
        self.scroller.then_text("ms-conv-title", "New Chat").await;
        self.scroller
            .then_text("ms-conv-subtitle", "How can I help you today?")
            .await;
    }

    pub(super) async fn choose_stream_response(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .then_enabled("message-scroller-stream-start", true)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-stop", false)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-expand", false)
            .await;

        self.scroller
            .when(Click("message-scroller-stream-start"))
            .await;
        self.scroller
            .then_text("ms-stream-reply-1-text", "Preparing response…")
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-start", false)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-stop", true)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-expand", false)
            .await;

        self.scroller.when(AdvanceMs(110)).await;
        self.scroller
            .then_text("ms-stream-reply-1-text", "The")
            .await;
        self.scroller.when(AdvanceMs(110)).await;
        self.scroller
            .then_text("ms-stream-reply-1-text", "The virtual")
            .await;

        self.scroller
            .when(Click("message-scroller-stream-reset"))
            .await;
        self.scroller.then_present("ms-stream-reply-1", false).await;
        self.scroller
            .then_text(
                "ms-stream-question-bubble-text",
                "How does streaming preserve my position?",
            )
            .await;
        self.scroller.when(AdvanceMs(220)).await;
        self.scroller.then_present("ms-stream-reply-1", false).await;
        self.scroller
            .then_enabled("message-scroller-stream-start", true)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-stop", false)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-expand", false)
            .await;
    }

    pub(super) async fn choose_stop_and_expand(&mut self) {
        self.scroller
            .given(&[OpenMessageScroller, Click("message-scroller-stream-start")])
            .await;
        for _ in 0..3 {
            self.scroller.when(AdvanceMs(110)).await;
        }
        self.scroller
            .then_text("ms-stream-reply-1-text", "The virtual list")
            .await;
        self.scroller
            .when(Click("message-scroller-stream-stop"))
            .await;
        self.scroller.when(AdvanceMs(220)).await;
        self.scroller
            .then_text("ms-stream-reply-1-text", "The virtual list")
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-start", true)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-stop", false)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-expand", true)
            .await;

        let before = self.scroller.then_bounds("ms-stream-reply-1").await;
        self.scroller
            .when(Click("message-scroller-stream-expand"))
            .await;
        let after = self.scroller.then_bounds("ms-stream-reply-1").await;
        assert!(after.height > before.height);
        self.scroller
            .then_text(
                "ms-stream-reply-1-text",
                &format!("The virtual list\n\n{EXPANDED_PART}"),
            )
            .await;

        // Finish full first stream after reset, then stop second stream partway.
        self.scroller
            .when(Click("message-scroller-stream-reset"))
            .await;
        self.scroller
            .when(Click("message-scroller-stream-start"))
            .await;
        let total_words = STREAM_TEXT.split(' ').count();
        for _ in 0..total_words {
            self.scroller.when(AdvanceMs(110)).await;
        }
        self.scroller
            .then_text("ms-stream-reply-2-text", STREAM_TEXT)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-start", true)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-expand", true)
            .await;

        self.scroller
            .when(Click("message-scroller-stream-start"))
            .await;
        for _ in 0..4 {
            self.scroller.when(AdvanceMs(110)).await;
        }
        self.scroller
            .when(Click("message-scroller-stream-stop"))
            .await;
        self.scroller.when(AdvanceMs(220)).await;
        self.scroller
            .then_text("ms-stream-reply-3-text", "The virtual list follows")
            .await;
        self.scroller
            .then_text("ms-stream-reply-2-text", STREAM_TEXT)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-stop", false)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-start", true)
            .await;
        self.scroller
            .then_enabled("message-scroller-stream-expand", true)
            .await;
    }

    pub(super) async fn activate_down_arrow_in_streaming_responses(&mut self) {
        self.scroller
            .given(&[
                OpenMessageScroller,
                Click("message-scroller-stream-start"),
                AdvanceMs(110),
            ])
            .await;
        self.scroller.when(ScrollTo("ms-stream-list", 0.0)).await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_present("message-scroller-stream-jump", true)
            .await;
        self.scroller.when(AdvanceMs(110)).await;
        self.scroller
            .when(Click("message-scroller-stream-jump"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_present("message-scroller-stream-jump", false)
            .await;
        self.scroller
            .then_visible_in("ms-stream-reply-1", "ms-stream-list")
            .await;
        self.scroller.when(AdvanceMs(110)).await;
        self.scroller
            .then_visible_in("ms-stream-reply-1", "ms-stream-list")
            .await;
    }

    pub(super) async fn choose_load_five_earlier_and_oldest(&mut self) {
        self.scroller
            .given(&[
                OpenMessageScroller,
                ScrollTo("ms-history-list", -120.0),
                Redraw,
            ])
            .await;
        let list_before = self.scroller.then_bounds("ms-history-list").await;
        let anchor_before = self.scroller.then_bounds("ms-history-row-12").await;
        self.scroller
            .when(Click("message-scroller-history-load"))
            .await;
        let list_after = self.scroller.then_bounds("ms-history-list").await;
        let anchor_after = self.scroller.then_bounds("ms-history-row-12").await;
        assert!(
            ((anchor_before.top - list_before.top) - (anchor_after.top - list_after.top)).abs()
                <= 1.0
        );

        self.scroller
            .when(Click("message-scroller-history-oldest"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-history-earlier-1", "ms-history-list")
            .await;
        let mut prev = self.scroller.then_bounds("ms-history-earlier-1").await.top;
        for index in 2..=5 {
            let rect = self
                .scroller
                .then_bounds(&format!("ms-history-earlier-{index}"))
                .await;
            assert!(rect.top > prev);
            prev = rect.top;
        }
        let first_orig = self.scroller.then_bounds("ms-history-row-1").await;
        assert!(first_orig.top > prev);
    }

    pub(super) async fn jumping_to_messages_is_isolated(&mut self) {
        self.scroller
            .given(&[
                OpenMessageScroller,
                Click("message-scroller-history-load"),
                Click("message-scroller-jump-first"),
            ])
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-jump-row-1", "ms-jump-list")
            .await;
        let history_before = self.scroller.then_scroll_offset("ms-history-list").await;
        let stream_before = self.scroller.then_scroll_offset("ms-stream-list").await;

        self.scroller.when(Click("message-scroller-jump-9")).await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-jump-row-9", "ms-jump-list")
            .await;
        let history_after = self.scroller.then_scroll_offset("ms-history-list").await;
        let stream_after = self.scroller.then_scroll_offset("ms-stream-list").await;
        assert!((history_before - history_after).abs() <= 0.5);
        assert!((stream_before - stream_after).abs() <= 0.5);

        self.scroller
            .when(Click("message-scroller-jump-latest"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-jump-row-18", "ms-jump-list")
            .await;
    }

    pub(super) async fn empty_conversation_toggles(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .then_text("ms-empty-title", "No messages yet")
            .await;
        self.scroller
            .then_text(
                "ms-empty-subtitle",
                "Send a message to start the conversation",
            )
            .await;
        self.scroller
            .then_text("message-scroller-empty-toggle", "Add first message")
            .await;

        self.scroller
            .when(Click("message-scroller-empty-toggle"))
            .await;
        self.scroller.then_present("ms-empty-title", false).await;
        self.scroller.then_present("ms-empty-subtitle", false).await;
        self.scroller
            .then_text(
                "ms-empty-row-1-bubble-text",
                "A first message replaces the application-owned empty state.",
            )
            .await;
        self.scroller
            .then_text("message-scroller-empty-toggle", "Clear conversation")
            .await;

        self.scroller
            .when(Click("message-scroller-empty-toggle"))
            .await;
        self.scroller
            .then_text("ms-empty-title", "No messages yet")
            .await;
        self.scroller
            .then_text(
                "ms-empty-subtitle",
                "Send a message to start the conversation",
            )
            .await;
        self.scroller
            .then_text("message-scroller-empty-toggle", "Add first message")
            .await;
    }

    pub(super) async fn custom_and_application_controls(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller.then_text("ms-custom-status", "Hidden").await;
        self.scroller
            .then_present("message-scroller-custom-jump", false)
            .await;
        self.scroller
            .then_visible_in("ms-custom-row-18", "ms-custom-list")
            .await;

        self.scroller
            .when(Click("message-scroller-custom-reveal"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-custom-row-1", "ms-custom-list")
            .await;
        self.scroller.then_text("ms-custom-status", "Visible").await;
        self.scroller
            .then_present("message-scroller-custom-jump", true)
            .await;
        self.scroller
            .when(Hover("message-scroller-custom-jump"))
            .await;
        self.scroller
            .then_text("ms-custom-jump-tip", "Return to the latest message")
            .await;

        self.scroller
            .then_enabled("message-scroller-app-latest", false)
            .await;
        self.scroller.then_has_scrollbar("ms-app-list", false).await;
        self.scroller
            .when(Click("message-scroller-app-first"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-app-row-1", "ms-app-list")
            .await;
        self.scroller
            .then_enabled("message-scroller-app-latest", true)
            .await;

        self.scroller
            .when(Click("message-scroller-custom-jump"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-custom-row-18", "ms-custom-list")
            .await;
        self.scroller.then_text("ms-custom-status", "Hidden").await;
        self.scroller
            .then_visible_in("ms-app-row-1", "ms-app-list")
            .await;

        self.scroller
            .when(Click("message-scroller-app-latest"))
            .await;
        self.scroller.when(Redraw).await;
        self.scroller
            .then_visible_in("ms-app-row-18", "ms-app-list")
            .await;
        self.scroller
            .then_enabled("message-scroller-app-latest", false)
            .await;
        self.scroller.then_has_scrollbar("ms-app-list", false).await;
    }

    pub(super) async fn compare_the_visible_headings_and_descriptions(&mut self) {
        self.scroller.given(&[OpenMessageScroller]).await;
        self.scroller
            .then_text("panel-title", "MessageScroller")
            .await;
        self.scroller
            .then_text(
                "panel-description",
                "A virtualized message list with tail following, unread navigation, and anchor preservation.",
            )
            .await;
        let expected = [
            (
                1,
                "Conversation",
                "Scroll upward, append a row, jump to unread, or prepend history to exercise each behavior.",
            ),
            (
                2,
                "Streaming responses",
                "Append one assistant response, grow its text progressively, and remeasure only that row.",
            ),
            (
                3,
                "Loading earlier messages",
                "Prepend history without disturbing the currently visible message anchor.",
            ),
            (
                4,
                "Jumping to messages",
                "Applications resolve stable message IDs to their current row indices.",
            ),
            (
                5,
                "Empty conversation",
                "The application owns empty states and switches to a virtual list when data arrives.",
            ),
            (
                6,
                "Custom jump button",
                "Change the built-in button, transition, tooltip, list spacing, and row styles.",
            ),
            (
                7,
                "Application-owned controls",
                "Disable built-in chrome and place the jump action wherever the product needs it.",
            ),
        ];
        for (index, heading, caption) in expected {
            self.scroller
                .then_text(&format!("ms-heading-{index}"), heading)
                .await;
            self.scroller
                .then_text(&format!("ms-caption-{index}"), caption)
                .await;
        }
    }
}
