//! Provide reusable assertion steps for the `AlertDialog` specification.

use super::protocol::{Action, AlertDialogPanel, Gallery, Layout, Rect, Target};

#[allow(dead_code)]
pub(super) struct Steps<D>(pub D);
#[allow(dead_code)]
pub(super) struct Example {
    pub id: &'static str,
    pub heading: &'static str,
    pub description: &'static str,
    pub trigger: &'static str,
    pub title: Option<&'static str>,
    pub body: &'static str,
    pub cancel: Option<&'static str>,
    pub action: &'static str,
}

#[allow(dead_code)]
pub(super) fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 2.,
        "Expected {expected} pixels, got {actual}"
    );
}

#[allow(dead_code)]
impl<D: Gallery> Steps<D> {
    pub fn rect(&self, id: &str) -> Rect {
        let r = self.0.bounds(id).unwrap_or_else(|| panic!("Measure {id}"));
        assert!(r.width > 0. && r.height > 0., "Empty {id}");
        r
    }
    pub fn read(&mut self, id: &str, value: &str) -> Rect {
        assert_eq!(self.0.text(id).as_deref(), Some(value), "{id}");
        self.rect(id)
    }
    fn optional(&mut self, id: &str, value: Option<&str>) {
        if let Some(label) = value {
            self.read(id, label);
        } else {
            assert!(self.0.bounds(id).is_none(), "Unexpected {id}");
            assert_eq!(self.0.text(id), None, "Unexpected {id}");
        }
    }
    pub fn open(&mut self, e: &Example) {
        self.optional("alert-dialog-result", None);
        self.read(e.id, e.trigger);
        self.0.click(e.id);
        self.prompt(e);
    }
    pub fn prompt(&mut self, e: &Example) {
        let modal = self.rect("alert-dialog-modal");
        let permission = e.trigger == "Request Permission";
        // Dialog applies its width property after the story style.
        near(modal.width, 448.);
        near(modal.middle(), 1141. / 2.);
        near(modal.y + modal.height / 2., 2000. / 2.);
        assert!(modal.bottom() <= 2000.);
        self.optional("alert-dialog-title", e.title);
        let body = self.read("alert-dialog-message", e.body);
        if e.title.is_some() {
            assert!(self.rect("alert-dialog-title").bottom() <= body.y);
        }
        let footer = self.rect("alert-dialog-footer");
        assert!(
            body.y >= modal.y
                && body.bottom() <= footer.y
                && footer.bottom() <= modal.bottom() + 1.
        );
        self.optional("alert-dialog-cancel", e.cancel);
        let action = self.read("alert-dialog-confirm", e.action);
        assert!(action.y >= footer.y && action.bottom() <= footer.bottom() + 1.);
        if e.cancel.is_some() {
            let cancel = self.rect("alert-dialog-cancel");
            if permission {
                near(cancel.y - action.bottom(), 8.);
                near(action.width, footer.width);
                near(cancel.width, footer.width);
                near(action.middle(), modal.middle());
                near(cancel.middle(), modal.middle());
            } else {
                near(action.x - cancel.x - cancel.width, 8.);
                near(cancel.y, action.y);
                if matches!(e.trigger, "Delete Account" | "Install Update") {
                    near(cancel.width, action.width);
                    near(cancel.x, footer.x);
                    near(action.x + action.width, footer.x + footer.width);
                }
            }
        } else if e.action == "Sign in" {
            near(action.width, footer.width);
        }
        if e.trigger == "Delete Account" {
            assert_eq!(self.0.color("alert-dialog-confirm"), "#EF4444");
        }
        if e.trigger == "Discard Draft" {
            near(footer.width, modal.width);
            near(action.width, self.rect("alert-dialog-cancel").width);
            near(footer.x + footer.width - action.x - action.width, 16.);
            near(action.y - footer.y, 17.);
        }
        if matches!(e.trigger, "Delete File" | "Discard Draft") {
            assert_eq!(self.0.color("alert-dialog-confirm"), "#EF4444");
        }
        let icon = "alert-dialog-icon";
        match e.trigger {
            "Request Permission" => {
                assert_eq!(self.0.icon(icon), "triangle-alert.svg");
                assert_eq!(self.0.color(icon), "#EAB308");
                let r = self.rect(icon);
                near(r.width, 40.);
                near(r.height, 40.);
                near(r.middle(), modal.middle());
                assert!(r.bottom() <= self.rect("alert-dialog-title").y);
            }
            "Delete File" => {
                assert_eq!(self.0.icon(icon), "info.svg");
                assert_eq!(self.0.color(icon), "#EF4444");
                let r = self.rect(icon);
                let title = self.rect("alert-dialog-title");
                assert!(r.x + r.width <= title.x);
                near(r.y, title.y);
            }
            _ => assert!(self.0.bounds(icon).is_none()),
        }
        if e.trigger == "Close During Sync" {
            assert_eq!(self.0.icon("alert-dialog-cross-icon"), "close.svg");
            let cross = self.rect("alert-dialog-cross");
            assert!(cross.x > modal.middle() && cross.y < body.y);
        } else {
            assert!(self.0.bounds("alert-dialog-cross").is_none());
        }
    }
    pub fn click_background(&mut self, background: &Example) {
        let target = self.rect(background.id);
        assert!(target.y > self.rect("alert-dialog-modal").bottom());
        self.0.click(background.id);
    }
    pub fn closed(&mut self, e: &Example, result: Option<&str>) {
        for id in [
            "alert-dialog-modal",
            "alert-dialog-message",
            "alert-dialog-confirm",
            "alert-dialog-cancel",
        ] {
            assert!(self.0.bounds(id).is_none(), "Still visible: {id}");
        }
        assert_eq!(self.0.focus(), e.id, "Return focus to the trigger");
        self.optional("alert-dialog-result", result);
        self.read(e.id, e.trigger);
    }
    pub fn remains(&mut self, e: &Example, result: Option<&str>) {
        self.prompt(e);
        self.optional("alert-dialog-result", result);
    }
}

/// Observe the outcome of each `AlertDialog` step on live hosts.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(super) enum Observation {
    Closed(Target, Option<&'static str>),
    Visible(Target, bool),
    Text(Target, &'static str),
    Layout(Layout),
}

#[allow(dead_code)]
pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub then: &'static [Observation],
}

#[allow(dead_code)]
pub(super) struct AlertDialogExample {
    pub steps: &'static [Step],
}

#[allow(dead_code)]
pub(super) struct AlertDialogSteps<'a, D> {
    panel: &'a mut D,
}

#[allow(dead_code)]
impl<'a, D: AlertDialogPanel> AlertDialogSteps<'a, D> {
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
                    assert!(self.panel.closed().await, "Hide alert dialog modal");
                    assert!(
                        self.panel.opener_restored(opener).await,
                        "Restore opener {opener:?}"
                    );
                    match result {
                        Some(expected) => {
                            assert_eq!(
                                self.panel.text(Target::Result).await.as_deref(),
                                Some(expected),
                                "Expected result text {expected:?}"
                            );
                        }
                        None => {
                            assert!(
                                !self.panel.visible(Target::Result).await,
                                "Expected no alert-dialog-result"
                            );
                        }
                    }
                }
                Observation::Visible(target, expected) => {
                    assert_eq!(self.panel.visible(target).await, expected, "{target:?}");
                }
                Observation::Text(target, value) => {
                    assert_eq!(
                        self.panel.text(target).await.as_deref(),
                        Some(value),
                        "{target:?}"
                    );
                }
                Observation::Layout(layout) => {
                    assert!(self.panel.layout(layout).await, "{layout:?}");
                }
            }
        }
    }
}
