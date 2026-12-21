//! Register the shared examples on both simulated desktop delivery paths.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    dsl::{Example, Start, Step},
    infra::drivers::desktop::DesktopNumberInput,
    spec::{number_input_examples, NumberInputSpec},
};

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_case {
    ($server:literal, $example:ident, _) => {};
    ($server:literal, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut desktop = DesktopNumberInput::setup($server, $example.start).await;
                NumberInputSpec::new(&mut desktop)
                    .act_and_observe(&$example, stringify!($name))
                    .await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($example:ident($start:ident, $initial:expr) { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: Example = Example {
                start: Start::$start,
                initial: &$initial,
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        mod desktop_local {
            use super::*;

            $($(register_case!(false, $example, $name);)+)+
        }

        mod desktop_in_process_server {
            use super::*;

            $($(register_case!(true, $example, $name);)+)+
        }
    };
}

number_input_examples!(register_delivery_modes);
