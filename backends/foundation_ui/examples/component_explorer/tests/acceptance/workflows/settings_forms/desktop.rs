//! Register each scenario once for each simulated desktop delivery mode.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{dsl::Step, spec};
use crate::simulated_settings_forms::SimulatedSettingsForms;

macro_rules! register_one {
    ($steps:ident, _, $start:expr, $server:literal) => {};
    ($steps:ident, $name:ident, $start:expr, $server:literal) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut driver = SimulatedSettingsForms::setup($server).await;
                spec::run(&mut driver, $start, $steps, stringify!($name)).await;
            });
        }
    };
}

macro_rules! food_preview {
    ($server:literal) => {
        #[valtron_test]
        async fn searching_for_bro_shows_broccoli_and_hides_carrot() {
            crate::combobox::check_food_preview($server).await;
        }
        #[valtron_test]
        async fn clicking_filtered_broccoli_leaves_the_field_without_a_committed_value() {
            crate::combobox::check_unavailable_food($server).await;
        }
    };
}

macro_rules! register_delivery_modes {
    (
        $($steps:ident($start:expr) {
            $($name:tt => $action:expr, [$($observation:expr),* $(,)?],)*
        })+
    ) => {
        $(
            const $steps: &[Step] = &[
                $(Step {
                    name: stringify!($name),
                    action: $action,
                    observations: &[$($observation),*],
                },)*
            ];
        )+

        mod desktop_local {
            use super::*;

            $($(register_one!($steps, $name, $start, false);)*)+
            food_preview!(false);
        }

        mod desktop_in_process_server {
            use super::*;

            $($(register_one!($steps, $name, $start, true);)*)+
            food_preview!(true);
        }
    };
}

spec::examples!(register_delivery_modes);
