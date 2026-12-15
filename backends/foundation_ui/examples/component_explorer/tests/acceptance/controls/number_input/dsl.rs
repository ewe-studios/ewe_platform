//! Replay the Given steps and verify each visible result.

use super::protocol::{Action, Field, NumberInputPanel};

#[derive(Clone, Copy)]
pub(super) enum Observation {
    Accepted(bool),
    Draft(Field, &'static str),
    HelpVisible,
    DetailEntryFocused,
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

pub(super) struct NumberInputSteps<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: NumberInputPanel> NumberInputSteps<'a, D> {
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
                Observation::Draft(field, expected) => {
                    assert_eq!(
                        self.driver.draft(field).await.as_deref(),
                        Some(expected),
                        "{field:?}"
                    );
                }
                Observation::HelpVisible => assert!(
                    self.driver
                        .help_text()
                        .await
                        .is_some_and(|text| !text.is_empty()),
                    "Show Number Input help"
                ),
                Observation::DetailEntryFocused => {
                    assert!(
                        self.driver.detail_entry_has_focus().await,
                        "Focus the Number Input entry"
                    );
                }
            }
        }
    }
}
