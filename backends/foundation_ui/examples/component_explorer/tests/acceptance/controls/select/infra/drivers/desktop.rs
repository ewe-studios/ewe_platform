//! Read the actual Select controls in the Explorer window.

use std::{future::Future, pin::Pin};

use foundation_ui::gpui::inspection::ElementCollection;
use foundation_ui_native::infrastructure::testing::desktop::DesktopFormOptions;

use super::super::super::protocol::{Action, Field, SelectProtocol, Selection, VisibleOption};
use crate::infra::{
    CheckboxState, DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation,
    WindowRequest, WindowStep,
};

fn selector(id: &str, role: ElementRole) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role,
        require_bounds: true,
        border: None,
    }
}

fn press(id: &str) -> WindowStep {
    WindowStep::Press { id: id.into() }
}

fn prefix(field: Field) -> &'static str {
    match field {
        Field::Country => "select-country",
        Field::Fruit => "select-fruit",
        Field::Locked => "select-locked",
        Field::Interface => "select-interface",
        Field::Compact => "select-compact",
        Field::Language => "select-language",
        Field::Empty => "select-empty",
        Field::Region => "select-region",
    }
}

fn steps(field: Field, action: &Action<'_>) -> Vec<WindowStep> {
    let base = prefix(field);
    match action {
        Action::Open | Action::TryLocked => vec![press(&format!("{base}-trigger"))],
        Action::FocusSearch => vec![press(&format!("{base}-query"))],
        Action::Search(query) => vec![WindowStep::TypeText {
            text: (*query).into(),
        }],
        Action::Choose(value) => vec![press(&format!("{base}-{}", value.to_lowercase()))],
        Action::EnterPhone(number) => vec![
            press("select-phone"),
            WindowStep::TypeText {
                text: (*number).into(),
            },
        ],
        Action::Clear => vec![press("select-clear-country")],
        Action::Enlarge => vec![press("select-size-large")],
        Action::Lock => vec![press("select-disabled")],
        Action::Reset => vec![press("select-reset")],
    }
}

fn request(field: Field, action: Option<&Action<'_>>) -> WindowRequest {
    use ElementRole::{Button, RadioButton, Text, TextField};
    let base = prefix(field);
    let mut request = WindowRequest {
        required: vec![selector(&format!("{base}-trigger"), Button)],
        collect: [
            ("", RadioButton),
            ("query", TextField),
            ("empty", Text),
            ("group-", Text),
        ]
        .into_iter()
        .map(|(suffix, role)| ElementCollection {
            id_prefix: format!("{base}-{suffix}"),
            role,
        })
        .collect(),
        steps: action.map_or_else(Vec::new, |a| steps(field, a)),
        ..WindowRequest::default()
    };
    if matches!(field, Field::Country | Field::Interface) {
        request
            .required
            .push(selector(&format!("{base}-summary"), Text));
    }
    if matches!(field, Field::Region) {
        request.required.push(selector("select-phone", TextField));
    }
    request
}

fn read(field: Field, window: &WindowObservation) -> Selection {
    let base = prefix(field);
    let trigger = &window.elements[&format!("{base}-trigger")];
    let bounds = trigger.bounds.expect("Measure the current choice");
    let text = |id: &str| window.elements.get(id).map(|entry| entry.text.clone());
    let base_prefix = format!("{base}-");
    let results: Vec<_> = window
        .elements
        .iter()
        .filter(|(id, row)| {
            id.starts_with(&base_prefix) && row.role == Some(ElementRole::RadioButton)
        })
        .map(|(_, row)| VisibleOption {
            label: row.text.clone(),
            selected: match row.state {
                Some(CheckboxState::Checked) => Some(true),
                Some(CheckboxState::Unchecked) => Some(false),
                _ => None,
            },
            width: row.bounds.map(|bounds| bounds.width),
        })
        .collect();
    let groups = window
        .elements
        .iter()
        .filter(|(id, _)| id.starts_with(&format!("{base}-group-")) && id.ends_with("-heading"))
        .map(|(_, heading)| heading.text.clone())
        .collect();
    let empty = text(&format!("{base}-empty"));
    let open = !results.is_empty()
        || empty.is_some()
        || window.elements.contains_key(&format!("{base}-query"));
    Selection {
        title: trigger.text.clone(),
        open,
        width: bounds.width,
        height: bounds.height,
        enabled: trigger.enabled,
        groups,
        results,
        empty,
        summary: text(&format!("{base}-summary")),
        phone: text("select-phone"),
    }
}

impl SelectProtocol for DesktopDriver {
    async fn open_example_and_observe(&mut self, field: Field) -> Selection {
        self.open_example(Example::Select).await;
        read(field, &self.observe(request(field, None)).await)
    }
    fn act_and_observe<'a>(
        &'a mut self,
        field: Field,
        action: Action<'a>,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + 'a>> {
        Box::pin(async move {
            let action_request = request(field, Some(&action));
            let interval = DesktopFormOptions::default().interval;
            if matches!(action, Action::TryLocked | Action::FocusSearch) {
                return read(field, &self.observe(action_request).await);
            }
            let before = self.observe(request(field, None)).await;
            let after = self
                .observe_until(action_request, interval, |after| {
                    changed(field, &action, &before, after)
                })
                .await;
            read(field, &after)
        })
    }
}

// Wait for the product to publish an update before the scenario checks its value.
fn changed(
    field: Field,
    action: &Action<'_>,
    before: &WindowObservation,
    after: &WindowObservation,
) -> bool {
    let trigger = format!("{}-trigger", prefix(field));
    let before_trigger = &before.elements[&trigger];
    let after_trigger = &after.elements[&trigger];
    match action {
        Action::Search(_) => !before.elements.keys().eq(after.elements.keys()),
        Action::Open | Action::Choose(_) => {
            !before.elements.keys().eq(after.elements.keys())
                || before_trigger.text != after_trigger.text
        }
        Action::Clear | Action::Reset => before_trigger.text != after_trigger.text,
        Action::Lock => before_trigger.enabled != after_trigger.enabled,
        Action::Enlarge => {
            before_trigger.bounds.map(|b| b.height) != after_trigger.bounds.map(|b| b.height)
        }
        Action::EnterPhone(_) => {
            before.elements["select-phone"].text != after.elements["select-phone"].text
        }
        Action::TryLocked | Action::FocusSearch => false,
    }
}
