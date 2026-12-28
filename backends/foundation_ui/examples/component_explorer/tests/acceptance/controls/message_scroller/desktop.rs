use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopMessageScroller, spec::MessageScrollerSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopMessageScroller, MessageScrollerSpec;
    open_message_scroller,
    choose_append,
    append_while_reading_history,
    choose_scroll_to_unread,
    choose_prepend_history,
    send_a_nonempty_draft,
    press_send_icon,
    choose_reset_conversation,
    choose_stream_response,
    choose_stop_and_expand,
    activate_down_arrow_in_streaming_responses,
    choose_load_five_earlier_and_oldest,
    jumping_to_messages_is_isolated,
    empty_conversation_toggles,
    custom_and_application_controls,
    compare_the_visible_headings_and_descriptions,
);
