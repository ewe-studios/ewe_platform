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

// Verify partial drafts, signs and grouping without converting the amount to a float.
#[test]
fn input_format_preserves_decimal_precision_and_partial_code_groups() {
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
    let amount_format = InputFormat::from_classes(classes).expect("Read the field's format");
    for (typed, shown) in [
        ("", ""),
        ("+", "+"),
        ("-1.", "-1."),
        ("-2345.00", "-2,345.00"),
        ("+1234567.123", "+1,234,567.123"),
    ] {
        assert_eq!(amount_format.display(typed).as_deref(), Some(shown));
    }
    for invalid in ["--1", "3-4", "0.1234", "0..5", "2kg"] {
        assert!(amount_format.display(invalid).is_none(), "{invalid}");
    }
    let code = InputFormat::Pattern("AAA-###-AAA");
    for (typed, shown) in [
        ("xy", "xy"),
        ("xyz", "xyz"),
        ("xyz1b2", "xyz-1b2"),
        ("xyz1b2abc", "xyz-1b2-abc"),
    ] {
        assert_eq!(code.display(typed).as_deref(), Some(shown));
    }
    for invalid in ["2", "xy2", "xyz12.", "xyz1b2abcx"] {
        assert!(code.display(invalid).is_none(), "{invalid}");
    }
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
