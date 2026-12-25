//! Register each `LayoutDirection` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedLayoutDirection, spec::LayoutDirectionSpec};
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
                let mut fixture = SimulatedLayoutDirection::<$server>::setup().await;
                LayoutDirectionSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_layout_direction,
    switch_to_right_to_left,
    enter_arabic_name,
    switch_back_to_left_to_right,
    compare_headings_and_descriptions,
    read_original_controls,
    inspect_next,
    inspect_restored_next,
);
