//! Register each Resizable acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedResizable, spec::ResizableSpec};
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
                let mut fixture = SimulatedResizable::<$server>::setup().await;
                ResizableSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_resizable,
    drag_nested_left_past_minimum,
    drag_nested_left_beyond_maximum,
    drag_nested_bottom_toward_bottom,
    drag_nested_bottom_past_printed_limit,
    widen_growing_left_2,
    choose_hide_left_fixed,
    choose_show_left_fixed,
    choose_compact_left,
    choose_reset_left,
    choose_compact_right,
    choose_reset_right,
    compare_visible_headings_and_descriptions,
    compare_nested_rows,
    reach_upper_limit_of_left_2,
    reach_lower_limit_of_left_2,
    switch_to_growing_side_panes,
    hide_growing_left_pane,
    restore_growing_left_pane,
    read_programmatic_controls,
    stop_shrinking_fixed_right_pane,
);
