use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopMessage, spec::MessageSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopMessage, MessageSpec;
    typing_updates_the_reply_draft,
    pressing_enter_on_retry_preserves_the_edited_draft,
);
