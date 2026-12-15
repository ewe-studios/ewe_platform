//! Run each checked action with its own desktop session.

mod review;
mod sizing;
mod structured;

pub(super) use review::review_examples;
pub(super) use sizing::size_examples;
pub(super) use structured::structured_examples;

use super::{
    dsl::{Example, InputSteps},
    protocol::InputPanel,
};

pub(super) async fn act_and_observe<D: InputPanel>(driver: &mut D, example: &Example, name: &str) {
    let index = example
        .steps
        .iter()
        .position(|step| step.name == Some(name))
        .expect("Find the named scenario");
    let (prior, current) = example.steps.split_at(index);
    let step = &current[0];
    let mut dsl = InputSteps::new(driver);
    dsl.given(example.initial, prior).await;
    dsl.when(step.action).await;
    dsl.then(step.then).await;
}
