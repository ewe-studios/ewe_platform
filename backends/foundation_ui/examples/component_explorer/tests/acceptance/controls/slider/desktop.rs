//! Register each scenario with a fresh fixture on its desktop thread.

use super::{infra::SimulatedSlider, spec::SliderSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedSlider::<$server>::setup().await;
                SliderSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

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

register_delivery_modes!(
    right_increases_volume_by_one_step,
    home_sets_the_minimum_volume,
    left_keeps_volume_at_its_minimum,
    end_sets_the_maximum_volume,
    the_volume_midpoint_is_zero,
    the_lower_price_stops_at_the_upper_price,
    the_upper_price_cannot_cross_the_lower_price,
    the_upper_price_reaches_one_hundred,
    the_lower_price_moves_without_the_upper_price,
    right_increases_the_displayed_capacity,
    the_reversed_capacity_track_shows_two_gigabytes,
    end_sets_the_duration_to_twelve_months,
    up_increases_temperature_by_one_step,
    home_sets_the_minimum_temperature,
    end_sets_the_maximum_temperature,
    right_increases_speed_by_one_step,
    the_first_speed_quarter_is_half_speed,
    the_speed_midpoint_is_normal_speed,
    the_third_speed_quarter_doubles_speed,
    home_sets_the_minimum_speed,
    end_sets_the_maximum_speed,
    the_lower_level_position_attenuates_output,
    the_unity_position_shows_zero_decibels,
    the_upper_level_position_boosts_output,
    home_sets_the_output_level_to_silence,
    end_sets_the_maximum_output_level,
    the_vertical_hue_position_shows_ninety_degrees,
    a_pointer_cannot_change_locked_volume,
    locked_volume_rejects_focus,
    locked_lower_price_rejects_focus,
    locked_upper_price_rejects_focus,
    locked_capacity_rejects_focus,
    locked_duration_rejects_focus,
    locked_temperature_rejects_focus,
    locked_hue_rejects_focus,
    locked_saturation_rejects_focus,
    locked_lightness_rejects_focus,
    locked_alpha_rejects_focus,
    locked_speed_rejects_focus,
    locked_output_level_rejects_focus,
    duration_labels_show_each_even_month,
    changing_temperature_preserves_the_duration,
    color_tracks_are_vertical_at_narrow_width,
    color_tracks_fit_inside_the_panel_at_narrow_width,
    color_tracks_are_vertical_at_wide_width,
    color_tracks_fit_inside_the_panel_at_wide_width,
    maximum_lightness_updates_the_color_to_white,
    copy_places_the_latest_color_on_the_clipboard,
    copy_confirms_that_the_color_is_on_the_clipboard,
    reset_restores_the_default_volume,
    opening_detail_keeps_the_changed_preview_speed,
    returning_to_the_catalog_keeps_the_changed_detail_speed,
    returning_to_the_catalog_restores_slider_card_focus,
);
