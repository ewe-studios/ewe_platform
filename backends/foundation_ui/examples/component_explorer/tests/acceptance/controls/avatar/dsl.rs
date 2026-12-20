use super::protocol::{Action, AvatarPanel, Groups, Portrait, Preview, Sample, Size};

// File fingerprints for Kit portraits 5518, 28998859, 20092316, 22312482 and 150917089.
const KIT: [u64; 5] = [
    0x63d1_3b26_43c7_1036,
    0x4d7d_4647_8c9d_51e0,
    0x9567_2a1c_874c_627e,
    0x01f9_3aa6_a456_bc26,
    0x55b1_c475_219b_2d93,
];

pub(super) struct AvatarDsl<'a, D>(&'a mut D);

impl<'a, D: AvatarPanel> AvatarDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given_the_avatar_panel_is_open(&mut self) {
        assert_eq!(
            self.0.title().await.as_deref(),
            Some("Avatar"),
            "Open Avatar"
        );
    }

    pub(super) async fn when_i_inspect_the_initial_portraits(&mut self) -> [Option<u64>; 12] {
        self.0.first_portraits().await
    }

    pub(super) fn then_the_initial_portraits_use_the_original_pictures(
        pictures: [Option<u64>; 12],
    ) {
        let [first, drawing, third, yellow, blue] = KIT.map(Some);
        assert_eq!(&pictures[..2], &[first, drawing], "Image");
        assert_eq!(&pictures[2..5], &[first, drawing, third], "Upper group");
        assert_eq!(
            &pictures[5..10],
            &[first, drawing, third, yellow, blue],
            "Limited group"
        );
        assert_eq!(&pictures[10..], &[first, third], "Custom shape and style");
    }

    pub(super) async fn given_jason_has_a_portrait(&mut self) {
        self.given_the_avatar_panel_is_open().await;
        self.0.perform(Action::Back).await;
        let portrait = self.0.portrait().await;
        Self::then_jason_has_a_portrait(&portrait);
    }

    pub(super) async fn given_i_removed_the_portrait(&mut self) {
        self.given_jason_has_a_portrait().await;
        self.0.perform(Action::ClickRemove).await;
        let portrait = self.0.portrait().await;
        Self::then_jason_shows_initials(&portrait);
    }

    pub(super) async fn given_i_reopened_avatar_and_focused_restore(&mut self) {
        self.given_i_removed_the_portrait().await;
        self.0.perform(Action::OpenAvatar).await;
        self.given_the_avatar_panel_is_open().await;
        self.0.perform(Action::Back).await;
        let portrait = self.0.portrait().await;
        Self::then_jason_shows_initials(&portrait);
        self.0.perform(Action::FocusRestore).await;
    }

    pub(super) async fn given_medium_is_selected(&mut self) {
        self.given_the_avatar_panel_is_open().await;
        self.then_menu_matches(Size::Medium).await;
    }

    pub(super) async fn given_large_is_selected(&mut self) {
        self.given_medium_is_selected().await;
        self.0.perform(Action::SelectSize(Size::Large)).await;
        self.then_menu_matches(Size::Large).await;
    }

    pub(super) async fn when_i_read_the_portrait_examples(&mut self) -> Portrait {
        self.0.portrait().await
    }

    pub(super) async fn when_i_click_remove_image(&mut self) -> Portrait {
        self.0.perform(Action::ClickRemove).await;
        self.0.portrait().await
    }

    pub(super) async fn when_i_press_enter_on_restore_image(&mut self) -> Portrait {
        self.0.perform(Action::RestoreWithEnter).await;
        self.0.portrait().await
    }

    pub(super) async fn when_i_go_back_to_the_gallery(&mut self) -> Preview {
        self.0.perform(Action::OpenAvatar).await;
        self.0.perform(Action::Back).await;
        self.0.preview().await
    }

    pub(super) async fn when_i_read_the_groups(&mut self) -> Groups {
        self.0.groups().await
    }

    pub(super) async fn when_i_select_size(&mut self, size: Size) {
        self.0.perform(Action::SelectSize(size)).await;
    }

    pub(super) async fn when_i_reset_the_portrait(&mut self) -> Portrait {
        self.0.perform(Action::Reset).await;
        self.0.portrait().await
    }

    pub(super) async fn when_i_reset_the_size(&mut self) {
        self.0.perform(Action::Back).await;
        self.0.perform(Action::Reset).await;
        self.0.perform(Action::OpenAvatar).await;
    }

    pub(super) fn then_jason_has_a_portrait(portrait: &Portrait) {
        assert_eq!(portrait.pictures[0], Some(KIT[0]));
        assert_eq!(portrait.fallback, None);
        assert!(portrait.shows_picture, "Show Jason Lee's portrait");
    }

    pub(super) fn then_jason_shows_initials(portrait: &Portrait) {
        assert_eq!(portrait.source, None);
        assert!(!portrait.shows_picture, "Hide the removed portrait");
        assert_eq!(
            portrait.text.as_deref(),
            Some("JL"),
            "Show Jason Lee's initials"
        );
    }

    pub(super) fn then_the_other_examples_keep_their_content(portrait: &Portrait) {
        assert_eq!(
            portrait.initials_example.as_deref(),
            Some("JL"),
            "Keep the initials example"
        );
        assert_eq!(portrait.pictures[1], Some(KIT[1]));
        assert!(portrait.anonymous_has_picture, "Keep the unnamed portrait");
    }

    pub(super) fn then_the_images_have_names(portrait: &Portrait) {
        for label in ["Jason Lee", "User", "Building"] {
            assert!(
                portrait.image_labels.iter().any(|actual| actual == label),
                "Expose image {label}"
            );
        }
    }

    pub(super) fn then_restore_keeps_keyboard_focus(portrait: &Portrait) {
        assert!(
            portrait.control_has_focus,
            "Keep keyboard focus on the image control"
        );
    }

    pub(super) fn then_the_preview_keeps_initials_and_focus(preview: &Preview) {
        assert_eq!(
            preview.text.as_deref(),
            Some("JL"),
            "Keep the initials in the gallery"
        );
        assert!(preview.card_has_focus, "Return focus to the Avatar card");
    }

    pub(super) fn then_image_and_custom_samples_use_the_original_portraits(portrait: &Portrait) {
        assert_eq!(
            portrait.pictures,
            [Some(KIT[0]), Some(KIT[1]), Some(KIT[0]), Some(KIT[2])]
        );
    }

    pub(super) fn then_the_groups_keep_their_member_limits(groups: &Groups) {
        assert_eq!(
            groups.default_members,
            KIT[..3],
            "Upper row from left to right"
        );
        assert_eq!(groups.limited_members, KIT, "Lower row from left to right");
    }

    pub(super) fn then_only_the_limited_group_has_an_ellipsis(groups: &Groups) {
        assert_eq!(groups.default_ellipsis, None);
        assert_eq!(groups.initials_count, None);
        assert!(
            groups.unexpected_examples.is_empty(),
            "{:?}",
            groups.unexpected_examples
        );
        Self::check_limited_ellipsis(groups);
    }

    pub(super) fn then_the_groups_are_centered_and_overlap(groups: &Groups) {
        assert_eq!(groups.horizontal_steps.len(), 6);
        for step in &groups.horizontal_steps {
            assert!(
                (step - 33.6).abs() <= 1.,
                "Expected 70% of 48 pixels, saw {step}"
            );
        }
        assert!(
            (groups.row_centers[0] - groups.row_centers[1]).abs() <= 1.,
            "{:?}",
            groups.row_centers
        );
        assert!(
            (groups.row_step - 68.).abs() <= 1.,
            "Row step {}",
            groups.row_step
        );
    }

    pub(super) fn then_the_ellipsis_has_a_small_gap(groups: &Groups) {
        assert!(
            (groups.ellipsis_gap - 4.).abs() <= 1.,
            "Ellipsis gap {}",
            groups.ellipsis_gap
        );
    }

    pub(super) async fn when_the_image_fails(&mut self) -> Portrait {
        self.0.perform(Action::Fail).await;
        self.0.portrait().await
    }

    pub(super) fn then_the_failed_image_uses_initials(portrait: &Portrait) {
        assert_eq!(
            portrait.source.as_deref(),
            Some("/explorer-media/invalid-portrait.png")
        );
        assert_eq!(portrait.fallback.as_deref(), Some("JL"));
        Self::then_the_other_examples_keep_their_content(portrait);
    }

    pub(super) async fn then_the_sections_match(&mut self) {
        let page = self.0.sections().await;
        assert_eq!(
            page.copy,
            [
                "Avatar",
                "Represent a person or organization with an image or fallback.",
                "Image",
                "Use an image when one is available.",
                "Fallback",
                "Show initials or an icon when no image is available.",
                "Group",
                "Groups can limit visible avatars and show overflow.",
                "Custom shape",
                "Set an explicit size and corner radius.",
                "Custom style",
                "Add borders and shadows to the image."
            ]
        );
        assert!(page.extra_controls.is_empty(), "{:?}", page.extra_controls);
        assert!(page.trigger_right_of_heading);
        for pair in page.vertical_ranges.windows(2) {
            assert!(
                pair[0].1 <= pair[1].0,
                "Overlapping or reversed sections {pair:?}"
            );
        }
    }

    pub(super) async fn then_menu_matches(&mut self, size: Size) {
        let label = match size {
            Size::ExtraSmall => "XSmall",
            Size::Small => "Small",
            Size::Medium => "Medium",
            Size::Large => "Large",
        };
        let menu = self.0.menu().await;
        assert_eq!(menu.trigger, format!("Size: {label}"));
        assert!(!menu.initially_visible && !menu.still_visible);
        for ((text, checked, _), expected) in menu
            .choices
            .iter()
            .zip(["XSmall", "Small", "Medium", "Large"])
        {
            assert_eq!(text, expected);
            assert_eq!(*checked, label == expected);
        }
        assert!(menu.choices.windows(2).all(|pair| pair[0].2 < pair[1].2));
    }

    pub(super) async fn then_size_matches(&mut self, size: Size) {
        self.then_menu_matches(size).await;
        let diameter = match size {
            Size::ExtraSmall => 16.,
            Size::Small => 24.,
            Size::Medium => 48.,
            Size::Large => 80.,
        };
        let samples = self.0.samples().await;
        let sample = |name: &str| samples.iter().find(|s| s.name == name).unwrap();
        check_appearance(&samples, diameter);
        for (group, count) in [("default", 3), ("limited", 5)] {
            for index in 1..count {
                let first = sample(&format!("{group}-{index}"));
                let next = sample(&format!("{group}-{}", index + 1));
                assert!(
                    first.depth > next.depth,
                    "{} must cover {}",
                    first.name,
                    next.name
                );
                assert_eq!(first.center[1], next.center[1]);
                assert!((next.center[0] - first.center[0] - 0.7 * diameter).abs() <= 1.);
            }
        }
        assert_eq!(sample("limited-5").center[1], sample("ellipsis").center[1]);
        for (left, right) in [("jason", "anonymous"), ("initials", "building")] {
            let center = sample(left).center[0].midpoint(sample(right).center[0]);
            assert!((center - sample("shape").center[0]).abs() <= 1.);
        }
        assert!((sample("shape").center[0] - sample("style").center[0]).abs() <= 1.);
        let groups = self.0.groups().await;
        Self::then_the_groups_keep_their_member_limits(&groups);
        Self::then_only_the_limited_group_has_an_ellipsis(&groups);
        Self::then_the_ellipsis_has_a_small_gap(&groups);
        assert!((groups.row_step - diameter - 20.).abs() <= 1.);
        for center in groups.row_centers {
            assert!(
                (center - sample("shape").center[0]).abs() <= 1.,
                "Center the group"
            );
        }
        let portrait = self.0.portrait().await;
        Self::then_image_and_custom_samples_use_the_original_portraits(&portrait);
        Self::then_the_other_examples_keep_their_content(&portrait);
    }

    pub(super) async fn then_the_rows_match_kit_spacing(&mut self) {
        let samples = self.0.samples().await;
        let sample = |name: &str| samples.iter().find(|s| s.name == name).unwrap();
        let diameter = 48.;
        for (left, right) in [
            ("jason", "anonymous"),
            ("initials", "user"),
            ("user", "building"),
        ] {
            let a = sample(left).center;
            let b = sample(right).center;
            assert_eq!(a[1], b[1]);
            assert!(
                (b[0] - a[0] - diameter - 16.).abs() <= 1.,
                "Spacing between {left} and {right}"
            );
        }
    }

    fn check_limited_ellipsis(groups: &Groups) {
        assert_eq!(
            groups.limited_ellipsis.as_deref(),
            Some("⋯"),
            "Keep the limited group ellipsis"
        );
    }
}

