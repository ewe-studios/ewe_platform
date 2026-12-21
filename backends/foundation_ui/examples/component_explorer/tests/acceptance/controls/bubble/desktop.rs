//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::dsl::Gallery;
use crate::simulated_bubble::open;
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_delivery_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!($scenario, false);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!($scenario, true);)+
        }
    };
}

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            // Drive the future on the thread that owns the simulated window.
            block_on_future_scoped(async {
                let mut fixture = open($server).await;
                Gallery(&mut fixture).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    headings_and_descriptions,
    variant_sentences,
    light_treatments,
    incoming_precedes_outgoing,
    opposite_reaction_edges,
    group_pairs,
    like_by_pointer,
    like_by_space,
    tab_keeps_reactions_unchanged,
    tab_reaches_report,
    tab_reaches_disclosure,
    tab_reaches_read_indicator,
    tab_reaches_failure_control,
    leave_like,
    leave_error_control,
    message_column_and_frames,
    like_hint,
    guide_destination,
    report_has_no_action,
    expand_review,
    collapse_review,
    attached_indicators,
    read_time,
    leave_read_indicator,
    error_hint,
    open_failure,
    escape_failure,
    outside_failure,
    rich_content,
    custom_style,
);
