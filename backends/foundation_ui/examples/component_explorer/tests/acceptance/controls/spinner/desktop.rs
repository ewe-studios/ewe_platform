//! Register each Spinner acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedSpinner, spec::SpinnerSpec};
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
                let mut fixture = SimulatedSpinner::<$server>::setup().await;
                SpinnerSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_spinner,
    compare_one_rotation,
    change_page_size,
    read_descriptions,
    compare_rotating_shapes,
    compare_shapes_with_reduced_motion,
);
