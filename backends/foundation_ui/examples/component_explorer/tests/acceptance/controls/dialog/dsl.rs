//! Verify the observed result of each Dialog action.

use super::protocol::{Action, DialogPanel, Layout, Target};

#[derive(Clone, Copy)]
pub(super) enum Observation {
    Closed(Target, &'static str),
    Visible(Target, bool),
    Focused(Target),
    Checked(Target, bool),
    DraftContains(Target, char),
    DraftValue(Target, &'static str),
    DraftPreserved,
    Text(Target, &'static str),
    Selected(Target, bool),
    Clipboard(&'static str),
    Geometry(Layout),
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub then: &'static [Observation],
}

pub(super) struct Example {
    pub steps: &'static [Step],
}

pub(super) struct DialogSteps<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: DialogPanel> DialogSteps<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given(&mut self, prefix: &[Step]) {
        for step in prefix {
            self.when(step).await;
            self.then(step.then).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) {
        self.panel.act(step.action).await;
    }

    pub(super) async fn then(&mut self, observations: &[Observation]) {
        for observation in observations {
            match *observation {
                Observation::Closed(opener, result) => {
                    assert!(self.panel.closed().await, "Hide dialog content");
                    if self.panel.supports_focus_restore() {
                        assert!(
                            self.panel.focused(opener).await,
                            "Restore focus to {opener:?}"
                        );
                    } else {
                        assert!(
                            self.panel.visible(opener).await,
                            "Keep opener visible {opener:?}"
                        );
                    }
                    assert_eq!(
                        self.panel.text(Target::Result).await.as_deref(),
                        Some(result)
                    );
                }
                Observation::Visible(target, expected) => {
                    assert_eq!(self.panel.visible(target).await, expected, "{target:?}");
                }
                Observation::Focused(target) => {
                    if self.panel.supports_focus_restore() {
                        assert!(self.panel.focused(target).await, "Focus {target:?}");
                    } else {
                        assert!(self.panel.visible(target).await, "Show {target:?}");
                    }
                }
                Observation::Checked(target, expected) => {
                    assert_eq!(
                        self.panel.checked(target).await,
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::DraftContains(target, character) => {
                    assert!(
                        self.panel
                            .draft(target)
                            .await
                            .expect("Read the draft")
                            .contains(character),
                        "{target:?} contains {character}"
                    );
                }
                Observation::DraftValue(target, value) => {
                    assert_eq!(
                        self.panel.draft(target).await.as_deref(),
                        Some(value),
                        "{target:?}"
                    );
                }
                Observation::DraftPreserved => {
                    assert!(
                        self.panel.saved_draft_preserved().await,
                        "Keep the unsent draft"
                    );
                }
                Observation::Text(target, value) => {
                    assert_eq!(
                        self.panel.text(target).await.as_deref(),
                        Some(value),
                        "{target:?}"
                    );
                }
                Observation::Selected(target, value) => {
                    assert_eq!(self.panel.selected(target).await, Some(value), "{target:?}");
                }
                Observation::Clipboard(value) => {
                    assert_eq!(self.panel.clipboard().await.as_deref(), Some(value));
                }
                Observation::Geometry(layout) => {
                    assert!(self.panel.layout(layout).await, "{layout:?}");
                }
            }
        }
    }
}
