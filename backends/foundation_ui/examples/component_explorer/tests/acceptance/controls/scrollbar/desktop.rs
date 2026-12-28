//! Register each `Scrollbar` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedScrollbar, spec::ScrollbarSpec};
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
                let mut fixture = SimulatedScrollbar::<$server>::setup().await;
                ScrollbarSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_scrollbar,
    open_dataset_and_placement_menus,
    scroll_wide_last_row,
    scroll_stress_bottom,
    scroll_standard_bottom,
    select_short,
    change_placement_top_left,
    change_placement_top_right,
    change_placement_bottom_left,
    change_placement_bottom_right,
    headings_and_thumb_axis_isolation,
    compare_horizontal_travel,
);
