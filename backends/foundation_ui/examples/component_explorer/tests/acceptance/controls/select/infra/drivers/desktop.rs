//! Read the actual Select controls in the Explorer window.

use std::{future::Future, pin::Pin};

use foundation_ui::gpui::inspection::ElementCollection;
use foundation_ui_native::infrastructure::testing::desktop::DesktopFormOptions;

use super::super::super::protocol::{
    Action, Caption, Field, Section, SelectProtocol, Selection, VisibleOption,
};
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
        Action::Enlarge => vec![press("select-size"), press("select-size-large")],
        Action::Lock => vec![press("select-options"), press("select-disabled")],
        Action::Dismiss => vec![press("panel-description")],
    }
}

fn request(field: Field, action: Option<&Action<'_>>) -> WindowRequest {
    use ElementRole::{Button, RadioButton, Text, TextField};
    let base = prefix(field);
    WindowRequest {
        required: vec![
            selector(&format!("{base}-trigger"), Button),
            selector("panel-back", Button),
            selector("panel-description", Text),
        ],
        collect: [RadioButton, TextField, Text, Button, ElementRole::Image]
            .into_iter()
            .map(|role| ElementCollection {
                id_prefix: "select-".into(),
                role,
            })
            .chain([ElementCollection {
                id_prefix: "panel-title".into(),
                role: Text,
            }])
            .collect(),
        steps: action.map_or_else(Vec::new, |a| steps(field, a)),
        ..WindowRequest::default()
    }
}

fn read(field: Field, window: &WindowObservation) -> Selection {
    let base = prefix(field);
    let trigger = &window.elements[&format!("{base}-trigger")];
    let bounds = trigger.bounds.expect("Measure the current choice");
    let text = |id: &str| window.elements.get(id).map(|entry| entry.text.clone());
    let base_prefix = format!("{base}-");
    let mut results: Vec<_> = window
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
            width: row.bounds.expect("Measure option").width,
            top: row.bounds.expect("Locate option").y,
        })
        .collect();
    results.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut entries: Vec<_> = window
        .elements
        .iter()
        .filter(|(id, _)| id.starts_with("select-"))
        .collect();
    entries.sort_by(|(_, a), (_, b)| match (a.bounds, b.bounds) {
        (Some(a), Some(b)) => a.y.total_cmp(&b.y),
        (a, b) => a.is_none().cmp(&b.is_none()),
    });
    let reports = entries
        .iter()
        .filter(|(id, _)| id.ends_with("-summary") || id.as_str() == "select-other-text")
        .map(|(_, v)| v.text.clone())
        .collect();
    let triggers = entries
        .iter()
        .filter(|(id, v)| id.ends_with("-trigger") && v.role == Some(ElementRole::Button))
        .map(|(_, v)| (v.text.clone(), v.enabled))
        .collect();
    let caption = |id: &str| {
        window
            .elements
            .get(id)
            .filter(|entry| entry.role == Some(ElementRole::Text))
            .map(|entry| Caption {
                text: entry.text.clone(),
                position: entry
                    .bounds
                    .filter(|b| b.width > 0. && b.height > 0.)
                    .map(|b| (b.x, b.y)),
            })
    };
    let mut sections = vec![Section {
        key: "panel".into(),
        heading: caption("panel-title"),
        description: caption("panel-description"),
    }];
    for (id, _) in &entries {
        if let Some(key) = id
            .strip_suffix("-heading")
            .filter(|key| !key.contains("-group-"))
        {
            sections.push(Section {
                key: key.into(),
                heading: caption(id),
                description: caption(&format!("{key}-description")),
            });
        }
    }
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
        reports,
        triggers,
        sections,
        send: text("select-send"),
        phone: text("select-phone"),
    }
}

impl SelectProtocol for DesktopDriver {
    fn open_example_and_observe(
        &mut self,
        field: Field,
    ) -> Pin<Box<dyn Future<Output = Selection> + Send + '_>> {
        Box::pin(async move {
            self.open_example(Example::Select).await;
            read(field, &self.observe(request(field, None)).await)
        })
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
    let base = format!("{}-", prefix(field));
    let trigger = format!("{base}trigger");
    let field_changed = || {
        !before
            .elements
            .keys()
            .filter(|id| id.starts_with(&base))
            .eq(after.elements.keys().filter(|id| id.starts_with(&base)))
    };
    let before_trigger = &before.elements[&trigger];
    let after_trigger = &after.elements[&trigger];
    match action {
        Action::Search(query) => {
            after
                .elements
                .get(&format!("{}-query", prefix(field)))
                .is_some_and(|entry| entry.text == *query)
                && field_changed()
        }
        Action::Open | Action::Choose(_) => {
            field_changed() || before_trigger.text != after_trigger.text
        }
        Action::Dismiss => !after
            .elements
            .contains_key(&format!("{}-empty", prefix(field))),
        Action::Clear => before_trigger.text != after_trigger.text,
        Action::Lock => before_trigger.enabled != after_trigger.enabled,
        Action::Enlarge => {
            before_trigger.bounds.map(|b| b.height) != after_trigger.bounds.map(|b| b.height)
        }
        Action::EnterPhone(number) => after.elements["select-phone"].text == *number,
        Action::TryLocked | Action::FocusSearch => false,
    }
}
