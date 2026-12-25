//! Register each `Marker` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedMarker, spec::MarkerSpec};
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
            block_on_future_scoped(async {
                let mut fixture = SimulatedMarker::<$server>::setup().await;
                MarkerSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_marker,
    read_the_four_states,
    compare_with_icon,
    compare_loading_indicators,
    compare_sweeps,
    continue_observing_playback,
    read_separator_and_border,
    read_links_and_buttons,
    retry_a_failed_send,
    choose_open_draft,
    read_the_last_strip,
    compare_visible_headings_and_descriptions,
    compare_alignment_with_status,
    inspect_loading_crop_and_reusable_shimmer,
    read_the_shimmer_examples_in_order,
    read_loading_text_with_reduced_motion,
);
