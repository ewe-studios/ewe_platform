use super::protocol::{CalendarPanel, Input, Item};

#[derive(Debug)]
pub(super) enum Observation {
    Accepted(bool),
    Visible(Item, bool),
    Selected(Item, bool),
    Focused(Item),
    Text(Item, &'static str),
    Value(Item, &'static str),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub input: Input,
    pub observations: &'static [Observation],
}

pub(super) struct Calendar<'a, D>(&'a mut D);

impl<'a, D: CalendarPanel> Calendar<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given(&mut self, prior: &[Step]) {
        for step in prior {
            let accepted = self.when(step).await;
            self.then(step, accepted).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) -> bool {
        self.0.act(step.input).await
    }

    pub(super) async fn then(&mut self, step: &Step, accepted: bool) {
        for observation in step.observations {
            use Observation::*;
            match *observation {
                Accepted(expected) => assert_eq!(accepted, expected, "{:?}", step.input),
                Visible(item, expected) => {
                    assert_eq!(self.0.visible(item).await, expected, "{observation:?}");
                }
                Selected(item, expected) => {
                    assert_eq!(
                        self.0.selected(item).await,
                        Some(expected),
                        "{observation:?}"
                    );
                }
                Focused(item) => assert!(self.0.focused(item).await, "{observation:?}"),
                Text(item, expected) => {
                    assert_eq!(
                        self.0.text(item).await.as_deref(),
                        Some(expected),
                        "{observation:?}"
                    );
                }
                Value(item, expected) => {
                    assert_eq!(
                        self.0.value(item).await.as_deref(),
                        Some(expected),
                        "{observation:?}"
                    );
                }
            }
        }
    }
}
