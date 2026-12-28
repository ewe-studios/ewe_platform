//! Set up the examples and check the results through the protocol.

pub(super) use super::protocol::Start;
use super::protocol::{Action, History, Input, Reading, Request, SettingsForms, Target};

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

impl Step {
    fn input(&self) -> Input {
        let requests = self
            .observations
            .iter()
            .map(|&observation| match observation {
                Observation::Text(t, _)
                | Observation::Contains(t, _)
                | Observation::EndsWith(t, _)
                | Observation::NumberAbove(t, _)
                | Observation::EscapeHint(t) => Request::Text(t),
                Observation::Value(t, _) => Request::Value(t),
                Observation::Selected(t, _) => Request::Selected(t),
                Observation::Focused(t) => Request::Focused(t),
                Observation::Shown(t, _) => Request::Shown(t),
                Observation::CustomerRetained => Request::Customer,
                Observation::FocusRefused => Request::Accepted,
            })
            .collect();
        Input {
            action: self.action,
            requests,
        }
    }
}

pub(super) struct SettingsFormsDsl<'a, D> {
    driver: &'a mut D,
    prior: &'a [Step],
    trigger: &'a Step,
    history: History,
}

impl<'a, D: SettingsForms> SettingsFormsDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D, steps: &'a [Step], name: &str) -> Self {
        let index = steps
            .iter()
            .position(|step| step.name == name)
            .expect("Find the named scenario");
        let (prior, remaining) = steps.split_at(index);
        Self {
            driver,
            prior,
            trigger: &remaining[0],
            history: History::default(),
        }
    }

    pub(super) fn given_the_starting_view_and_prior_inputs(&mut self, start: Start) {
        let prior = self.prior.iter().map(Step::input).collect();
        self.history = self.driver.prepare(start, prior);
    }

    pub(super) fn when_i_perform_the_named_action(&mut self) {
        self.history
            .records
            .push(self.driver.perform(self.trigger.input()));
    }

    pub(super) fn then_the_observations_match_the_example(self) {
        for (target, opened) in self.history.setup {
            assert!(opened, "Open {target:?}");
        }
        assert_eq!(self.history.records.len(), self.prior.len() + 1);
        for (step, record) in self
            .prior
            .iter()
            .chain(std::iter::once(self.trigger))
            .zip(self.history.records)
        {
            let refused = step
                .observations
                .iter()
                .any(|value| matches!(value, Observation::FocusRefused));
            assert_eq!(
                record.accepted, !refused,
                "Input result for {:?}",
                record.action
            );
            assert_eq!(step.observations.len(), record.readings.len());
            for (&expected, actual) in step.observations.iter().zip(record.readings) {
                match (expected, actual) {
                    (Observation::Text(t, want), Reading::Text(text)) => {
                        assert_eq!(text.as_deref(), Some(want), "{t:?}");
                    }
                    (Observation::Value(t, want), Reading::Value(value)) => {
                        assert_eq!(value.as_deref(), want, "{t:?}");
                    }
                    (Observation::Selected(t, want), Reading::Selected(value)) => {
                        assert_eq!(value, Some(want), "{t:?}");
                    }
                    (Observation::Focused(t), Reading::Focused(focused)) => {
                        assert!(focused, "Focus stays on {t:?}");
                    }
                    (Observation::Shown(t, want), Reading::Shown(shown)) => {
                        assert_eq!(shown, want, "Visibility of {t:?}");
                    }
                    (Observation::EndsWith(t, suffix), Reading::Text(Some(text))) => assert!(
                        text.ends_with(suffix),
                        "{t:?} ends with {suffix:?}. Read {text:?}"
                    ),
                    (Observation::EscapeHint(_), Reading::Text(Some(escape))) => assert!(
                        escape.eq_ignore_ascii_case("escape")
                            || escape.eq_ignore_ascii_case("esc")
                            || escape == "⎋",
                        "Display an Escape key hint. Read {escape:?}"
                    ),
                    (Observation::Contains(t, want), Reading::Text(Some(text))) => assert!(
                        text.contains(want),
                        "{t:?} includes {want:?}. Read {text:?}"
                    ),
                    (Observation::NumberAbove(t, minimum), Reading::Text(Some(text))) => {
                        let number = text.parse::<u32>().expect("Read the numeric result");
                        assert!(number > minimum, "{t:?} exceeds {minimum}. Read {number}");
                    }
                    (Observation::CustomerRetained, Reading::Customer(current)) => assert_eq!(
                        current, self.history.customer,
                        "Keep the customer name after the invalid edit"
                    ),
                    (Observation::FocusRefused, Reading::Accepted(accepted)) => {
                        assert!(!accepted, "Focus is refused");
                    }
                    _ => panic!("Missing observation for {:?}", record.action),
                }
            }
        }
    }
}
