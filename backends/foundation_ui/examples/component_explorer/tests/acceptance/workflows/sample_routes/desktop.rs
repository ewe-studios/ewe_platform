//! Give each sample its own fixture in Local and in-process Server modes.

pub(crate) use super::dsl::{observe_sample_step, replay_sample_after_opening, sample_actions};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    dsl::{SampleCase, Step},
    spec::{act_and_observe, sample_examples},
};
use crate::simulated_sample_routes::gallery_session;

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

// Each scenario holds a thread-local gpui::AppCell across asynchronous steps.
macro_rules! register_case {
    ($server:literal, $example:ident, _) => {};
    ($server:literal, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut driver = gallery_session($server).await;
                act_and_observe(SampleCase::named(&mut driver, $example, stringify!($name))).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($example:ident { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: &[Step] = &[$(Step {
                name: case_name!($name),
                action: $action,
                observations: &$then,
            },)+];
        )+

        pub(super) fn sample_steps(example: &str) -> &'static [Step] {
            match example {
                $(stringify!($example) => $example,)+
                _ => panic!("Find the sample sequence {example}"),
            }
        }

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

sample_examples!(register_delivery_modes);
