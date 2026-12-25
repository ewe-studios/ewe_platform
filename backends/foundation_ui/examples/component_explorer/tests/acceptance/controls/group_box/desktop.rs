//! Register each `GroupBox` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedGroupBox, spec::GroupBoxSpec};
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
                let mut fixture = SimulatedGroupBox::<$server>::setup().await;
                GroupBoxSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_group_box,
    change_product_updates,
    change_private_contributions,
    choose_dark,
    read_custom_style,
    compare_visible_headings_and_descriptions,
    inspect_initial_settings,
    turn_off_without_title_switch,
    choose_light,
    select_system_with_keyboard,
    choose_save_preferences,
    compare_privacy_labels,
);
