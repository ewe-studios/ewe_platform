use super::protocol::{
    BadgeExamples, BadgePanel, DocumentBadge, Examples, Inbox, InboxAction, Size,
};

pub(super) struct BadgeDsl<'a, D> {
    panel: &'a mut D,
    document_badge: Option<DocumentBadge>,
    inbox: Option<Inbox>,
    examples: Option<BadgeExamples>,
    selected: Option<bool>,
}

impl<'a, D: BadgePanel> BadgeDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            document_badge: None,
            inbox: None,
            examples: None,
            selected: None,
        }
    }

    pub(super) async fn given_the_badge_panel_is_open(&mut self) {
        assert_eq!(
            self.panel.title().await.as_deref(),
            Some("Badge"),
            "Open the Badge panel"
        );
    }

    pub(super) async fn given_the_inbox_has_three_unread_messages(&mut self) {
        self.given_the_badge_panel_is_open().await;
        self.inbox = Some(self.panel.inbox().await);
        self.then_the_inbox_still_shows_three();
    }

    pub(super) async fn given_the_inbox_has_103_unread_messages(&mut self) {
        self.given_the_inbox_has_three_unread_messages().await;
        self.act(InboxAction::Activate).await;
        self.then_the_inbox_shows_the_limit_and_names_the_exact_count();
    }

    pub(super) async fn given_i_have_cleared_the_inbox(&mut self) {
        self.given_the_inbox_has_three_unread_messages().await;
        self.act(InboxAction::Clear).await;
        self.then_only_the_unread_count_disappears();
    }

    pub(super) async fn given_medium_is_selected(&mut self) {
        assert_eq!(
            self.panel.size_selected(Size::Medium).await,
            Some(true),
            "Start at Medium"
        );
    }

    pub(super) async fn given_large_is_selected(&mut self) {
        self.given_medium_is_selected().await;
        assert_eq!(
            self.panel.select_size(Size::Large).await,
            Some(true),
            "Set Large first"
        );
    }

    pub(super) async fn when_i_read_the_document_badge(&mut self) {
        self.document_badge = Some(self.panel.document_badge().await);
    }

    pub(super) async fn when_i_read_the_inbox(&mut self) {
        self.inbox = Some(self.panel.inbox().await);
    }

    pub(super) async fn when_i_press_enter_on_inbox(&mut self) {
        self.act(InboxAction::PressEnter).await;
    }

    pub(super) async fn when_i_click_inbox(&mut self) {
        self.act(InboxAction::Click).await;
    }

    pub(super) async fn when_i_activate_inbox(&mut self) {
        self.act(InboxAction::Activate).await;
    }

    pub(super) async fn when_i_clear_the_inbox(&mut self) {
        self.act(InboxAction::Clear).await;
    }

    pub(super) async fn when_i_reset_the_example(&mut self) {
        self.act(InboxAction::Reset).await;
    }

    pub(super) async fn when_i_compare(&mut self, examples: Examples) {
        self.examples = Some(self.panel.examples(examples).await);
    }

    pub(super) async fn when_i_select(&mut self, size: Size) {
        self.selected = self.panel.select_size(size).await;
    }

    pub(super) fn then_document_keeps_its_text_and_pin_status(&self) {
        let badge = self
            .document_badge
            .as_ref()
            .expect("Read the Document badge");
        assert_eq!(badge.text.as_deref(), Some("Document"), "Read Document");
        assert!(badge.pin_visible, "Show the Document pin");
        check_names(&badge.accessible_names, &["Pinned"]);
    }

    pub(super) fn then_the_inbox_still_shows_three(&self) {
        self.check_inbox(Some("3"), &["3 unread messages"]);
    }

    pub(super) fn then_the_inbox_shows_the_limit_and_names_the_exact_count(&self) {
        self.check_inbox(Some("99+"), &["103 unread messages"]);
    }

    pub(super) fn then_inbox_keeps_keyboard_focus(&self) {
        assert!(self.inbox().focused, "Keep keyboard focus on Inbox");
    }

    pub(super) fn then_only_the_unread_count_disappears(&self) {
        self.check_inbox(None, &[]);
    }

    pub(super) fn then_icon_counts_show_three_and_the_limit(&self) {
        self.check_examples(
            &[Some("3"), Some("99+")],
            &["3 notifications", "103 inbox messages"],
        );
    }

    pub(super) fn then_portrait_counts_show_three_and_the_limit(&self) {
        self.check_examples(
            &[Some("3"), Some("99+")],
            &["3 messages for Sara Li", "103 messages for Alex Kim"],
        );
    }

    pub(super) fn then_the_color_examples_show_a_count_and_a_numberless_dot(&self) {
        self.check_examples(&[Some("3"), Some("●")], &[]);
    }

    pub(super) fn then_the_verified_and_favorite_icons_are_visible(&self) {
        self.check_examples(&[None, None], &["Verified", "Favorite"]);
    }

    pub(super) fn then_the_nested_examples_keep_each_indicator_and_description(&self) {
        self.check_examples(
            &[
                Some("99+"),
                Some("2"),
                Some("3"),
                Some("●"),
                None,
                None,
                None,
                None,
            ],
            &[
                "212 messages",
                "2 messages",
                "3 messages",
                "Online",
                "Verified account",
                "Favorite account",
                "Important account",
                "Daytime",
            ],
        );
    }

    pub(super) fn then_the_size_is_selected(&self) {
        assert_eq!(self.selected, Some(true), "Select the requested badge size");
    }

    async fn act(&mut self, action: InboxAction) {
        self.inbox = Some(self.panel.act_on_inbox(action).await);
    }

    fn inbox(&self) -> &Inbox {
        self.inbox.as_ref().expect("Read Inbox first")
    }

    fn check_inbox(&self, text: Option<&str>, labels: &[&str]) {
        let inbox = self.inbox();
        assert_eq!(
            inbox.unread.text.as_deref(),
            text,
            "Show the expected unread count"
        );
        assert_eq!(
            inbox.unread.visible,
            text.is_some(),
            "Show or hide the unread indicator"
        );
        assert_eq!(
            inbox.available.text.as_deref(),
            Some("●"),
            "Keep the status dot numberless"
        );
        assert!(inbox.available.visible, "Keep the Available dot visible");
        check_names(&inbox.accessible_names, &["Inbox", "Available", "Pinned"]);
        check_names(&inbox.accessible_names, labels);
    }

    fn check_examples(&self, text: &[Option<&str>], labels: &[&str]) {
        let examples = self.examples.as_ref().expect("Read the examples first");
        assert_eq!(examples.indicators.len(), text.len(), "Read each example");
        for (index, (indicator, expected)) in examples.indicators.iter().zip(text).enumerate() {
            assert!(indicator.visible, "Show badge example {}", index + 1);
            if let Some(expected) = expected {
                assert_eq!(
                    indicator.text.as_deref(),
                    Some(*expected),
                    "Read badge example {}",
                    index + 1
                );
            }
        }
        check_names(&examples.accessible_names, labels);
    }
}

fn check_names(actual: &[String], expected: &[&str]) {
    for name in expected {
        assert!(
            actual.iter().any(|actual| actual == name),
            "Expose the name {name}"
        );
    }
}
