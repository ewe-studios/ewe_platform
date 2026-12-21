mod related;

use std::collections::BTreeSet;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;
use serde_json::Value;

use super::{named, tap};

pub(super) const CASE_GROUPS: [(&str, &[&str]); 8] = [
    (
        "language",
        &[
            "focused-command",
            "missing-command",
            "updated-list",
            "concurrent-list",
            "photo-order",
            "private-name",
            "missing-counter",
        ],
    ),
    (
        "settings",
        &["product-updates", "locked-updates-off", "locked-updates-on"],
    ),
    (
        "forms",
        &[
            "quantity-range",
            "quantity-correction",
            "quantity-trailing-text",
        ],
    ),
    (
        "workspaces",
        &["workspace-return", "workspace-overflow", "workspace-narrow"],
    ),
    (
        "collections",
        &["collection-long", "collection-empty", "collection-insert"],
    ),
    (
        "visuals",
        &["visual-next-image", "visual-description", "visual-recovery"],
    ),
    (
        "dialogs",
        &[
            "interrupt-draft",
            "interrupt-cancel-task",
            "interrupt-announcement",
        ],
    ),
    (
        "messages",
        &["message-retry", "message-remove", "message-held-retry"],
    ),
];

pub(super) fn visible_cards(store: &RefStore) -> BTreeSet<String> {
    let snapshot: Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    assert_eq!(snapshot["reports"], serde_json::json!([]));
    snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|node| {
            node["props"]["ID"]
                .as_str()?
                .strip_prefix("story-card-")
                .map(str::to_owned)
        })
        .collect()
}

pub(super) fn expect_card_inventory(store: &RefStore) {
    let expected = CASE_GROUPS
        .iter()
        .flat_map(|(_, cases)| cases.iter().copied())
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    assert_eq!(expected.len(), 28);
    assert_eq!(visible_cards(store), expected);
    for (group, cases) in CASE_GROUPS {
        assert_eq!(
            named(store, &format!("story-group-{group}"))["kind"],
            "STACK"
        );
        for case in cases {
            assert_eq!(
                named(store, &format!("story-preview-{case}"))["kind"],
                "STACK"
            );
            let action = named(store, case);
            assert_eq!(action["kind"], "BUTTON");
            let title = named(store, &format!("story-title-{case}"));
            let description = named(store, &format!("story-description-{case}"));
            assert_eq!(action["props"]["A11Y_LABEL"], title["text"]);
            assert!(description["text"]
                .as_str()
                .is_some_and(|text| !text.is_empty()));
        }
    }
}

pub(super) fn expect_story_return(store: &RefStore, case: &str) {
    // The updated list starts in French so a file update can preserve that language.
    let label = if case == "updated-list" {
        "Retour aux scénarios"
    } else {
        "Back to stories"
    };
    assert_eq!(named(store, "show-catalog")["text"], label, "{case}");
}

async fn search(core: &NativeCore, store: &mut RefStore, value: &str) {
    let control = named(store, "story-search");
    let mut input = EventInput::receiving_view();
    input.node_id = control["id"].as_u64().unwrap().try_into().unwrap();
    input.event_name = "change".into();
    input.value = value.into();
    let action = control["actions"]["CHANGE"].as_str().unwrap();
    let reply = core.trigger(action.into(), input).await.unwrap().unwrap();
    assert!(store.receive(&reply));
}

// WHY: Workflow discovery must give each approved case one distinct route.
// WHAT: Match the eight groups, open every card action, and return to Stories.
#[valtron_test]
async fn local_stories_open_all_twenty_eight_case_routes() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let core = NativeCore::builder(
        NativePlatform::Desktop,
        ctx,
        component_explorer::registry::<false>().unwrap(),
    )
    .build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    assert!(store.receive(&full));
    tap(&core, &mut store, "catalog-stories").await;
    expect_card_inventory(&store);

    for (_, cases) in CASE_GROUPS {
        for case in cases {
            tap(&core, &mut store, case).await;
            assert!(visible_cards(&store).is_empty(), "Open {case}");
            expect_story_return(&store, case);
            tap(&core, &mut store, "show-catalog").await;
            assert_eq!(named(&store, "catalog-stories")["props"]["CHECKED"], "true");
            assert!(visible_cards(&store).contains(*case), "Return to {case}");
        }
    }

    search(&core, &mut store, "50").await;
    assert_eq!(
        visible_cards(&store),
        BTreeSet::from(["collection-long".into()])
    );
    tap(&core, &mut store, "collection-long").await;
    tap(&core, &mut store, "show-catalog").await;
    assert_eq!(named(&store, "story-search")["props"]["VALUE"], "50");
    assert_eq!(
        visible_cards(&store),
        BTreeSet::from(["collection-long".into()])
    );
}
