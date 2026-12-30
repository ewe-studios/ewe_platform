//! Measure the Button gallery on the simulated desktop.

use foundation_core::valtron::valtron_test;

use crate::{
    button::variants::protocol::{
        ADDITIONAL_ACTIONS, ButtonSize, Control, Example, GalleryOption, GroupChoice, PROGRESS,
        SIZES, VARIANTS, Variant,
    },
    simulated_button::{Rect, ReferenceGallery, ReviewWindow, Section},
};

#[valtron_test]
async fn variants_fit_the_panel_at_both_review_widths() {
    for server in [false, true] {
        ReferenceSteps(ReferenceGallery::open(server).await).review_layout();
    }
}

struct ReferenceSteps(ReferenceGallery);

impl ReferenceSteps {
    fn review_layout(&mut self) {
        self.given_button_is_open();
        self.when_i_use_the_reference_window();
        self.then_all_sections_match_the_reference();
        self.then_icons_share_the_reference_row();
        self.then_the_search_icon_is_centered();
        self.when_i_use_the_wide_window();
        self.then_all_variants_fit();
        self.when_i_use_the_narrow_window();
        self.then_all_variants_fit();
    }

    fn given_button_is_open(&mut self) {
        assert_eq!(self.0.error(), None);
        assert_eq!(self.0.title().as_deref(), Some("Button"));
    }
    fn when_i_use_the_reference_window(&mut self) {
        self.0.resize(ReviewWindow::Reference);
    }
    fn when_i_use_the_wide_window(&mut self) {
        self.0.resize(ReviewWindow::Wide);
    }
    fn when_i_use_the_narrow_window(&mut self) {
        self.0.resize(ReviewWindow::Narrow);
    }
    fn then_all_sections_match_the_reference(&self) {
        // The continuation image scrolls the detail up by 961 pixels.
        for (section, top, height) in [
            (Section::Pressed, 264., 66.),
            (Section::Variants, 429., 114.),
            (Section::Icons, 642., 66.),
            (Section::Progress, 807., 66.),
            (Section::Outline, 972., 149.),
            (Section::Dropdown, 1220., 114.),
            (Section::Horizontal, 1414., 66.),
            (Section::Vertical, 1560., 130.),
            (Section::Selection, 1789., 66.),
            (Section::IconOnly, 1954., 66.),
            (Section::CustomSize, 2119., 58.),
            (Section::CustomColor, 2257., 66.),
        ] {
            let region = self.0.frame(section);
            assert_eq!(
                region,
                Rect {
                    x: 271.,
                    y: top,
                    width: 854.,
                    height
                },
                "{section:?}"
            );
        }
    }

    fn then_icons_share_the_reference_row(&self) {
        use Example::*;
        let section = self.0.frame(Section::Icons);
        let mut first_x = None;
        let mut previous = None;
        for (example, width) in [
            (IconConfirm, 98.),
            (IconAbort, 83.),
            (IconMaximize, 107.),
            (IconCustomChild, 153.),
            (IconGhostConfirm, 96.),
            (IconLink, 51.),
            (IconText, 98.),
        ] {
            let bounds = self.0.example(example);
            assert_eq!(bounds.center()[1], 675., "{example:?}");
            assert!(
                bounds.x >= section.x && bounds.right() <= section.right(),
                "{example:?} fits in {section:?}: {bounds:?}"
            );
            // Allow small width differences from platform font metrics across macOS and Linux.
            assert!(
                (bounds.width - width).abs() <= 10.,
                "{example:?}: expected width near {width}, got {}",
                bounds.width
            );
            if let Some(right) = previous {
                assert_eq!(bounds.x.to_bits(), f32::to_bits(right + 16.), "{example:?}");
            } else {
                first_x = Some(bounds.x);
            }
            previous = Some(bounds.right());
        }
        let row_center = f32::midpoint(first_x.unwrap(), previous.unwrap());
        assert!(
            (row_center - section.center()[0]).abs() <= 1.,
            "Icon row stays centered in {section:?}: {row_center}"
        );
    }

