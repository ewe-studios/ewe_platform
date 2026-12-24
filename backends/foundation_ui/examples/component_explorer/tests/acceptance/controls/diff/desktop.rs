//! Register each Diff acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedDiff, spec::DiffSpec};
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
                let mut fixture = SimulatedDiff::<$server>::setup().await;
                DiffSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    page_title_and_description,
    opening_labels,
    opening_layout,
    opening_patch_geometry,
    navigation_icons_and_names,
    retry_patch_shows_the_old_and_new_lines_and_review,
    description_change,
    search_prompt_returns_after_clear,
    empty_search_in_each_theme,
    source_marker_colors,
    inline_review_geometry,
    next_selects_the_delay_change,
    previous_returns_to_the_attempt_count,
    navigation_wraps_at_scroll_limits,
    next_after_description_uses_the_scroll_limit,
    split_keeps_the_current_change,
    copying_selected_lines_omits_gutter_numbers,
    horizontal_scroll_and_mode_reset,
    resolve_and_reopen,
    warning_details,
    single_line_review,
    review_range,
    search_matches_only_source,
    example_menu,
    display_defaults,
    an_unchanged_file_disables_change_navigation,
    added_and_deleted_columns,
    unicode_is_lossless,
    long_lines_wrap_without_edits,
    indicators_and_tint,
    hover_follows_pointer,
    inline_emphasis,
    words_rebuilds_in_split,
    separators,
    large_file_context,
    keyboard_paging,
    pull_request_files_and_disclosure,
    metadata_only,
    missing_newline,
    conflict_choices,
    fold_edges,
    keyboard_selection,
    select_all_added_source,
);
