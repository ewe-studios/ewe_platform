//! Verify `Accordion` and `Collapsible` variants, modes, styles, icons, tags, and transitions.

use foundation_ui::components::{
    navigation::{
        Accordion, AccordionItem, AccordionSize, AccordionStyle, Collapsible,
        CollapsibleTriggerPlacement,
    },
    Button,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

fn sample_sections() -> Vec<AccordionItem> {
    vec![
        AccordionItem::section(
            "accessible",
            Button::new("acc-accessible", "Is it accessible?", "host:toggle"),
            "Is it accessible?",
        )
        .with_icon("info")
        .with_badge(Html::view_element(
            "Text",
            vec![("id".into(), "acc-new-tag".into())],
            false,
        ))
        .with_answer(
            "Screen readers read expanded states and keyboard focus moves across headers.",
        ),
        AccordionItem::section(
            "content",
            Button::new("acc-content", "Can it hold controls?", "host:toggle"),
            "Can it hold controls?",
        )
        .with_icon("inbox")
        .with_answer("Items accept any child element.")
        .with_content(Html::view_element(
            "Stack",
            vec![("id".into(), "acc-extra-slot".into())],
            false,
        )),
        AccordionItem::section(
            "disabled-row",
            Button::new("acc-disabled", "Disabled row", "host:toggle"),
            "Disabled row",
        )
        .with_enabled(false)
        .with_icon("")
        .with_answer("Disabled rows stay closed."),
    ]
}

#[test]
fn accordion_single_multiple_and_collapsible_transitions() {
    let items = sample_sections();
    let mut group = Accordion::new("faq-group", false);

    assert!(!group.is_open("accessible"));
    assert!(!group.is_open("content"));

    // Verify single mode opens one row and closes the previous row.
    assert!(group.toggle(&items, "accessible"));
    assert!(group.is_open("accessible"));
    assert!(!group.is_open("content"));

    assert!(group.toggle(&items, "content"));
    assert!(!group.is_open("accessible"));
    assert!(group.is_open("content"));

    // Verify an open row collapses when toggled again.
    assert!(group.toggle(&items, "content"));
    assert!(!group.is_open("content"));

    // Verify unknown keys return false and preserve current state.
    assert!(!group.toggle(&items, "missing"));

    // Verify switching to multiple mode keeps active rows and opens more rows together.
    assert!(group.toggle(&items, "accessible"));
    group.set_multiple(true);
    assert!(group.is_open("accessible"));
    assert!(group.toggle(&items, "content"));
    assert!(group.is_open("accessible"));
    assert!(group.is_open("content"));

    // Verify switching back to single mode clears extra rows on the next new toggle.
    group.set_multiple(false);
    assert!(group.is_open("accessible"));
    assert!(group.is_open("content"));
    assert!(group.toggle(&items, "accessible"));
    assert!(!group.is_open("accessible"));
    assert!(group.is_open("content"));
}

#[test]
fn accordion_styles_sizes_icons_tags_and_descriptions() {
    let items = sample_sections();

    // Verify Plain (ghost), Bordered, and Framed (elevated) container styles.
    let plain = Accordion::new("plain-acc", false)
        .with_style(AccordionStyle::Plain)
        .render(&items);
    assert_eq!(attr(&plain, "id"), Some("plain-acc"));
    assert_eq!(attr(&plain, "class"), Some("accordion-group"));
    assert_eq!(attr(&plain, "spacing"), Some("0"));
    assert!(!has_class(&plain, "accordion-border"));
    assert!(!has_class(&plain, "accordion-rim"));

    let bordered = Accordion::new("border-acc", false)
        .with_style(AccordionStyle::Bordered)
        .render(&items);
    assert_eq!(
        attr(&bordered, "class"),
        Some("accordion-group accordion-border")
    );

    let framed = Accordion::new("framed-acc", false)
        .with_style(AccordionStyle::Framed)
        .render(&items);
    assert_eq!(
        attr(&framed, "class"),
        Some("accordion-group accordion-rim")
    );
    assert_eq!(framed.children.len(), 1);
    assert_eq!(
        attr(&framed.children[0], "class"),
        Some("accordion-wide accordion-border")
    );
    assert_eq!(framed.children[0].children.len(), 8);
    assert!(find_by_id(&framed, "framed-acc-divider-1").is_some());
    assert!(find_by_id(&framed, "framed-acc-divider-2").is_some());

    // Verify every AccordionSize variant and case-insensitive label parser.
    let sizes = [
        (AccordionSize::XSmall, "XSmall", "xsmall"),
        (AccordionSize::Small, "Small", "Small"),
        (AccordionSize::Medium, "Medium", "MEDIUM"),
        (AccordionSize::Large, "Large", "large"),
        (AccordionSize::Custom, "Custom", "CuStOm"),
    ];
    for (variant, suffix, raw_label) in sizes {
        assert_eq!(variant.as_str(), suffix);
        assert_eq!(AccordionSize::from_label(raw_label), Some(variant));

        let mut sized = Accordion::new("sized-acc", false);
        sized.set_size(variant);
        assert_eq!(sized.size(), variant);
        assert!(sized.toggle(&items, "content"));

        let tree = sized.render(&items);
        let header = find_by_id(&tree, "acc-content").expect("Content trigger exists");
        assert!(has_class(header, &format!("accordion-header-{suffix}")));
        let body = find_by_id(&tree, "acc-content-body").expect("Open content body exists");
        assert!(has_class(body, "accordion-open"));
        assert!(has_class(body, &format!("accordion-body-{suffix}")));
        assert_eq!(
            text_content(find_by_id(&tree, "acc-content-answer").expect("Answer text renders")),
            Some("Items accept any child element.")
        );
        assert!(find_by_id(&tree, "acc-extra-slot").is_some());
    }
    assert_eq!(AccordionSize::from_label("unknown"), None);

    // Verify plain icons, tiled icons, tags, bold titles, and muted answers.
    let mut styled = Accordion::new("styled-acc", true)
        .with_size(AccordionSize::Custom)
        .with_style(AccordionStyle::Framed)
        .with_icons(true)
        .with_icon_tiles(true)
        .with_icon_assets("/explorer-media/", ".svg")
        .with_bold_titles(true)
        .with_muted_answers(true);
    styled.toggle_key("accessible");

    let tiled_tree = styled.render(&items);
    let tile = find_by_id(&tiled_tree, "acc-accessible-tile").expect("Icon tile exists");
    assert!(has_class(tile, "accordion-tile"));
    assert_eq!(attr(tile, "align"), Some("center"));
    let icon = find_by_id(tile, "acc-accessible-icon").expect("Tiled icon exists");
    assert_eq!(attr(icon, "source"), Some("/explorer-media/info.svg"));
    assert_eq!(attr(icon, "width"), Some("16"));
    assert_eq!(attr(icon, "height"), Some("16"));
    assert!(find_by_id(&tiled_tree, "acc-new-tag").is_some());
    assert!(has_class(
        find_by_id(&tiled_tree, "acc-accessible-title").expect("Title exists"),
        "accordion-bold"
    ));
    assert!(has_class(
        find_by_id(&tiled_tree, "acc-accessible-answer").expect("Answer exists"),
        "accordion-muted"
    ));
    assert!(find_by_id(&tiled_tree, "acc-disabled-icon").is_none());

    // Verify switching from tiled icons to plain icons removes the tile wrapper.
    let plain_icons_tree = styled.clone().with_icon_tiles(false).render(&items);
    assert!(find_by_id(&plain_icons_tree, "acc-accessible-tile").is_none());
    assert!(find_by_id(&plain_icons_tree, "acc-accessible-icon").is_some());

    // Verify disabling icons hides all leading icons.
    let hidden_icons_tree = styled.with_icons(false).render(&items);
    assert!(find_by_id(&hidden_icons_tree, "acc-accessible-icon").is_none());
    assert!(find_by_id(&hidden_icons_tree, "acc-content-icon").is_none());
}

#[test]
fn accordion_disabled_items_and_keyboard_navigation_contracts() {
    let items = sample_sections();
    let mut group = Accordion::new("kbd-acc", false);

    // Verify disabled row blocks toggles, omits tap bindings, and hides its chevron.
    assert!(!group.toggle(&items, "disabled-row"));
    assert!(!group.is_open("disabled-row"));
    assert!(group.toggle(&items, "accessible"));

    let active_tree = group.render(&items);
    let enabled_btn = find_by_id(&active_tree, "acc-accessible").expect("Enabled trigger");
    assert_eq!(attr(enabled_btn, "enabled"), Some("true"));
    assert_eq!(attr(enabled_btn, "expanded"), Some("true"));
    assert_eq!(attr(enabled_btn, "ewe:on:tap"), Some("host:toggle"));
    assert!(!has_class(enabled_btn, "skip-tab"));

    let closed_btn = find_by_id(&active_tree, "acc-content").expect("Closed enabled trigger");
    assert_eq!(attr(closed_btn, "enabled"), Some("true"));
    assert_eq!(attr(closed_btn, "expanded"), Some("false"));
    assert_eq!(attr(closed_btn, "ewe:on:tap"), Some("host:toggle"));
    assert!(!has_class(closed_btn, "skip-tab"));

    let disabled_btn = find_by_id(&active_tree, "acc-disabled").expect("Disabled trigger");
    assert_eq!(attr(disabled_btn, "enabled"), Some("false"));
    assert_eq!(attr(disabled_btn, "expanded"), Some("false"));
    assert_eq!(attr(disabled_btn, "ewe:on:tap"), None);
    assert!(find_by_id(&active_tree, "acc-disabled-chevron").is_none());
    assert!(has_class(
        find_by_id(&active_tree, "acc-disabled-title").expect("Disabled title"),
        "accordion-muted"
    ));

    // Verify group disable blocks every trigger while preserving existing open state.
    group.set_disabled(true);
    assert!(group.is_disabled());
    assert!(!group.toggle(&items, "content"));
    assert!(group.is_open("accessible"));

    let disabled_tree = group.render(&items);
    for (id, title_id) in [
        ("acc-accessible", "acc-accessible-title"),
        ("acc-content", "acc-content-title"),
        ("acc-disabled", "acc-disabled-title"),
    ] {
        let btn = find_by_id(&disabled_tree, id).expect("Header button exists");
        assert_eq!(attr(btn, "enabled"), Some("false"));
        assert_eq!(attr(btn, "ewe:on:tap"), None);
        assert!(has_class(
            find_by_id(&disabled_tree, title_id).expect("Title exists"),
            "accordion-muted"
        ));
    }
    assert!(find_by_id(&disabled_tree, "acc-accessible-chevron").is_none());
    assert!(find_by_id(&disabled_tree, "acc-content-chevron").is_none());
}

#[test]
fn accordion_disclosures_and_collapsible_variants() {
    let first_disclosure = Collapsible::new(
        "disc-one",
        "disc-one-panel",
        Button::new("disc-one-trigger", "First", "host:disc"),
    )
    .with_retained_content(true);
    let second_disclosure = Collapsible::new(
        "disc-two",
        "disc-two-panel",
        Button::new("disc-two-trigger", "Second", "host:disc"),
    )
    .with_disabled(true);

    let items = vec![
        AccordionItem::new(
            "one",
            first_disclosure.clone(),
            Html::view_element("Text", vec![("id".into(), "disc-one-body".into())], false),
        ),
        AccordionItem::new(
            "two",
            second_disclosure,
            Html::view_element("Text", vec![("id".into(), "disc-two-body".into())], false),
        ),
    ];

    let mut group = Accordion::new("disc-acc", false);
    assert!(group.toggle(&items, "one"));
    let tree = group.render(&items);
    assert_eq!(attr(&tree, "id"), Some("disc-acc"));
    assert_eq!(attr(&tree, "class"), Some("accordion"));

    let open_panel = find_by_id(&tree, "disc-one-panel").expect("Open disclosure panel");
    assert_eq!(attr(open_panel, "hidden"), Some("false"));
    assert!(has_class(open_panel, "accordion-open"));
    assert!(find_by_id(&tree, "disc-one-body").is_some());
    assert!(find_by_id(&tree, "disc-two-panel").is_none());

    // Verify bottom placement, trigger classes, tooltip, and bottom card layout on Collapsible.
    let face = Html::view_element("Text", vec![("id".into(), "custom-face".into())], false);
    let content = vec![Html::view_element(
        "Text",
        vec![("id".into(), "custom-body".into())],
        false,
    )];
    let custom = first_disclosure
        .clone()
        .with_container_class("custom-disc")
        .with_spacing("8")
        .with_trigger_placement(CollapsibleTriggerPlacement::Bottom)
        .with_trigger_wrapper_class("trigger-wrap")
        .with_trigger_classes("open-trig", "closed-trig")
        .with_trigger_tooltip("Toggle details");

    let custom_closed =
        custom.render_custom(false, true, face.clone(), |w| w, None, content.clone());
    assert!(has_class(&custom_closed, "custom-disc"));
    assert_eq!(attr(&custom_closed, "spacing"), Some("8"));
    let retained_panel =
        find_by_id(&custom_closed, "disc-one-panel").expect("Retained closed panel exists");
    assert_eq!(attr(retained_panel, "hidden"), Some("true"));
    assert!(has_class(retained_panel, "accordion-closed"));
    assert!(find_by_id(&custom_closed, "disc-one-trigger-tooltip").is_some());
    assert!(has_class(
        find_by_id(&custom_closed, "disc-one-trigger").expect("Closed trigger exists"),
        "closed-trig"
    ));

    let bottom_card = custom.render_bottom_card(
        true,
        true,
        "card-surface",
        "card-class",
        face,
        Html::view_element("Text", vec![("id".into(), "card-summary".into())], false),
        content,
    );
    assert_eq!(attr(&bottom_card.children[0], "id"), Some("card-surface"));
    assert!(find_by_id(&bottom_card.children[0], "custom-body").is_some());
    assert_eq!(
        attr(
            find_by_id(&bottom_card, "disc-one-trigger").expect("Open trigger exists"),
            "expanded"
        ),
        Some("true")
    );

    // Verify Collapsible chevron helpers map open and closed states.
    assert_eq!(
        attr(&Collapsible::chevron("chev-open", true), "source"),
        Some("chevron-down")
    );
    assert_eq!(
        attr(&Collapsible::chevron("chev-closed", false), "source"),
        Some("chevron-right")
    );
    assert_eq!(
        attr(&Collapsible::vertical_chevron("vchev-open", true), "source"),
        Some("chevron-up")
    );
    assert_eq!(
        attr(
            &Collapsible::vertical_chevron("vchev-closed", false),
            "source"
        ),
        Some("chevron-down")
    );
}

#[cfg(feature = "web")]
mod web_accordion {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{
        accordion, accordion::BEHAVIOURS, AccordionConfig, AccordionItem as WebAccordionItem,
    };
    use foundation_ui_traits::Html;
    use foundation_ui_wire::{OperationT, WebOperationT as Web};
    use foundation_wasm_ui::App;

    fn wire_name<'a>(
        id: u16,
        custom: Option<&'a str>,
        names: &'static [&'static str],
    ) -> Option<&'a str> {
        if id == 0 {
            custom
        } else {
            names.get(usize::from(id) - 1).copied()
        }
    }

    fn all_ops(sent: &Rc<RefCell<Vec<Vec<OperationT>>>>) -> Vec<OperationT> {
        sent.borrow().iter().flatten().cloned().collect()
    }

    #[test]
    fn web_accordion_signal_state_aria_and_disabled_policies() {
        assert_eq!(BEHAVIOURS.len(), 2);

        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (open_items, set_open) = ctx.signal::<Vec<String>>(vec!["a".to_owned()]);
        let items = vec![
            WebAccordionItem {
                value: "a".to_owned(),
                header: Html::text("Section A"),
                panel: Html::text("Panel A"),
                disabled: false,
            },
            WebAccordionItem {
                value: "b".to_owned(),
                header: Html::text("Section B"),
                panel: Html::text("Panel B"),
                disabled: true,
            },
        ];

        let _handle = accordion(
            &ctx,
            &rcv,
            AccordionConfig {
                multiple: true,
                disabled: false,
                class: Some("custom-web-accordion".into()),
            },
            &open_items,
            set_open.clone(),
            items,
        );
        app.stabilize().unwrap();

        let ops = all_ops(&sent);
        let has_attr = |attr_name: &str, expected: &str| {
            ops.iter().any(|op| {
                matches!(
                    op,
                    OperationT {
                        web: Web::WebSetAttribute(ref row),
                        ..
                    } if wire_name(
                        row.attr_id,
                        row.custom_attr.as_deref(),
                        foundation_ui_traits::ATTR_NAMES,
                    ) == Some(attr_name)
                        && row.value.as_deref() == Some(expected)
                )
            })
        };

        assert!(has_attr("data-multiple", ""));
        assert!(has_attr("aria-controls", "accordion-panel-a"));
        assert!(has_attr("aria-labelledby", "accordion-trigger-a"));
        assert!(has_attr("aria-expanded", "true"));
        assert!(has_attr("aria-expanded", "false"));
        assert!(has_attr("disabled", ""));

        // Verify updating the open set updates expanded state without errors.
        set_open.set(Vec::new());
        app.stabilize().unwrap();
        let updated_ops = all_ops(&sent);
        assert!(updated_ops.iter().any(|op| {
            matches!(
                op,
                OperationT {
                    web: Web::WebSetAttribute(ref row),
                    ..
                } if wire_name(
                    row.attr_id,
                    row.custom_attr.as_deref(),
                    foundation_ui_traits::ATTR_NAMES,
                ) == Some("aria-expanded")
                    && row.value.as_deref() == Some("false")
            )
        }));
    }
}

