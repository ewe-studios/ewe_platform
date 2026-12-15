//! Register the same Input scenarios in both desktop delivery modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    dsl::{Example, Start, Step},
    infra::drivers::desktop::DesktopInput,
    spec::{act_and_observe, review_examples, size_examples, structured_examples},
};
use crate::simulated_input::REVIEW_VIEWPORTS;

macro_rules! scenario_name {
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
                let viewports: &[Option<(f32, f32)>] = match $example.start {
                    Start::InputAtReviewWidths => &REVIEW_VIEWPORTS.map(Some),
                    _ => &[None],
                };
                for &viewport in viewports {
                    let mut desktop = DesktopInput::open($server, $example.start, viewport).await;
                    act_and_observe(&mut desktop, &$example, stringify!($name)).await;
                }
            });
        }
    };
}

macro_rules! register_examples {
    ($($example:ident($start:ident, $initial:expr) {
        $($name:tt => $action:expr, $then:expr,)+
    })+) => {
        $(
            const $example: Example = Example {
                start: Start::$start,
                initial: &$initial,
                steps: &[$(Step {
                    name: scenario_name!($name),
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

mod review {
    use super::*;

    review_examples!(register_examples);
}

mod structured {
    use super::*;

    structured_examples!(register_examples);
}

mod sizing {
    use super::*;

    size_examples!(register_examples);
}
