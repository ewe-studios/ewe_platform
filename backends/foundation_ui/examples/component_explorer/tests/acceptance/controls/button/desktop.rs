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
    holding_preserves_the_label_and_target,
    release_keeps_the_story_without_a_receipt,
);
