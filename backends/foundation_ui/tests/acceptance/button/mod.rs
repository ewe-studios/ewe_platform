//! Verify `Button`, `CancelButton`, `SubmitButton`, and Button gallery behavior without a host.

use foundation_ui::components::{
    overlays::{Tooltip, TooltipPlacement},
    Button, CancelButton, SubmitButton,
};
use foundation_ui_traits::{Html, HtmlTag, Part};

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

#[test]
fn button_variants_sizes_roles_and_callbacks_render_expected_attributes() {
    let variants = [
        ("btn-default", "Default", "button-demo-default"),
        ("btn-primary", "Primary", "button-demo-primary"),
        ("btn-secondary", "Secondary", "button-demo-secondary"),
        ("btn-danger", "Danger", "button-demo-danger"),
        ("btn-warning", "Warning", "button-demo-warning"),
        ("btn-success", "Success", "button-demo-success"),
        ("btn-info", "Info", "button-demo-info"),
        ("btn-ghost", "Ghost", "button-demo-ghost"),
        ("btn-link", "Link", "button-demo-link"),
        ("btn-text", "Text", "button-demo-text"),
        (
            "btn-outline-primary",
            "Outline Primary",
            "button-demo-outline-primary",
        ),
        (
            "btn-outline-danger",
            "Outline Danger",
            "button-demo-outline-danger",
        ),
        (
            "btn-outline-warning",
            "Outline Warning",
            "button-demo-outline-warning",
        ),
        (
            "btn-outline-success",
            "Outline Success",
            "button-demo-outline-success",
        ),
        (
            "btn-outline-info",
            "Outline Info",
            "button-demo-outline-info",
        ),
    ];
    let sizes = [
        "button-demo-xs",
        "button-demo-small",
        "button-demo-medium",
        "button-demo-large",
    ];

    for (id, label, variant_class) in variants {
        for size_class in sizes {
            let classes = format!("button-demo {variant_class} {size_class}");
            let enabled = Button::new(id, label, "host:activate")
                .with_utility_classes(classes.clone())
                .with_value(id)
                .with_selected(false)
                .with_action_state()
                .render(true);
            assert_eq!(enabled.tag, Some(HtmlTag::from_name("Button")));
            assert_eq!(attr(&enabled, "id"), Some(id));
            assert_eq!(attr(&enabled, "a11y_label"), Some(label));
            assert_eq!(attr(&enabled, "enabled"), Some("true"));
            assert_eq!(attr(&enabled, "checked"), Some("false"));
            assert_eq!(attr(&enabled, "value"), Some(id));
            assert_eq!(attr(&enabled, "ewe:on:tap"), Some("host:activate"));
            assert_eq!(enabled.parts, [Part::state_marker(0)]);
            assert!(has_class(&enabled, variant_class));
            assert!(has_class(&enabled, size_class));
            assert_eq!(text_content(&enabled), Some(label));

            let disabled = Button::new(id, label, "host:activate")
                .with_utility_classes(format!("{classes} button-demo-disabled"))
                .with_selected(true)
                .with_action_state()
                .render(false);
            assert_eq!(attr(&disabled, "enabled"), Some("false"));
            assert_eq!(attr(&disabled, "checked"), Some("true"));
            assert_eq!(attr(&disabled, "ewe:on:tap"), None);
            assert!(disabled.parts.is_empty());
            assert!(has_class(&disabled, "button-demo-disabled"));
        }
    }

    // Verify passive, link, cancel, and submit button contracts.
    let passive = Button::passive("passive-info", "Info")
        .with_utility_classes("button-demo-default")
        .render(true);
    assert_eq!(attr(&passive, "enabled"), Some("true"));
    assert_eq!(attr(&passive, "ewe:on:tap"), None);
    assert!(has_class(&passive, Button::PASSIVE_CLASS));
    assert!(has_class(&passive, "button-demo-default"));

    let link = Button::new("docs-link", "Open docs", "host:open_link")
        .as_link("docs-key")
        .render(true);
    assert!(has_class(&link, "external-link"));
    assert_eq!(attr(&link, "value"), Some("docs-key"));
    assert_eq!(attr(&link, "ewe:on:tap"), Some("host:open_link"));

    let cancel = CancelButton::new("dialog-cancel", "Dismiss", "host:cancel")
        .with_face("Close")
        .with_utility_classes("cancel-style")
        .with_value("cancel-val")
        .with_action_state()
        .render(true);
    assert_eq!(cancel.tag, Some(HtmlTag::from_name("CancelButton")));
    assert_eq!(attr(&cancel, "a11y_label"), Some("Dismiss"));
    assert_eq!(text_content(&cancel), Some("Close"));
    assert_eq!(attr(&cancel, "value"), Some("cancel-val"));
    assert_eq!(attr(&cancel, "ewe:on:tap"), Some("host:cancel"));
    assert_eq!(cancel.parts, [Part::state_marker(0)]);

    let submit = SubmitButton::new("form-submit", "Save", "host:submit")
        .with_face("Save changes")
        .with_utility_classes("submit-style")
        .with_value("submit-val")
        .with_action_state()
        .render(true);
    assert_eq!(submit.tag, Some(HtmlTag::from_name("SubmitButton")));
    assert_eq!(attr(&submit, "a11y_label"), Some("Save"));
    assert_eq!(text_content(&submit), Some("Save changes"));
    assert_eq!(attr(&submit, "value"), Some("submit-val"));
    assert_eq!(attr(&submit, "ewe:on:tap"), Some("host:submit"));
    assert_eq!(submit.parts, [Part::state_marker(0)]);
}

