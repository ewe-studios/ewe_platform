use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::{named, tap};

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

// Why: A story visit must preserve the user's component selections.
// What: The public checkbox goes from mixed to selected once after a Settings round trip.
#[valtron_test]
async fn checkbox_group_keeps_selection_across_its_related_story() {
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
    change(&core, &mut store, "gallery-checkbox-notes", true).await;
    assert_eq!(
        named(&store, "gallery-checkbox-all")["props"]["INDETERMINATE"],
        "true"
    );
    assert_eq!(
        named(&store, "gallery-switch-enabled")["props"]["CHECKED"],
        "false"
    );
    tap(&core, &mut store, "Checkbox").await;

    change(&core, &mut store, "checkbox-notes", true).await;
    assert_eq!(
        named(&store, "checkbox-all")["props"]["INDETERMINATE"],
        "true"
    );
    tap(&core, &mut store, "related-product-updates").await;
    assert_eq!(
        named(&store, "accepted-setting-changes")["text"],
        "Accepted changes: 0"
    );
    tap(&core, &mut store, "show-catalog").await;
    assert_eq!(
        named(&store, "checkbox-selected-count")["text"],
        "Selected 1 of 2"
    );

    let before = named(&store, "checkbox-all")["id"].clone();
    change(&core, &mut store, "checkbox-all", true).await;
    change(&core, &mut store, "checkbox-all", true).await;
    let all = named(&store, "checkbox-all");
    assert_eq!(all["id"], before);
    assert_eq!(all["props"]["INDETERMINATE"], "false");
    assert_eq!(all["props"]["CHECKED"], "true");
    assert_eq!(
        named(&store, "checkbox-selected-count")["text"],
        "Selected 2 of 2"
    );
    assert_eq!(
        named(&store, "checkbox-activation-count")["text"],
        "Checkbox activations: 2"
    );
    let locked = named(&store, "checkbox-locked");
    assert_eq!(locked["props"]["ENABLED"], "false");
    assert_eq!(locked["props"]["CHECKED"], "true");
    assert!(locked["actions"]["CHANGE"].is_null());
    tap(&core, &mut store, "checkbox-reset").await;
    assert_eq!(
        named(&store, "checkbox-selected-count")["text"],
        "Selected 0 of 2"
    );
    assert_eq!(
        named(&store, "checkbox-activation-count")["text"],
        "Checkbox activations: 0"
    );
}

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

// Why: Demonstration coverage must use the approved set of reference keys.
// What: The reference list contains 84 unique entries and includes the new focus sample.
#[test]
fn explorer_reference_keys_cover_all_84_distinct_panels() {
    let source =
        include_str!("../../../../../../.workbenches/foundation_ui_platforms/source-map.md");
    let (_, inventory) = source.split_once("## Explorer reference update").unwrap();
    let expected = inventory
        .lines()
        .filter(|line| line.starts_with("| ["))
        .flat_map(|line| line.split('|').nth(3).unwrap().trim().split(", "))
        .collect::<Vec<_>>();
    let actual = component_explorer::REFERENCE_PANELS;
    assert_eq!(actual.as_slice(), expected);
    assert_eq!(
        actual
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        84
    );
}
