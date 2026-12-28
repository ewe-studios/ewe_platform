use super::{protocol::Commands, steps::Steps};
pub(super) fn open_command<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_gallery();
    gallery.when_open_command();
    gallery.then_six_sections_appear();
    gallery.then_idle_editor();
}
pub(super) fn suggestions<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_inline();
    gallery.when_read_palette();
    gallery.then_suggestions_are_visible();
}
pub(super) fn smile<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_inline();
    gallery.when_search("smile");
    gallery.then_emoji_is_selected();
    gallery.then_typed_editor();
}
pub(super) fn confirm_smile<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_smile_matches();
    gallery.when_confirm();
    gallery.then_second_result();
}
pub(super) fn open_menu<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_detail();
    gallery.when_open_menu();
    gallery.then_dialog_focused();
    gallery.then_open_editor();
    gallery.when_dismiss();
    gallery.then_dialog_dismissed();
    gallery.when_open_menu();
    gallery.then_open_editor();
}
pub(super) fn calculator<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_menu();
    gallery.when_search("Calculator");
    gallery.then_calculator_only();
}
pub(super) fn confirm_menu<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_menu();
    gallery.when_confirm();
    gallery.then_calendar_closes_menu();
}
pub(super) fn dismiss_menu<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_previous_confirmation();
    gallery.when_dismiss_menu();
    gallery.then_confirmation_survives();
}
pub(super) fn next_action<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_quick_with_confirmation();
    gallery.when_down();
    gallery.then_duplicate_is_current();
}
pub(super) fn replace_result<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_duplicate_selected();
    gallery.when_confirm();
    gallery.then_second_result();
}
pub(super) fn reach_globe<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_scrollable();
    gallery.when_move_to_end();
    gallery.then_globe_stays_visible();
}
pub(super) fn variable_rows<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_custom_rows();
    gallery.when_down();
    gallery.then_two_intrinsic_heights();
}
pub(super) fn tesla<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("tesla");
    gallery.then_tesla_quote();
}
pub(super) fn hk<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("hk");
    gallery.then_hong_kong();
}
pub(super) fn no_match<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("zzz");
    gallery.when_confirm();
    gallery.then_empty_search();
}
pub(super) fn headings<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_detail();
    gallery.when_read_palette();
    gallery.then_descriptions_match();
}
pub(super) fn disabled_enter<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_disabled_match();
    gallery.when_confirm();
    gallery.then_disabled_retains_result();
}
pub(super) fn checked_command<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_inline();
    gallery.when_read_palette();
    gallery.then_emoji_checked();
}
pub(super) fn quick_entries<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_quick();
    gallery.when_read_palette();
    gallery.then_three_actions();
    gallery.when_confirm();
    gallery.then_first_result();
}
pub(super) fn scroll_groups<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_scrollable();
    gallery.when_read_palette();
    gallery.then_four_groups();
}
pub(super) fn popular<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_read_palette();
    gallery.then_popular_quotes();
}
pub(super) fn confirm_tesla<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_tesla_selected();
    gallery.when_confirm();
    gallery.then_tesla_closes();
    gallery.when_open_stocks();
    gallery.then_popular_quotes();
}
pub(super) fn popular_amounts<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_read_palette();
    gallery.then_popular_quotes();
    gallery.when_reopening_in_dark();
    gallery.then_dark_quotes();
}
pub(super) fn empty_menu_query<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_menu();
    gallery.when_read_palette();
    gallery.then_empty_menu();
}
pub(super) fn moutai_code<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("600519.sh");
    gallery.then_moutai_quote();
}
pub(super) fn moutai_company<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("kweichow moutai co., ltd.");
    gallery.then_moutai_quote();
}
pub(super) fn wuliangye_code<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("000858.sz");
    gallery.then_wuliangye_quote();
}
pub(super) fn wuliangye_company<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("wuliangye yibin co., ltd.");
    gallery.then_wuliangye_quote();
}
pub(super) fn shared_suffix<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("co., ltd.");
    gallery.then_two_mainland_quotes();
}
pub(super) fn confirm_calendar<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_inline();
    gallery.when_confirm();
    gallery.then_first_result();
}
pub(super) fn cancel_lookup<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_start_lookup();
    gallery.then_loading();
    gallery.when_clear_query();
    gallery.then_popular_quotes();
    gallery.when_let_time_pass();
    gallery.then_popular_quotes();
}
pub(super) fn hong_kong_suffix<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup(".hk");
    gallery.then_hong_kong();
}
pub(super) fn company_by_name<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("tesla");
    gallery.then_selected_tesla();
}
pub(super) fn confirm_sole_result<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_tesla_selected();
    gallery.when_confirm();
    gallery.then_tesla_closes();
}
pub(super) fn stock_down<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stock_trigger();
    gallery.when_down();
    gallery.then_stock_focus();
}
pub(super) fn stock_empty<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_lookup("zzz");
    gallery.then_empty_search();
}
pub(super) fn stock_escape<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_empty_stocks();
    gallery.when_dismiss();
    gallery.then_trigger_focus();
}
pub(super) fn stock_height<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_read_palette();
    gallery.then_popular_quotes();
    gallery.when_start_lookup();
    gallery.then_loading();
    gallery.when_clear_query();
    gallery.then_popular_quotes();
    gallery.when_lookup("zzz");
    gallery.then_empty_search();
}
use super::protocol::Shortcut;
pub(super) fn settings_shortcuts<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_inline();
    gallery.when_shortcut(Shortcut::Profile);
    gallery.then_section_one_row_zero();
    gallery.when_shortcut(Shortcut::Billing);
    gallery.then_section_one_row_one();
    gallery.when_shortcut(Shortcut::Settings);
    gallery.then_section_one_row_two();
}
pub(super) fn navigation_shortcuts<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_scrollable();
    gallery.when_shortcut(Shortcut::Home);
    gallery.then_first_result();
    gallery.when_shortcut(Shortcut::Inbox);
    gallery.then_second_result();
    gallery.when_shortcut(Shortcut::Documents);
    gallery.then_documents();
    gallery.when_shortcut(Shortcut::Folders);
    gallery.then_folders();
}
pub(super) fn action_shortcuts<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_scrollable();
    gallery.when_shortcut(Shortcut::NewFile);
    gallery.then_section_one_row_zero();
    gallery.when_shortcut(Shortcut::Copy);
    gallery.then_section_one_row_one();
}
pub(super) fn erase_query<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_scrollable();
    gallery.when_search("ho");
    gallery.when_backspace();
    gallery.then_query_shortens();
}
pub(super) fn delete_action<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_scrollable();
    gallery.when_backspace();
    gallery.then_section_one_row_two();
}
pub(super) fn cancel_focused<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_dialog_after_calendar();
    gallery.when_focus_moves_to_a_result();
    gallery.then_calendar_focused();
    gallery.when_dismiss();
    gallery.then_confirmation_survives();
}
pub(super) fn close_pending<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks_after_calendar();
    gallery.when_start_lookup();
    gallery.then_loading();
    gallery.when_dismiss();
    gallery.then_pending_closed();
    gallery.when_open_stocks();
    gallery.then_popular_quotes();
    gallery.when_let_time_pass();
    gallery.then_popular_quotes();
    gallery.then_first_result();
}
pub(super) fn delayed_lookup<D: Commands>(mut gallery: Steps<D>) {
    gallery.given_stocks();
    gallery.when_start_lookup();
    gallery.then_loading();
    gallery.when_delay_ends();
    gallery.then_moutai_quote();
}
