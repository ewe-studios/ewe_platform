//! Register each Skeleton acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedSkeleton, spec::SkeletonSpec};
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
                let mut fixture = SimulatedSkeleton::<$server>::setup().await;
                SkeletonSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(open_skeleton, pulse, narrow, headings, card);
