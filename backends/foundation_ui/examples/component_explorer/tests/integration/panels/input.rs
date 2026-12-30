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
    assert_eq!(named(&store, "input-default-1")["kind"], "TEXT_INPUT");
    assert_eq!(named(&store, "input-complete")["kind"], "TEXT_INPUT");

    let field = named(&store, "input-complete");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(field["id"].as_u64().unwrap()).unwrap();
    event.event_name = "change".into();
    event.value = "Keep this note".into();
    let action = field["actions"]["CHANGE"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the submitted draft");
    assert!(store.receive(&frame));

    assert_eq!(
        named(&store, "input-complete")["props"]["VALUE"],
        "Keep this note"
    );

    let phone = named(&store, "input-phone");
    let mut phone_event = EventInput::receiving_view();
    phone_event.node_id = u32::try_from(phone["id"].as_u64().unwrap()).unwrap();
    phone_event.event_name = "change".into();
    phone_event.value = "4155550198".into();
    let phone_action = phone["actions"]["CHANGE"].as_str().unwrap();
    let frame = core
        .trigger(phone_action.into(), phone_event)
        .await
        .unwrap()
        .expect("Receive the masked phone update");
    assert!(store.receive(&frame));
    assert_eq!(
        named(&store, "input-phone-value")["text"],
        "Value: \"(415)-555-0198\""
    );
    assert_eq!(
        named(&store, "input-phone-unmask")["text"],
        "Unmask Value: \"4155550198\""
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
        assert_eq!(named(&store, "input-default-1")["kind"], "TEXT_INPUT");
        assert_eq!(named(&store, "input-phone")["kind"], "TEXT_INPUT");
        assert_eq!(named(&store, "input-focused-value")["text"], "Value: None");
    }
}
