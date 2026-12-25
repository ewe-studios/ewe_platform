//! Register each Table acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedTable, spec::TableSpec};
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
                let mut fixture = SimulatedTable::<$server>::setup().await;
                TableSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_table,
    status_and_payment,
    total,
    bordered,
    change_size,
    description,
    stripes,
    hover_default,
    transfer_hover,
    column_geometry,
    fixed_tags,
);