fn check_appearance(samples: &[Sample], diameter: f32) {
    let sample = |name: &str| samples.iter().find(|s| s.name == name).unwrap();
    for item in samples {
        let name = item.name.as_str();
        let side = if matches!(name, "shape" | "style") {
            100.
        } else {
            diameter
        };
        assert_eq!(item.size, [side; 2], "{name}");
        let radius = if name == "shape" { 20. } else { side / 2. };
        assert_eq!(item.corners, [radius; 4], "{name}");
        if matches!(name, "shape" | "style") {
            assert_eq!(
                item.borders,
                [if name == "style" { 3. } else { 1. }; 4],
                "{name}"
            );
        }
        assert_eq!(
            item.has_source,
            !matches!(name, "initials" | "user" | "building" | "ellipsis"),
            "{name}"
        );
    }
    check_icon(
        sample("user"),
        &[
            (19, 21),
            (19, 19),
            (15, 15),
            (9, 15),
            (5, 19),
            (5, 21),
            (12, 3),
            (16, 7),
            (12, 11),
            (8, 7),
            (12, 3),
        ],
    );
    check_icon(
        sample("building"),
        &[
            (10, 12),
            (14, 12),
            (10, 8),
            (14, 8),
            (14, 21),
            (14, 18),
            (12, 16),
            (10, 18),
            (10, 21),
            (6, 10),
            (4, 10),
            (2, 12),
            (2, 19),
            (4, 21),
            (20, 21),
            (22, 19),
            (22, 9),
            (20, 7),
            (18, 7),
            (6, 21),
            (6, 5),
            (8, 3),
            (16, 3),
            (18, 5),
            (18, 21),
        ],
    );
}

// Convert each endpoint from the 24-unit Kit drawing to the centered 60 percent icon.
fn check_icon(sample: &Sample, endpoints: &[(i16, i16)]) {
    assert_eq!(sample.outline.len(), endpoints.len(), "{}", sample.name);
    for (actual, &(x, y)) in sample.outline.iter().zip(endpoints) {
        let expected = [x, y].map(|value| f32::from(value - 12) * sample.size[0] / 40.);
        for axis in 0..2 {
            assert!(
                (actual[axis] - expected[axis]).abs() < 1.,
                "{} {actual:?} expected {expected:?}",
                sample.name
            );
        }
    }
}
