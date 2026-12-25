//! Register each Shimmer acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedShimmer, spec::ShimmerSpec};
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
                let mut fixture = SimulatedShimmer::<$server>::setup().await;
                ShimmerSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_shimmer,
    four_seconds,
    band_widths,
    opposite_directions,
    replay,
    narrow_window,
    headings,
    shared_style,
    independent_replay,
    ordered_labels,
    typography,
    reduced_motion,
);
