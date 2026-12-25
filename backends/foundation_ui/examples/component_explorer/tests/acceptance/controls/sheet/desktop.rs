//! Register each Sheet acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedSheet, spec::SheetSpec};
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
                let mut fixture = SimulatedSheet::<$server>::setup().await;
                SheetSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_sheet,
    physical_placements,
    search_and_empty_list,
    heart_and_confirm_food,
    nested_confirm_dialog_and_escape,
    scrollable_sheet,
    overlay_backdrop_dismissal,
    focus_back_and_test_action,
    headings_and_descriptions,
);
