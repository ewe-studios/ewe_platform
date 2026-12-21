//! Apply prerequisites once and check the observed outcome of the trigger.

use super::protocol::{Action, Media, Priority, SampleRoutes, Target};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Debug)]
enum Reading {
    Text(Option<String>),
    Flag(Option<bool>),
    Media(Option<Media>),
    Priority(Option<Priority>),
}

type Recorded = Vec<(Observation, Reading)>;
struct Visit {
    card: Result<(), String>,
    example: Result<(), String>,
    readings: Vec<(&'static [Observation], Recorded)>,
}
pub(crate) struct SampleSteps<'a, D> {
    driver: &'a mut D,
    saved: Recorded,
    actions: Vec<(Action, bool)>,
    visit: Option<Visit>,
    action: Option<(Action, bool)>,
    carousel: Option<Result<(), String>>,
}

impl<'a, D: SampleRoutes> SampleSteps<'a, D> {
    pub(crate) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            saved: Vec::new(),
            actions: Vec::new(),
            visit: None,
            action: None,
            carousel: None,
        }
    }

    pub(super) async fn given(&mut self, prior: &[Step]) {
        for step in prior {
            let accepted = self.when(step.action).await;
            Self::assert_action(step.action, accepted);
            self.observe(step.observations).await;
        }
    }

    pub(super) async fn when(&mut self, action: Action) -> bool {
        self.driver
            .act(action)
            .await
            .unwrap_or_else(|error| panic!("{action:?} failed: {error}"))
    }

    fn assert_action(action: Action, accepted: bool) {
        assert_eq!(accepted, !matches!(action, Action::Reject(_)), "{action:?}");
    }

    async fn save(&mut self, observations: &[Observation]) {
        self.saved.clear();
        for &observation in observations {
            let reading = match observation {
                Observation::Text(t, _)
                | Observation::DifferentText(t, _)
                | Observation::StartsWith(t, _)
                | Observation::Contains(t, _) => Reading::Text(self.driver.text(t).await),
                Observation::Shown(t, _) => Reading::Flag(Some(self.driver.shown(t).await)),
                Observation::Checked(t, _) => Reading::Flag(self.driver.checked(t).await),
                Observation::Selected(t, _) => Reading::Flag(self.driver.selected(t).await),
                Observation::Focused(t) => Reading::Flag(Some(self.driver.focused(t).await)),
                Observation::InView(t, _) => Reading::Flag(Some(self.driver.in_view(t).await)),
                Observation::AccessibleText(..) => {
                    Reading::Text(self.driver.accessible_text().await)
                }
                Observation::Priority(t, _) => Reading::Priority(self.driver.priority(t).await),
                Observation::Value(t, _) => Reading::Text(self.driver.value(t).await),
                Observation::Draft(t, _) => Reading::Text(self.driver.draft(t).await),
                Observation::Fallback(t, _) | Observation::NoFallback(t) => {
                    Reading::Text(self.driver.fallback(t).await)
                }
                Observation::Media(t, _) => Reading::Media(self.driver.media(t).await),
                Observation::ClipboardContains(_) => Reading::Text(self.driver.clipboard().await),
                Observation::Guide(t) => Reading::Text(self.driver.guide(t).await),
            };
            self.saved.push((observation, reading));
        }
    }
    fn check_saved(&self, expected: &[Observation]) {
        self.check_actions();
        Self::check_readings(&self.saved, expected);
    }
    fn check_actions(&self) {
        for (action, accepted) in &self.actions {
            Self::assert_action(*action, *accepted);
        }
    }
    fn check_readings(saved: &Recorded, expected: &[Observation]) {
        assert_eq!(saved.len(), expected.len());
        for ((observed, reading), expected) in saved.iter().zip(expected) {
            assert_eq!(observed, expected);
            let matches = match (*observed, reading) {
                (
                    Observation::Text(_, e)
                    | Observation::Value(_, e)
                    | Observation::Draft(_, e)
                    | Observation::Fallback(_, e),
                    Reading::Text(v),
                ) => v.as_deref() == Some(e),
                (Observation::DifferentText(_, e), Reading::Text(v)) => v.as_deref() != Some(e),
                (Observation::StartsWith(_, e), Reading::Text(Some(v))) => v.starts_with(e),
                (
                    Observation::Contains(_, e) | Observation::ClipboardContains(e),
                    Reading::Text(Some(v)),
                ) => v.contains(e),
                (
                    Observation::Shown(_, e)
                    | Observation::Checked(_, e)
                    | Observation::Selected(_, e)
                    | Observation::InView(_, e),
                    Reading::Flag(Some(v)),
                ) => *v == e,
                (Observation::Focused(_), Reading::Flag(Some(true)))
                | (Observation::NoFallback(_), Reading::Text(None))
                | (Observation::Guide(_), Reading::Text(Some(_))) => true,
                (Observation::AccessibleText(text, e), Reading::Text(Some(v))) => {
                    v.contains(text) == e
                }
                (Observation::Priority(_, e), Reading::Priority(Some(v))) => *v == e,
                (Observation::Media(_, e), Reading::Media(Some(v))) => *v == e,
                _ => false,
            };
            assert!(matches, "{expected:?} observed {reading:?}");
        }
    }
    async fn observe(&mut self, observations: &[Observation]) {
        self.save(observations).await;
        self.check_saved(observations);
    }
}
mod routes;

use super::desktop::sample_steps;

pub(super) struct SampleCase<'a, D> {
    steps: SampleSteps<'a, D>,
    prior: &'a [Step],
    trigger: &'a Step,
    accepted: Option<bool>,
}
impl<'a, D: SampleRoutes> SampleCase<'a, D> {
    pub(super) fn named(driver: &'a mut D, steps: &'a [Step], name: &str) -> Self {
        let index = steps
            .iter()
            .position(|step| step.name == Some(name))
            .expect("Find the named sample scenario");
        Self {
            steps: SampleSteps::new(driver),
            prior: &steps[..index],
            trigger: &steps[index],
            accepted: None,
        }
    }
    pub(super) async fn given_i_complete_the_previous_steps(&mut self) {
        self.steps.given(self.prior).await;
    }
    pub(super) async fn when_i_take_the_named_action(&mut self) {
        self.accepted = Some(self.steps.when(self.trigger.action).await);
        self.steps.save(self.trigger.observations).await;
    }
    pub(super) fn then_i_see_the_expected_result(&self) {
        SampleSteps::<D>::assert_action(
            self.trigger.action,
            self.accepted.expect("Activate the sample first"),
        );
        self.steps.check_saved(self.trigger.observations);
    }
}
fn expected(example: &str, name: &str) -> &'static [Observation] {
    sample_steps(example)
        .iter()
        .find(|step| step.name == Some(name))
        .expect("Find named outcome")
        .observations
}
pub(crate) fn sample_actions(example: &str) -> impl Iterator<Item = Action> {
    sample_steps(example).iter().map(|step| step.action)
}

pub(crate) async fn observe_sample_step(
    desktop: &mut impl SampleRoutes,
    example: &str,
    name: &str,
) {
    let step = sample_steps(example)
        .iter()
        .find(|step| step.name == Some(name))
        .expect("Find the named sample scenario");
    SampleSteps::new(desktop).observe(step.observations).await;
}

pub(crate) async fn replay_sample_after_opening(
    desktop: &mut impl SampleRoutes,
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
