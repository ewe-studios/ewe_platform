use super::protocol::{
    Appearance, AvatarPanel, Content, Groups, Menu, Part, Portrait, PortraitChange, Preview,
    Sample, Sections, Size, Source,
};
// File fingerprints for Explorer portraits jason, 28998859, 20092316, 22312482 and 150917089.
const KIT: [u64; 5] = [
    0xcd54_9918_370d_a64c,
    0x7d21_e063_1648_61b5,
    0x9e32_bd94_d4be_1d9d,
    0x01f9_3aa6_a456_bc26,
    0x55b1_c475_219b_2d93,
];

mod renderer;
#[derive(Default)]
struct Observations {
    evidence: renderer::Measurements,
    title: Option<String>,
    portrait: Option<Portrait>,
    preview: Option<Preview>,
    groups: Option<Groups>,
    pictures: Option<[Option<u64>; 12]>,
    appearance: Option<Appearance>,
    menu: Option<Menu>,
    caption: Option<String>,
    page: Option<Sections>,
    visible: Vec<Part>,
}
pub(super) struct AvatarDsl<'a, D> {
    driver: &'a mut D,
    read: Observations,
}
impl<'a, D: AvatarPanel> AvatarDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            read: Observations::default(),
        }
    }
    pub(super) fn given_the_gallery_is_open(&self) {
        assert!(self.driver.in_gallery());
    }
    pub(super) fn when_i_open_avatar(&mut self) {
        self.read.title = self.driver.open_avatar();
    }
    pub(super) fn then_avatar_opens(&self) {
        assert_eq!(
            self.read.title.as_deref(),
            Some("Avatar"),
            "Open the visible Avatar card"
        );
    }
    pub(super) fn given_the_avatar_panel_is_open(&mut self) {
        self.given_the_gallery_is_open();
        self.when_i_open_avatar();
        self.then_avatar_opens();
    }
    pub(super) fn when_i_inspect_the_initial_portraits(&mut self) {
        self.read.pictures = Some(self.driver.read_initial_portraits());
    }
    pub(super) fn then_the_initial_portraits_use_the_original_pictures(&self) {
        let pictures = self.read.pictures.expect("Initial portraits");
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

    pub(super) fn given_jason_has_a_portrait(&mut self) {
        self.given_the_avatar_panel_is_open();
        self.read.portrait = Some(self.driver.visit_preview());
        self.then_jason_has_a_portrait();
    }
    pub(super) fn given_i_removed_the_portrait(&mut self) {
        self.given_jason_has_a_portrait();
        self.when_i_click_remove_image();
        self.then_jason_shows_initials();
    }
    pub(super) fn given_i_reopened_avatar_and_focused_restore(&mut self) {
        self.given_i_removed_the_portrait();
        self.read.portrait = Some(self.driver.prepare_restore());
        self.then_jason_shows_initials();
        assert!(self.portrait().control_has_focus);
    }
    pub(super) fn given_medium_is_selected(&mut self) {
        self.given_the_avatar_panel_is_open();
        self.read.menu = Some(self.driver.compare_sizes());
        self.then_menu_matches(Size::Medium);
    }
    pub(super) fn given_large_is_selected(&mut self) {
        self.given_medium_is_selected();
        self.when_i_select_size(Size::Large);
        self.read.menu = Some(self.driver.compare_sizes());
        self.then_menu_matches(Size::Large);
    }
    pub(super) fn when_i_read_the_portrait_examples(&mut self) {
        self.read.portrait = Some(self.driver.inspect_portraits());
    }
    pub(super) fn when_i_go_back_to_the_gallery(&mut self) {
        self.read.preview = Some(self.driver.revisit_preview());
    }
    fn read_group_parts(&mut self) {
        self.read.visible = [
            Part::GroupFrame,
            Part::InitialsRow,
            Part::Ana,
            Part::OverflowToggle,
            Part::UpperEllipsis,
            Part::OverflowCount,
            Part::LowerEllipsis,
        ]
        .into_iter()
        .filter(|part| self.driver.shown(*part))
        .collect();
    }
    pub(super) fn when_i_read_the_groups(&mut self) {
        self.read.groups = Some(self.driver.read_groups());
        self.read_group_parts();
    }
    pub(super) fn when_i_read_right_to_left(&mut self) {
        self.read.groups = Some(self.driver.read_right_to_left());
        self.read_group_parts();
    }
    pub(super) fn when_i_select_size(&mut self, size: Size) {
        self.read.caption = Some(self.driver.select_size(size));
    }
    pub(super) fn when_i_reset_the_size(&mut self) {
        self.read.caption = Some(self.driver.reset_size());
    }
    pub(super) fn when_i_compare_rows(&mut self) {
        self.read.appearance = Some(self.driver.appearance());
        self.read_group_parts();
    }
    pub(super) fn when_i_compare_sizes(&mut self) {
        self.read.menu = Some(self.driver.compare_sizes());
        self.when_i_compare_rows();
    }
    pub(super) fn when_i_read_the_sections(&mut self) {
        self.read.page = Some(self.driver.inspect_sections());
        self.read.visible = [
            Part::SizeMenu,
            Part::Remove,
            Part::Fail,
            Part::Reset,
            Part::OverflowToggle,
            Part::PreviewRemove,
            Part::PreviewReset,
            Part::PreviewFail,
        ]
        .into_iter()
        .filter(|part| self.driver.shown(*part))
        .collect();
    }
    fn portrait(&self) -> &Portrait {
        self.read
            .portrait
            .as_ref()
            .or_else(|| self.read.appearance.as_ref().map(|a| &a.portrait))
            .expect("Read portrait")
    }
    fn groups(&self) -> &Groups {
        self.read
            .groups
            .as_ref()
            .or_else(|| self.read.appearance.as_ref().map(|a| &a.groups))
            .expect("Read groups")
    }
    pub(super) fn when_i_click_remove_image(&mut self) {
        self.read.portrait = Some(self.driver.update_portrait(PortraitChange::Remove));
    }
    pub(super) fn when_i_press_enter_on_restore_image(&mut self) {
        self.read.portrait = Some(
            self.driver
                .update_portrait(PortraitChange::RestoreWithEnter),
        );
    }
    pub(super) fn when_i_reset_the_portrait(&mut self) {
        self.read.portrait = Some(self.driver.update_portrait(PortraitChange::Reset));
    }
    pub(super) fn when_the_image_fails(&mut self) {
        self.read.portrait = Some(self.driver.update_portrait(PortraitChange::Fail));
    }
    pub(super) fn then_jason_has_a_portrait(&self) {
        let portrait = self.portrait();
        assert_eq!(portrait.pictures[0], Some(KIT[0]));
        assert_eq!(portrait.fallback, None);
        assert!(portrait.shows_picture, "Show Jason Lee's portrait");
    }

    pub(super) fn then_jason_shows_initials(&self) {
        let portrait = self.portrait();
        assert_eq!(portrait.source, Source::Absent);
        assert!(!portrait.shows_picture, "Hide the removed portrait");
        assert_eq!(
            portrait.text.as_deref(),
            Some("JL"),
            "Show Jason Lee's initials"
        );
    }

    pub(super) fn then_the_other_examples_keep_their_content(&self) {
        let portrait = self.portrait();
        assert_eq!(
            portrait.initials_example.as_deref(),
            Some("JL"),
            "Keep the initials example"
        );
        assert_eq!(portrait.pictures[1], Some(KIT[1]));
        assert!(portrait.anonymous_has_picture, "Keep the unnamed portrait");
    }

    pub(super) fn then_the_images_have_names(&self) {
        let portrait = self.portrait();
        for label in ["Jason Lee", "User", "Building"] {
            assert!(
                portrait.image_labels.iter().any(|actual| actual == label),
                "Expose image {label}"
            );
        }
    }

    pub(super) fn then_restore_keeps_keyboard_focus(&self) {
        let portrait = self.portrait();
        assert!(
            portrait.control_has_focus,
            "Keep keyboard focus on the image control"
        );
    }

    pub(super) fn then_the_preview_keeps_initials_and_focus(&self) {
        let preview = self.read.preview.as_ref().expect("Read preview");
        assert_eq!(
            preview.text.as_deref(),
            Some("JL"),
            "Keep the initials in the gallery"
        );
        assert!(preview.card_has_focus, "Return focus to the Avatar card");
    }

    pub(super) fn then_image_and_custom_samples_use_the_original_portraits(&self) {
        let portrait = self.portrait();
        assert_eq!(
            portrait.pictures,
            [Some(KIT[0]), Some(KIT[1]), Some(KIT[0]), Some(KIT[2])]
        );
    }

    pub(super) fn then_the_groups_keep_their_member_limits(&self) {
        let groups = self.groups();
        assert_eq!(
            groups.default_members,
            KIT[..3],
            "Upper row from left to right"
        );
        assert_eq!(groups.limited_members, KIT, "Lower row from left to right");
    }

    pub(super) fn then_only_the_limited_group_has_an_ellipsis(&self) {
        let groups = self.groups();
        assert_eq!(groups.default_ellipsis, None);
        assert_eq!(groups.initials_count, None);
        assert_eq!(self.read.visible, [Part::GroupFrame, Part::LowerEllipsis]);
        Self::check_limited_ellipsis(groups);
    }

    pub(super) fn then_the_groups_are_centered_and_overlap(&self) {
        self.check_order(33.6);
        self.check_spacing();
    }
    fn check_spacing(&self) {
        let groups = self.groups();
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

    pub(super) fn then_the_ellipsis_has_a_small_gap(&self) {
        let groups = self.groups();
        assert!(
            (groups.ellipsis_gap - 4.).abs() <= 1.,
            "Ellipsis gap {}",
            groups.ellipsis_gap
        );
    }

    pub(super) fn then_the_failed_image_uses_initials(&self) {
        let portrait = self.portrait();
        assert_eq!(portrait.source, Source::UnavailablePortrait);
        assert_eq!(portrait.fallback.as_deref(), Some("JL"));
        self.then_the_other_examples_keep_their_content();
    }

    pub(super) fn then_the_sections_match(&self) {
        let page = self.read.page.as_ref().expect("Read sections");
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
        assert_eq!(self.read.visible, [Part::SizeMenu]);
        assert!(page.trigger_right_of_heading);
        for pair in page.vertical_ranges.windows(2) {
            assert!(
                pair[0].1 <= pair[1].0,
                "Overlapping or reversed sections {pair:?}"
            );
        }
    }

    pub(super) fn then_menu_matches(&self, size: Size) {
        let label = match size {
            Size::ExtraSmall => "XSmall",
            Size::Small => "Small",
            Size::Medium => "Medium",
            Size::Large => "Large",
        };
        let menu = self.read.menu.as_ref().expect("Compare sizes");
        if let Some(caption) = &self.read.caption {
            assert_eq!(caption, &menu.trigger);
        }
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

    fn check_order(&self, step: f32) {
        let groups = self.groups();
        assert_eq!(groups.earlier_on_top, [true; 6]);
        for actual in groups.first_to_second {
            assert!(
                (actual - step).abs() <= 1.,
                "First step {actual}, expected {step}"
            );
        }
    }
    pub(super) fn then_the_groups_start_on_the_right(&self) {
        let groups = self.groups();
        self.check_order(-33.6);
        self.check_spacing();
        self.then_the_ellipsis_has_a_small_gap();
        self.then_only_the_limited_group_has_an_ellipsis();
        assert_eq!(groups.default_members, [KIT[2], KIT[1], KIT[0]]);
        let mut reversed = KIT;
        reversed.reverse();
        assert_eq!(groups.limited_members, reversed);
    }
    pub(super) fn then_size_matches(&self, size: Size) {
        self.then_menu_matches(size);
        let diameter = match size {
            Size::ExtraSmall => 16.,
            Size::Small => 24.,
            Size::Medium => 48.,
            Size::Large => 80.,
        };

        let view = self.read.appearance.as_ref().expect("Compare sizes");
        check_appearance(&view.samples, diameter);
        assert_eq!(view.ordered_overlap.len(), 6);
        for &(step, offset, above) in &view.ordered_overlap {
            assert!(above);
            assert_eq!(offset, 0.);
            assert!((step - 0.7 * diameter).abs() <= 1.);
        }
        assert_eq!(view.last_label_offset, 0.);
        assert_eq!(view.row_offsets.len(), 5);
        for offset in &view.row_offsets {
            assert!(offset.abs() <= 1.);
        }
        self.then_the_groups_keep_their_member_limits();
        self.then_only_the_limited_group_has_an_ellipsis();
        self.then_the_ellipsis_has_a_small_gap();
        assert!((self.groups().row_step - diameter - 20.).abs() <= 1.);
        self.then_image_and_custom_samples_use_the_original_portraits();
        self.then_the_other_examples_keep_their_content();
    }
    pub(super) fn then_the_rows_match_kit_spacing(&self) {
        let view = self.read.appearance.as_ref().expect("Read row spacing");
        assert_eq!(view.row_gaps.len(), 3);
        for &(gap, offset) in &view.row_gaps {
            assert_eq!(offset, 0.);
            assert!((gap - 16.).abs() <= 1.);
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
    assert_eq!(samples.len(), 16);
    let sample = |kind| samples.iter().find(|s| s.kind == kind).unwrap();
    for item in samples {
        let name = item.kind;
        let side = if matches!(name, Content::Shape | Content::Style) {
            100.
        } else {
            diameter
        };
        assert_eq!(item.size, [side; 2], "{name:?}");
        let radius = if name == Content::Shape {
            20.
        } else {
            side / 2.
        };
        assert_eq!(item.corners, [radius; 4], "{name:?}");
        if matches!(name, Content::Shape | Content::Style) {
            assert_eq!(
                item.borders,
                [if name == Content::Style { 3. } else { 1. }; 4],
                "{name:?}"
            );
        }
        assert_eq!(
            item.has_source,
            !matches!(
                name,
                Content::Initials | Content::User | Content::Building | Content::Ellipsis
            ),
            "{name:?}"
        );
    }
    check_icon(
        sample(Content::User),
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
        sample(Content::Building),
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
    assert_eq!(sample.outline.len(), endpoints.len(), "{:?}", sample.kind);
    for (actual, &(x, y)) in sample.outline.iter().zip(endpoints) {
        let expected = [x, y].map(|value| f32::from(value - 12) * sample.size[0] / 40.);
        for axis in 0..2 {
            assert!(
                (actual[axis] - expected[axis]).abs() < 1.,
                "{:?} {actual:?} expected {expected:?}",
                sample.kind
            );
        }
    }
}
