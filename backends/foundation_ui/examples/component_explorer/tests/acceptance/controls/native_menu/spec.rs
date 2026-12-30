//! Declare all 12 Story 23 (`NativeMenu`) scenarios and the Kit sidebar reference scenario.

use super::protocol::NativeMenuDriver;
use super::steps::Steps;

pub(super) fn open_native_menu<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_component_gallery_open();
    steps.when_open_native_menu();
    steps.then_closed_gallery_layout_matches_kit();
    steps.when_left_click("nm-builder-trigger");
    steps.then_menu_stays_closed_and_panel_visible();
    steps.when_left_click("nm-items-trigger");
    steps.then_menu_stays_closed_and_panel_visible();
}

pub(super) fn right_click_builder<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_native_menu_open();
    steps.when_right_click("nm-builder-trigger");
    steps.then_builder_menu_matches_kit_with_word_wrap_checked();
}

pub(super) fn choose_word_wrap<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_builder_menu_open();
    steps.when_choose_word_wrap_and_reopen_builder();
    steps.then_word_wrap_cleared_without_report();
}

pub(super) fn open_more<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_open_recent_expanded();
    steps.when_hover("nm-item-more");
    steps.then_more_contains_project_c_and_d();
}

pub(super) fn open_edit<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_native_menu_open();
    steps.when_open_edit_expand_share_and_choose_email();
    steps.then_edit_menu_share_and_email_close_without_report();
}

pub(super) fn choose_open_menu<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_native_menu_open();
    steps.when_open_menu_dismiss_and_inspect_builder();
    steps.then_dropdown_opens_dismisses_and_preserves_word_wrap();
}

pub(super) fn read_descriptions<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_native_menu_open();
    steps.when_read_page();
    steps.then_headings_and_descriptions_match_kit();
}

pub(super) fn clear_in_builder<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_builder_menu_open();
    steps.when_clear_in_builder_and_inspect_dropdown();
    steps.then_dropdown_shows_word_wrap_clear();
}

pub(super) fn enable_in_dropdown<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_dropdown_menu_open_with_word_wrap_clear();
    steps.when_enable_in_dropdown_and_inspect_builder();
    steps.then_builder_shows_word_wrap_checked();
}

pub(super) fn inspect_open_recent<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_builder_menu_open();
    steps.when_hover("nm-item-open-recent");
    steps.then_open_recent_shows_projects_and_more();
}

pub(super) fn open_github_once<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_dropdown_menu_open();
    steps.when_choose_github();
    steps.then_github_closes_and_requests_link_once();
}

pub(super) fn reject_disabled_item<D: NativeMenuDriver>(mut steps: Steps<D>) {
    steps.given_builder_menu_open();
    steps.when_reject_disabled_from_keyboard_then_pointer();
    steps.then_disabled_item_rejected_from_keyboard_and_pointer();
}

pub(super) fn choose_native_menu_among_matching_titles<D: NativeMenuDriver>(
    mut steps: Steps<D>,
) {
    steps.given_sidebar_search_contains("menu");
    steps.when_choose_native_menu_from_sidebar();
    steps.then_exact_native_menu_title_is_open();
}
