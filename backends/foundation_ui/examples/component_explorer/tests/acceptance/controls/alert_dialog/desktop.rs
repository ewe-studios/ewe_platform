//! Register one test per visible outcome and delivery mode.

use super::dsl::Steps;
use crate::simulated_alert_dialog::DesktopAlertDialog;
use foundation_core::valtron::valtron_test;

macro_rules! cases {
    ($mode:ident, $server:literal, $($case:ident),+ $(,)?) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    Steps(DesktopAlertDialog::open($server).await).$case();
                }
            )+
        }
    };
}

macro_rules! both {
    ($($case:ident),+ $(,)?) => {
        cases!(local, false, $($case),+);
        cases!(in_process_server, true, $($case),+);
    };
}

both!(
    open_alertdialog,
    scroll_from_default_to_prevent_close,
    inspect_discard_footer_and_overlay,
    inspect_update_footer,
    read_the_page_description,
    choose_discard_draft,
    choose_cancel,
    choose_discard,
    confirm_delete,
    choose_request_permission,
    choose_allow,
    choose_deny,
    confirm_account_deletion,
    choose_continue_without_title,
    choose_sign_in,
    choose_later,
    choose_update,
    press_escape,
    choose_got_it,
    open_confirmation,
    choose_close,
    choose_wait,
    choose_delete_file,
    cancel_file_deletion,
    choose_delete_account,
    cancel_account_deletion,
    choose_cancel_without_a_title,
    choose_ok_without_a_title,
    choose_show_session_expiry,
    choose_install_update,
    choose_review_notice,
    choose_ok_in_confirm_mode,
    choose_cancel_in_confirm_mode,
    choose_close_during_sync,
    tab_from_cancel,
    tab_from_confirm,
    shift_tab_from_cancel,
    shift_tab_from_confirm,
    read_the_network_instructions,
    press_escape_while_syncing,
    click_the_close_cross_while_syncing,
    click_outside_the_confirmation,
    compare_the_visible_headings_and_descriptions,
);
