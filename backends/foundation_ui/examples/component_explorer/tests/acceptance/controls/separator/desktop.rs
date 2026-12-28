//! Register each `Separator` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedSeparator, spec::SeparatorSpec};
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
                let mut fixture = SimulatedSeparator::<$server>::setup().await;
                SeparatorSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_separator,
    vertical_row,
    compact_example,
    headings_and_descriptions,
    four_rules,
    supporting_sentence,
);
