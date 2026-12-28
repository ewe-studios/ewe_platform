//! Register each `InputGroup` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedInputGroup, spec::InputGroupSpec};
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
                let mut fixture = SimulatedInputGroup::<$server>::setup().await;
                InputGroupSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_and_search_counts,
    text_additions_and_buttons,
    dropdown_menus_and_popover,
    labels_actions_and_shortcut,
    validation_disabled_and_spinners,
    composers_form_chat_and_sizes,
    headings_and_descriptions,
);
