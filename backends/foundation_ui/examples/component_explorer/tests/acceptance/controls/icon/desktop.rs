//! Register each `Icon` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedIcon, spec::IconSpec};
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
                let mut fixture = SimulatedIcon::<$server>::setup().await;
                IconSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_icon,
    reject_legacy_icon_controls,
    inspect_search_button_lens,
    choose_search,
    choose_search_in_the_menu,
    compare_clone_and_entity,
    compare_the_sizes_and_colors,
    read_the_six_section_headings,
    read_the_samples_from_left_to_right,
    try_to_activate_searching,
    open_actions,
    press_escape_in_actions,
    read_the_symbols_in_order,
    compare_the_two_corner_symbols,
    read_the_three_compact_controls,
    read_custom_size,
    compare_visible_headings_and_descriptions,
    press_enter_on_the_menu_action,
    activate_samples_without_new_report,
);
