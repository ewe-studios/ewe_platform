//! Register each `Label` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedLabel, spec::LabelSpec};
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
                let mut fixture = SimulatedLabel::<$server>::setup().await;
                LabelSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_label,
    search_for_cjk,
    search_for_system_with_prefix_match,
    compare_alignment_and_wrapping,
    reveal_the_balance,
    mask_the_balance,
    compare_visible_headings_and_descriptions,
    read_initial_masking_and_matching_controls,
    search_for_system_as_substring,
    enable_prefix_match,
    search_for_design_with_prefix_match,
    choose_mask_by_search_field,
    choose_balance_eye,
);
