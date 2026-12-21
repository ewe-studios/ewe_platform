//! Run each example on a fresh desktop.
macro_rules! examples {
    ($mode:ident, $server:literal, $($name:ident),+ $(,)?) => {
        mod $mode {
            use super::super::{dsl::Steps,infra::drivers::desktop::Desktop};
            use foundation_core::valtron::valtron_test;
            $(
                #[valtron_test]
                async fn $name() {
                    Steps::new(Desktop::open($server).await).$name();
                }
            )+
        }
    };
}
macro_rules! both {
    ($($name:ident),+ $(,)?) => {
        examples!(desktop_local,false,$($name),+);
        examples!(desktop_in_process_server,true,$($name),+);
    };
}
both!(
    open_collapsible,
    page_description,
    initial_frame_geometry,
    toggle_details,
    collapse_details,
    click_question_text,
    bottom_trigger,
    expand_settings,
    toggle_email,
    expand_keys,
    development_more,
    collapse_ui,
    expand_profile,
    headings_and_descriptions,
    initial_disclosures,
    turn_off_push,
    turn_on_sms,
    reopen_settings,
    displayed_masks,
    add_key,
    billing,
    expand_ui,
    hover_nested_rows,
    collapse_components,
    reopen_components,
    password_answer,
    billing_summary,
    collapse_profile,
    restore_profile_details,
    reveal_notification_defaults,
    restore_closed_folder,
    preserve_order_summary,
    base_restore_closed_child,
    base_restore_open_child,
    styled_question_in_both_themes
);
