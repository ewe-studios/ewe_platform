//! Register each Dock acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedDock, spec::DockSpec};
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
                let mut fixture = SimulatedDock::<$server>::setup().await;
                DockSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_dock,
    choose_search,
    choose_problems,
    drag_explorer_into_editor_center,
    drop_tab_at_edge,
    drag_center_divider,
    collapse_side_dock,
    choose_restore_layout,
    try_to_move_tab_when_locked,
    read_layout_choices,
    compare_visible_headings_and_descriptions,
    compare_initial_panel_dimensions,
    read_all_seven_tab_bodies,
    check_dock_options,
    save_layout,
    enable_tab_close_buttons,
    disable_collapsed_bottom_tab_bar,
    disable_split_divider_lines,
    disable_dock_toggle_buttons,
);
