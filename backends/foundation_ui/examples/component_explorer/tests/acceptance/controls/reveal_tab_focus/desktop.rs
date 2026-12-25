//! Register each `Reveal Tab Focus` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedRevealTabFocus, spec::RevealTabFocusSpec};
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
                let mut fixture = SimulatedRevealTabFocus::<$server>::setup().await;
                RevealTabFocusSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_nested_form,
    tab_into_form,
    tab_to_last_inner_field,
    tab_out_of_form,
    back_into_form,
    back_out_of_form,
    read_headings,
    type_and_revisit_draft,
    initial_position,
    scroll_inside_form,
    traverse_both_ways,
    reveal_clipped_previous_field,
);
