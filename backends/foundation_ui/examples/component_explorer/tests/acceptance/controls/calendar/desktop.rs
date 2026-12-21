//! Register each Calendar scenario for Local and in-process Server delivery.

use super::{
    driver::SimulatedCalendar,
    dsl::Step,
    spec::{calendar_scenarios, CalendarSpec},
};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_case {
    ($server:literal, $steps:ident, _) => {};
    ($server:literal, $steps:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedCalendar::setup($server).await;
                CalendarSpec::new(&mut fixture)
                    .act_and_observe($steps, stringify!($name))
                    .await;
            });
        }
    };
}

macro_rules! register_cases {
    ($($group:ident { $($name:tt => $action:expr, $observations:expr,)+ })+) => {
        $(
            const $group: &[Step] = &[$(Step {
                name: case_name!($name),
                input: $action,
                observations: &$observations,
            },)+];
        )+

        mod desktop_local {
            use super::*;

            $($(register_case!(false, $group, $name);)+)+
        }

        mod desktop_in_process_server {
            use super::*;

            $($(register_case!(true, $group, $name);)+)+
        }
    };
}

calendar_scenarios!(register_cases);
