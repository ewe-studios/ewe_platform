//! Register the shared examples on both simulated desktop delivery paths.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use crate::simulated_dialog::DesktopDialog;

use super::{
    dsl::{Example, Step},
    spec::{dialog_examples, DialogSpec},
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
    ($server:literal, $example:ident, $width:expr, _) => {};
    ($server:literal, $example:ident, $width:expr, $name:ident) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut desktop = DesktopDialog::setup($server, $width).await;
                DialogSpec::new(&mut desktop)
                    .act_and_observe(&$example, stringify!($name))
                    .await;
            });
        }
    };
}

macro_rules! register_standard {
    ($server:literal, $example:ident, Standard, $name:tt) => {
        register_case!($server, $example, None, $name);
    };
    ($server:literal, $example:ident, Resized, $name:tt) => {};
}

macro_rules! register_resized {
    ($server:literal, $example:ident, $width:expr, Resized, $name:tt) => {
        register_case!($server, $example, Some($width), $name);
    };
    ($server:literal, $example:ident, $width:expr, Standard, $name:tt) => {};
}

macro_rules! desktop_mode {
    ($mode:ident, $server:literal, $($example:ident($fixture:ident) { $($name:tt),+ })+) => {
        mod $mode {
            use super::*;

            $($(register_standard!($server, $example, $fixture, $name);)+)+

            mod wide {
                use super::*;

                $($(register_resized!($server, $example, 1320., $fixture, $name);)+)+
            }

            mod narrow {
                use super::*;

                $($(register_resized!($server, $example, 640., $fixture, $name);)+)+
            }
        }
    };
}

macro_rules! register_delivery_modes {
    ($($example:ident($fixture:ident) { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: Example = Example {
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        desktop_mode!(desktop_local, false, $($example($fixture) { $($name),+ })+);
        desktop_mode!(desktop_in_process_server, true, $($example($fixture) { $($name),+ })+);
    };
}

dialog_examples!(register_delivery_modes);
