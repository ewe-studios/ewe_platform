use std::collections::BTreeSet;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::{named, tap};

#[valtron_test]
async fn ios_catalog_keeps_one_lazy_viewport_during_search() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let registry = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(NativePlatform::Ios, ctx, registry).build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .expect("Receive the catalog");
    assert!(store.receive(&full));

    let gallery = named(&store, "catalog-content");
    assert_eq!(gallery["kind"], "LIST", "The iOS gallery loads rows lazily");
    let sidebar = named(&store, "component-sidebar");
    assert_eq!(
        sidebar["children"].as_array().unwrap().last(),
        Some(&gallery["id"])
    );
    let all_cards = active_component_cards(&store);
    let expected_count = component_explorer::REFERENCE_PANELS
        .iter()
        .filter(|key| **key != "Welcome")
        .count();
    assert_eq!(all_cards.len(), expected_count);
    assert_eq!(
        gallery["children"].as_array().unwrap().len(),
        all_cards.len()
    );
    assert_eq!(
        named(&store, "catalog-components")["props"]["CHECKED"],
        "true"
    );

    let search = named(&store, "component-search");
    let action = search["actions"]["CHANGE"].as_str().unwrap();
    let mut input = EventInput::receiving_view();
    input.node_id = u32::try_from(search["id"].as_u64().unwrap()).unwrap();
    input.event_name = "change".into();
    for (query, expected) in [
        (
            "Avatar",
            &[String::from("Avatar"), String::from("Empty")][..],
        ),
        ("", &all_cards),
    ] {
        input.value = query.into();
        let reply = core
            .trigger(action.into(), input.clone())
            .await
            .unwrap()
            .expect("Receive the filtered catalog");
        assert!(store.receive(&reply));
        let gallery = named(&store, "catalog-content");
        assert_eq!(gallery["kind"], "LIST");
        assert_eq!(
            named(&store, "component-sidebar")["children"]
                .as_array()
                .unwrap()
                .last(),
            Some(&gallery["id"])
        );
        assert_eq!(
            gallery["children"].as_array().unwrap().len(),
            expected.len()
        );
        let mut cards = active_component_cards(&store);
        cards.sort();
        let mut expected = expected.to_vec();
        expected.sort();
        assert_eq!(cards, expected);
        let field = named(&store, "component-search");
        assert_eq!(field["id"], search["id"]);
        assert_eq!(field["props"]["VALUE"], query);
    }
}

// Why: A person can browse demonstrations without losing access to workflow cases.
// What: The two named selectors open their respective catalog sections.
#[valtron_test]
async fn catalog_sections_keep_the_original_workflow_entry() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let registry = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .expect("Receive the catalog");
    assert!(store.receive(&full));
    assert_eq!(named(&store, "catalog-section-title")["text"], "Components");

    for key in ["Checkbox", "Switch", "Button", "Input", "Tabs", "Dialog"] {
        let card = named(&store, &format!("gallery-card-{key}"));
        assert_eq!(card["kind"], "STACK");
    }
    tap(&core, &mut store, "gallery-category").await;
    tap(&core, &mut store, "category-settings").await;
    assert_eq!(named(&store, "gallery-category")["text"], "Settings");
    assert_eq!(named(&store, "gallery-card-Switch")["kind"], "STACK");
    tap(&core, &mut store, "catalog-stories").await;
    assert_eq!(named(&store, "catalog-section-title")["text"], "Stories");
    tap(&core, &mut store, "focused-command").await;
    assert_eq!(named(&store, "file-command")["text"], "File");
}

mod checkbox;
async fn change(core: &NativeCore, store: &mut RefStore, name: &str, checked: bool) {
    let control = named(store, name);
    let mut input = EventInput::receiving_view();
    input.node_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    input.event_name = "change".into();
    input.value = checked.to_string();
    input.checked = checked;
    let action = control["actions"]["CHANGE"].as_str().unwrap();
    let reply = core
        .trigger(action.into(), input)
        .await
        .unwrap()
        .expect("Receive the checkbox update");
    assert!(store.receive(&reply));
}