#[test]
fn button_icons_loading_progress_and_groups_compose_expected_trees() {
    let leading = Button::icon_asset("lead-check", "/explorer-media/check.svg", 16, "icon-tint");
    let trailing = Button::icon_asset(
        "trail-caret",
        "/explorer-media/chevron-down.svg",
        16,
        "icon-tint button-caret",
    );
    let icon_button = Button::new("confirm-btn", "Confirm", "host:confirm")
        .with_utility_classes("button-demo button-demo-primary")
        .render_with_icons(
            Some(leading),
            None,
            Some(trailing),
            "8",
            "button-demo-face",
            true,
        );
    assert!(has_class(&icon_button, "button-with-content"));
    let trigger = find_by_id(&icon_button, "confirm-btn").expect("Trigger button exists");
    assert!(has_class(trigger, "button-with-content-trigger"));
    assert_eq!(attr(trigger, "ewe:on:tap"), Some("host:confirm"));
    assert!(find_by_id(&icon_button, "lead-check").is_some());
    assert!(find_by_id(&icon_button, "trail-caret").is_some());

    // Verify loading spinner replacement keeps button passive and omits tap action.
    let spinner = Button::icon_asset(
        "confirm-btn-busy",
        "/explorer-media/loader.svg",
        16,
        "icon-tint spinner-ring",
    );
    let loading_button = Button::passive("confirm-btn", "Confirm")
        .with_utility_classes("button-demo button-demo-primary loading-face")
        .render_with_icons(Some(spinner), None, None, "8", "button-demo-face", true);
    let loading_trigger =
        find_by_id(&loading_button, "confirm-btn").expect("Loading trigger exists");
    assert_eq!(attr(loading_trigger, "ewe:on:tap"), None);
    assert!(has_class(loading_trigger, "loading-face"));
    assert!(find_by_id(&loading_button, "confirm-btn-busy").is_some());

    // Verify determinate progress ring clamps out-of-range percentages.
    let progress = Button::passive("install-btn", "Installing...")
        .with_utility_classes("button-demo button-demo-primary")
        .render_progress(120, 0xFAFA_FA33, 0xFAFA_FAFF, "button-primary-ring");
    assert_eq!(attr(&progress, "id"), Some("install-btn"));
    assert!(has_class(&progress, "button-demo-progress"));
    let ring = find_by_id(&progress, "install-btn-ring").expect("Progress ring exists");
    assert_eq!(ring.tag, Some(HtmlTag::from_name("DrawingSurface")));
    assert!(attr(ring, "drawing").is_some_and(|d| d.contains("track") && d.contains("fill")));

    // Verify joined horizontal and vertical groups assign edge classes.
    assert_eq!(Button::group_edge_class(false, 0, 1), "");
    assert_eq!(Button::group_edge_class(false, 0, 3), "joined-left");
    assert_eq!(Button::group_edge_class(false, 1, 3), "joined-center");
    assert_eq!(Button::group_edge_class(false, 2, 3), "joined-right");
    assert_eq!(Button::group_edge_class(true, 0, 3), "joined-top");
    assert_eq!(Button::group_edge_class(true, 1, 3), "joined-middle");
    assert_eq!(Button::group_edge_class(true, 2, 3), "joined-bottom");

    let horizontal = Button::joined_group(
        false,
        "button-demo-joined",
        [
            (Button::new("h-1", "One", "host:1"), true),
            (Button::new("h-2", "Two", "host:2"), true),
            (Button::new("h-3", "Three", "host:3"), false),
        ],
    );
    assert_eq!(attr(&horizontal, "axis"), Some("horizontal"));
    assert!(has_class(
        find_by_id(&horizontal, "h-1").unwrap(),
        "joined-left"
    ));
    assert!(has_class(
        find_by_id(&horizontal, "h-2").unwrap(),
        "joined-center"
    ));
    assert!(has_class(
        find_by_id(&horizontal, "h-3").unwrap(),
        "joined-right"
    ));
    assert_eq!(
        attr(find_by_id(&horizontal, "h-3").unwrap(), "ewe:on:tap"),
        None
    );

    let vertical = Button::joined_group(
        true,
        "button-demo-joined",
        [
            (Button::new("v-1", "One", "host:1"), true),
            (Button::new("v-2", "Two", "host:2"), true),
        ],
    );
    assert_eq!(attr(&vertical, "axis"), Some("vertical"));
    assert!(has_class(
        find_by_id(&vertical, "v-1").unwrap(),
        "joined-top"
    ));
    assert!(has_class(
        find_by_id(&vertical, "v-2").unwrap(),
        "joined-bottom"
    ));
}