    fn then_the_search_icon_is_centered(&self) {
        let first = self.0.example(Example::Search);
        assert_eq!(first.center(), [578., 1987.]);
    }
    fn then_all_variants_fit(&self) {
        let panel = self.0.panel();
        for example in &VARIANTS {
            let control = self.0.variant(example.variant);
            assert!(
                control.x >= panel.x && control.right() <= panel.right(),
                "{:?} fits in {panel:?}",
                example.variant
            );
        }
    }
}

macro_rules! register {
    ($case:ident,$scenario:ident,$modes:expr) => {
        #[valtron_test]
        async fn $case() {
            for server in $modes {
                ReferenceSteps(ReferenceGallery::standard(server).await).$scenario();
            }
        }
    };
}
register!(
    compact_width_busy_indicators_and_reset_follow_option_changes,
    compact_reset,
    [false, true]
);
register!(
    reference_sections_rings_custom_size_and_group_joins_are_visible,
    narrow_sections,
    [false, true]
);
register!(
    final_reference_example_scrolls_into_the_pointer_region,
    last_example,
    [false, true]
);
register!(
    primary_matches_each_kit_height_at_both_review_widths,
    primary_heights,
    [false, true]
);
register!(
    local_info_icon_restores_after_loading,
    loading_icon,
    [false]
);
register!(
    in_process_server_info_icon_restores_after_loading,
    loading_icon,
    [true]
);

