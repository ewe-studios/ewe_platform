//! Exercise one visible menu path per example.
use super::{protocol::Driver, steps::Steps};
pub(super) fn open_menu<D: Driver>(mut menu: Steps<D>) {
    menu.given_gallery();
    menu.when_open();
    menu.then_sections();
}
pub(super) fn open_edit<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_edit();
    menu.then_edit_rows();
}
pub(super) fn copy<D: Driver>(mut menu: Steps<D>) {
    menu.given_edit();
    menu.when_copy();
    menu.then_copied();
}
pub(super) fn cut<D: Driver>(mut menu: Steps<D>) {
    menu.given_edit();
    menu.when_cut();
    menu.then_cut();
}
pub(super) fn paste<D: Driver>(mut menu: Steps<D>) {
    menu.given_edit();
    menu.when_paste();
    menu.then_pasted();
}
pub(super) fn handle_click<D: Driver>(mut menu: Steps<D>) {
    menu.given_edit();
    menu.when_handle();
    menu.then_handled();
}
pub(super) fn custom_subtitle<D: Driver>(mut menu: Steps<D>) {
    menu.given_edit();
    menu.when_custom();
    menu.then_custom();
}
pub(super) fn disabled<D: Driver>(mut menu: Steps<D>) {
    menu.given_renamed_edit();
    menu.when_disabled();
    menu.then_unchanged();
}
pub(super) fn link_destinations<D: Driver>(mut menu: Steps<D>) {
    menu.given_links();
    menu.when_inspect_links();
    menu.then_destinations();
}
pub(super) fn destructive_order<D: Driver>(mut menu: Steps<D>) {
    menu.given_destructive();
    menu.when_read();
    menu.then_actions();
}
pub(super) fn first_region<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_first();
    menu.then_context();
}
pub(super) fn open_settings<D: Driver>(mut menu: Steps<D>) {
    menu.given_context();
    menu.when_settings();
    menu.then_settings();
}
pub(super) fn open_more<D: Driver>(mut menu: Steps<D>) {
    menu.given_settings();
    menu.when_more();
    menu.then_more();
}
pub(super) fn open_even_more<D: Driver>(mut menu: Steps<D>) {
    menu.given_more();
    menu.when_deeper();
    menu.then_deeper();
}
pub(super) fn open_deepest<D: Driver>(mut menu: Steps<D>) {
    menu.given_even_more();
    menu.when_deepest();
    menu.then_leaves();
}
pub(super) fn choose_leaf<D: Driver>(mut menu: Steps<D>) {
    menu.given_deepest();
    menu.when_leaf();
    menu.then_leaf();
}
pub(super) fn second_region<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_second();
    menu.then_short_context();
}
pub(super) fn open_long<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_long();
    menu.then_long();
}
pub(super) fn open_short<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_short();
    menu.then_compact();
}
pub(super) fn headings<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_read();
    menu.then_titles();
}
pub(super) fn third_region<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_third();
    menu.then_short_context();
}
pub(super) fn first_about<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_first();
    menu.then_internal();
}
pub(super) fn enable_checks<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_enable();
    menu.then_left();
}
pub(super) fn move_checks<D: Driver>(mut menu: Steps<D>) {
    menu.given_left();
    menu.when_move();
    menu.then_right();
}
pub(super) fn clear_checks<D: Driver>(mut menu: Steps<D>) {
    menu.given_right();
    menu.when_clear();
    menu.then_none();
}
pub(super) fn disabled_delete<D: Driver>(mut menu: Steps<D>) {
    menu.given_renamed_destructive();
    menu.when_permanent();
    menu.then_unchanged();
}
pub(super) fn last_branch<D: Driver>(mut menu: Steps<D>) {
    menu.given_long();
    menu.when_last();
    menu.then_last();
}
pub(super) fn read_short<D: Driver>(mut menu: Steps<D>) {
    menu.given_short();
    menu.when_read();
    menu.then_five();
}
pub(super) fn rename<D: Driver>(mut menu: Steps<D>) {
    menu.given_destructive();
    menu.when_rename();
    menu.then_renamed();
}
pub(super) fn rename_action<D: Driver>(mut menu: Steps<D>) {
    menu.given_destructive();
    menu.when_rename();
    menu.then_renamed();
}
pub(super) fn shortcut<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_search_all();
    menu.then_search();
}
pub(super) fn exact_title<D: Driver>(mut menu: Steps<D>) {
    menu.given_matches();
    menu.when_choose_title();
    menu.then_exact();
}
pub(super) fn shared_check<D: Driver>(mut menu: Steps<D>) {
    menu.given_page();
    menu.when_cross();
    menu.then_shared();
}
pub(super) fn custom_check<D: Driver>(mut menu: Steps<D>) {
    menu.given_left();
    menu.when_custom_check();
    menu.then_right();
}
pub(super) fn clear_shortcut<D: Driver>(mut menu: Steps<D>) {
    menu.given_right();
    menu.when_shortcut();
    menu.then_trigger_keeps_focus();
    menu.when_edit();
    menu.then_none();
}
pub(super) fn last_duplicate<D: Driver>(mut menu: Steps<D>) {
    menu.given_scrolled();
    menu.when_duplicate();
    menu.then_duplicate();
}
