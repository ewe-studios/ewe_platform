//! Register every outcome with a fresh simulated desktop at each width.

use super::{infra::SimulatedButton, spec::ButtonSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_cases {
    ($name:ident, $server:literal, $width:literal, $($scenario:ident),+ $(,)?) => {
        mod $name {
            use super::*;

            $(
                #[valtron_test]
                fn $scenario() {
                    block_on_future_scoped(async {
                        let mut fixture = SimulatedButton::setup($server, $width).await;
                        ButtonSpec::new(fixture.driver()).$scenario().await;
                    });
                }
            )+
        }
    };
}

macro_rules! register_desktops {
    ($($scenario:ident),+ $(,)?) => {
        register_cases!(desktop_local_wide, false, 1320., $($scenario),+);
        register_cases!(desktop_local_narrow, false, 640., $($scenario),+);
        register_cases!(desktop_in_process_server_wide, true, 1320., $($scenario),+);
        register_cases!(desktop_in_process_server_narrow, true, 640., $($scenario),+);
    };
}

register_desktops!(
    locked_rejects_enter,
    locked_rejects_click,
    finish_rejects_enter_before_save,
    finish_rejects_click_before_save,
    save_accepts_enter_once,
    busy_save_rejects_a_second_enter,
    finish_completes_pending_save,
    finish_rejects_enter_after_completion,
);
