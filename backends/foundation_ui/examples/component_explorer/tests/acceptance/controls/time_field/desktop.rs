//! Register each `TimeField` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedTimeField, spec::TimeFieldSpec};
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
                let mut fixture = SimulatedTimeField::<$server>::setup().await;
                TimeFieldSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_time_field,
    press_up,
    press_down,
    type_14,
    enter_45_seconds,
    type_p_period,
    type_a_period,
    disabled_refuses_edits,
    compare_invalid_with_disabled,
    edit_invalid_time,
    read_descriptions,
    read_initial_times,
    seconds_up_keeps_disabled,
    press_left_in_default,
    press_right_in_default,
    change_size,
);
