//! Register each `GridLayout` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedGridLayout, spec::GridLayoutSpec};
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
                let mut fixture = SimulatedGridLayout::<$server>::setup().await;
                GridLayoutSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_grid_layout,
    drag_orders_to_empty_position,
    resize_revenue,
    try_to_drag_notes,
    drop_tile_onto_occupied_space,
    enable_one_column,
    try_to_resize_inventory,
    choose_reset_layout,
    compare_visible_headings_and_descriptions,
    read_layout_positions_from_zero,
    shrink_revenue_beyond_minimum,
    enlarge_conversion_beyond_maximum,
    select_free,
    select_horizontal,
    press_right_arrow_on_orders,
    press_shift_right_arrow_on_orders,
    drag_tile_by_body,
    drag_header_into_empty_position,
    select_orders_before_moving,
);
