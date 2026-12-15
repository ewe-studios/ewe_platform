//! Apply the prerequisites and verify each observed result.

use super::protocol::{Action, OwnedWorkflows, Target};

#[derive(Clone, Copy, Debug)]
pub(super) enum Observation {
    Shown(Target, bool),
    Text(Target, &'static str),
    Label(Target, &'static str),
    Enabled(Target, bool),
    Focused(Target),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub observations: &'static [Observation],
}

pub(super) struct OwnedWorkflowSteps<'a, D>(&'a mut D);

impl<'a, D: OwnedWorkflows> OwnedWorkflowSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self(driver)
    }

    pub(super) async fn given(&mut self, prior: &[Step]) {
        for step in prior {
            self.0.act(step.action).await;
            self.observe(step.observations).await;
        }
    }

    pub(super) async fn when(&mut self, action: Action) {
        self.0.act(action).await;
    }

    pub(super) async fn then(&mut self, observations: &[Observation]) {
        self.observe(observations).await;
    }

    async fn observe(&mut self, observations: &[Observation]) {
        for observation in observations {
            match *observation {
                Observation::Shown(target, expected) => {
                    assert_eq!(self.0.is_shown(target).await, expected, "{target:?}");
                }
                Observation::Text(target, expected) => {
                    assert_eq!(
                        self.0.text(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Label(target, expected) => {
                    assert_eq!(
                        self.0.label(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Enabled(target, expected) => {
                    assert_eq!(self.0.enabled(target).await, Some(expected), "{target:?}");
                }
                Observation::Focused(target) => {
                    assert!(
                        self.0.has_focus(target).await,
                        "Focus returns to {target:?}"
                    );
                }
            }
        }
    }
}
