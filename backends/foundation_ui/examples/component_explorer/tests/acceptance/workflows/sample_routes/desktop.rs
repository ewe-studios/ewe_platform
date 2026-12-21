//! Give each sample its own fixture in Local and in-process Server modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::desktop::HeadlessDesktop;

use super::{
    dsl::{SampleSteps, Step},
    spec::{act_and_observe, sample_examples},
};
use crate::explorer;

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
                let mut desktop = explorer($server).await;
                act_and_observe(&mut desktop, $example, stringify!($name)).await;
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

        fn sample_steps(example: &str) -> &'static [Step] {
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

pub(crate) fn sample_actions(example: &str) -> impl Iterator<Item = Action> {
    sample_steps(example).iter().map(|step| step.action)
}

pub(crate) async fn observe_sample_step(desktop: &mut HeadlessDesktop, example: &str, name: &str) {
    let step = sample_steps(example)
        .iter()
        .find(|step| step.name == Some(name))
        .expect("Find the named sample scenario");
    SampleSteps::new(desktop).observe(step.observations).await;
}

pub(crate) async fn replay_sample_after_opening(
    desktop: &mut HeadlessDesktop,
    example: &str,
    opener: Target,
) {
    let steps = sample_steps(example);
    let start = steps
        .iter()
        .position(|step| step.action == Action::Enter(opener))
        .expect("Find the route opening action");
    let mut dsl = SampleSteps::new(desktop);
    dsl.observe(steps[start].observations).await;
    dsl.given(&steps[start + 1..]).await;
}
