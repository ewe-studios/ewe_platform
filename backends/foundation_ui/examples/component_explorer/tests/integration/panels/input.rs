use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn text_input_submits_and_renders_the_committed_draft() {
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

    tap(&core, &mut store, "catalog-components").await;
    tap(&core, &mut store, "Input").await;
    assert_eq!(named(&store, "input-draft")["kind"], "TEXT_INPUT");

    let field = named(&store, "input-draft");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(field["id"].as_u64().unwrap()).unwrap();
    event.event_name = "submit".into();
    event.value = "Keep this note".into();
    let action = field["actions"]["SUBMIT"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the submitted draft");
    assert!(store.receive(&frame));

    assert_eq!(
        named(&store, "input-draft")["props"]["VALUE"],
        "Keep this note"
    );
    assert_eq!(
        named(&store, "input-status")["text"],
        "Last submitted text: Keep this note"
    );
    assert_eq!(
        named(&store, "input-submission-count")["text"],
        "Submissions: 1"
    );
}

#[test]
fn input_format_roundtrips_through_rendered_field_classes() {
    use foundation_ui::{components::TextInput, shared::input_format::InputFormat};

    let format = InputFormat::Decimal { fraction_digits: 3 };
    let amount = TextInput::new("amount", "Amount")
        .with_format(format)
        .render("-2345.00");
    let classes = amount
        .attributes
        .iter()
        .find(|(name, _)| name.name() == Some("class"))
        .unwrap()
        .1
        .as_ref();
    assert!(matches!(
        InputFormat::from_classes(classes),
        Some(InputFormat::Decimal { fraction_digits: 3 })
    ));
}

// Only the desktop host can read the draft of a focused field.
#[valtron_test]
async fn mobile_input_omits_the_desktop_focus_readout() {
    for platform in [NativePlatform::Ios, NativePlatform::Android] {
        let ctx = foundation_core::env::host();
        component_explorer::install(&ctx);
        let registry = component_explorer::registry::<false>().unwrap();
        let core = NativeCore::builder(platform, ctx, registry).build();
        let full = core
            .trigger(
                "host:component_catalog".into(),
                EventInput::receiving_view(),
            )
            .await
            .unwrap()
            .expect("Receive the catalog");
        let mut store = RefStore::new();
        assert!(store.receive(&full));
        tap(&core, &mut store, "catalog-components").await;
        tap(&core, &mut store, "Input").await;
        assert_eq!(named(&store, "input-draft")["kind"], "TEXT_INPUT");
        assert_eq!(named(&store, "input-phone")["kind"], "TEXT_INPUT");
        let snapshot: serde_json::Value = serde_json::from_str(&store.snapshot_json()).unwrap();
        assert!(
            !snapshot["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|node| { node["props"]["ID"] == "input-focused-value" }),
            "Only expose a readout on hosts that can update it"
        );
    }
}
