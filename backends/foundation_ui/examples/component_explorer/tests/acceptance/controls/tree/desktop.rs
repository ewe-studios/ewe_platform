//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedTree, spec::TreeSpec};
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
                let mut fixture = SimulatedTree::<$server>::setup().await;
                TreeSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_tree,
    expand_crates,
    expand_src,
    select_tree_rs,
    press_enter_renames_selected_file,
    read_context_actions,
    open_copy_submenu,
    choose_copy_name,
    choose_copy_path,
    collapse_that_folder,
    press_escape_closes_menu,
    read_folder_actions,
    choose_delete_on_sample,
    select_the_only_browser_root,
    distinguish_display_parent_from_file_path,
    selecting_ui_reports_component_path,
    expand_story_reveals_tree_story_and_gallery,
    keyboard_navigation_expands_moves_and_collapses,
    keyboard_menu_navigation_reaches_copy_path_and_escapes,
    secondary_click_preserves_selection_and_targets_clicked_folder,
    back_restores_gallery_filter_and_closes_menus,
);
