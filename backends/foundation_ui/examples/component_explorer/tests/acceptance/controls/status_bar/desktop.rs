//! Register each `StatusBar` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedStatusBar, spec::StatusBarSpec};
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
                let mut fixture = SimulatedStatusBar::<$server>::setup().await;
                StatusBarSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_status_bar,
    read_its_tooltip,
    read_its_groups,
    hover_over_the_count,
    compare_the_five_rows,
    compare_the_visible_headings_and_descriptions,
    click_main,
    click_the_line_position,
    inspect_syncing,
    activate_utf_8,
    activate_rust,
    activate_the_bell_beside_3,
    read_the_alignment_captions,
    dismiss_notice_after_command,
    toggle_light_and_dark_theme,
);
