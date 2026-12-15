//! Register each gallery scenario with a fresh simulated desktop.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::spec::GalleryDetailSpec;
use crate::simulated_gallery_detail::SimulatedGalleryDetail;

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedGalleryDetail::setup($server).await;
                GalleryDetailSpec::new(&mut fixture).$scenario().await;
            });
        }
    };
}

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

register_delivery_modes!(
    searching_the_catalog_for_calendar_hides_button,
    opening_filtered_calendar_shows_detail_and_focuses_back,
    searching_the_detail_rail_for_button_hides_calendar,
    choosing_button_keeps_the_rail_query_and_focuses_the_selection,
    back_from_button_restores_the_filtered_catalog_and_calendar_focus,
    back_accepts_enter_after_scrolling_the_compact_example,
    narrowing_input_hides_the_rail_search,
    the_narrow_input_rail_search_rejects_focus,
    the_narrow_input_row_rejects_focus_and_leaves_back_focused,
    widening_restores_the_rail_and_keeps_input_selected,
    back_from_widened_input_returns_focus_to_its_catalog_link,
    stories_after_returning_from_input_shows_the_language_group,
);
