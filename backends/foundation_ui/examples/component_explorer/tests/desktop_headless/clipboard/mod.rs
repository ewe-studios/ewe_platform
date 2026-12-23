mod dsl;
mod infra;
mod protocol;
mod spec;

macro_rules! register {
    ($mode:ident,$server:literal,$($case:ident),+) => {
        mod $mode {
            use super::{dsl::Steps,infra::drivers::Desktop,spec};
            use foundation_core::valtron::valtron_test;
            $(
                #[valtron_test]
                async fn $case() {
                    spec::$case(&mut Steps::new(Desktop::open($server).await));
                }
            )+
        }
    };
}
macro_rules! both {
    ($($case:ident),+ $(,)?) => {
        register!(desktop_local,false,$($case),+);
        register!(desktop_in_process_server,true,$($case),+);
    };
}
both!(
    filtering_to_the_clipboard_preview_does_not_copy,
    opening_the_clipboard_example_does_not_copy,
    open_clipboard,
    choose_copy_value,
    copy_with_input,
    copy_the_edited_value,
    compare_the_page_description,
    compare_the_section_order,
    compare_the_copy_actions,
    compare_the_resting_input_paint,
    confirm_the_default_copy_once,
    measure_the_clipboard_layout,
    compare_the_visible_headings_and_descriptions,
    activate_copy_value_with_the_keyboard,
    activate_the_copy_suffix,
    activate_copy_again_immediately,
    copy_revised_after_the_check_disappears,
    copy_the_empty_field,
    copy_the_padded_text,
    copy_the_latest_draft,
    the_notification_closes_without_copying_again,
    the_second_action_has_its_own_deadline,
    the_suffix_stays_visible_in_a_narrow_window,
    editing_the_copy_field_does_not_copy,
    pressing_enter_on_copy_writes_and_confirms_the_edited_text,
    copying_the_brief_reports_the_copied_file_name,
    resetting_clipboard_feedback_reports_ready_to_copy,
);

use foundation_core::valtron::valtron_test;
#[valtron_test]
async fn rejected_clipboard_command_leaves_the_clipboard_empty_and_reports_the_error() {
    spec::rejected_command(&mut dsl::RejectedSteps::new(
        infra::drivers::RejectedDesktop::open().await,
    ));
}
