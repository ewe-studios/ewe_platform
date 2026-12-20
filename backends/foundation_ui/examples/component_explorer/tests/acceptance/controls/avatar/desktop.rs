//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedAvatar, spec::AvatarSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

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
        fn $scenario() {
            // Drive the future on the thread that owns the simulated window.
            block_on_future_scoped(async {
                let mut fixture = SimulatedAvatar::<$server>::setup().await;
                AvatarSpec::new(fixture.driver()).$scenario().await;
            });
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
