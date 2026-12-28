use super::protocol::{
    BadgeExamples, BadgePanel, DocumentBadge, Examples, Inbox, InboxAction, Size,
};

pub(super) struct BadgeDsl<'a, D> {
    panel: &'a mut D,
    document_badge: Option<DocumentBadge>,
    inbox: Option<Inbox>,
    examples: Option<BadgeExamples>,
    selected: Option<bool>,
    gallery: Option<super::protocol::Gallery>,
}

impl<'a, D: BadgePanel> BadgeDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            document_badge: None,
            inbox: None,
            examples: None,
            selected: None,
            gallery: None,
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
        self.when_i_read_the_gallery().await;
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

impl<D: BadgePanel> BadgeDsl<'_, D> {
    pub(super) async fn when_i_open_size(&mut self) -> Vec<(String, bool)> {
        self.panel.size_choices().await
    }
    pub(super) fn then_only_medium_is_selected(options: &[(String, bool)]) {
        assert_eq!(
            options,
            [
                ("XSmall", false),
                ("Small", false),
                ("Medium", true),
                ("Large", false)
            ]
            .map(|(label, selected)| (label.to_owned(), selected))
        );
    }

    pub(super) async fn when_i_read_the_gallery(&mut self) {
        self.gallery = Some(self.panel.gallery().await);
    }

    fn gallery(&self) -> &super::protocol::Gallery {
        self.gallery.as_ref().expect("Inspect the Badge examples")
    }

    pub(super) fn then_only_gallery_examples_appear(&self) {
        let extras = &self.gallery().app_controls;
        assert!(
            extras.is_empty(),
            "Application controls in Badge: {extras:?}"
        );
    }

    pub(super) fn then_each_dot_has_no_number(&self) {
        for (row, index) in [(3, 0), (4, 1), (5, 3)] {
            let dot = &self.gallery().groups[row].hosts[index].markers[0];
            assert!(
                matches!(dot.text.as_deref(), None | Some("●" | "")),
                "Unexpected dot text {dot:?}"
            );
            assert_eq!((dot.width, dot.height), (4., 4.));
        }
    }

    pub(super) async fn when_i_read_the_page_description(&mut self) -> Option<String> {
        self.panel.description().await
    }

    pub(super) fn then_the_description_explains_the_indicator(actual: Option<&str>) {
        assert_eq!(
            actual,
            Some("A red dot that indicates the number of unread messages.")
        );
    }

    pub(super) fn then_the_six_groups_match(&self, size: Size) {
        let gallery = self.gallery();
        let (trigger, portrait, icon, symbol) = match size {
            Size::ExtraSmall => ("Size: XSmall", 16., 12., 10.),
            Size::Small => ("Size: Small", 24., 14., 10.),
            Size::Medium => ("Size: Medium", 48., 16., 16.),
            Size::Large => ("Size: Large", 80., 24., 24.),
        };
        // Explorer portraits jason, 28998859, 20092316, 22312482 and 150917089 in reference order.
        let [first, second, favorite, important, day] = [
            0xcd54_9918_370d_a64c_u64,
            0x7d21_e063_1648_61b5,
            0x9e32_bd94_d4be_1d9d,
            0x01f9_3aa6_a456_bc26,
            0x55b1_c475_219b_2d93,
        ]
        .map(Some);
        let rows = [
            ("Icon", vec![None, None]),
            ("Count", vec![first, second]),
            ("Badge icon", vec![first, favorite]),
            ("Dot", vec![first]),
            ("Color", vec![first, first]),
            ("Nested", vec![first, favorite, important, day]),
        ];
        assert_eq!(gallery.groups.len(), rows.len());
        let mut previous_bottom = 0_f32;
        for (group, (heading, images)) in gallery.groups.iter().zip(rows) {
            assert_eq!(group.heading.as_deref(), Some(heading));
            assert!(
                group.heading_top > previous_bottom,
                "Section order at {heading}"
            );
            assert_eq!(group.hosts.len(), images.len());
            let (cx, cy) = group.box_center.expect("Measure the example box");
            let first = group.hosts.first().expect("Measure the first example");
            let last = group.hosts.last().expect("Measure the last example");
            assert!(
                ((first.left + last.left + last.width) / 2. - cx).abs() <= 1.,
                "Center {heading} horizontally"
            );
            let mut previous_right = 0_f32;
            for (i, (host, image)) in group.hosts.iter().zip(images).enumerate() {
                assert_eq!(host.portrait, image, "{heading} portrait {i}");
                let diameter = match (heading, i) {
                    ("Icon", _) => icon,
                    ("Nested", 1) => 80.,
                    ("Nested", 3) => 24.,
                    _ => portrait,
                };
                assert_eq!(
                    (host.width, host.height),
                    (diameter, diameter),
                    "{heading} host {i}"
                );
                assert!(
                    host.left > previous_right && host.top > group.heading_top,
                    "{heading} order at {i}"
                );
                assert!(
                    (host.top + diameter / 2. - cy).abs() <= 1.,
                    "Center {heading} vertically"
                );
                if i > 0 {
                    assert!(
                        (host.left - previous_right - 16.).abs() <= 1.,
                        "Space {heading} examples"
                    );
                }
                previous_right = host.left + diameter;
                previous_bottom = previous_bottom.max(host.top + diameter);
                assert_eq!(host.markers.len(), if heading == "Nested" { 2 } else { 1 });
                for (j, mark) in host.markers.iter().enumerate() {
                    let is_symbol = heading == "Badge icon" || j == 1;
                    assert_eq!(mark.symbol, is_symbol, "{heading} symbol {i}");
                    if is_symbol {
                        assert_eq!((mark.width, mark.height), (symbol, symbol));
                        assert!(
                            (mark.bottom - host.top - diameter).abs() <= 1.
                                && (mark.right - previous_right).abs() <= 1.,
                            "Lower corner {heading} {i}"
                        );
                    } else {
                        check_upper_corner(heading, i, size, host, symbol, mark);
                    }
                }
            }
        }
        self.then_each_dot_has_no_number();
        assert_eq!(gallery.size.as_deref(), Some(trigger));
        check_names(
            &gallery.names,
            &["Bell", "Inbox tray", "103 inbox messages", "212 messages"],
        );
    }
}

