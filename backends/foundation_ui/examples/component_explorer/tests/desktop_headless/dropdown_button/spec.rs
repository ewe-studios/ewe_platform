//! Exercise the agreed examples in feature order.
use super::{protocol::SplitButtons, steps::Steps};
pub(super) fn open_dropdown_button<D: SplitButtons>(mut story: Steps<D>) {
    story.given_gallery();
    story.when_open_dropdown_button();
    story.then_default_gallery();
}
pub(super) fn export_view<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_export();
    story.then_current_view_exported();
}
pub(super) fn export_all<D: SplitButtons>(mut story: Steps<D>) {
    story.given_export_commands();
    story.when_export_rows();
    story.then_csv_exported();
}
pub(super) fn download_report<D: SplitButtons>(mut story: Steps<D>) {
    story.given_export_commands();
    story.when_download_report();
    story.then_pdf_exported();
}
pub(super) fn save_document<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_save();
    story.then_document_saved();
}
pub(super) fn save_new<D: SplitButtons>(mut story: Steps<D>) {
    story.given_save_commands();
    story.when_save_as_file();
    story.then_new_file_saved();
}
pub(super) fn save_template<D: SplitButtons>(mut story: Steps<D>) {
    story.given_save_commands();
    story.when_save_template();
    story.then_template_saved();
}
pub(super) fn open_latest<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_open_latest();
    story.then_latest_opened();
}
pub(super) fn open_report<D: SplitButtons>(mut story: Steps<D>) {
    story.given_recent_files();
    story.when_open_report();
    story.then_report_opened();
}
pub(super) fn open_watchlist<D: SplitButtons>(mut story: Steps<D>) {
    story.given_recent_files();
    story.when_open_watchlist();
    story.then_watchlist_opened();
}
pub(super) fn disabled_export<D: SplitButtons>(mut story: Steps<D>) {
    story.given_disabled_buttons();
    story.when_export_arrow();
    story.then_disabled_export_unchanged();
}
pub(super) fn loading_save<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_loading();
    story.then_only_save_busy();
}
pub(super) fn default_options<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_options();
    story.then_only_shadow_checked();
}
pub(super) fn disable_shadow<D: SplitButtons>(mut story: Steps<D>) {
    story.given_saved_document();
    story.when_turn_shadow_off();
    story.then_shadow_change_keeps_faces();
}
pub(super) fn shadow_disabled<D: SplitButtons>(mut story: Steps<D>) {
    story.given_shadow_off();
    story.when_options();
    story.then_shadow_clear();
}
pub(super) fn shadow_restored<D: SplitButtons>(mut story: Steps<D>) {
    story.given_shadow_restored();
    story.when_options();
    story.then_shadow_restored();
}
pub(super) fn page_descriptions<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_read_page();
    story.then_descriptions();
}
pub(super) fn split_faces<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_read_page();
    story.then_three_treatments();
}
pub(super) fn loading_menu<D: SplitButtons>(mut story: Steps<D>) {
    story.given_save_loading();
    story.when_save_arrow();
    story.then_save_commands();
}
pub(super) fn save_tooltip<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_hover_save();
    story.then_save_tip();
}
pub(super) fn export_menu<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_export_arrow();
    story.then_export_commands();
}
pub(super) fn cancel_recent<D: SplitButtons>(mut story: Steps<D>) {
    story.given_recent_files();
    story.when_cancel();
    story.then_recent_closed();
}
pub(super) fn large_size<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_large();
    story.then_wider_controls();
}
pub(super) fn selected_faces<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_selected();
    story.then_selected_controls();
}
pub(super) fn compact_faces<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_compact();
    story.then_compact_controls();
}
pub(super) fn disabled_save<D: SplitButtons>(mut story: Steps<D>) {
    story.given_disabled_buttons();
    story.when_try_disabled_controls();
    story.then_all_disabled();
}
pub(super) fn dismiss_export<D: SplitButtons>(mut story: Steps<D>) {
    story.given_export_commands();
    story.when_cancel();
    story.then_export_closed();
}
pub(super) fn alternate_export<D: SplitButtons>(mut story: Steps<D>) {
    story.given_export_commands();
    story.when_download_report();
    story.then_pdf_with_original_label();
}
pub(super) fn matching_entry<D: SplitButtons>(mut story: Steps<D>) {
    story.given_button_results();
    story.when_choose_matching_entry();
    story.then_selected_gallery_entry();
}
pub(super) fn only_export_arrow<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_export_arrow();
    story.then_export_commands();
}
pub(super) fn keyboard_focus<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_focus_arrow();
    story.then_distinct_arrow();
}
pub(super) fn enter_export<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_enter_export();
    story.then_current_view_exported();
}
pub(super) fn enter_report<D: SplitButtons>(mut story: Steps<D>) {
    story.given_export_commands();
    story.when_enter_report();
    story.then_pdf_with_original_label();
}
pub(super) fn recent_hover<D: SplitButtons>(mut story: Steps<D>) {
    story.given_split_buttons();
    story.when_hover_each_half();
    story.then_shared_ghost();
}
pub(super) fn selected_escape<D: SplitButtons>(mut story: Steps<D>) {
    story.given_selected_export_menu();
    story.when_cancel();
    story.then_selected_focus_returns();
}
