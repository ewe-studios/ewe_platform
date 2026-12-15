//! Give each scenario a fresh Local or in-process Server fixture.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    dsl::Step,
    spec::{act_and_observe, owned_workflow_examples},
};
use crate::simulated_owned_outcomes::{DesktopInput, SimulatedOwnedOutcomes};

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_case {
    ($server:literal, $input:ident, $example:ident, _) => {};
    ($server:literal, $input:ident, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut desktop =
                    SimulatedOwnedOutcomes::setup($server, DesktopInput::$input).await;
                act_and_observe(&mut desktop, $example, stringify!($name)).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($example:ident($input:ident) { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: &[Step] = &[$(Step {
                name: case_name!($name),
                action: $action,
                observations: &$then,
            },)+];
        )+

        mod desktop_local {
            use super::*;

            $($(register_case!(false, $input, $example, $name);)+)+
        }

        mod desktop_in_process_server {
            use super::*;

            $($(register_case!(true, $input, $example, $name);)+)+
        }
    };
}

owned_workflow_examples!(register_delivery_modes);
