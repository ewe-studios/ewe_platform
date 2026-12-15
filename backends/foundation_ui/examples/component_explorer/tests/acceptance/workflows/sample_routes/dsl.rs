//! Apply prerequisites once and check the observed outcome of the trigger.

use super::protocol::{Action, Media, Priority, SampleRoutes, Target};

#[derive(Clone, Copy, Debug)]
pub(super) enum Observation {
    Text(Target, &'static str),
    DifferentText(Target, &'static str),
    StartsWith(Target, &'static str),
    Contains(Target, &'static str),
    Shown(Target, bool),
    Checked(Target, bool),
    Selected(Target, bool),
    Focused(Target),
    InView(Target, bool),
    AccessibleText(&'static str, bool),
    Priority(Target, Priority),
    Value(Target, &'static str),
    Draft(Target, &'static str),
    Fallback(Target, &'static str),
    NoFallback(Target),
    Media(Target, Media),
    ClipboardContains(&'static str),
    Guide(Target),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub observations: &'static [Observation],
}

pub(super) struct SampleSteps<'a, D>(&'a mut D);

impl<'a, D: SampleRoutes> SampleSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self(driver)
    }

    pub(super) async fn given(&mut self, prior: &[Step]) {
        for step in prior {
            let accepted = self.when(step.action).await;
            Self::assert_action(step.action, accepted);
            self.observe(step.observations).await;
        }
    }

    pub(super) async fn when(&mut self, action: Action) -> bool {
        self.0.act(action).await
    }

    fn assert_action(action: Action, accepted: bool) {
        assert_eq!(accepted, !matches!(action, Action::Reject(_)), "{action:?}");
    }

    pub(super) async fn then(
        &mut self,
        action: Action,
        accepted: bool,
        observations: &[Observation],
    ) {
        Self::assert_action(action, accepted);
        self.observe(observations).await;
    }

    pub(super) async fn observe(&mut self, observations: &[Observation]) {
        for observation in observations {
            match *observation {
                Observation::Text(target, expected) => {
                    assert_eq!(
                        self.0.text(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::DifferentText(target, old) => {
                    assert_ne!(
                        self.0.text(target).await.as_deref(),
                        Some(old),
                        "{target:?}"
                    );
                }
                Observation::StartsWith(target, expected) => {
                    let text = self.0.text(target).await.expect("Read the sample text");
                    assert!(
                        text.starts_with(expected),
                        "{target:?} starts with {expected:?}: {text:?}"
                    );
                }
                Observation::Contains(target, expected) => {
                    let text = self.0.text(target).await.expect("Read the sample text");
                    assert!(
                        text.contains(expected),
                        "{target:?} contains {expected:?}: {text:?}"
                    );
                }
                Observation::Shown(target, expected) => {
                    assert_eq!(self.0.shown(target).await, expected, "{target:?}");
                }
                Observation::Checked(target, expected) => {
                    assert_eq!(self.0.checked(target).await, Some(expected), "{target:?}");
                }
                Observation::Selected(target, expected) => {
                    assert_eq!(self.0.selected(target).await, Some(expected), "{target:?}");
                }
                Observation::Focused(target) => {
                    assert!(self.0.focused(target).await, "Focus is on {target:?}");
                }
                Observation::InView(target, expected) => {
                    assert_eq!(self.0.in_view(target).await, expected, "{target:?}");
                }
                Observation::AccessibleText(text, expected) => {
                    assert_eq!(self.0.accessible_text(text).await, expected, "{text:?}");
                }
                Observation::Priority(target, expected) => {
                    assert_eq!(self.0.priority(target).await, Some(expected), "{target:?}");
                }
                Observation::Value(target, expected) => {
                    assert_eq!(
                        self.0.value(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Draft(target, expected) => {
                    assert_eq!(
                        self.0.draft(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Fallback(target, expected) => {
                    assert_eq!(
                        self.0.fallback(target).await.as_deref(),
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::NoFallback(target) => {
                    assert_eq!(self.0.fallback(target).await, None, "{target:?}");
                }
                Observation::Media(target, expected) => {
                    assert_eq!(self.0.media(target).await, Some(expected), "{target:?}");
                }
                Observation::ClipboardContains(expected) => {
                    let text = self.0.clipboard().await.expect("Read the copied text");
                    assert!(text.contains(expected), "{text:?}");
                }
                Observation::Guide(target) => {
                    assert!(
                        self.0.guide(target).await.is_some(),
                        "Select a named guide in {target:?}"
                    );
                }
            }
        }
    }
}
