//! Declare all 17 Story 24 (Toolbar) scenarios, Kit sidebar scenario, and all 4 Story 25 (`ToolbarGroup`) scenarios.

use super::protocol::{Arrow, ToolbarDriver};
use super::steps::Steps;

// ---- Story 24: 17 gallery scenarios in scenario order ----

pub(super) fn open_toolbar<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_component_gallery_open();
    steps.when_open_toolbar();
    steps.then_default_and_mixed_rows_match_kit();
}

pub(super) fn move_right_with_the_keyboard<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_new_has_focus();
    steps.when_move_arrow_across_row(Arrow::Right);
    steps.then_right_arrows_visited_all_controls_without_activation();
}

pub(super) fn move_left_with_the_keyboard<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_new_has_focus();
    steps.when_move_arrow_across_row(Arrow::Left);
    steps.then_left_arrows_visited_all_controls_without_activation();
}

pub(super) fn choose_bold<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_formatting_controls_are_clear();
    steps.when_toggle("toolbar-bold");
    steps.then_only_bold_is_pressed_and_font_stays_inter();
}

pub(super) fn choose_georgia<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_font_menu_is_open();
    steps.when_choose_font("toolbar-font-georgia");
    steps.then_georgia_replaces_inter_and_menu_closes();
}

pub(super) fn choose_hong_kong<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_market_selector_is_open();
    steps.when_choose_market("toolbar-market-hk");
    steps.then_market_is_hong_kong_and_other_controls_stay_unchanged();
}

pub(super) fn search_for_fill<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_order_search_is_open();
    steps.when_search_order_status("fill");
    steps.then_order_search_shows_only_filled();
}

pub(super) fn confirm_filled<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_filtered_order_option_is_active();
    steps.when_confirm_with_enter();
    steps.then_filled_confirmed_and_market_unchanged();
}

pub(super) fn choose_xsmall<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_medium_with_populated_values();
    steps.when_choose_xsmall_and_follow_up_sizes();
    steps.then_xsmall_shrinks_rows_and_preserves_values_with_follow_ups();
}

pub(super) fn try_to_open_market<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_disabled_with_populated_values();
    steps.when_try_disabled_interactions_and_re_enable();
    steps.then_disabled_rejects_all_changes_and_re_enable_restores_market();
}

pub(super) fn compare_the_visible_headings_and_descriptions<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_toolbar_open();
    steps.when_read_page();
    steps.then_headings_and_descriptions_match_kit();
}

pub(super) fn read_the_default_selections<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_toolbar_open();
    steps.when_read_page();
    steps.then_default_selections_match_kit();
}

pub(super) fn clear_bold<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_toolbar_open();
    steps.when_toggle("toolbar-bold");
    steps.then_all_formatting_toggles_are_clear();
}

pub(super) fn toggle_italic<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_toolbar_open();
    steps.when_toggle("toolbar-italic");
    steps.then_bold_and_italic_pressed_underline_clear();
}

pub(super) fn toggle_underline<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_bold_and_italic_are_pressed();
    steps.when_toggle("toolbar-underline");
    steps.then_all_three_pressed_and_font_unchanged();
}

pub(super) fn read_the_market_choices<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_toolbar_open();
    steps.when_open_market();
    steps.then_market_choices_appear_in_order();
}

pub(super) fn keep_the_toolbar_query_separate<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_hong_kong_and_filled_selected();
    steps.when_type_toolbar_search("AAPL");
    steps.then_search_aapl_stays_separate_from_pickers();
}

// ---- Story 24 Kit sidebar reference ----

pub(super) fn choose_toolbar_among_matching_titles<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_sidebar_search_contains("bar");
    steps.when_choose_toolbar_from_sidebar();
    steps.then_exact_toolbar_title_is_open_with_bar_filter();
}

// ---- Story 25: 4 ToolbarGroup scenarios ----

pub(super) fn group_activate_italic<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_formatting_controls_are_clear();
    steps.when_toggle("toolbar-italic");
    steps.then_italic_pressed_and_bold_stays_clear();
}

pub(super) fn group_inspect_boundaries<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_toolbar_open();
    steps.when_inspect_group_boundaries_across_themes_and_widths();
    steps.then_document_contains_new_and_save_with_visible_gap_before_history();
}

pub(super) fn group_clear_bold_while_italic_is_pressed<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_bold_and_italic_are_pressed();
    steps.when_toggle("toolbar-bold");
    steps.then_italic_remains_pressed_after_clearing_bold();
}

pub(super) fn group_keep_independent_formatting_choices<D: ToolbarDriver>(mut steps: Steps<D>) {
    steps.given_bold_active_and_georgia_selected();
    steps.when_toggle("toolbar-underline");
    steps.then_bold_and_underline_active_italic_clear_font_georgia();
}
