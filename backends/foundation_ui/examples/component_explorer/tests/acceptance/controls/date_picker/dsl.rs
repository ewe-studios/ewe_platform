//! Replay the Given steps and verify each visible result.

use super::protocol::{Action, DatePickerPanel, Display, Picker, Target};

#[derive(Clone, Copy)]
pub(super) enum Observation {
    Accepted(bool),
    Draft(Picker, &'static str),
    Display(Display, &'static str),
    Expanded(Picker, bool),
    Focused(Target),
    Unavailable(Target),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub then: &'static [Observation],
}

#[derive(Clone, Copy)]
pub(super) enum Start {
    Detail,
    FilteredGallery,
}

pub(super) struct Example {
    pub start: Start,
    pub initial: &'static [Observation],
    pub steps: &'static [Step],
}

pub(super) struct DatePickerSteps<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: DatePickerPanel> DatePickerSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn given(&mut self, example: &Example, prefix: &[Step]) {
        self.then(&example.initial, None).await;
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
                Observation::Draft(picker, expected) => {
                    assert_eq!(
                        self.driver.draft(picker).await.as_deref(),
                        Some(expected),
                        "{picker:?}"
                    );
                }
                Observation::Display(display, expected) => {
                    assert_eq!(
                        self.driver.display(display).await.as_deref(),
                        Some(expected),
                        "{display:?}"
                    );
                }
                Observation::Expanded(picker, expected) => {
                    assert_eq!(
                        self.driver.expanded(picker).await,
                        Some(expected),
                        "{picker:?}"
                    );
                }
                Observation::Focused(target) => {
                    assert!(self.driver.focused(target).await, "Focus {target:?}");
                }
                Observation::Unavailable(target) => {
                    assert!(
                        !self.driver.can_focus(target).await,
                        "Prevent focus on {target:?}"
                    );
                }
            }
        }
    }
}
