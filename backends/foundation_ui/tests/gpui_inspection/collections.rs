//! Check the desktop collection request and its native wire format.

use foundation_ui::gpui::inspection::{ElementCollection, ElementRole, WindowRequest};
use tracing_test::traced_test;

#[test]
#[traced_test]
fn selects_all_named_options_by_role_and_literal_prefix() {
    let options = ElementCollection {
        id_prefix: "select.option.".into(),
        role: ElementRole::RadioButton,
    };
    let nodes = [
        ("select.option.first", ElementRole::RadioButton),
        ("select.option.first", ElementRole::Text),
        ("Select.option.second", ElementRole::RadioButton),
        ("select.option.second", ElementRole::RadioButton),
        ("other.select.option.third", ElementRole::RadioButton),
    ];
    let ids: Vec<_> = nodes
        .into_iter()
        .filter(|(id, role)| options.matches(id, *role))
        .map(|(id, _)| id)
        .collect();
    assert_eq!(ids, ["select.option.first", "select.option.second"]);
}

#[test]
#[traced_test]
fn sends_typed_collections_without_required_elements() {
    let request = WindowRequest {
        collect: vec![
            ElementCollection {
                id_prefix: "options.".into(),
                role: ElementRole::RadioButton,
            },
            ElementCollection {
                id_prefix: "tags.".into(),
                role: ElementRole::Text,
            },
        ],
        ..WindowRequest::default()
    };
    let wire = serde_json::to_value(request).unwrap();
    assert_eq!(
        wire["collect"],
        serde_json::json!([
            {"id_prefix":"options.", "role":"radio_button"},
            {"id_prefix":"tags.", "role":"text"}
        ])
    );
    assert_eq!(wire["required"], serde_json::json!([]));
    assert!(WindowRequest::default().collect.is_empty());
}

#[test]
#[traced_test]
fn retains_native_role_geometry_and_selection_for_each_visible_match() {
    use foundation_ui::gpui::inspection::{CheckboxState, WindowObservation};

    let window: WindowObservation = serde_json::from_str(
        r#"{
        "window": 10,
        "window_bounds": {"x":50,"y":10,"width":320,"height":200},
        "elements": {
            "choice-1": {"role":"radio_button","text":"One","enabled":true,"state":"checked",
                         "bounds":{"x":51,"y":20,"width":100,"height":22}},
            "choice-2": {"role":"radio_button","text":"Two","enabled":false,"state":"unchecked",
                         "bounds":{"x":51,"y":42,"width":100,"height":22}},
            "choice-label": {"role":"text","text":"Choices","enabled":true,
                             "bounds":{"x":51,"y":64,"width":100,"height":22}}
        }
    }"#,
    )
    .expect("Decode the window and all three matches");
    let options = ElementCollection {
        id_prefix: "choice-".into(),
        role: ElementRole::RadioButton,
    };
    let matches: Vec<_> = window
        .elements
        .iter()
        .filter(|(id, node)| node.role.is_some_and(|role| options.matches(id, role)))
        .map(|(_, node)| (node.text.as_str(), node.state, node.enabled))
        .collect();
    assert_eq!(
        matches,
        [
            ("One", Some(CheckboxState::Checked), Some(true)),
            ("Two", Some(CheckboxState::Unchecked), Some(false)),
        ]
    );
    assert_eq!(
        window.elements["choice-label"].role,
        Some(ElementRole::Text)
    );
    assert_eq!(window.elements["choice-label"].state, None);
    let frame = window.window_bounds.unwrap();
    let label = window.elements["choice-label"].bounds.unwrap();
    assert_eq!(label.y - frame.y, 54.0);
}
