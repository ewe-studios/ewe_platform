use std::sync::Arc;

use foundation_context::{Ctx, MonotonicClock};
use foundation_i18n_consumer::{set_language, template, update};
use foundation_ui_runtime::{
    action::{prepare_messages, Context},
    view::{full_view, template_types::AttrName},
};
use foundation_ui_wire::{
    MountSurface, OperationT, PlacementKind, PropId, PropValueT, UiOperationT, WebOperationT,
};

#[test]
fn a_compiled_template_uses_translations_and_preserves_private_values() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let alias = ctx.alias("private-name");
    let private = format!("Template command {{{}}}", alias.value());
    set_language(&ctx, "fr");
    let render = Context::for_render_on(ctx.clone(), MountSurface::Web);
    let tree = template(&ctx, &private, true);
    full_view(&render, render.receiver(), &tree, None::<&()>).unwrap();

    let messages = prepare_messages(&ctx, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected a full view");
    };
    assert_eq!(frame.kind, PlacementKind::FullView);
    let operations = frame.operations.as_ref().unwrap();
    let text = display_text(operations);
    for expected in [
        "Titre",
        "Commande",
        "Mis en valeur",
        "Mixed start",
        "Mixed emphasis",
        "mixed end",
        "Raw phrase",
        &private,
        "Branche active",
        "Modèle imbriqué",
        "Message imbriqué",
    ] {
        assert!(
            text.contains(&expected),
            "missing {expected:?} from {text:?}"
        );
    }
    assert!(!text.contains(&"Branche inactive"));
    assert!(has_prop(
        operations,
        PropId::A11Y_LABEL,
        "Action de commande"
    ));
    assert!(has_prop(operations, PropId::ID, "File"));
    assert!(has_prop(
        operations,
        PropId::UTILITY_CLASSES,
        "Template command"
    ));
    assert!(has_attribute(operations, "alt", "Description de l'image"));
    assert!(has_attribute(operations, "value", "Template command"));
    assert!(has_attribute(operations, "title", "Raw title"));
    assert!(has_attribute(operations, "dir", "ltr"));
    assert!(operations.iter().any(|operation| matches!(
        &operation.ui,
        UiOperationT::BindAction(action) if action.action.as_deref() == Some("host:Open")
    )));
}

#[test]
fn a_named_update_uses_the_same_generated_catalog() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    set_language(&ctx, "fr");
    let render = Context::for_render_on(ctx.clone(), MountSurface::Web);
    update(&render).unwrap();

    let messages = prepare_messages(&ctx, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected the named update");
    };
    assert_eq!(frame.kind, PlacementKind::Swap);
    assert_eq!(
        frame.target.as_ref().unwrap().text.as_deref(),
        Some("command-list")
    );
    let operations = frame.operations.as_ref().unwrap();
    assert_eq!(display_text(operations), ["Mise à jour"]);
    assert!(has_prop(
        operations,
        PropId::A11Y_LABEL,
        "Libellé de mise à jour"
    ));
}

#[test]
fn a_right_to_left_view_preserves_the_direction_attribute() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    set_language(&ctx, "ar");
    let render = Context::for_render_on(ctx.clone(), MountSurface::Web);
    full_view(
        &render,
        render.receiver(),
        &template(&ctx, "Template command", false),
        None::<&()>,
    )
    .unwrap();
    let messages = prepare_messages(&ctx, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected a full view");
    };
    let operations = frame.operations.as_ref().unwrap();
    assert!(has_attribute(operations, "dir", "rtl"));
    assert!(display_text(operations).contains(&"الأوامر"));
}

#[test]
fn the_index_includes_both_branches_and_omits_protected_text() {
    let index: toml::Value =
        toml::from_str(include_str!(concat!(env!("OUT_DIR"), "/i18n.index.toml"))).unwrap();
    let messages = index["messages"].as_array().unwrap();
    let keys: Vec<_> = messages
        .iter()
        .map(|entry| entry["key"].as_str().unwrap())
        .collect();
    for key in [
        "Active branch",
        "Inactive branch",
        "Named update",
        "Nested explicit",
    ] {
        assert!(keys.contains(&key), "missing {key:?}");
    }
    for key in [
        "Mixed start",
        "Mixed emphasis",
        "mixed end",
        "Raw phrase",
        "Raw title",
        "rtl",
        "host:Open",
        "asset",
        "command-list",
    ] {
        assert!(!keys.contains(&key), "unexpected {key:?}");
    }
    let command = messages
        .iter()
        .find(|entry| entry["key"].as_str() == Some("Template command"))
        .unwrap();
    let locations = command["locations"].as_array().unwrap();
    assert_eq!(locations.len(), 2);
    assert_eq!(locations[0]["path"].as_str(), Some("src/lib.rs"));
    assert!(
        locations[0]["line"].as_integer().unwrap() < locations[1]["line"].as_integer().unwrap()
    );
}

fn display_text(operations: &[OperationT]) -> Vec<&str> {
    operations
        .iter()
        .filter_map(|op| match &op.ui {
            UiOperationT::SetText(text) => text.text.as_deref(),
            _ => match &op.web {
                WebOperationT::WebText(text) => text.content.as_deref(),
                _ => None,
            },
        })
        .collect()
}

fn has_prop(operations: &[OperationT], id: PropId, value: &str) -> bool {
    operations.iter().any(|op| {
        matches!(
            &op.ui,
            UiOperationT::SetProp(prop) if prop.prop == id
                && matches!(&prop.value, PropValueT::Text(text) if text.v.as_deref() == Some(value))
        )
    })
}

fn has_attribute(operations: &[OperationT], name: &str, value: &str) -> bool {
    let expected = AttrName::from_name(name);
    operations.iter().any(|op| {
        let WebOperationT::WebSetAttribute(attr) = &op.web else {
            return false;
        };
        let same_name = match &expected {
            AttrName::Id(id) => attr.attr_id == *id,
            AttrName::Name(name) => attr.custom_attr.as_deref() == Some(name),
        };
        same_name && attr.value.as_deref() == Some(value)
    })
}
