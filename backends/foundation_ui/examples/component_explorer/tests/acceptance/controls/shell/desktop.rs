//! Register each `Shell` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedShell, spec::ShellSpec};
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
                let mut fixture = SimulatedShell::<$server>::setup().await;
                ShellSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_shell,
    read_the_company_and_symbol_pairs,
    compare_each_quote,
    watch_apple,
    choose_watch_all,
    choose_clear,
    pause_the_board,
    choose_resume,
    choose_off,
    choose_repaint_only_at_16_milliseconds,
    choose_quotes_at_16_milliseconds,
    reload_script,
    reload_motion,
    change_the_motion_mode,
    read_settled_repaint_counters,
);