#[cfg(feature = "stories")]
mod explorer_stories {
    use std::{collections::BTreeMap, sync::Arc};

    use foundation_context::{
        env::{EntropySourceExt, Env},
        Ctx,
    };
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::stories::explorer;
    use foundation_ui_runtime::{
        action::{
            prepare_messages, ActionRef, ActionRegistry, Context, RawInput, RawInteraction, Surface,
        },
        state::{install_state_signer, verify_state, HmacStateSigner, StateConfig},
    };
    use foundation_ui_wire::{
        LengthUnit, MessageT, MountSurface, NodeKind, PlacementKind, Platform, PropId, PropValueT,
        SelectorKind, UiOperationT,
    };

    #[derive(Default)]
    struct Node {
        kind: NodeKind,
        text: Option<String>,
        props: BTreeMap<PropId, String>,
        actions: BTreeMap<String, String>,
        children: Vec<u32>,
        parent: Option<u32>,
        state: Option<Vec<u8>>,
    }

    struct ExplorerHarness {
        ctx: Ctx,
        registry: ActionRegistry,
        nodes: BTreeMap<u32, Node>,
    }

    impl ExplorerHarness {
        fn new<const SERVER: bool>() -> Self {
            let ctx = foundation_core::env::host();
            if SERVER {
                let key = ctx
                    .get::<Env>()
                    .expect("Host environment")
                    .entropy()
                    .fill_new()
                    .expect("Generate state key");
                let signer =
                    HmacStateSigner::new(key, StateConfig::default()).expect("Create state signer");
                install_state_signer(&ctx, Arc::new(signer));
                explorer::document::install_server(&ctx);
            } else {
                explorer::install(&ctx);
            }
            let registry = explorer::registry::<SERVER>().expect("Build Explorer action registry");
            let mut nodes = BTreeMap::new();
            nodes.insert(
                1,
                Node {
                    kind: NodeKind::STACK,
                    ..Node::default()
                },
            );
            let mut harness = Self {
                ctx,
                registry,
                nodes,
            };
            let catalog_action = if SERVER {
                "server:component_catalog"
            } else {
                "host:component_catalog"
            };
            harness.run_request(
                catalog_action,
                1,
                String::new(),
                RawInput::Text(String::new()),
                None,
            );
            harness.tap("gallery-side-Accordion");
            harness
        }

