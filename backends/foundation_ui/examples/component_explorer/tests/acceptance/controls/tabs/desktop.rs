//! Register each Tabs scenario once per delivery mode with a fresh fixture.

use super::{infra::SimulatedTabs, spec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedTabs::<$server>::setup().await;
                spec::$scenario(fixture.driver()).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($scenario:ident => $case:expr),+ $(,)?) => {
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

spec::scenarios!(register_delivery_modes);
