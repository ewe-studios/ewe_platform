//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::spec::CollectionSpec;
use crate::simulated_collection_viewports::SimulatedCollection;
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
                let mut fixture = SimulatedCollection::setup($server).await;
                CollectionSpec::new(&mut fixture).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    sorting_file_titles_keeps_notes_selected_and_one_batch_loaded,
    four_file_wheel_increments_show_two_batches,
    wheeling_further_keeps_two_file_batches,
    returning_to_row_fifty_reveals_it,
    top_reveals_the_first_row_and_keeps_row_fifty_selected,
    returning_from_the_top_reveals_row_fifty_again,
    an_unmatched_project_search_reports_no_projects,
    clear_search_empties_the_project_query,
    go_to_item_fifty_shows_the_list_item,
    an_unmatched_list_search_clears_selection_and_hides_item_fifty,
    the_shortcut_opens_the_selected_project_brief_menu,
    collapsing_documents_after_closing_the_menu_hides_the_project_brief,
);