        fn find_id(&self, id: &str) -> Option<u32> {
            self.nodes.iter().find_map(|(&node_id, node)| {
                (node.props.get(&PropId::ID).map(String::as_str) == Some(id)).then_some(node_id)
            })
        }

        fn node(&self, id: &str) -> &Node {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
            &self.nodes[&node_id]
        }

        fn has(&self, id: &str) -> bool {
            self.find_id(id).is_some()
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            self.node(id).props.get(&prop).map(String::as_str)
        }

        fn has_class(&self, id: &str, expected: &str) -> bool {
            self.prop(id, PropId::UTILITY_CLASSES)
                .is_some_and(|classes| classes.split_whitespace().any(|class| class == expected))
        }

        fn text(&self, id: &str) -> String {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
            let mut out = String::new();
            self.collect_text(node_id, &mut out);
            out
        }

        fn collect_text(&self, node_id: u32, out: &mut String) {
            let Some(node) = self.nodes.get(&node_id) else {
                return;
            };
            if let Some(text) = &node.text {
                out.push_str(text);
            }
            for &child in &node.children {
                self.collect_text(child, out);
            }
        }

        fn state_for_node(&self, mut node_id: u32) -> Option<Vec<u8>> {
            loop {
                let node = self.nodes.get(&node_id)?;
                if let Some(state) = &node.state {
                    return Some(state.clone());
                }
                node_id = node.parent?;
            }
        }

