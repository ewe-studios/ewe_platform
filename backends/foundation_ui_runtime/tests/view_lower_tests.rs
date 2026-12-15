use super::support::{test_ctx, WALL};
use foundation_ui_runtime::action::{prepare_messages, Context};
use foundation_ui_runtime::state::{
    install_state_signer, verify_state, HmacStateSigner, StateConfig,
};
use foundation_ui_runtime::view::{
    lower, mount, render,
    template_types::{AttrName, Html, HtmlTag, Part},
    LowerError, LowerOptions, TokenTable,
};
use foundation_ui_wire::{
    BehaviourId, MountSurface, PlacementKind, UiOperationT, WebBehaviourId, WebOperationT,
};
use std::sync::Arc;

fn element(tag: &'static str, id: u32) -> Html {
    let mut html = Html::new();
    html.tag = Some(HtmlTag::from_static(tag));
    html.attributes
        .push((AttrName::from_static("primal-id"), id.to_string().into()));
    html
}

#[test]
fn mixed_trees_allocate_distinct_ids_for_helpers_and_text() {
    let mut root = element("Stack", 0);
    let mut row = element("div", 0);
    row.children.push(Html::text("Milk"));
    root.children.extend([row.clone(), row]);
    let ops = lower(
        &root,
        &LowerOptions {
            id_base: 10,
            tokens: &TokenTable::default(),
        },
    )
    .unwrap();
    let edges: Vec<_> = ops
        .iter()
        .filter_map(|op| match &op.ui {
            UiOperationT::AppendChild(edge) => Some((edge.parent_id, edge.child_id)),
            _ => None,
        })
        .collect();
    assert_eq!(edges, [(11, 12), (10, 11), (13, 14), (10, 13)]);
    let registrations: Vec<_> = ops
        .iter()
        .filter_map(|op| match &op.web {
            WebOperationT::WebRegisterNode(node) => Some(node.node_id),
            _ => None,
        })
        .collect();
    assert_eq!(registrations, [11, 12, 13, 14]);
}

#[test]
fn rejects_invalid_properties_tokens_ids_and_state() {
    let tokens = TokenTable::default();
    let options = LowerOptions {
        id_base: 0,
        tokens: &tokens,
    };
    let mut text = element("Text", 0);
    text.attributes
        .push((AttrName::from_static("width"), "NaN".into()));
    assert!(matches!(
        lower(&text, &options),
        Err(LowerError::BadProp { .. })
    ));
    text.attributes.pop();
    text.attributes
        .push((AttrName::from_static("color"), "unknown".into()));
    assert!(matches!(
        lower(&text, &options),
        Err(LowerError::UnknownToken { .. })
    ));
    text.attributes.pop();
    text.parts.push(Part::state_marker(5));
    assert!(lower(&text, &options).is_ok());
    text.parts.push(Part::state_marker(0));
    assert_eq!(lower(&text, &options), Err(LowerError::MissingState));
    text.parts.clear();
    text.attributes
        .push((AttrName::from_static("primal::state"), "user bytes".into()));
    assert_eq!(lower(&text, &options), Err(LowerError::ReservedAttribute));
    assert_eq!(
        lower(&Html::text("loose"), &options),
        Err(LowerError::NoRootElement)
    );
}

#[test]
fn prepared_named_swap_and_initial_view_allocate_disjoint_native_nodes() {
    use foundation_ui_runtime::html;
    use foundation_ui_runtime::view::{full_view, place, Target, ViewIds};
    use std::collections::BTreeSet;

    let (base, _) = test_ctx(WALL);
    base.store(ViewIds::default());
    let update = Context::for_render_on(base.clone(), MountSurface::Native);
    place(
        &update,
        update.receiver(),
        PlacementKind::Swap,
        Target::from("#status"),
        None,
        Some(html! { <Text id="status">Updated</Text> }),
        None::<&()>,
    )
    .unwrap();
    let initial = Context::for_render_on(base.clone(), MountSurface::Native);
    full_view(
        &initial,
        initial.receiver(),
        &html! { <Stack><Text id="status">Ready</Text></Stack> },
        None::<&()>,
    )
    .unwrap();

    let created_nodes = |context: Context, kind: PlacementKind| {
        let messages = prepare_messages(&base, context.into_receiver().drain()).unwrap();
        let UiOperationT::Place(placement) = &messages[0].operation.as_ref().unwrap().ui else {
            panic!("expected placement");
        };
        assert_eq!(placement.kind, kind);
        let nodes: BTreeSet<_> = placement
            .operations
            .as_ref()
            .unwrap()
            .iter()
            .filter_map(|operation| match &operation.ui {
                UiOperationT::CreateNode(operation) => Some(operation.node_id),
                _ => None,
            })
            .collect();
        assert!(nodes.contains(&placement.root_node));
        nodes
    };
    let update_nodes = created_nodes(update, PlacementKind::Swap);
    let initial_nodes = created_nodes(initial, PlacementKind::FullView);
    assert!(
        update_nodes.iter().all(|node| *node >= 3),
        "the host reserves the receiving view identifiers"
    );
    assert!(update_nodes.is_disjoint(&initial_nodes));
}