#[test]
fn button_tooltips_attach_trigger_anchor_placement_and_delay() {
    let trigger = Button::new("tip-btn", "Save", "host:save").render(true);
    let mut tooltip = Tooltip::new("tip-btn-tooltip", "Save current changes")
        .with_placement(TooltipPlacement::TopCenter)
        .with_delay_ms(250);

    // Hidden tooltip omits hint element until shown.
    let hidden = tooltip.render(Some(trigger.clone()));
    assert!(find_by_id(&hidden, "tip-btn").is_some());
    assert!(find_by_id(&hidden, "tip-btn-tooltip").is_none());

    assert!(tooltip.show());
    assert!(!tooltip.show());
    let visible = tooltip.render(Some(trigger.clone()));
    let hint = find_by_id(&visible, "tip-btn-tooltip").expect("Visible tooltip exists");
    assert!(has_class(hint, "tooltip"));
    assert!(has_class(hint, "popup-anchor-tip-btn"));
    assert!(has_class(hint, "popup-top-center"));
    assert!(has_class(hint, "tooltip-delay-250"));
    assert_eq!(text_content(hint), Some("Save current changes"));

    tooltip.hide();
    let hidden_again = tooltip.render(Some(trigger.clone()));
    assert!(find_by_id(&hidden_again, "tip-btn-tooltip").is_none());

    // Desktop trigger renders tooltip metadata immediately.
    let desktop_tip = Tooltip::new("tip-btn-desktop", "Shortcut: Cmd+S")
        .with_desktop_trigger()
        .with_placement(TooltipPlacement::BottomCenter)
        .render(Some(trigger));
    let desktop_hint =
        find_by_id(&desktop_tip, "tip-btn-desktop").expect("Desktop trigger tooltip exists");
    assert!(has_class(desktop_hint, "desktop-overlay-trigger"));
    assert!(has_class(desktop_hint, "popup-anchor-tip-btn"));
    assert!(has_class(desktop_hint, "popup-bottom-center"));

    let empty = tooltip.render(None);
    assert!(empty.children.is_empty());
}

#[cfg(feature = "web")]
mod web_primitives {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use foundation_ui::web::{button, button_with_click, ButtonConfig, ButtonSlots};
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

    fn has_set_attr(ops: &[OperationT], attr_name: &str, expected: &str) -> bool {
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
    }

