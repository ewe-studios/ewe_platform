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
    detail_starts_with_the_file_hidden,
    disclosure_reveals_the_child,
    pointer_selects_the_file_and_displays_its_path,
    shortcut_opens_the_file_menu_with_copy_closed,
    copy_opens_both_file_choices,
    file_menu_open_reports_the_file_and_closes,
    file_menu_rename_reports_the_file_and_closes,
    file_menu_copy_name_reports_the_file_and_closes,
    file_menu_copy_path_reports_the_file_and_closes,
    file_menu_delete_reports_the_file_and_closes,
    reset_clears_the_selection_and_the_last_command,
    preview_right_expands_the_folder,
    preview_down_moves_focus_to_the_child,
    preview_enter_selects_the_focused_file,
    preview_close_discards_the_open_copy_menu,
    preview_left_moves_focus_to_the_parent,
    preview_left_collapses_the_focused_parent,
    reopening_documents_in_detail_restores_the_preview_selection,
    detail_actions_after_preview_start_with_copy_closed,
    detail_rename_uses_the_retained_preview_selection,
    focusing_the_folder_preserves_the_file_selection,
    shortcut_targets_the_focused_folder,
    escaping_the_folder_menu_returns_focus_to_the_folder,
    rename_after_reopening_the_folder_menu_uses_the_folder,
    space_selects_the_folder_before_secondary_click,
    secondary_click_on_file_preserves_selection,
    copy_path_from_secondary_click_on_file_uses_that_row,
    space_selects_the_file_before_secondary_click,
    secondary_click_on_folder_preserves_selection,
    copy_path_from_secondary_click_on_folder_uses_that_row,
    folder_menu_offers_rename_without_open,
    folder_delete_reports_the_folder_without_selecting_it,
    dragging_away_cancels_folder_activation,
    folder_click_expands_and_selects_the_first_row,
    space_selects_the_second_row_without_renaming_it,
    enter_after_space_requests_file_rename,
    second_folder_click_collapses_and_selects_the_folder,
    enter_requests_folder_rename_without_expanding_it,
    instructions_name_enter_and_secondary_click,
    selecting_the_file_after_keyboard_expansion_displays_its_path,
    filter_without_matches_hides_the_document_root,
    select_item_with_no_roots_keeps_selection_and_result_empty,
    select_item_matches_the_path_to_a_selected_root,
    shortcut_focuses_open_for_a_file,
    down_moves_from_open_to_rename,
    down_moves_from_rename_to_copy,
    right_opens_copy_and_focuses_name,
    down_moves_from_name_to_path,
    escape_from_path_closes_only_copy_and_focuses_its_trigger,
    escape_from_copy_closes_the_parent_menu_without_a_command,
    keyboard_path_after_cancel_and_reopen_reports_the_path_and_returns_focus,
    the_tree_starts_with_no_commands,
    closing_a_menu_does_not_add_a_command,
    accepting_open_adds_one_command,
    accepting_rename_adds_one_command,
    accepting_copy_name_adds_one_command,
    accepting_copy_path_adds_one_command,
    accepting_delete_adds_one_command,
    enter_on_the_selected_file_adds_one_command,
    reset_clears_the_command_count,
    copy_path_is_visible_before_leaving_detail,
    back_restores_gallery_filter_focus_and_selection_and_closes_menus,
    reopening_detail_after_back_keeps_selection_without_transient_state,
);
