//! Register each `List` acceptance scenario in both desktop delivery modes.

use super::{
    infra::SimulatedList,
    protocol::ListFixture,
    spec::ListSpec,
};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_delivery_modes {
    ($($scenario:ident => $fixture:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!($scenario, $fixture, false);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!($scenario, $fixture, true);)+
        }
    };
}

macro_rules! register_case {
    ($scenario:ident, $fixture:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedList::<$server>::setup(ListFixture::$fixture).await;
                ListSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_list_kit_light => KitDefault,
    five_company_sections_and_zero_change => FiveCompany,
    flat_zero_change => ZeroChange,
    open_menus => FiveCompany,
    search_trim_empty_and_toggle => FiveCompany,
    search_two_veums_and_preserve_query => TwoVeums,
    go_to_harbor_labs_selected_top_bottom => JumpSet,
    keyboard_selection_and_right_click => FiveCompany,
    loading_skeletons_and_initial_refresh => FiveCompany,
    lazy_load_threshold => LazyThreshold,
    lazy_load_group_filter => LazyGroupFilter,
    lazy_load_stop_cap => LazyCap,
    drag_reorder_and_cancel => FiveCompany,
);
