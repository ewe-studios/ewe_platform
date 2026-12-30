//! Register each Form acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedForm, spec::FormSpec};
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
                let mut fixture = SimulatedForm::<$server>::setup().await;
                FormSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_and_inspect_initial_values,
    title_options_and_selection,
    horizontal_and_multiple_columns,
    linked_choices_birthday_and_color,
    sizes_scale_email_height,
    headings_and_descriptions,
);