        fn tap(&mut self, id: &str) {
            self.try_tap(id)
                .unwrap_or_else(|err| panic!("Tap {id:?} failed: {err}"));
        }

        fn try_tap(&mut self, id: &str) -> Result<(), String> {
            let node_id = self
                .find_id(id)
                .ok_or_else(|| format!("Missing node {id:?}"))?;
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .ok_or_else(|| format!("Node {id:?} lacks TAP action"))?;
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            let state = self.state_for_node(node_id);
            self.try_run_request(&action, node_id, "tap".to_owned(), input_value, state)
        }

        fn change_checked(&mut self, id: &str, checked: bool) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks CHANGE action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                "change".to_owned(),
                RawInput::Text(if checked { "true" } else { "false" }.to_owned()),
                state,
            );
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) {
            self.try_run_request(action, root_node, event_name, input_value, state)
                .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
        }

        fn try_run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) -> Result<(), String> {
            let parsed =
                ActionRef::parse(action).map_err(|err| format!("Parse {action}: {err}"))?;
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .map_err(|err| format!("Lookup {action}: {err}"))?;
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed))
                    .transpose()
                    .map_err(|err| err.to_string())?
            } else {
                None
            };
            let call = Context::for_action_on_platform(
                self.ctx.clone(),
                MountSurface::Native,
                Platform::Desktop,
                Some(root_node),
            );
            let event = RawInteraction {
                node_id: root_node,
                event_name,
                input_value,
                state_body,
            };
            block_on_future_scoped(entry.call_raw(&call, event)).map_err(|err| err.to_string())?;
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).map_err(|err| err.to_string())?;
            for message in messages {
                self.apply_message(message);
            }
            Ok(())
        }

        fn apply_message(&mut self, message: MessageT) {
            if let Some(op) = message.operation {
                self.apply_ui_op(op.ui);
            }
        }

        fn insert_child(&mut self, parent_id: u32, child_id: u32, before_id: Option<u32>) {
            if child_id == 0 || !self.nodes.contains_key(&child_id) {
                return;
            }
            if let Some(child) = self.nodes.get_mut(&child_id) {
                child.parent = Some(parent_id);
            }
            if let Some(parent) = self.nodes.get_mut(&parent_id) {
                if !parent.children.contains(&child_id) {
                    let pos = before_id
                        .and_then(|target| parent.children.iter().position(|&c| c == target))
                        .unwrap_or(parent.children.len());
                    parent.children.insert(pos, child_id);
                }
            }
        }

        fn remove_subtree(&mut self, node_id: u32) {
            if let Some(node) = self.nodes.remove(&node_id) {
                if let Some(parent) = node.parent.and_then(|pid| self.nodes.get_mut(&pid)) {
                    parent.children.retain(|&child| child != node_id);
                }
                for child in node.children {
                    self.remove_subtree(child);
                }
            }
        }

        fn apply_ui_op(&mut self, op: UiOperationT) {
            match op {
                UiOperationT::CreateNode(v) => {
                    self.remove_subtree(v.node_id);
                    self.nodes.insert(
                        v.node_id,
                        Node {
                            kind: v.kind,
                            ..Node::default()
                        },
                    );
                }
                UiOperationT::SetText(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        node.text = v.text;
                    }
                }
                UiOperationT::SetProp(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let Some(text) = prop_value_text(&v.value) {
                            node.props.insert(v.prop, text);
                        }
                    }
                }
                UiOperationT::AppendChild(v) => {
                    self.insert_child(v.parent_id, v.child_id, None);
                }
                UiOperationT::InsertBefore(v) => {
                    self.insert_child(v.parent_id, v.child_id, Some(v.before_id));
                }
                UiOperationT::Remove(v) => self.remove_subtree(v.node_id),
                UiOperationT::ReplaceSubtree(v) => {
                    let children = self
                        .nodes
                        .get_mut(&v.node_id)
                        .map(|n| std::mem::take(&mut n.children))
                        .unwrap_or_default();
                    for child in children {
                        self.remove_subtree(child);
                    }
                    for nested in v.operations.unwrap_or_default() {
                        self.apply_ui_op(nested.ui);
                    }
                }
                UiOperationT::BindAction(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let (Some(event), Some(action)) = (v.event.variant_name(), v.action) {
                            node.actions.insert(event.to_owned(), action);
                        }
                    }
                }
                UiOperationT::UnbindAction(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let Some(event) = v.event.variant_name() {
                            node.actions.remove(event);
                        }
                    }
                }
                UiOperationT::AttachState(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.root_node) {
                        node.state = v.state;
                    }
                }
                UiOperationT::Place(place) => {
                    if place.kind == PlacementKind::FullView {
                        let children = self
                            .nodes
                            .get_mut(&1)
                            .map(|n| std::mem::take(&mut n.children))
                            .unwrap_or_default();
                        for child in children {
                            self.remove_subtree(child);
                        }
                        for nested in place.operations.unwrap_or_default() {
                            self.apply_ui_op(nested.ui);
                        }
                        self.insert_child(1, place.root_node, None);
                        return;
                    }
                    let target_id = match place.target.as_ref().map(|t| t.kind) {
                        Some(SelectorKind::Receiving) | None => 1,
                        Some(SelectorKind::Id | SelectorKind::TypedId) => {
                            let name = place
                                .target
                                .as_ref()
                                .and_then(|t| t.text.as_deref())
                                .unwrap_or_default();
                            self.find_id(name).unwrap_or(1)
                        }
                        Some(SelectorKind::NodeId) => {
                            place.target.as_ref().map_or(1, |t| t.node_id)
                        }
                        _ => 1,
                    };
                    if place.kind == PlacementKind::Remove {
                        self.remove_subtree(target_id);
                        return;
                    }
                    let parent = if place.kind == PlacementKind::Swap {
                        self.nodes.get(&target_id).and_then(|n| n.parent)
                    } else {
                        Some(target_id)
                    }
                    .unwrap_or(1);
                    let before = if place.kind == PlacementKind::Swap {
                        self.nodes.get(&parent).and_then(|p| {
                            p.children
                                .iter()
                                .position(|&c| c == target_id)
                                .and_then(|idx| p.children.get(idx + 1).copied())
                        })
                    } else {
                        None
                    };
                    if place.kind == PlacementKind::Swap {
                        self.remove_subtree(target_id);
                    }
                    for nested in place.operations.unwrap_or_default() {
                        self.apply_ui_op(nested.ui);
                    }
                    self.insert_child(parent, place.root_node, before);
                }
                _ => {}
            }
        }
    }

    fn prop_value_text(value: &PropValueT) -> Option<String> {
        match value {
            PropValueT::Length(v) => {
                let length = v.v.as_ref()?;
                match length.unit {
                    LengthUnit::Point => Some(format!("{}pt", length.value)),
                    LengthUnit::Percent => Some(format!("{}%", length.value)),
                    LengthUnit::Auto => Some("auto".to_owned()),
                    _ => None,
                }
            }
            PropValueT::FontToken(v) => Some(format!("font:{}", v.id)),
            PropValueT::ColorToken(v) => Some(format!("color:{}", v.id)),
            PropValueT::Alignment(v) => v.v.variant_name().map(ToOwned::to_owned),
            PropValueT::Axis(v) => v.v.variant_name().map(ToOwned::to_owned),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            PropValueT::Text(v) => v.v.clone(),
            _ => None,
        }
    }

    fn verify_accordion_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        assert_eq!(app.node("accordion-default").kind, NodeKind::STACK);
        assert_eq!(app.node("accordion-accessible").kind, NodeKind::BUTTON);
        assert_eq!(app.text("panel-title"), "Accordion");
        assert_eq!(
            app.text("panel-description"),
            "The accordion uses collapse internally to make it collapsible."
        );
        assert_eq!(app.text("accordion-new"), "New");
        assert_eq!(
            app.prop("accordion-accessible", PropId::EXPANDED),
            Some("true")
        );
        assert_eq!(
            app.prop("accordion-account", PropId::EXPANDED),
            Some("true")
        );
        assert_eq!(
            app.prop("accordion-disabled-item", PropId::ENABLED),
            Some("false")
        );
        assert!(app.try_tap("accordion-disabled-item").is_err());

        // Verify single mode expands content with controls and collapses accessible.
        app.tap("accordion-content");
        assert_eq!(
            app.prop("accordion-accessible", PropId::EXPANDED),
            Some("false")
        );
        assert_eq!(
            app.prop("accordion-content", PropId::EXPANDED),
            Some("true")
        );
        assert!(app.has("accordion-switch"));
        assert!(app.has("accordion-checkbox"));
        app.change_checked("accordion-switch", true);
        assert_eq!(app.prop("accordion-switch", PropId::CHECKED), Some("true"));
        app.change_checked("accordion-checkbox", true);
        assert_eq!(
            app.prop("accordion-checkbox", PropId::CHECKED),
            Some("true")
        );

        // Verify collapsing the active item leaves all default rows closed.
        app.tap("accordion-content");
        assert_eq!(
            app.prop("accordion-content", PropId::EXPANDED),
            Some("false")
        );

        // Verify Multiple, Icons, Bordered, and Disabled options.
        app.tap("accordion-options");
        app.tap("accordion-option-multiple");
        app.tap("accordion-accessible");
        app.tap("accordion-animated");
        assert_eq!(
            app.prop("accordion-accessible", PropId::EXPANDED),
            Some("true")
        );
        assert_eq!(
            app.prop("accordion-animated", PropId::EXPANDED),
            Some("true")
        );

        app.tap("accordion-options");
        app.tap("accordion-option-icons");
        assert!(app.has("accordion-accessible-icon"));
        assert!(!app.has("accordion-disabled-item-icon"));

        app.tap("accordion-options");
        app.tap("accordion-option-bordered");
        assert!(app.has_class("accordion-default", "accordion-border"));

        app.tap("accordion-options");
        app.tap("accordion-option-disabled");
        assert!(app.try_tap("accordion-content").is_err());
        assert!(app.try_tap("accordion-privacy").is_err());
        app.tap("accordion-options");
        app.tap("accordion-option-disabled");

        // Verify Size menu updates Default rows while keeping Custom fixed.
        for (id, label, suffix) in [
            ("accordion-size-xsmall", "Size: XSmall", "XSmall"),
            ("accordion-size-small", "Size: Small", "Small"),
            ("accordion-size-medium", "Size: Medium", "Medium"),
            ("accordion-size-large", "Size: Large", "Large"),
        ] {
            app.tap("accordion-size");
            app.tap(id);
            assert_eq!(app.text("accordion-size"), label);
            assert!(app.has_class(
                "accordion-accessible",
                &format!("accordion-header-{suffix}")
            ));
            assert!(app.has_class("accordion-account", "accordion-header-Custom"));
        }
    }

    #[test]
    fn accordion_explorer_local_and_server_flows_succeed() {
        verify_accordion_explorer_flow::<false>();
        verify_accordion_explorer_flow::<true>();
    }
}
