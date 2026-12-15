//! Apply the same setup, action, and assertions through any Input driver.

use std::collections::HashMap;

use super::protocol::{Action, Field, InputPanel, InputRole, Key, Target, Value};

#[derive(Clone, Copy)]
pub(super) enum Start {
    Input,
    InputAtReviewWidths,
    QuantityCorrection,
}

pub(super) struct Example {
    pub start: Start,
    pub initial: &'static [Observation],
    pub steps: &'static [Step],
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub then: &'static [Observation],
}

#[derive(Clone, Copy)]
pub(super) enum Observation {
    Equals(Value, &'static str),
    AllEqual(&'static [(Value, &'static str)]),
    Contains(Value, &'static str, bool),
    ContainsIgnoringCase(Value, &'static str),
    LongerThan(Value, usize),
    Save(Value),
    Same(Value),
    Appended(Field, &'static str),
    AllAppended(&'static [Field], &'static str),
    AllRestored(&'static [Field]),
    Focused(Target),
    Visible(Target, bool),
    Selected(Target),
    AnnouncesRole(Field, InputRole),
    Masked(Field),
    AnnouncesText(&'static str, bool),
}

pub(super) struct InputSteps<'a, D> {
    driver: &'a mut D,
    saved: HashMap<Value, String>,
}

impl<'a, D: InputPanel> InputSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            saved: HashMap::new(),
        }
    }

    pub(super) async fn given(&mut self, initial: &[Observation], prior: &[Step]) {
        self.then(initial).await;
        for step in prior {
            self.when(step.action).await;
            self.then(step.then).await;
        }
    }

    pub(super) async fn when(&mut self, action: Action) {
        match action {
            Action::Observe => {}
            Action::Focus(target, expected) => {
                assert_eq!(
                    self.driver.focus(target).await,
                    expected,
                    "Focus {target:?}"
                );
            }
            Action::Activate(target, expected) => {
                assert_eq!(
                    self.driver.activate(target).await,
                    expected,
                    "Activate {target:?} with Enter"
                );
            }
            Action::Click(target) => self.driver.click(target).await,
            Action::Type(text) => {
                for character in text.chars() {
                    self.driver.press(Key::Character(character)).await;
                }
            }
            Action::Press(key) => self.driver.press(key).await,
        }
    }

    pub(super) async fn then(&mut self, observations: &[Observation]) {
        for &observation in observations {
            match observation {
                Observation::Equals(value, expected) => {
                    self.check_value(value, expected).await;
                }
                Observation::AllEqual(values) => {
                    for &(value, expected) in values {
                        self.check_value(value, expected).await;
                    }
                }
                Observation::Contains(value, text, expected) => {
                    assert_eq!(
                        self.read(value).await.contains(text),
                        expected,
                        "Check {text:?} in {value:?}"
                    );
                }
                Observation::ContainsIgnoringCase(value, text) => {
                    assert!(
                        self.read(value).await.to_lowercase().contains(text),
                        "Find {text:?} in {value:?}"
                    );
                }
                Observation::LongerThan(value, length) => {
                    assert!(
                        self.read(value).await.len() > length,
                        "Check the length of {value:?}"
                    );
                }
                Observation::Save(value) => {
                    let text = self.read(value).await;
                    assert!(
                        self.saved.insert(value, text).is_none(),
                        "Save {value:?} once"
                    );
                }
                Observation::Same(value) => self.check_saved(value, "").await,
                Observation::Appended(field, suffix) => {
                    self.check_saved(Value::Draft(field), suffix).await;
                }
                Observation::AllAppended(fields, suffix) => {
                    for &field in fields {
                        self.check_saved(Value::Draft(field), suffix).await;
                    }
                }
                Observation::AllRestored(fields) => {
                    for &field in fields {
                        self.check_saved(Value::Draft(field), "").await;
                    }
                }
                Observation::Focused(target) => {
                    assert!(
                        self.driver.focused(target).await,
                        "Keep focus on {target:?}"
                    );
                }
                Observation::Visible(target, expected) => {
                    assert_eq!(
                        self.driver.visible(target).await,
                        expected,
                        "Show {target:?}"
                    );
                }
                Observation::Selected(target) => {
                    assert_eq!(
                        self.driver.selected(target).await,
                        Some(true),
                        "Select {target:?}"
                    );
                }
                Observation::AnnouncesRole(field, role) => {
                    assert!(
                        self.driver.announces_role(field, role).await,
                        "Announce the label and {role:?} role for {field:?}"
                    );
                }
                Observation::Masked(field) => {
                    let private = self.read(Value::Draft(field)).await;
                    let mask = self.driver.mask(field, &private).await;
                    assert!(!mask.text_is_exposed, "Keep {field:?} text private");
                    assert_eq!(
                        mask.value,
                        "•".repeat(private.chars().count()),
                        "Mask {field:?}"
                    );
                }
                Observation::AnnouncesText(text, expected) => {
                    assert_eq!(
                        self.driver.announces_text(text).await,
                        expected,
                        "Check accessibility exposure for the password draft"
                    );
                }
            }
        }
    }

    async fn read(&mut self, value: Value) -> String {
        self.driver
            .value(value)
            .await
            .unwrap_or_else(|| panic!("Read {value:?}"))
    }

    async fn check_value(&mut self, value: Value, expected: &str) {
        assert_eq!(self.read(value).await, expected, "Read {value:?}");
    }

    async fn check_saved(&mut self, value: Value, suffix: &str) {
        let actual = self.read(value).await;
        let before = self.saved.get(&value).expect("Save the starting value");
        assert_eq!(actual, format!("{before}{suffix}"), "Keep {value:?}");
    }
}