// Why: Keep the reference order from the approved Explorer table.
#[test]
fn explorer_reference_keys_follow_the_approved_order() {
    let expected = include_str!("fixtures/approved_explorer_panel_order.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(|line| line.split(", "))
        .collect::<Vec<_>>();
    assert_eq!(expected.len(), 85);
    assert_eq!(
        expected.iter().copied().collect::<BTreeSet<_>>().len(),
        expected.len(),
        "The approved Explorer order uses each key once"
    );
    assert_eq!(component_explorer::REFERENCE_PANELS.as_slice(), expected);
}

pub(super) fn active_component_cards(store: &RefStore) -> Vec<String> {
    let snapshot: serde_json::Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|node| {
            node["props"]["ID"]
                .as_str()?
                .strip_prefix("gallery-title-")
                .map(str::to_owned)
        })
        .collect()
}

#[valtron_test]
async fn active_component_cards_match_the_gallery_assignments() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let registry = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .expect("Receive the catalog");
    assert!(store.receive(&full));
    let source_map =
        include_str!("../../../../../../.workbenches/foundation_ui_platforms/source-map.md");
    let cards = active_component_cards(&store);
    assert_gallery_registration(source_map, &cards);
    let registered: BTreeSet<_> = cards.iter().map(String::as_str).collect();
    let reference: BTreeSet<_> = component_explorer::REFERENCE_PANELS
        .into_iter()
        .filter(|key| *key != "Welcome")
        .collect();
    assert_eq!(
        registered, reference,
        "Active cards match the Explorer references"
    );
}

fn assert_gallery_registration(source_map: &str, cards: &[String]) {
    let (_, gallery) = source_map
        .split_once("## Gallery assignments")
        .expect("Find the Gallery assignment table");
    let rows = gallery
        .lines()
        .take_while(|line| !line.starts_with("## "))
        .filter_map(|line| line.strip_prefix("| Gallery | `"))
        .map(|row| {
            row.split_once("` | ")
                .expect("Read a Gallery source name")
                .0
        })
        .filter(|name| *name != "Welcome")
        .collect::<Vec<_>>();
    let assigned: BTreeSet<_> = rows.iter().copied().collect();
    let registered: BTreeSet<_> = cards.iter().map(String::as_str).collect();
    assert_eq!(
        assigned.len(),
        rows.len(),
        "Gallery source names must be unique"
    );
    assert_eq!(
        registered.len(),
        cards.len(),
        "Explorer card keys must be unique"
    );
    let missing: Vec<_> = assigned.difference(&registered).collect();
    let unassigned: Vec<_> = registered.difference(&assigned).collect();
    assert!(
        missing.is_empty() && unassigned.is_empty(),
        "Missing Explorer cards {missing:?}. Explorer cards without Gallery assignments {unassigned:?}."
    );
    assert_eq!(assigned.len(), 84);
}

#[valtron_test]
async fn settings_and_forms_cards_open_exact_details_and_keep_the_filter() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let registry = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .expect("Receive the catalog");
    assert!(store.receive(&full));

    for (category, expected) in [
        (
            "settings",
            &[
                "Checkbox", "Combobox", "Radio", "Select", "Settings", "Slider", "Switch", "Toggle",
            ][..],
        ),
        (
            "actions",
            &[
                "Button",
                "Command",
                "DropdownButton",
                "Kbd",
                "Menu",
                "NativeMenu",
                "Toolbar",
            ][..],
        ),
        (
            "forms",
            &[
                "Calendar",
                "ColorPicker",
                "DatePicker",
                "Form",
                "Input",
                "InputGroup",
                "NumberInput",
                "OtpInput",
                "Picker",
                "Questionnaire",
                "Rating",
                "Speech",
                "Stepper",
                "Textarea",
                "TimeField",
            ][..],
        ),
    ] {
        tap(&core, &mut store, "gallery-category").await;
        tap(&core, &mut store, &format!("category-{category}")).await;
        for key in expected {
            assert!(
                active_component_cards(&store)
                    .iter()
                    .any(|active| active == key)
            );
            assert_eq!(
                named(&store, &format!("gallery-preview-{key}"))["kind"],
                "STACK"
            );
            tap(&core, &mut store, key).await;
            assert_eq!(named(&store, "panel-title")["text"], *key);
            assert_eq!(named(&store, "panel-content")["kind"], "STACK");
            tap(&core, &mut store, "panel-back").await;
            assert_eq!(
                named(&store, "gallery-category")["text"]
                    .as_str()
                    .unwrap()
                    .to_lowercase(),
                category
            );
        }
    }
}