    fn has_remove_attr(ops: &[OperationT], attr_name: &str) -> bool {
        ops.iter().any(|op| {
            matches!(
                op,
                OperationT {
                    web: Web::WebRemoveAttribute(ref row),
                    ..
                } if wire_name(
                    row.attr_id,
                    row.custom_attr.as_deref(),
                    foundation_ui_traits::ATTR_NAMES,
                ) == Some(attr_name)
            )
        })
    }

    #[test]
    fn web_button_and_click_callback_handle_disabled_loading_and_invocation() {
        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (loading, set_loading) = ctx.signal(false);
        let clicks = Rc::new(Cell::new(0_usize));
        let counter = Rc::clone(&clicks);
        let on_click = ctx.callback(move |_| {
            counter.set(counter.get() + 1);
        });

        let _focusable_disabled = button(
            &ctx,
            &rcv,
            ButtonConfig {
                disabled: false,
                focusable_when_disabled: true,
                class: Some("btn-secondary".into()),
                aria_label: Some("Locked save".into()),
                aria_describedby: Some("save-tip".into()),
            },
            ButtonSlots::single(foundation_ui_traits::Html::text("Save")),
            Some(loading.clone()),
        );
        app.stabilize().unwrap();
        let ops = all_ops(&sent);
        assert!(has_remove_attr(&ops, "disabled"));
        assert!(has_set_attr(&ops, "aria-disabled", "true"));
        assert!(has_set_attr(&ops, "aria-describedby", "save-tip"));
        assert!(has_set_attr(&ops, "class", "btn-secondary"));

        let _clickable = button_with_click(
            &ctx,
            &rcv,
            ButtonConfig {
                disabled: false,
                focusable_when_disabled: false,
                class: Some("btn-primary".into()),
                aria_label: Some("Run action".into()),
                aria_describedby: None,
            },
            ButtonSlots::single(foundation_ui_traits::Html::text("Run")),
            Some(loading),
            on_click.clone(),
        );
        app.stabilize().unwrap();
        let ops = all_ops(&sent);
        assert!(has_set_attr(&ops, "aria-label", "Run action"));
        assert!(has_remove_attr(&ops, "data-loading"));

        app.signals().invoke_callback(
            on_click.callback_id(),
            foundation_signals::EventData::default(),
        );
        assert_eq!(clicks.get(), 1);

        set_loading.set(true);
        app.stabilize().unwrap();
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
        writer::ClientCaps, LengthUnit, MessageT, MountSurface, NodeKind, PlacementKind, Platform,
        PropId, PropValueT, SelectorKind, UiOperationT,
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
            Self::with_caps::<SERVER>(None)
        }

