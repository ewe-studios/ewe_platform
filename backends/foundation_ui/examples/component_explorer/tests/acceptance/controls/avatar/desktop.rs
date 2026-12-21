//! Register each scenario with a fresh desktop fixture.

use super::{infra::SimulatedAvatar, spec::AvatarSpec};
use foundation_core::valtron::valtron_test;

macro_rules! register_delivery_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!($scenario, false);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!($scenario, true);)+
        }
    };
}

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        async fn $scenario() {
            let mut fixture = SimulatedAvatar::<$server>::setup().await;
            AvatarSpec::new(fixture.driver()).$scenario();
        }
    };
}

register_delivery_modes!(
    initial_portraits_have_the_original_images_without_a_theme_change,
    opening_avatar_uses_medium_dimensions,
    medium_portraits_match_kit_spacing,
    headings_and_examples_follow_kit_order,
    failed_preview_source_uses_initials,
    portrait_and_fallback_examples_expose_names,
    clicking_remove_shows_initials_and_keeps_other_examples,
    back_keeps_initials_and_returns_focus_to_avatar,
    enter_restores_the_portrait_and_keeps_focus,
    reset_restores_the_portrait,
    groups_start_with_three_and_five_portraits,
    image_and_custom_samples_use_the_original_portraits,
    only_the_limited_group_has_an_ellipsis,
    medium_groups_are_centered_and_overlap,
    ellipsis_is_separate_from_the_last_portrait,
    extra_small_becomes_selected,
    small_becomes_selected,
    large_becomes_selected,
    medium_becomes_selected_again,
    reset_selects_medium_again,
);

use super::infra::{with_each_desktop, Screen};

macro_rules! renderer_case {
    ($case:ident, $($screen:ident),+) => {
        pub(crate) async fn $case() {
            with_each_desktop(&[$(Screen::$screen),+], |driver| {
                AvatarSpec::new(driver).$case();
            }).await;
        }
    };
}

renderer_case!(
    portrait_image_source_and_accessibility_roles_survive_the_gallery_round_trip,
    Reference
);
renderer_case!(
    group_portraits_resolve_and_hidden_parts_have_no_bounds,
    Reference
);
renderer_case!(
    standard_portraits_change_bounds_and_custom_portraits_stay_fixed,
    Reference
);
renderer_case!(
    earlier_circles_paint_over_the_following_portraits,
    Reference
);
renderer_case!(
    fallback_icons_paint_the_kit_user_and_building_outlines,
    Reference
);
renderer_case!(custom_portraits_keep_their_corners_and_border, Reference);
renderer_case!(avatar_detail_keeps_the_kit_sections_in_order, Reference);
renderer_case!(
    narrow_avatar_preview_keeps_the_portrait_controls_available,
    Reference
);
renderer_case!(first_avatar_view_matches_the_reference_column, Reference);
renderer_case!(
    narrow_avatar_detail_keeps_all_five_examples_inside_the_window,
    Tablet,
    Compact,
    Phone
);
renderer_case!(narrow_large_avatar_group_scrolls_to_both_ends, Phone);
