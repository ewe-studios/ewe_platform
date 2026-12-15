//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedStepper, spec::StepperSpec};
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
                let mut fixture = SimulatedStepper::<$server>::setup().await;
                StepperSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    clicking_step_three_changes_only_the_horizontal_example,
    keyboard_activation_returns_to_step_two,
    changing_to_vertical_retains_the_choices,
    activating_the_first_vertical_step_changes_only_that_example,
    changing_to_horizontal_retains_the_choices,
    clicking_shipping_changes_only_its_example,
    clicking_check_changes_only_its_example,
    clicking_center_third_changes_only_its_example,
    disabling_the_panel_keeps_the_current_choices,
    enabling_the_panel_keeps_the_current_choices,
    clicking_disabled_second_keeps_the_choices,
    keyboard_activation_of_disabled_second_is_rejected,
    clicking_disabled_order_keeps_the_choices,
    keyboard_activation_of_disabled_order_is_rejected,
    clicking_disabled_folder_keeps_the_choices,
    keyboard_activation_of_disabled_folder_is_rejected,
    clicking_disabled_center_first_keeps_the_choices,
    keyboard_activation_of_disabled_center_first_is_rejected,
    keyboard_activation_selects_preview_after_enabling,
    keyboard_activation_selects_finish,
    keyboard_activation_selects_building,
    keyboard_activation_selects_asterisk,
    keyboard_activation_selects_center_second,
    reset_restores_the_default_choices,
    vertical_and_centered_examples_show_descriptions,
    extra_small_preserves_the_choices,
    small_preserves_the_choices,
    large_preserves_the_choices,
    returning_to_medium_preserves_the_choices,
);