        fn with_caps<const SERVER: bool>(caps: Option<ClientCaps>) -> Self {
            let ctx = foundation_core::env::host();
            if let Some(caps) = caps {
                ctx.store(caps);
            }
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
            harness.tap("gallery-side-Button");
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

    const ALL_SECTIONS: [&str; 12] = [
        "button-section-pressed",
        "button-section-variants",
        "button-section-icons",
        "button-section-progress",
        "button-section-outline",
        "button-section-dropdown",
        "button-section-horizontal",
        "button-section-vertical",
        "button-section-selection",
        "button-section-icon-only",
        "button-section-custom-size",
        "button-section-custom-color",
    ];

    const ALL_VARIANTS: [(&str, &str, &str); 19] = [
        ("button-0", "Default", "button-demo-default"),
        ("button-1", "Primary", "button-demo-primary"),
        ("button-2", "Secondary", "button-demo-secondary"),
        ("button-4", "Danger", "button-demo-danger"),
        ("button-4-warning", "Warning", "button-demo-warning"),
        ("button-4-success", "Success", "button-demo-success"),
        ("button-5-info", "Info", "button-demo-info"),
        ("button-5-ghost", "Ghost", "button-demo-ghost"),
        ("button-5-link", "Link", "button-demo-link"),
        ("button-5-text", "Text", "button-demo-text"),
        (
            "button-outline-1",
            "Primary Button",
            "button-demo-outline-primary",
        ),
        ("button-outline-2", "Normal Button", "button-demo-default"),
        (
            "button-outline-4-danger",
            "Danger Button",
            "button-demo-outline-danger",
        ),
        (
            "button-outline-4-warning",
            "Warning Button",
            "button-demo-outline-warning",
        ),
        (
            "button-outline-4-success",
            "Success Button",
            "button-demo-outline-success",
        ),
        (
            "button-outline-5-info",
            "Info Button",
            "button-demo-outline-info",
        ),
        (
            "button-outline-5-ghost",
            "Ghost Button",
            "button-demo-ghost",
        ),
        ("button-outline-5-link", "Link Button", "button-demo-link"),
        ("button-outline-5-text", "Text Button", "button-demo-text"),
    ];

    fn assert_gallery_sections_variants_and_actions<const SERVER: bool>() {
        let mut harness = ExplorerHarness::new::<SERVER>();
        assert_eq!(harness.text("panel-title"), "Button");
        assert_eq!(harness.text("story-size"), "Size: Medium");
        assert_eq!(harness.text("button-options"), "Options");

        for section_id in ALL_SECTIONS {
            assert!(harness.has(section_id), "Missing section {section_id}");
            assert!(
                harness.has(&format!("{section_id}-frame")),
                "Missing section frame {section_id}-frame"
            );
        }

        // Verify every variant and outline button renders and accepts taps.
        for (id, label, class_name) in ALL_VARIANTS {
            assert_eq!(harness.text(id), label, "{id}");
            assert!(harness.has_class(id, class_name), "{id} -> {class_name}");
            assert!(harness.has_class(id, "button-demo-medium"), "{id}");
            harness.tap(id);
        }

        // Verify icon, dropdown, custom color, and group buttons activate cleanly.
        for id in [
            "custom-pressed-style",
            "button-icon-1",
            "button-icon-2",
            "button-icon-3",
            "button-icon-4",
            "button-icon-5-ghost",
            "button-icon-6-link",
            "button-icon-6-text",
            "button-dropdown-caret-primary",
            "button-dropdown-caret-default",
            "button-outline-3",
            "button-dropdown-caret-ghost",
            "button-dropdown-caret-link",
            "button-dropdown-caret-small",
            "button-one",
            "button-two",
            "button-three",
            "button-vertical-one",
            "button-vertical-two",
            "button-vertical-three",
            "button-6-custom",
            "button-outline-6-custom",
            "button-outline-6-custom-1",
        ] {
            harness.tap(id);
        }

        // Verify icon-only, favorite, and progress buttons remain passive.
        for passive_id in [
            "icon-button-primary",
            "icon-button-secondary",
            "icon-button-danger",
            "icon-button-small-primary",
            "icon-button-outline",
            "icon-button-ghost",
            "icon-button-9",
            "progress-button-1",
            "progress-button-2",
            "progress-button-3",
            "progress-button-4",
        ] {
            assert!(
                harness.try_tap(passive_id).is_err(),
                "{passive_id} must not bind a tap action"
            );
        }
        assert_eq!(harness.node("button-0").kind, NodeKind::BUTTON);
        assert_eq!(harness.node("progress-button-1").kind, NodeKind::STACK);
        assert!(harness.has("progress-button-1-ring"));
        assert!(harness.has("progress-button-4-ring"));
    }

    fn assert_sizes_and_options_flow<const SERVER: bool>() {
        let mut harness = ExplorerHarness::new::<SERVER>();

        // Switch through every size from XSmall to Large.
        for (size_id, label, size_class, icon_px) in [
            ("button-size-xs", "Size: XSmall", "button-demo-xs", "12pt"),
            (
                "button-size-small",
                "Size: Small",
                "button-demo-small",
                "14pt",
            ),
            (
                "button-size-large",
                "Size: Large",
                "button-demo-large",
                "24pt",
            ),
            (
                "button-size-medium",
                "Size: Medium",
                "button-demo-medium",
                "16pt",
            ),
        ] {
            harness.tap("story-size");
            assert!(harness.has("story-size-choices"));
            harness.tap(size_id);
            assert!(!harness.has("story-size-choices"));
            assert_eq!(harness.text("story-size"), label);
            assert!(harness.has_class("button-1", size_class));
            assert_eq!(
                harness.prop("button-icon-1-glyph", PropId::WIDTH),
                Some(icon_px)
            );
        }

        // Enable Disabled and verify enabled buttons become disabled.
        harness.tap("button-options");
        assert!(harness.has("button-options-choices"));
        harness.tap("button-option-disabled");
        assert_eq!(harness.prop("button-1", PropId::ENABLED), Some("false"));
        assert!(harness.has_class("button-1", "button-demo-disabled"));
        assert!(harness.has_class("button-6-custom", "button-disabled-custom"));
        assert!(harness.has_class("button-outline-6-custom", "button-disabled-outline-custom"));
        assert!(harness.try_tap("button-1").is_err());

        // Single-selection toggle switches directly from Disabled to Loading.
        harness.tap("loading-toggle-button");
        assert_eq!(
            harness.prop("disabled-toggle-button", PropId::CHECKED),
            Some("false")
        );
        assert_eq!(
            harness.prop("loading-toggle-button", PropId::CHECKED),
            Some("true")
        );
        assert!(harness.has("button-icon-1-busy"));
        assert!(!harness.has("button-icon-1-glyph"));
        assert!(harness.has_class("button-1", "loading-face"));
        assert!(harness.try_tap("button-1").is_err());
        // Horizontal and vertical groups do not become loading.
        harness.tap("button-one");
        harness.tap("button-vertical-one");

        // Enable Multiple selection, then combine Selected and Compact.
        harness.tap("button-options");
        harness.tap("button-option-multiple");
        harness.tap("selected-toggle-button");
        harness.tap("compact-toggle-button");
        assert_eq!(
            harness.prop("loading-toggle-button", PropId::CHECKED),
            Some("true")
        );
        assert_eq!(
            harness.prop("selected-toggle-button", PropId::CHECKED),
            Some("true")
        );
        assert_eq!(
            harness.prop("compact-toggle-button", PropId::CHECKED),
            Some("true")
        );
        assert_eq!(harness.prop("button-1", PropId::CHECKED), Some("true"));
        assert!(harness.has_class("button-1", "button-demo-selected"));
        assert!(harness.has_class("button-1", "button-compact"));
    }

    fn assert_fallback_save_workflow<const SERVER: bool>() {
        let caps = ClientCaps {
            platform: Platform::Desktop,
            mount: MountSurface::Native,
            vocabulary_version: 0,
        };
        let mut harness = ExplorerHarness::with_caps::<SERVER>(Some(caps));
        assert_eq!(harness.text("button-status"), "No save is in progress.");
        assert_eq!(
            harness.text("button-activation-count"),
            "Accepted activations: 0"
        );
        assert_eq!(
            harness.text("button-selected-status"),
            "Cancel is not selected"
        );
        assert!(harness.try_tap("button-locked").is_err());
        assert!(harness.try_tap("button-finish").is_err());

        // Start save, toggle cancel selection, then finish save.
        harness.tap("button-save");
        assert_eq!(
            harness.text("button-status"),
            "Save in progress. Activate Finish save to complete."
        );
        assert_eq!(
            harness.text("button-activation-count"),
            "Accepted activations: 1"
        );
        assert!(harness.try_tap("button-save").is_err());

        harness.tap("button-cancel");
        assert_eq!(harness.text("button-selected-status"), "Cancel is selected");
        assert_eq!(
            harness.text("button-activation-count"),
            "Accepted activations: 2"
        );

        harness.tap("button-finish");
        assert_eq!(harness.text("button-status"), "No save is in progress.");
        assert_eq!(
            harness.text("button-activation-count"),
            "Accepted activations: 3"
        );
    }

    #[test]
    fn local_button_gallery_covers_all_sections_variants_icons_and_progress() {
        assert_gallery_sections_variants_and_actions::<false>();
    }

    #[test]
    fn server_button_gallery_covers_all_sections_variants_icons_and_progress() {
        assert_gallery_sections_variants_and_actions::<true>();
    }

    #[test]
    fn local_button_sizes_and_options_update_all_variants() {
        assert_sizes_and_options_flow::<false>();
    }

    #[test]
    fn server_button_sizes_and_options_update_all_variants() {
        assert_sizes_and_options_flow::<true>();
    }

    #[test]
    fn local_button_fallback_save_workflow_handles_loading_cancel_and_locked() {
        assert_fallback_save_workflow::<false>();
    }

    #[test]
    fn server_button_fallback_save_workflow_handles_loading_cancel_and_locked() {
        assert_fallback_save_workflow::<true>();
    }
}
