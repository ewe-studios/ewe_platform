//! Register each `VirtualList` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedVirtualList, spec::VirtualListSpec};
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
                let mut fixture = SimulatedVirtualList::<$server>::setup().await;
                VirtualListSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_virtual_list,
    choose_row_50,
    choose_center_25,
    choose_bottom,
    choose_top,
    scroll_wide_bottom_right,
    choose_bottom_in_stress,
    read_short_grid,
    choose_vertical_axis,
    choose_horizontal_axis,
    choose_both_axis,
    headings,
    scroll_across_first_row,
    return_to_standard,
    scroll_across_last_row,
    measure_data_cells,
    visible_range_format,
);
