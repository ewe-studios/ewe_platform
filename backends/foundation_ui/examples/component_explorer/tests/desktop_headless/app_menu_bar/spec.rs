//! Acceptance scenarios for Story 20 (`AppMenuBar`).

use super::{protocol::Driver, steps::Steps};

pub(super) fn escape_dismisses_edit_without_action<D: Driver>(mut bar: Steps<D>) {
    bar.given_edit_open_from_components_tab();
    bar.when_press_escape();
    bar.then_edit_closed_focus_restored_and_no_action_ran();
}

pub(super) fn move_right_switches_open_menu_without_action<D: Driver>(mut bar: Steps<D>) {
    bar.given_application_menu_open();
    bar.when_move_right();
    bar.then_edit_open_and_application_closed_without_action();
}

pub(super) fn appearance_change_preserves_selected_language<D: Driver>(mut bar: Steps<D>) {
    bar.given_french_selected();
    bar.when_select_dark_appearance();
    bar.then_dark_and_french_checked_in_both_menus();
}

pub(super) fn open_from_application_menu_displays_components<D: Driver>(mut bar: Steps<D>) {
    bar.given_stories_page();
    bar.when_choose_open_from_application_menu();
    bar.then_components_displayed_with_one_open_action_and_no_external_link();
}

pub(super) fn open_website_from_help_menu_displays_components<D: Driver>(mut bar: Steps<D>) {
    bar.given_stories_page();
    bar.when_choose_open_website_from_help_menu();
    bar.then_components_displayed_with_one_open_action_and_no_external_link();
}

pub(super) fn primary_open_shortcut_displays_components<D: Driver>(mut bar: Steps<D>) {
    bar.given_stories_page();
    bar.when_press_primary_open_shortcut();
    bar.then_components_displayed_with_one_open_action_and_no_external_link();
}

pub(super) fn menu_groups_and_disabled_documentation<D: Driver>(mut bar: Steps<D>) {
    bar.given_explorer();
    bar.then_structure_and_disabled_documentation_match_kit();
}

pub(super) fn styled_active_edit_and_idle_application<D: Driver>(mut bar: Steps<D>) {
    bar.given_explorer();
    bar.then_edit_active_and_application_idle_across_themes_and_widths();
}
