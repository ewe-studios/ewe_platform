use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopClipboard, spec::ClipboardSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopClipboard, ClipboardSpec;
    filtering_to_the_clipboard_preview_does_not_copy,
    opening_the_clipboard_example_does_not_copy,
    editing_the_copy_field_does_not_copy,
    pressing_enter_on_copy_writes_and_confirms_the_edited_text,
);
