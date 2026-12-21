use super::protocol::{CalendarPanel, Check, Input, Item};

#[derive(Debug)]
pub(super) enum Observation {
    Accepted(bool),
    Focused(Item),
    Expect(Check),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub input: Input,
    pub observations: &'static [Observation],
}

pub(super) struct Calendar<'a, D>(pub(super) &'a mut D);

impl<D: CalendarPanel> Calendar<'_, D> {
    pub(super) async fn given(&mut self, steps: &[Step]) {
        for step in steps {
            let accepted = self.when(step).await;
            self.then(step, accepted).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) -> bool {
        self.0.act(step.input).await
    }

    pub(super) async fn then(&mut self, step: &Step, accepted: bool) {
        for observation in step.observations {
            match *observation {
                Observation::Accepted(expected) => {
                    assert_eq!(accepted, expected, "{:?}", step.input);
                }
                Observation::Focused(item) => {
                    assert!(self.0.focused(item).await, "{observation:?}");
                }
                Observation::Expect(check) => self.0.verify(check).await,
            }
        }
    }
}
