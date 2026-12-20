//! Replay the Given inputs and verify the observations after the When input.

use super::protocol::{Action, Control, PopoverPanel};

#[derive(Clone, Copy)]
pub(super) enum Observation {
    Accepted(bool),
    ClosedAt(Control),
    PopupClosed,
    Text(&'static str),
    Visible(Control, bool),
    Focus(Control),
    Draft(&'static str),
    Result(&'static str),
    ArrowEnabled(bool),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub then: &'static [Observation],
}

#[derive(Clone, Copy)]
pub(super) enum Start {
    Explorer,
    Panel,
    WidePanel,
    NarrowPanel,
}

pub(super) struct Example {
    pub start: Start,
    pub initial: &'static [Observation],
    pub steps: &'static [Step],
}

pub(super) struct PopoverSteps<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: PopoverPanel> PopoverSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn given(&mut self, example: &Example, prefix: &[Step]) {
        self.then(example.initial, None).await;
        for step in prefix {
            let result = self.when(step).await;
            self.then(step.then, result).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) -> Option<bool> {
        self.driver.act(step.action).await
    }

    pub(super) async fn then(&mut self, observations: &[Observation], result: Option<bool>) {
        for observation in observations {
            match *observation {
                Observation::Accepted(expected) => assert_eq!(result, Some(expected)),
                Observation::ClosedAt(control) => {
                    assert!(!self.driver.is_open().await, "The popup closes");
                    assert!(self.driver.has_focus(control).await, "Focus {control:?}");
                }
                Observation::PopupClosed => assert!(!self.driver.is_open().await),
                Observation::Text(text) => {
                    assert!(self.driver.shows_text(text).await, "Read {text}");
                }
                Observation::Visible(control, visible) => {
                    assert_eq!(
                        self.driver.is_visible(control).await,
                        visible,
                        "{control:?}"
                    );
                }
                Observation::Focus(control) => {
                    assert!(self.driver.has_focus(control).await, "Focus {control:?}");
                }
                Observation::Draft(value) => {
                    assert_eq!(self.driver.draft().await.as_deref(), Some(value));
                }
                Observation::Result(value) => {
                    assert_eq!(self.driver.result().await.as_deref(), Some(value));
                }
                Observation::ArrowEnabled(value) => {
                    assert_eq!(self.driver.arrow_enabled().await, Some(value));
                }
            }
        }
    }
}
