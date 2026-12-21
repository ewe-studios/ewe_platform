//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedImage, spec::ImageSpec};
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
            block_on_future_scoped(async {
                let mut fixture = SimulatedImage::<$server>::setup().await;
                ImageSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    wide_detail_explains_the_local_vector_example,
    narrow_detail_explains_the_local_vector_example,
    opening_detail_shows_the_first_chart,
    keyboard_previous_stops_at_the_first_chart,
    pointer_previous_stops_at_the_first_chart,
    pointer_next_shows_the_second_chart,
    failing_the_second_chart_keeps_its_description,
    keyboard_next_leaves_the_failed_chart_for_the_third,
    keyboard_next_stops_at_the_third_chart,
    pointer_next_stops_at_the_third_chart,
    pointer_previous_returns_to_the_failed_chart,
    keyboard_previous_returns_to_the_first_chart,
    keyboard_next_returns_to_the_failed_chart,
    back_restores_search_focus_and_the_failed_chart_preview,
    reopening_detail_restores_the_failed_second_chart,
    retry_restores_the_second_chart_in_place,
    reset_returns_to_the_first_chart_after_the_second_fails,
    revisiting_the_second_chart_after_reset_shows_it_available,
    filtering_components_keeps_the_image_card_and_hides_button,
    failing_the_preview_keeps_the_first_chart_description,
    pointer_open_carries_the_failed_preview_into_detail,
    retry_restores_the_first_chart_after_preview_failure,
    reset_restores_the_first_chart_after_preview_failure,
    back_restores_search_focus_and_the_reset_chart_preview,
);
