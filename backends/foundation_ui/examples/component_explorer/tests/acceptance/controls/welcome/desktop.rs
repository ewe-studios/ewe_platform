//! Register each `Welcome` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedWelcome, spec::WelcomeSpec};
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
                let mut fixture = SimulatedWelcome::<$server>::setup().await;
                WelcomeSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_introduction,
    scroll_to_framework_architecture,
    select_part_of_the_paragraph,
    scroll_back_to_start,
    inspect_the_language_and_badge_destinations,
    read_the_dependency_tree,
    read_the_ecosystem_comparison,
    scroll_the_selected_heading_into_the_middle,
    read_features_in_order,
    read_remaining_sections_in_order,
    compare_the_visible_headings_and_descriptions,
);
