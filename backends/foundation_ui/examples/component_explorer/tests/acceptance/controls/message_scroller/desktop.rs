use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopMessageScroller, spec::MessageScrollerSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopMessageScroller, MessageScrollerSpec;
    starting_the_response_shows_the_first_chunk,
    reading_the_next_chunk_updates_the_sample_response,
);
