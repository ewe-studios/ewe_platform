//! Register each comparison with a fresh simulated desktop fixture.

use super::{infra::SimulatedEditorDiff, spec::EditorDiffSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_case {
    ($scenario:ident, $server:literal, $width:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedEditorDiff::setup($server, $width).await;
                EditorDiffSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

macro_rules! register_scenarios {
    ($($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            mod wide {
                use super::super::*;
                $(register_case!($scenario, false, 1320.);)+
            }

            mod narrow {
                use super::super::*;
                $(register_case!($scenario, false, 640.);)+
            }
        }

        mod desktop_in_process_server {
            mod wide {
                use super::super::*;
                $(register_case!($scenario, true, 1320.);)+
            }

            mod narrow {
                use super::super::*;
                $(register_case!($scenario, true, 640.);)+
            }
        }
    };
}

register_scenarios!(
    checking_the_four_pairs_of_row_fills,
    checking_gutter_assets_without_source_text,
    scrolling_original_preserves_the_modified_schedule_edge,
    reading_the_editor_diff_page,
    comparing_all_64_lines_and_four_change_markers,
    reading_options_before_and_after_changes,
    mirroring_icons_uses_the_text_edge_for_order,
    dragging_original_aligns_rows_before_release,
    dragging_modified_returns_to_line_one,
    scrolling_modified_stops_at_line_64,
    copying_progress_from_original,
    rejecting_cut_in_original,
    rejecting_delete_in_original,
    rejecting_paste_in_original,
    copying_progress_from_modified,
    rejecting_cut_in_modified,
    rejecting_delete_in_modified,
    rejecting_paste_in_modified,
    copying_long_source_after_horizontal_scroll,
    placing_both_gutters_on_the_left_preserves_source_rows,
    centering_the_gutters_preserves_source_rows,
    placing_icons_before_numbers_updates_both_panes,
    editing_original_leaves_both_revisions_intact,
    editing_modified_leaves_both_revisions_intact,
    scrolling_down_moves_both_sources_under_fixed_headings,
    scrolling_up_returns_both_sources_to_the_start,
);
