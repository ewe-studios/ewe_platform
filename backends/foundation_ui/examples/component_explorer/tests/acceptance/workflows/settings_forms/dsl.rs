//! Set up the examples and check the results through the protocol.

use super::protocol::{Action, Panel, Preference, QuantityCase, SettingsForms, Target};

#[derive(Clone, Copy)]
pub(super) enum Start {
    Catalog,
    Panel(Panel),
    Preference(Preference),
    Quantity(QuantityCase),
}

#[derive(Clone, Copy)]
pub(super) enum Observation {
    Text(Target, &'static str),
    Value(Target, Option<&'static str>),
    Selected(Target, bool),
    Focused(Target),
    Shown(Target, bool),
    EndsWith(Target, char),
    EscapeHint(Target),
    Contains(Target, &'static str),
    NumberAbove(Target, u32),
    CustomerRetained,
    FocusRefused,
}

pub(super) struct Step {
    pub(super) name: &'static str,
    pub(super) action: Action,
    pub(super) observations: &'static [Observation],
}

pub(super) struct SettingsFormsDsl<'a, D> {
    driver: &'a mut D,
    customer: Option<String>,
}

impl<'a, D: SettingsForms> SettingsFormsDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            customer: None,
        }
    }

    pub(super) async fn given(&mut self, start: Start, prior: &[Step]) {
        match start {
            Start::Catalog => {}
            Start::Panel(panel) => {
                self.enter(Target::ComponentsTab).await;
                self.enter(Target::Panel(panel)).await;
            }
            Start::Preference(example) => {
                self.enter(Target::StoriesTab).await;
                self.enter(Target::Preference(example)).await;
            }
            Start::Quantity(example) => {
                self.enter(Target::StoriesTab).await;
                self.enter(Target::QuantityCase(example)).await;
                self.customer = self.driver.value(Target::CustomerName).await;
            }
        }
        for step in prior {
            let accepted = self.when(step).await;
            self.then(step, accepted).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) -> bool {
        self.driver.act(step.action).await
    }

    pub(super) async fn then(&mut self, step: &Step, accepted: bool) {
        let focus_refused = step
            .observations
            .iter()
            .any(|observation| matches!(observation, Observation::FocusRefused));
        assert_eq!(
            accepted, !focus_refused,
            "Input result for {:?}",
            step.action
        );
        for &observation in step.observations {
            match observation {
                Observation::Text(target, expected) => {
                    assert_eq!(
                        self.driver.text(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Value(target, expected) => {
                    assert_eq!(
                        self.driver.value(target).await.as_deref(),
                        expected,
                        "{target:?}"
                    );
                }
                Observation::Selected(target, expected) => {
                    assert_eq!(
                        self.driver.selected(target).await,
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Focused(target) => {
                    assert!(
                        self.driver.focused(target).await,
                        "Focus stays on {target:?}"
                    );
                }
                Observation::Shown(target, expected) => {
                    assert_eq!(
                        self.driver.shown(target).await,
                        expected,
                        "Visibility of {target:?}"
                    );
                }
                Observation::EndsWith(target, suffix) => {
                    let text = self.read(target).await;
                    assert!(
                        text.ends_with(suffix),
                        "{target:?} ends with {suffix:?}. Read {text:?}"
                    );
                }
                Observation::EscapeHint(target) => {
                    let escape = self.read(target).await;
                    assert!(
                        escape.eq_ignore_ascii_case("escape")
                            || escape.eq_ignore_ascii_case("esc")
                            || escape == "⎋",
                        "Display an Escape key hint. Read {escape:?}"
                    );
                }
                Observation::Contains(target, expected) => {
                    let text = self.read(target).await;
                    assert!(
                        text.contains(expected),
                        "{target:?} includes {expected:?}. Read {text:?}"
                    );
                }
                Observation::NumberAbove(target, minimum) => {
                    let text = self.read(target).await;
                    let number = text.parse::<u32>().expect("Read the numeric result");
                    assert!(
                        number > minimum,
                        "{target:?} exceeds {minimum}. Read {number}"
                    );
                }
                Observation::CustomerRetained => {
                    let current = self.driver.value(Target::CustomerName).await;
                    assert_eq!(
                        current, self.customer,
                        "Keep the customer name after the invalid edit"
                    );
                }
                Observation::FocusRefused => {}
            }
        }
    }

    async fn enter(&mut self, target: Target) {
        assert!(
            self.driver.act(Action::Enter(target)).await,
            "Open {target:?}"
        );
    }

    async fn read(&mut self, target: Target) -> String {
        self.driver
            .text(target)
            .await
            .unwrap_or_else(|| panic!("Read {target:?}"))
    }
}
