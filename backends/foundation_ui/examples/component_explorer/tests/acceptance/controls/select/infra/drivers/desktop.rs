//! Read the actual Select controls in the Explorer window.

use super::super::super::protocol::{Action, Field, SelectProtocol, Selection};
use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
    WindowStep,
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
        Action::Search(query) => vec![
            press(&format!("{base}-query")),
            WindowStep::TypeText {
                text: (*query).into(),
            },
        ],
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

fn options(field: Field) -> &'static [&'static str] {
    match field {
        Field::Fruit => &[
            "apple",
            "pear",
            "orange",
            "banana",
            "grape",
            "pineapple",
            "watermelon",
            "avocado",
        ],
        Field::Country => &["ar", "ca"],
        Field::Interface | Field::Compact => &["gpui", "iced"],
        Field::Language => &["rust", "go", "cpp", "javascript"],
        Field::Region => &["cn", "jp"],
        Field::Locked => &["apple"],
        Field::Empty => &[],
    }
}

fn request(field: Field, action: Option<Action<'_>>) -> WindowRequest {
    use ElementRole::{Button, RadioButton, Text, TextField};
    let base = prefix(field);
    let mut request = WindowRequest {
        required: vec![selector(&format!("{base}-trigger"), Button)],
        steps: action.as_ref().map_or_else(Vec::new, |a| steps(field, a)),
        ..WindowRequest::default()
    };
    let open = matches!(action, Some(Action::Open | Action::Search(_)));
    if matches!(
        field,
        Field::Country | Field::Fruit | Field::Locked | Field::Language
    ) {
        let query = selector(&format!("{base}-query"), TextField);
        if open {
            request.required.push(query)
        } else {
            request.absent.push(query)
        }
    }
    if matches!(field, Field::Country | Field::Interface) {
        request
            .required
            .push(selector(&format!("{base}-summary"), Text));
    }
    if matches!(action, Some(Action::EnterPhone(_) | Action::Choose(_)))
        && matches!(field, Field::Region)
    {
        request.required.push(selector("select-phone", TextField));
    }
    if matches!(action, Some(Action::Search(_))) && matches!(field, Field::Country) {
        request
            .required
            .push(selector("select-country-group-c-heading", Text));
    }
    if open && matches!(field, Field::Empty) {
        request.required.push(selector("select-empty-empty", Text));
    }
    for key in options(field) {
        let option = selector(&format!("{base}-{key}"), RadioButton);
        let displayed = match action {
            Some(Action::Open) => true,
            Some(Action::Search(query)) => match field {
                Field::Country => *key == "ca",
                _ => key.contains(query),
            },
            _ => false,
        };
        if displayed {
            request.required.push(option);
        } else {
            request.absent.push(option);
        }
    }
    request
}

fn read(field: Field, window: WindowObservation) -> Selection {
    let base = prefix(field);
    let trigger = &window.elements[&format!("{base}-trigger")];
    let bounds = trigger.bounds.expect("Measure the current choice");
    let text = |id: &str| window.elements.get(id).map(|entry| entry.text.clone());
    let results: Vec<_> = options(field)
        .iter()
        .filter_map(|key| text(&format!("{base}-{key}")))
        .collect();
    let empty = text("select-empty-empty");
    let open = !results.is_empty()
        || empty.is_some()
        || window.elements.contains_key(&format!("{base}-query"));
    Selection {
        title: trigger.text.clone(),
        open,
        width: bounds.width,
        height: bounds.height,
        menu: window
            .elements
            .get("select-fruit-watermelon")
            .and_then(|element| element.bounds)
            .map(|bounds| (bounds.width, bounds.height)),
        group: text("select-country-group-c-heading"),
        results,
        empty,
        summary: text(&format!("{base}-summary")),
        phone: text("select-phone"),
    }
}

impl SelectProtocol for DesktopDriver {
    async fn open_example_and_observe(&mut self, field: Field) -> Selection {
        self.open_example(Example::Select).await;
        read(field, self.observe(request(field, None)).await)
    }
    async fn act_and_observe(&mut self, field: Field, action: Action<'_>) -> Selection {
        read(field, self.observe(request(field, Some(action))).await)
    }
}