fn check_upper_corner(
    heading: &str,
    i: usize,
    size: Size,
    host: &super::protocol::Host,
    symbol: f32,
    mark: &super::protocol::Mark,
) {
    let expected = match (heading, i) {
        ("Icon" | "Count" | "Color", 0) | ("Nested", 2) => Some("3"),
        ("Icon" | "Count", 1) | ("Nested", 0) => Some("99+"),
        ("Nested", 1) => Some("2"),
        _ => None,
    };

    let (kit_top, offset, height): (f32, f32, f32) = if let Some(text) = expected {
        assert_eq!(mark.text.as_deref(), Some(text));
        assert!(mark.width >= 14.);
        let (top, per_character) = match (heading, i, size) {
            ("Nested", 0 | 1, _) | (_, _, Size::Large) => (2., 1.),
            (_, _, Size::Medium) => (-3., 3.),
            _ => (-4., 4.),
        };
        (
            top,
            per_character * if text == "99+" { 3. } else { 1. },
            14.,
        )
    } else {
        assert_eq!(mark.width, 4.);
        (0., 0., 4.)
    };
    assert_eq!(mark.height, height, "{heading} marker {i}");
    // The outer marker paints last. Move it only enough to clear the symbol.
    let top = if heading == "Nested" {
        kit_top.min(host.height - symbol - height)
    } else {
        kit_top
    };
    assert!(
        (mark.top - host.top - top).abs() <= 1.
            && (mark.right - host.left - host.width - offset).abs() <= 1.
            && mark.right - mark.width < host.left + host.width,
        "Upper corner {heading} {i} at {size:?} needs offsets {top}, {offset} for {host:?}"
    );
}
