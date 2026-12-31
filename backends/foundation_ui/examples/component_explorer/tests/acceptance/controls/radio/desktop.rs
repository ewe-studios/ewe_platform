//! Register a fresh simulated desktop fixture for each delivery and scenario.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::drivers::desktop::SimulatedRadio, spec::RadioSpec};

macro_rules! register_case {
    ($server:literal, $name:ident => $scenario:ident $(($index:literal))? $(at $width:literal, $height:literal)?) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut fixture = register_case!(@setup $server $(, $width, $height)?);
                RadioSpec::new(fixture.driver()).$scenario($($index)?).await;
            });
        }
    };
    (@setup $server:literal) => { SimulatedRadio::<$server>::setup().await };
    (@setup $server:literal, $width:literal, $height:literal) => {
        SimulatedRadio::<$server>::setup()
            .await
            .with_comparison_viewport($width, $height)
    };
}

macro_rules! register_delivery_modes {
    ($($name:ident => $scenario:ident $(($index:literal))? $(at $width:literal, $height:literal)?);+ $(;)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!(false, $name => $scenario $(($index))? $(at $width, $height)?);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!(true, $name => $scenario $(($index))? $(at $width, $height)?);)+
        }
    };
}

register_delivery_modes!(
    read_delivery_descriptions => descriptions_explain_delivery_options;
    choose_express => express_replaces_standard_and_keeps_billing;
    click_disabled_pickup => clicking_pickup_keeps_express_and_billing;
    try_pickup_with_enter => pickup_rejects_keyboard_activation;
    choose_monthly => changing_billing_keeps_express(0);
    choose_lifetime => changing_billing_keeps_express(1);
    choose_yearly => changing_billing_keeps_express(2);
    choose_standard => standard_replaces_express_and_keeps_billing;
    down_moves_from_standard_to_express => keyboard_moves_focus_to_the_next_choice(0);
    tab_moves_to_selected_yearly => keyboard_moves_focus_to_the_next_choice(1);
    right_moves_from_yearly_to_lifetime => keyboard_moves_focus_to_the_next_choice(2);
    shift_tab_returns_to_selected_express => keyboard_moves_focus_to_the_next_choice(3);
    down_skips_disabled_pickup => keyboard_moves_focus_to_the_next_choice(4);
    up_skips_disabled_pickup => up_skips_pickup_and_keeps_the_billing_choice;
    choose_extra_small_in_narrow_view => changing_size_preserves_both_choices(0) at 640., 760.;
    choose_small_in_narrow_view => changing_size_preserves_both_choices(1) at 640., 760.;
    choose_medium_in_narrow_view => changing_size_preserves_both_choices(2) at 640., 760.;
    choose_large_in_narrow_view => changing_size_preserves_both_choices(3) at 640., 760.;
    choose_extra_small_in_wide_view => changing_size_preserves_both_choices(0) at 1320., 1000.;
    choose_small_in_wide_view => changing_size_preserves_both_choices(1) at 1320., 1000.;
    choose_medium_in_wide_view => changing_size_preserves_both_choices(2) at 1320., 1000.;
    choose_large_in_wide_view => changing_size_preserves_both_choices(3) at 1320., 1000.;
    orientations_in_narrow_view => the_two_groups_follow_their_orientations at 640., 760.;
    orientations_in_wide_view => the_two_groups_follow_their_orientations at 1320., 1000.;
    billing_fits_in_narrow_view => the_billing_choices_fit_in_the_panel at 640., 760.;
    billing_fits_in_wide_view => the_billing_choices_fit_in_the_panel at 1320., 1000.;
    open_detail_after_preview_selection => opening_detail_keeps_the_preview_choice;
    go_back_after_detail_selection => going_back_keeps_express_and_restores_card_focus;
    reopen_detail => reopening_detail_keeps_both_choices;
    reset_after_reopening => reset_restores_both_defaults;
    headings_and_descriptions => headings_and_descriptions_match_radio_cards;
    reset_in_detail => reset_in_detail_restores_both_defaults;
);