impl ReferenceSteps {
    fn compact_reset(&mut self) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};
        self.given_button_is_open();
        let normal = self.given_primary_size();
        self.when_i_toggle_options(&[Disabled, Loading, Selected]);
        let busy = self.given_primary_size();
        self.when_i_toggle_options(&[Compact]);
        self.then_primary_is_narrower(busy);
        self.when_i_toggle_options(&[Disabled]);
        self.then_all_variants_are_busy();
        self.when_i_toggle_options(&[Loading]);
        self.when_i_activate(Control::Variant(Variant::Primary));
        self.when_i_toggle_options(&[Compact, Selected]);
        self.then_primary_size_is_restored(normal);
    }
    fn narrow_sections(&mut self) {
        self.given_button_is_open();
        self.when_i_use_the_narrow_window();
        self.then_sections_follow_story_order();
        self.then_each_ring_is_present();
        self.then_favorite_keeps_its_custom_size();
        self.then_adjacent_buttons_join();
    }
    fn last_example(&mut self) {
        self.given_button_is_open();
        self.when_i_use_the_narrow_window();
        self.when_i_toggle_options(&[GalleryOption::Shadow]);
        for item in ADDITIONAL_ACTIONS {
            let accepted = self.when_i_invoke_the_story_example(item);
            Self::then_invocation_succeeds(accepted, item);
        }
        let viewport = self.given_detail_viewport();
        self.when_i_reveal_the_final_example();
        self.then_the_final_example_is_reachable(viewport);
    }
    fn primary_heights(&mut self) {
        self.given_button_is_open();
        self.when_i_activate(Control::Choice(GroupChoice::Disabled));
        self.when_i_activate(Control::Choice(GroupChoice::Selected));
        self.when_i_toggle_options(&[GalleryOption::Multiple]);
        self.when_i_activate(Control::Choice(GroupChoice::Compact));
        self.when_i_activate(Control::Choice(GroupChoice::Compact));
        self.when_i_use_the_wide_window();
        for choice in SIZES {
            self.when_i_activate(Control::Size(choice));
            self.then_primary_tracks_size(choice);
        }
        self.when_i_use_the_narrow_window();
        for choice in SIZES {
            self.when_i_activate(Control::Size(choice));
            self.then_primary_tracks_size(choice);
        }
    }
    fn loading_icon(&mut self) {
        self.given_button_is_open();
        self.then_info_shows_its_symbol();
        self.when_i_toggle_options(&[GalleryOption::Loading]);
        self.then_info_shows_only_a_spinner();
        self.when_i_toggle_options(&[GalleryOption::Loading]);
        self.then_info_shows_its_symbol();
    }
    fn given_primary_size(&self) -> (f32, f32) {
        let primary = self.0.variant(Variant::Primary);
        (primary.width, primary.height)
    }
    fn when_i_toggle_options(&mut self, options: &[GalleryOption]) {
        for &item in options {
            self.when_i_activate(Control::Option(item));
        }
    }
    fn when_i_activate(&mut self, c: Control) {
        let accepted = self.when_i_request_activation(c);
        Self::then_activation_succeeds(accepted, c);
    }
    fn when_i_request_activation(&mut self, c: Control) -> bool {
        self.0.activate(c)
    }
    fn then_activation_succeeds(accepted: bool, c: Control) {
        assert!(accepted, "Activate {c:?}");
    }
    fn then_primary_is_narrower(&self, busy: (f32, f32)) {
        let compact = self.given_primary_size();
        assert!(compact.0 < busy.0);
        assert_eq!(compact.1.to_bits(), busy.1.to_bits());
    }
    fn then_primary_size_is_restored(&self, normal: (f32, f32)) {
        assert_eq!(self.given_primary_size(), normal);
    }
    fn then_all_variants_are_busy(&self) {
        for item in &VARIANTS {
            assert!(
                self.0.busy(Control::Variant(item.variant)),
                "{:?}",
                item.variant
            );
        }
    }
    fn then_sections_follow_story_order(&self) {
        use Section::*;
        let mut previous = 0.;
        for item in [
            Pressed,
            Variants,
            Icons,
            Progress,
            Outline,
            Dropdown,
            Horizontal,
            Vertical,
            Selection,
            IconOnly,
            CustomSize,
            CustomColor,
        ] {
            let top = self.0.section(item).y;
            assert!(top > previous, "{item:?} follows its prior section");
            previous = top;
        }
    }
    fn then_each_ring_is_present(&self) {
        for (ring, _) in PROGRESS {
            assert!(self.0.has_ring(ring), "{ring:?}");
        }
    }
    fn then_favorite_keeps_its_custom_size(&self) {
        let face = self.0.example(Example::Favorite);
        assert_eq!((face.width, face.height), (24., 24.));
    }
    fn then_adjacent_buttons_join(&self) {
        let a = self.0.example(Example::HorizontalOne);
        let b = self.0.example(Example::HorizontalTwo);
        assert_eq!((a.y, a.right()), (b.y, b.x));
        let a = self.0.example(Example::VerticalOne);
        let b = self.0.example(Example::VerticalTwo);
        assert_eq!((a.x, a.bottom()), (b.x, b.y));
    }
    fn when_i_invoke_the_story_example(&mut self, item: Example) -> bool {
        self.0.invoke(item)
    }
    fn then_invocation_succeeds(accepted: bool, item: Example) {
        assert!(accepted, "{item:?}");
    }
    fn given_detail_viewport(&self) -> Rect {
        self.0.viewport()
    }
    fn when_i_reveal_the_final_example(&mut self) {
        self.0.reveal_last();
    }
    fn then_the_final_example_is_reachable(&self, viewport: Rect) {
        assert!(viewport.contains(self.0.example(Example::CustomOutlineWithIcon).center()));
    }
    fn then_primary_tracks_size(&self, choice: ButtonSize) {
        let height: f32 = match choice {
            ButtonSize::ExtraSmall => 20.,
            ButtonSize::Small => 24.,
            ButtonSize::Medium | ButtonSize::Large => 32.,
        };
        assert_eq!(
            self.0.variant(Variant::Primary).height.to_bits(),
            height.to_bits(),
            "{choice:?}"
        );
    }
    fn then_info_shows_its_symbol(&self) {
        let info = Control::Example(Example::Info);
        assert!(self.0.glyph(info));
        assert!(!self.0.busy(info));
    }
    fn then_info_shows_only_a_spinner(&self) {
        let info = Control::Example(Example::Info);
        assert!(!self.0.glyph(info));
        assert!(self.0.busy(info));
    }
}
