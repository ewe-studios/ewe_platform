//! Replay the Given steps and check the observations after one trigger.

use super::protocol::{Action, SidebarPanel, Target};

#[derive(Clone, Copy)]
pub(crate) enum Start {
    Catalog,
    Detail,
    Sized(f32, f32),
}

#[derive(Clone, Copy)]
pub(crate) enum Observation {
    Accepted(bool),
    Text(Target, &'static str),
    Hidden(Target),
    Selected(Target, bool),
    Checked(Target, bool),
    Focused(Target),
    Route(Target, &'static str),
}

pub(crate) struct Step {
    pub(crate) action: Action,
    pub(crate) then: &'static [Observation],
}

pub(super) struct SidebarSteps<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: SidebarPanel> SidebarSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn given(&mut self, prefix: &[Step]) {
        for step in prefix {
            let result = self.when(step).await;
            self.then(step, result).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) -> Option<bool> {
        self.driver.act(step.action).await
    }

    pub(super) async fn then(&mut self, step: &Step, result: Option<bool>) {
        for observation in step.then {
            match *observation {
                Observation::Accepted(expected) => {
                    assert_eq!(result, Some(expected), "{:?}", step.action);
                }
                Observation::Text(name, expected) => {
                    assert_eq!(
                        self.driver.text(name).await.as_deref(),
                        Some(expected),
                        "{name:?}"
                    );
                }
                Observation::Hidden(name) => {
                    assert!(!self.driver.visible(name).await, "Hide {name:?}");
                }
                Observation::Selected(name, expected) => {
                    assert_eq!(self.driver.selected(name).await, Some(expected), "{name:?}");
                }
                Observation::Checked(name, expected) => {
                    assert_eq!(self.driver.checked(name).await, Some(expected), "{name:?}");
                }
                Observation::Focused(expected) => {
                    assert!(self.driver.has_focus(expected).await, "Focus {expected:?}");
                }
                Observation::Route(name, title) => {
                    assert_eq!(
                        self.driver.text(Target::Current).await.as_deref(),
                        Some(title),
                        "Show the current route"
                    );
                    assert_eq!(self.driver.selected(name).await, Some(true), "{name:?}");
                }
            }
        }
    }
}
