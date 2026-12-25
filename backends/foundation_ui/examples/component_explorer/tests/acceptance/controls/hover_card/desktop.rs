use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopHoverCard, spec::HoverCardSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopHoverCard, HoverCardSpec;
    open_hover_card,
    hover_over_hover_over_me,
    hover_over_huacnlee,
    scroll_inside_the_long_card,
    timing_delays_and_cancellation,
    position_anchors_and_gap,
    compare_the_visible_headings_and_descriptions,
);
