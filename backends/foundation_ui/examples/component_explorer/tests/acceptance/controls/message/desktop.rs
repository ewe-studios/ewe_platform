use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopMessage, spec::MessageSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopMessage, MessageSpec;
    open_message,
    compare_the_sender_slots,
    read_the_support_message,
    tab_copy_to_like,
    tab_like_to_save,
    tab_save_to_retry,
    enter_on_copy_message,
    enter_on_like_message,
    enter_on_save_message,
    inspect_its_footer,
    read_the_two_messages,
    press_enter_on_open,
    read_the_assistant_response,
    press_enter_on_like_this_response,
    read_group_and_custom_style,
    compare_the_visible_headings_and_descriptions,
    activate_its_retry_action,
    click_its_retry_action,
    action_tooltips_show_on_hover,
    read_imessage_bubbles,
    read_android_messages_bubbles,
);
