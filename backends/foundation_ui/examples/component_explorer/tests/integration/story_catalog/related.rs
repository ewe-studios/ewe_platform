//! Check route identity and return separately from the four reported relevance failures.

use component_explorer::REFERENCE_PANELS;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;
use serde_json::Value;

// Story headings differ from the shorter catalog card labels.
// These identify destinations. They do not assign a story to any panel.
const STORIES: &[(&str, &str, &str)] = &[
    (
        "focused-command",
        "language-case",
        "Change language while working",
    ),
    (
        "missing-command",
        "language-case",
        "Read a command without a translation",
    ),
    (
        "updated-list",
        "language-case",
        "Continuer après une mise à jour",
    ),
    (
        "concurrent-list",
        "language-case",
        "Keep my place when the language changes",
    ),
    (
        "photo-order",
        "language-case",
        "Read a count in its natural order",
    ),
    (
        "private-name",
        "language-case",
        "Keep a personal name intact",
    ),
    (
        "missing-counter",
        "language-case",
        "Continue when a translation is unavailable",
    ),
    ("product-updates", "settings-case", "Change product updates"),
    (
        "locked-updates-off",
        "settings-case",
        "Product updates locked off",
    ),
    (
        "locked-updates-on",
        "settings-case",
        "Product updates locked on",
    ),
    ("quantity-range", "order-case", "Check a quantity range"),
    (
        "quantity-correction",
        "order-case",
        "Submit a corrected quantity",
    ),
    (
        "quantity-trailing-text",
        "order-case",
        "Correct a quantity with extra text",
    ),
    ("workspace-return", "workspace-case", "Return to Notes"),
    (
        "workspace-overflow",
        "workspace-case",
        "Select Notes from the tab menu",
    ),
    (
        "workspace-narrow",
        "workspace-case",
        "Keep Notes selected in a narrow view",
    ),
    (
        "collection-long",
        "collection-case",
        "Return to selected row 50",
    ),
    (
        "collection-empty",
        "collection-case",
        "Read an empty collection",
    ),
    (
        "collection-insert",
        "collection-case",
        "Find the same row after an insertion",
    ),
    ("visual-next-image", "visual-case", "Browse three charts"),
    (
        "visual-description",
        "visual-case",
        "Read the missing image description",
    ),
    (
        "visual-recovery",
        "visual-case",
        "Continue after an image fails",
    ),
    (
        "interrupt-draft",
        "interrupt-case",
        "Dismiss a dialog and keep the draft",
    ),
    (
        "interrupt-cancel-task",
        "interrupt-case",
        "Cancel a running task",
    ),
    (
        "interrupt-announcement",
        "interrupt-case",
        "Keep the draft during a task update",
    ),
    ("message-retry", "message-case", "Retry an attachment"),
    (
        "message-remove",
        "message-case",
        "Remove a failed attachment",
    ),
    (
        "message-held-retry",
        "message-case",
        "Remove an attachment during retry",
    ),
];

use super::{named, tap};

const GENUINE_PANELS: &[(&str, &str)] = &[
    ("Attachment", "message-held-retry"),
    ("Dialog", "interrupt-draft"),
    ("Empty", "collection-empty"),
    ("Form", "quantity-range"),
    ("Input", "quantity-range"),
    ("LayoutDirection", "focused-command"),
    ("List", "collection-long"),
    ("Message", "message-retry"),
    ("Settings", "product-updates"),
    ("Switch", "product-updates"),
    ("Tabs", "workspace-overflow"),
];

fn has_panel(store: &RefStore, panel: &str) -> bool {
    let view: Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    view["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == panel)
}

fn related_route(store: &RefStore, panel: &str) -> Option<String> {
    let view: Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    assert_eq!(view["reports"], serde_json::json!([]), "{panel}");
    let mut links = view["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| node["kind"] == "BUTTON")
        .filter_map(|node| node["props"]["ID"].as_str()?.strip_prefix("related-"));
    let route = links.next()?.to_owned();
    assert!(
        links.next().is_none(),
        "{panel} offers multiple related stories"
    );
    Some(route)
}

// Only genuine panels expose a related story link. Verify each link opens its story and returns.
#[valtron_test]
async fn related_stories_return_to_the_originating_panel() {
    // The updated list starts in French. Give each route a fresh document.
    let mut verified = 0usize;
    for panel in REFERENCE_PANELS {
        let ctx = foundation_core::env::host();
        component_explorer::install(&ctx);
        let core = NativeCore::builder(
            NativePlatform::Desktop,
            ctx,
            component_explorer::registry::<false>().unwrap(),
        )
        .build();
        let mut store = RefStore::new();
        let frame = core
            .trigger(
                "host:component_catalog".into(),
                EventInput::receiving_view(),
            )
            .await
            .unwrap()
            .unwrap();
        assert!(store.receive(&frame));
        if !has_panel(&store, panel) {
            assert_eq!(panel, "Welcome", "{panel} missing from catalog");
            continue;
        }
        tap(&core, &mut store, panel).await;
        let title = named(&store, "panel-title")["text"].clone();
        let actual = related_route(&store, panel);
        let expected = GENUINE_PANELS
            .iter()
            .find(|&&(key, _)| key == panel)
            .map(|&(_, route)| route);
        assert_eq!(
            actual.as_deref(),
            expected,
            "{panel} related story link mismatch"
        );
        let Some(route) = actual else {
            continue;
        };
        verified += 1;
        let (_, root, heading) = STORIES
            .iter()
            .find(|(name, _, _)| *name == route)
            .unwrap_or_else(|| panic!("{panel} links to unknown story {route}"));
        tap(&core, &mut store, &format!("related-{route}")).await;
        assert_eq!(
            named(&store, root)["kind"],
            "STACK",
            "{panel} opens {route}"
        );
        let story: Value = serde_json::from_str(&store.snapshot_json()).unwrap();
        assert!(
            story["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|node| node["text"] == *heading),
            "{panel} opens {route}: expected {heading}"
        );
        tap(&core, &mut store, "show-catalog").await;
        assert_eq!(
            named(&store, "panel-title")["text"],
            title,
            "Return from {route} to {panel}"
        );
        assert_eq!(
            related_route(&store, panel).as_deref(),
            Some(route.as_str()),
            "Return to {panel}"
        );
    }
    assert_eq!(verified, GENUINE_PANELS.len());
}
