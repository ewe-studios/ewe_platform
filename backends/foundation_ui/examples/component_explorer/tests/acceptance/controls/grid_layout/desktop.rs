//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedGridLayout, spec::GridLayoutSpec};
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
                let mut fixture = SimulatedGridLayout::<$server>::setup().await;
                GridLayoutSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    occupied_drop_preserves_separate_cells,
    available_drop_moves_activity,
    enter_reflows_the_moved_cards_to_one_column,
);
