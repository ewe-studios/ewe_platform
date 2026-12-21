//! Register the shared scenarios on both simulated desktop delivery paths.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::drivers::desktop::SimulatedSwitch, spec::SwitchSpec};

macro_rules! register_case {
    ($server:literal, $name:ident, $scenario:ident $(, $index:literal)?) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedSwitch::<$server>::setup().await;
                SwitchSpec::new(fixture.driver()).$scenario($($index)?).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($name:ident => $scenario:ident $(($index:literal))?),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!(false, $name, $scenario $(, $index)?);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!(true, $name, $scenario $(, $index)?);)+
        }
    };
}

register_delivery_modes!(
    click_product_updates => clicking_an_enabled_setting_changes_only_that_setting(0),
    click_security_alerts => clicking_an_enabled_setting_changes_only_that_setting(1),
    click_transcribe => clicking_an_enabled_setting_changes_only_that_setting(2),
    click_success => clicking_an_enabled_setting_changes_only_that_setting(3),
    click_destructive => clicking_an_enabled_setting_changes_only_that_setting(4),
    space_on_product_updates => space_restores_the_setting_and_keeps_focus(0),
    space_on_security_alerts => space_restores_the_setting_and_keeps_focus(1),
    space_on_transcribe => space_restores_the_setting_and_keeps_focus(2),
    space_on_success => space_restores_the_setting_and_keeps_focus(3),
    space_on_destructive => space_restores_the_setting_and_keeps_focus(4),
    click_locked_download => clicking_a_locked_setting_leaves_it_unchanged(0),
    click_locked_preference => clicking_a_locked_setting_leaves_it_unchanged(1),
    click_locked_airplane => clicking_a_locked_setting_leaves_it_unchanged(2),
    click_disabled => clicking_a_locked_setting_leaves_it_unchanged(3),
    click_locked_weekly_summary => clicking_a_locked_setting_leaves_it_unchanged(4),
    click_locked_updates => clicking_a_locked_setting_leaves_it_unchanged(5),
    keyboard_on_locked_download => a_locked_setting_rejects_keyboard_activation(0),
    keyboard_on_locked_preference => a_locked_setting_rejects_keyboard_activation(1),
    keyboard_on_locked_airplane => a_locked_setting_rejects_keyboard_activation(2),
    keyboard_on_disabled => a_locked_setting_rejects_keyboard_activation(3),
    keyboard_on_locked_weekly_summary => a_locked_setting_rejects_keyboard_activation(4),
    keyboard_on_locked_updates => a_locked_setting_rejects_keyboard_activation(5),
    choose_small => choosing_a_size_preserves_the_setting(0),
    choose_extra_small => choosing_a_size_preserves_the_setting(1),
    choose_large => choosing_a_size_preserves_the_setting(2),
    choose_medium => choosing_a_size_preserves_the_setting(3),
    space_turns_on_the_preview => space_turns_on_the_preview,
    opening_detail_shows_the_preview_change => opening_detail_shows_the_preview_change,
    returning_keeps_the_preview_and_restores_card_focus => returning_keeps_the_preview_and_restores_card_focus,
    reopening_keeps_the_size_and_change_count => reopening_keeps_the_size_and_change_count,
    reset_restores_the_default_values_and_size => reset_restores_the_default_values_and_size,
);