#[test]
fn atomic_swap_keeps_root_and_signs_only_explicit_targets() {
    let (base, _) = test_ctx(WALL);
    install_state_signer(
        &base,
        Arc::new(HmacStateSigner::new([4; 32], StateConfig::default()).unwrap()),
    );
    let ctx = Context::for_action(base.clone(), MountSurface::Web, Some(40));
    let mut page = element("Stack", 2);
    let mut input = element("TextInput", 0);
    input.parts.push(Part::state_marker(0));
    page.children.push(input);
    let html = render(&ctx, ctx.receiver(), page.clone(), Some(&"a")).unwrap();
    assert_eq!(html.runtime_id, Some(40));
    let messages = prepare_messages(&base, ctx.into_receiver().drain()).unwrap();
    assert_eq!(messages.len(), 1);
    let UiOperationT::Place(place) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected placement")
    };
    assert_eq!(place.kind, PlacementKind::Swap);
    assert_eq!(place.target.as_ref().unwrap().node_id, 40);
    let ops = place.operations.as_ref().unwrap();
    let states: Vec<_> = ops
        .iter()
        .filter_map(|op| match &op.ui {
            UiOperationT::AttachState(state) => {
                Some((state.root_node, state.state.as_ref().unwrap()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].0, 40);
    assert_ne!(states[1].0, 40);
    assert_eq!(states[0].1, states[1].1);
    assert_eq!(verify_state(&base, states[0].1).unwrap(), br#""a""#);
    let orphan = Context::for_action(base.clone(), MountSurface::Web, None);
    assert!(render(&orphan, orphan.receiver(), page.clone(), Some(&"b")).is_err());
    assert!(orphan.into_receiver().drain().is_empty());
    let initial = Context::for_render(base);
    assert!(mount(
        &page,
        &LowerOptions {
            id_base: 10,
            tokens: &TokenTable::default()
        },
        1,
        initial.receiver(),
        None::<&()>
    )
    .is_err());
    assert!(initial.into_receiver().drain().is_empty());
}

// WHY: A mixed selection needs its own checkbox state on each host.
// WHAT: Lower the checkbox and its Boolean mixed property into the frame.
#[test]
fn portable_checkbox_lowers_the_mixed_state() {
    let mut checkbox = element("Checkbox", 2);
    checkbox
        .attributes
        .push((AttrName::from_static("indeterminate"), "true".into()));
    let options = LowerOptions {
        id_base: 10,
        tokens: &TokenTable::default(),
    };
    let operations = lower(&checkbox, &options).expect("Checkbox lowers");
    assert!(matches!(
        &operations[0].ui,
        UiOperationT::CreateNode(node)
            if node.kind.variant_name() == Some("CHECKBOX") && node.node_id == 12
    ));
    assert!(operations.iter().any(|operation| matches!(
        &operation.ui,
        UiOperationT::SetProp(prop)
            if prop.node_id == 12
                && prop.prop.variant_name() == Some("INDETERMINATE")
                && matches!(&prop.value, foundation_ui_wire::PropValueT::Bool(value) if value.v)
    )));

    checkbox.attributes.last_mut().unwrap().1 = "mixed".into();
    assert!(matches!(
        lower(&checkbox, &options),
        Err(LowerError::BadProp { .. })
    ));
}

#[test]
fn portable_vocabulary_lowers_each_node_and_property() {
    use foundation_ui_wire::{NodeKind, PropId, PropValueT};
    let mut tokens = TokenTable::new();
    let color = tokens.color("--accent");
    let font = tokens.font("--body");
    let options = LowerOptions {
        id_base: 10,
        tokens: &tokens,
    };
    for (name, kind) in [
        ("Stack", NodeKind::STACK),
        ("Text", NodeKind::TEXT),
        ("Image", NodeKind::IMAGE),
        ("Button", NodeKind::BUTTON),
        ("TextInput", NodeKind::TEXT_INPUT),
        ("SearchInput", NodeKind::SEARCH_INPUT),
        ("Toggle", NodeKind::TOGGLE),
        ("List", NodeKind::LIST),
        ("Scroll", NodeKind::SCROLL),
        ("Spacer", NodeKind::SPACER),
        ("Overlay", NodeKind::OVERLAY),
        ("Modal", NodeKind::MODAL),
        ("BottomSheet", NodeKind::BOTTOM_SHEET),
    ] {
        let ops = lower(&element(name, 2), &options).unwrap();
        assert!(
            matches!(&ops[0].ui,UiOperationT::CreateNode(op) if op.kind==kind && op.node_id==12)
        );
    }
    let mut node = element("Stack", 0);
    for (name, value) in [
        ("padding", "2"),
        ("spacing", "5"),
        ("align", "stretch"),
        ("color", "--accent"),
        ("font", "--body"),
        ("enabled", "true"),
        ("a11y_label", "List"),
        ("axis", "vertical"),
        ("value", "12"),
        ("checked", "false"),
        ("source", "icon"),
        ("placeholder", "Type"),
        ("background", "--accent"),
        ("width", "50%"),
        ("height", "auto"),
        ("hidden", "false"),
    ] {
        node.attributes
            .push((AttrName::from_static(name), value.into()));
    }
    let ops = lower(&node, &options).unwrap();
    let props: Vec<_> = ops
        .iter()
        .filter_map(|op| match &op.ui {
            UiOperationT::SetProp(p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(props.len(), 16);
    assert!(props
        .iter()
        .any(|p| p.prop == PropId::COLOR
            && matches!(&p.value,PropValueT::ColorToken(t) if t.id==color)));
    assert!(props.iter().any(
        |p| p.prop == PropId::FONT && matches!(&p.value,PropValueT::FontToken(t) if t.id==font)
    ));
}

#[test]
fn scoped_script_and_behaviours_belong_to_the_parent() {
    let mut root = element("Stack", 1);
    for name in ["dialog", "focus_trap"] {
        let mut marker = element("div", 1);
        marker
            .attributes
            .push((AttrName::from_static("data-ewe-behaviour"), name.into()));
        root.children.push(marker);
    }
    let mut script = Html::new();
    script.tag = Some(HtmlTag::from_static("script"));
    script
        .attributes
        .push((AttrName::from_static("primal:script"), "".into()));
    script
        .children
        .push(Html::text("scope.action('notify', notify)"));
    root.children.push(script);
    let ops = lower(
        &root,
        &LowerOptions {
            id_base: 40,
            tokens: &TokenTable::new(),
        },
    )
    .unwrap();
    assert_eq!(ops.len(), 4);
    assert!(matches!(&ops[1].ui,UiOperationT::UiBehaviour(b) if b.node_id==41));
    assert!(
        matches!(&ops[2].web,WebOperationT::WebBehaviour(b) if b.node_id==41 && b.custom.as_deref()==Some("focus_trap"))
    );
    assert!(
        matches!(&ops[3].web,WebOperationT::ScriptNode(s) if s.parent_id==41 && s.node_id==42 && s.body.as_deref()==Some("scope.action('notify', notify)"))
    );
}

#[test]
fn shared_and_web_markers_lower_to_distinct_wire_forms() {
    for (tag, name) in [("Overlay", "scroll_lock"), ("Stack", "hover")] {
        let mut root = element(tag, 1);
        let mut marker = element("div", 1);
        marker
            .attributes
            .push((AttrName::from_static("data-ewe-behaviour"), name.into()));
        root.children.push(marker);
        let ops = lower(
            &root,
            &LowerOptions {
                id_base: 40,
                tokens: &TokenTable::new(),
            },
        )
        .unwrap();
        assert_eq!(ops.len(), 2);
        let row = &ops[1];
        if name == "scroll_lock" {
            assert!(matches!(&row.ui, UiOperationT::UiBehaviour(behaviour)
                if behaviour.node_id == 41
                    && behaviour.behaviour == BehaviourId::SCROLL_LOCK
                    && behaviour.args.as_ref().is_none_or(Vec::is_empty)));
            assert!(matches!(&row.web, WebOperationT::NONE));
        } else {
            assert!(matches!(&row.web, WebOperationT::WebBehaviour(behaviour)
                if behaviour.node_id == 41
                    && behaviour.behaviour == WebBehaviourId::UNKNOWN
                    && behaviour.custom.as_deref() == Some("hover")
                    && behaviour.args.as_ref().is_none_or(Vec::is_empty)));
            assert!(matches!(&row.ui, UiOperationT::NONE));
        }
    }
}

#[test]
fn unknown_behaviour_name_fails_during_lowering() {
    let mut root = element("Stack", 1);
    let mut marker = element("div", 1);
    marker.attributes.push((
        AttrName::from_static("data-ewe-behaviour"),
        "unregistered_behaviour".into(),
    ));
    root.children.push(marker);

    let result = lower(
        &root,
        &LowerOptions {
            id_base: 40,
            tokens: &TokenTable::new(),
        },
    );
    assert!(matches!(
        result,
        Err(LowerError::BadProp { node_id: 41, prop, value })
            if prop == "data-ewe-behaviour" && value == "unregistered_behaviour"
    ));
}

#[test]
fn reserved_region_identifiers_cannot_overlap_the_allocated_nodes() {
    use foundation_ui_runtime::{
        html,
        view::{anchor, lower, LowerOptions, TokenTable},
    };
    let options = LowerOptions {
        id_base: 100,
        tokens: &TokenTable::default(),
    };
    let parent = anchor(44, html! {<Stack/>});
    let duplicate = anchor(44, html! {<Text/>});
    assert!(lower(&html! {<Stack>{parent}{duplicate}</Stack>}, &options).is_err());
    assert!(lower(&anchor(100, html! {<Text/>}), &options).is_err());
    let ops = lower(&anchor(44, html! {<Text>Hello</Text>}), &options).unwrap();
    assert!(ops.iter().any(
        |op| matches!(&op.ui,foundation_ui_wire::UiOperationT::CreateNode(node) if node.node_id==44)
    ));
}

#[test]
fn frame_mount_markup_has_a_native_subscription_and_preserves_the_web_target() {
    use foundation_ui_runtime::{
        html,
        view::{lower, LowerOptions, TokenTable},
    };
    let options = LowerOptions {
        id_base: 100,
        tokens: &TokenTable::default(),
    };
    let view = html! {<mount-stream protocol="frame" transport="sse" api="/live" data-channel-id="2" data-resume-from="7" target="#sink"/>};
    let ops = lower(&view, &options).unwrap();
    assert!(ops.iter().any(|op|matches!(&op.ui,foundation_ui_wire::UiOperationT::LiveMount(m) if m.endpoint.as_deref()==Some("/live") && m.channel_id==2 && m.resume_from==7)));
    assert!(ops.iter().any(|op|matches!(&op.web,foundation_ui_wire::WebOperationT::WebSetAttribute(a) if a.value.as_deref()==Some("#sink"))));
}

#[test]
fn typed_stream_mount_lowers_like_the_existing_frame_element() {
    use foundation_ui_runtime::{
        html,
        view::{lower, LowerOptions, TokenTable},
    };

    let options = LowerOptions {
        id_base: 100,
        tokens: &TokenTable::default(),
    };
    let typed = html! {
        <MountStream endpoint="/live" channel="2" cursor="7" shared="false"/>
    };
    let existing = html! {
        <mount-stream protocol="frame" api="/live" data-channel-id="2"
                      data-resume-from="7" data-connection-shared="false"/>
    };
    let typed = lower(&typed, &options).unwrap();
    let existing = lower(&existing, &options).unwrap();
    assert_eq!(typed, existing);
}

#[test]
fn mounted_refresh_rejects_duplicate_names_and_an_unrelated_allocator() {
    use foundation_ui_runtime::{html, view::full_view_with_mount};

    let original = html! {
        <Stack id="page"><Text id="heading">Original heading</Text></Stack>
    };
    let ctx = Context::for_render(test_ctx(WALL).0);
    let mount = full_view_with_mount(&ctx, ctx.receiver(), &original, None::<&()>)
        .unwrap()
        .unwrap();

    let refresh = Context::for_render(ctx.inner().fork());
    let first = html! { <Text id="heading">First heading</Text> };
    let second = html! { <Text id="heading">Second heading</Text> };
    let duplicate = html! { <Stack id="page">{first}{second}</Stack> };
    let error = mount
        .refresh(&refresh, refresh.receiver(), &duplicate, &["heading"])
        .unwrap_err();
    assert!(error.to_string().contains("heading"));
    assert!(refresh.into_receiver().drain().is_empty());

    let other = Context::for_render(test_ctx(WALL).0);
    full_view_with_mount(&other, other.receiver(), &original, None::<&()>)
        .unwrap()
        .unwrap();
    let refresh = Context::for_render(other.inner().fork());
    assert!(mount
        .refresh(&refresh, refresh.receiver(), &original, &["heading"])
        .is_err());
    assert!(refresh.into_receiver().drain().is_empty());
}

#[test]
fn named_replacement_keeps_other_handles_and_rejects_stale_or_duplicate_names() {
    use foundation_ui_runtime::{
        action::Interaction,
        html,
        view::{full_view_with_mount, ViewIds},
    };
    use foundation_ui_wire::{PropId, PropValueT};

    fn named_id(base: &foundation_context::Ctx, context: Context, name: &str) -> u32 {
        let messages = prepare_messages(base, context.into_receiver().drain()).unwrap();
        let UiOperationT::Place(placement) = &messages[0].operation.as_ref().unwrap().ui else {
            panic!("Read the queued placement");
        };
        placement
            .operations
            .as_ref()
            .unwrap()
            .iter()
            .find_map(|operation| {
                let UiOperationT::SetProp(prop) = &operation.ui else {
                    return None;
                };
                let PropValueT::Text(text) = &prop.value else {
                    return None;
                };
                (prop.prop == PropId::ID && text.v.as_deref() == Some(name)).then_some(prop.node_id)
            })
            .expect("Find the named node in the queued placement")
    }

    let (base, _) = test_ctx(WALL);
    base.store(ViewIds::default());
    let initial = Context::for_render_on(base.clone(), MountSurface::Native);
    let mut view = full_view_with_mount(
        &initial,
        initial.receiver(),
        &html! {
            <Stack>
                <Stack id="rows"><Button id="old-row">Old</Button></Stack>
                <Text id="summary">One row</Text>
            </Stack>
        },
        None::<&()>,
    )
    .unwrap()
    .unwrap();
    let original = named_id(&base, initial, "old-row");
    let old = Interaction {
        node_id: original,
        event_name: "tap".into(),
        input_value: String::new(),
        state: (),
    };
    assert!(view.owns_event("old-row", &old));

    let rejected = Context::for_render_on(base.clone(), MountSurface::Native);
    assert!(view
        .replace_named(
            &rejected,
            rejected.receiver(),
            "rows",
            &html! { <Stack id="rows"><Text id="summary">Duplicate</Text></Stack> },
            None::<&()>,
        )
        .is_err());
    assert_eq!(rejected.into_receiver().drain().len(), 0);
    assert!(view.owns_event("old-row", &old));

    let update = Context::for_render_on(base.clone(), MountSurface::Native);
    view.replace_named(
        &update,
        update.receiver(),
        "rows",
        &html! { <Stack id="rows"><Button id="new-row">New</Button></Stack> },
        None::<&()>,
    )
    .unwrap();
    let new = Interaction {
        node_id: named_id(&base, update, "new-row"),
        ..old
    };
    assert_ne!(new.node_id, original);
    assert!(view.owns_event("new-row", &new));
    assert!(!view.contains("old-row"));
    let text = Context::for_render_on(base, MountSurface::Native);
    view.refresh(
        &text, text.receiver(),
        &html! { <Stack><Text id="summary">New summary</Text><Button id="new-row">New label</Button></Stack> },
        &["summary", "new-row"],
    ).unwrap();
}
