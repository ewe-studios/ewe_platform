//! Register each shared example in both simulated desktop delivery modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    infra::drivers::desktop::DesktopSidebar,
    protocol::{Action::*, Key::*, Target::*},
    spec::{check_example, placement_examples, sidebar_examples, Observation::*, Start, Step},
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
    ($server:literal, _) => {};
    ($server:literal, $name:ident) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let index = CASES
                    .iter()
                    .position(|name| *name == Some(stringify!($name)))
                    .expect("Find the scenario trigger");
                let mut desktop = DesktopSidebar::setup($server, START).await;
                check_example(&mut desktop, STEPS, index).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($group:ident($start:ident $(($width:literal, $height:literal))?) {
        $($name:tt => $action:expr, $then:expr;)+
    })+) => {
        $(
            pub(crate) mod $group {
                use super::*;

                pub(crate) const START: Start = Start::$start $(($width, $height))?;
                pub(crate) const STEPS: &[Step] = &[$(Step {
                    action: $action,
                    then: &$then,
                },)+];
                const CASES: &[Option<&str>] = &[$(case_name!($name),)+];

                mod desktop_local {
                    use super::*;
                    $(register_case!(false, $name);)+
                }

                mod desktop_in_process_server {
                    use super::*;
                    $(register_case!(true, $name);)+
                }
            }
        )+
    };
}

sidebar_examples!(register_delivery_modes);
placement_examples!(register_delivery_modes, wide, 1320., 1000.);
placement_examples!(register_delivery_modes, narrow, 640., 760.);
