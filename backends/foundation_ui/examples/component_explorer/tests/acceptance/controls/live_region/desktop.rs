//! Register each `LiveRegion` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedLiveRegion, spec::LiveRegionSpec};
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
                let mut fixture = SimulatedLiveRegion::<$server>::setup().await;
                LiveRegionSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_live_region,
    activate_save,
    activate_save_second_time,
    activate_fail_save,
    compare_visible_headings_and_descriptions,
    read_initial_error_region,
    activate_fail_save_with_keyboard,
    activate_save_with_pointer,
    recover_from_failure_before_first_save,
);
