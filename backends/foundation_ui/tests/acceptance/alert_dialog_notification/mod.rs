//! Verify `AlertDialog` variants, close prevention, Explorer stories, and `Notification` lifecycle.

use foundation_ui::components::{
    overlays::{
        AlertDialog, AlertDialogFooterLayout, AlertDialogIconPlacement, CloseReason, Notification,
        NotificationItem, NotificationKind, NotificationPlacement,
    },
    Button,
};
use foundation_ui_traits::{Html, HtmlTag};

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

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

#[test]
fn alert_dialog_prevent_close_and_notification_card_lifecycle() {
    let mut dialog = AlertDialog::new("sync-alert", "Sync in progress");
    dialog.open();
    assert!(dialog.render(Html::new()).is_some());

    // Backdrop presses never close an AlertDialog even when the callback returns true.
    assert!(!dialog.close(CloseReason::Backdrop, |_| true));
    assert!(dialog.render(Html::new()).is_some());

    // A cancel callback that returns false keeps the dialog open.
    let closed_on_wait = dialog.close(CloseReason::Cancel, |_| false);
    assert!(!closed_on_wait);
    assert!(dialog.render(Html::new()).is_some());

    // A confirm callback that returns true closes the dialog so a feedback notification can show.
    let closed_on_confirm = dialog.close(CloseReason::Confirm, |_| true);
    assert!(closed_on_confirm);
    assert!(dialog.render(Html::new()).is_none());

    // Feedback notification renders inside a bounded card with a dismiss button and auto-dismiss delay.
    let mut notifications =
        Notification::new("alert-feedback").with_placement(NotificationPlacement::TopCenter);
    let item = NotificationItem::new("sync-cancelled", NotificationKind::Info)
        .with_title("Sync cancelled")
        .with_message("The background sync stopped before completion.")
        .with_auto_dismiss_ms(Some(4_000))
        .with_close_action("dismiss_notification", "sync-cancelled");
    assert!(!notifications.upsert_item(item));
    assert!(notifications.has_item("sync-cancelled"));

    let tree = notifications.render_stacks();
    let stack = find_by_id(&tree, "alert-feedback-top-center")
        .expect("Top-center notification stack must render");
    assert!(has_class(stack, "notification-stack"));

    let card = find_by_id(stack, "sync-cancelled").expect("Bounded notification card must render");
    assert!(has_class(card, "notification-card"));
    assert!(has_class(card, "toast-auto-ms-4000"));

    let close = find_by_id(card, "sync-cancelled-close")
        .expect("Notification card must include a close action");
    assert!(has_class(close, "notification-close"));

    let mut card_text = String::new();
    collect_text(card, &mut card_text);
    assert!(card_text.contains("Sync cancelled"));

    // Dismissing the notification removes it from the rendered stack.
    assert!(notifications.dismiss("sync-cancelled"));
    assert!(!notifications.has_item("sync-cancelled"));
    let cleared = notifications.render_stacks();
    assert!(find_by_id(&cleared, "sync-cancelled").is_none());
}

#[test]
fn alert_dialog_layouts_icons_and_close_button_variants() {
    let copy = Html::view_element(
        "Text",
        vec![("id".into(), "alert-dialog-message".into())],
        false,
    );
    let confirm = Button::new("alert-dialog-confirm", "Delete", "host:delete").render(true);
    let cancel = Button::cancel("alert-dialog-cancel", "Cancel", "host:cancel").render(true);

    // Closed AlertDialog renders nothing from render_layout.
    let mut leading = AlertDialog::new("alert-dialog-modal", "Delete File")
        .with_header_icon(
            Html::view_element(
                "Text",
                vec![("id".into(), "alert-dialog-icon".into())],
                false,
            ),
            AlertDialogIconPlacement::Leading,
        )
        .with_footer_layout(AlertDialogFooterLayout::Horizontal);
    assert!(leading
        .render_layout(copy.clone(), confirm.clone(), Some(cancel.clone()))
        .is_none());

    leading.open();
    let tree = leading
        .render_layout(copy.clone(), confirm.clone(), Some(cancel.clone()))
        .expect("Open leading-icon dialog must render");
    assert!(has_class(&tree, "alert-dialog"));
    let body = find_by_id(&tree, "alert-dialog-body").expect("Body scroll must render");
    let header = &body.children[0];
    assert_eq!(attr(header, "axis"), Some("horizontal"));
    assert_eq!(attr(&header.children[0], "id"), Some("alert-dialog-icon"));
    assert_eq!(
        attr(&header.children[1], "id"),
        Some("alert-dialog-message")
    );
    let footer = find_by_id(&tree, "alert-dialog-footer").expect("Footer must render");
    assert_eq!(attr(footer, "axis"), Some("horizontal"));
    assert_eq!(attr(&footer.children[0], "id"), Some("alert-dialog-cancel"));
    assert_eq!(
        attr(&footer.children[1], "id"),
        Some("alert-dialog-confirm")
    );

    // Top-centered icon with vertical footer places Confirm above Cancel.
    let mut vertical = AlertDialog::new("alert-dialog-modal", "Permission")
        .with_header_icon(
            Html::view_element(
                "Text",
                vec![("id".into(), "alert-dialog-icon".into())],
                false,
            ),
            AlertDialogIconPlacement::TopCentered,
        )
        .with_footer_layout(AlertDialogFooterLayout::Vertical);
    vertical.open();
    let vertical_tree = vertical
        .render_layout(copy.clone(), confirm.clone(), Some(cancel.clone()))
        .expect("Open vertical dialog must render");
    let vertical_footer =
        find_by_id(&vertical_tree, "alert-dialog-footer").expect("Vertical footer must render");
    assert_eq!(attr(vertical_footer, "axis"), None);
    assert_eq!(
        attr(&vertical_footer.children[0], "id"),
        Some("alert-dialog-confirm")
    );
    assert_eq!(
        attr(&vertical_footer.children[1], "id"),
        Some("alert-dialog-cancel")
    );

    // Close button without icon renders plain CancelButton inside header.
    let mut with_cross = AlertDialog::new("sync-modal", "Sync")
        .with_close_button(Button::cancel("sync-cross", "Close", "host:close"), None);
    with_cross.open();
    let cross_tree = with_cross
        .render_layout(copy, confirm, None)
        .expect("Open close-button dialog must render");
    let cross = find_by_id(&cross_tree, "sync-cross").expect("Header close button must render");
    assert_eq!(cross.tag, Some(HtmlTag::from_name("CancelButton")));
    let cross_footer =
        find_by_id(&cross_tree, "sync-footer").expect("Single-action footer must render");
    assert_eq!(cross_footer.children.len(), 1);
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
        MessageT, MountSurface, NodeKind, PlacementKind, Platform, PropId, PropValueT,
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
            harness.tap("gallery-side-AlertDialog");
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

        fn text(&self, id: &str) -> Option<&str> {
            self.node(id).text.as_deref()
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
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
            let state = self.state_for_node(node_id);
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            self.run_request(&action, node_id, "tap".to_owned(), input_value, state);
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) {
            let parsed =
                ActionRef::parse(action).unwrap_or_else(|err| panic!("Parse {action}: {err}"));
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .unwrap_or_else(|err| panic!("Lookup {action}: {err}"));
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed))
                    .transpose()
                    .unwrap_or_else(|err| panic!("Verify state for {action}: {err}"))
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
            block_on_future_scoped(entry.call_raw(&call, event))
                .unwrap_or_else(|err| panic!("Invoke {action}: {err}"));
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items)
                .unwrap_or_else(|err| panic!("Prepare messages for {action}: {err}"));
            for message in messages {
                self.apply_message(message);
            }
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
                        if let PropValueT::Text(text) = &v.value {
                            if let Some(text) = &text.v {
                                node.props.insert(v.prop, text.clone());
                            }
                        }
                    }
                }
                UiOperationT::AppendChild(v) => {
                    if let Some(child) = self.nodes.get_mut(&v.child_id) {
                        child.parent = Some(v.parent_id);
                    }
                    if let Some(parent) = self.nodes.get_mut(&v.parent_id) {
                        parent.children.push(v.child_id);
                    }
                }
                UiOperationT::InsertBefore(v) => {
                    if let Some(child) = self.nodes.get_mut(&v.child_id) {
                        child.parent = Some(v.parent_id);
                    }
                    if let Some(parent) = self.nodes.get_mut(&v.parent_id) {
                        let pos = parent
                            .children
                            .iter()
                            .position(|&c| c == v.before_id)
                            .unwrap_or(parent.children.len());
                        parent.children.insert(pos, v.child_id);
                    }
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

    #[test]
    fn explorer_alert_dialog_covers_all_ten_cards_and_reset_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            let triggers = [
                "alert-dialog-draft",
                "alert-dialog-file",
                "alert-dialog-permission",
                "alert-dialog-account",
                "alert-dialog-untitled",
                "alert-dialog-session",
                "alert-dialog-update",
                "alert-dialog-notice",
                "alert-dialog-confirmation",
                "alert-dialog-sync",
                "alert-dialog-reset",
            ];
            for id in triggers {
                assert!(app.has(id), "Missing AlertDialog control {id}");
            }

            // Default: Cancel and Discard update feedback, and Reset clears it.
            app.tap("alert-dialog-draft");
            assert_eq!(app.node("alert-dialog-modal").kind, NodeKind::MODAL);
            assert_eq!(
                app.node("alert-dialog-cancel").kind,
                NodeKind::CANCEL_BUTTON
            );
            app.tap("alert-dialog-cancel");
            assert!(!app.has("alert-dialog-modal"));
            assert_eq!(app.text("alert-dialog-result"), Some("Continuing to edit"));
            app.tap("alert-dialog-reset");
            assert!(!app.has("alert-dialog-notification"));

            app.tap("alert-dialog-draft");
            app.tap("alert-dialog-confirm");
            assert_eq!(app.text("alert-dialog-result"), Some("Draft discarded"));
            app.tap("alert-dialog-reset");
            assert!(!app.has("alert-dialog-result"));

            // Imperative API and Icon cards mount header icons.
            app.tap("alert-dialog-file");
            assert!(app.has("alert-dialog-icon"));
            app.tap("alert-dialog-confirm");
            assert_eq!(app.text("alert-dialog-result"), Some("File deleted"));
            app.tap("alert-dialog-reset");

            app.tap("alert-dialog-permission");
            assert!(app.has("alert-dialog-icon"));
            app.tap("alert-dialog-confirm");
            assert_eq!(
                app.text("alert-dialog-result"),
                Some("Thank you for allowing network access")
            );
            app.tap("alert-dialog-reset");

            // Destructive, Without title, Custom footer, and Custom content cards.
            app.tap("alert-dialog-account");
            app.tap("alert-dialog-confirm");
            assert_eq!(
                app.text("alert-dialog-result"),
                Some("Your account has been deleted")
            );
            app.tap("alert-dialog-reset");

            app.tap("alert-dialog-untitled");
            assert!(!app.has("alert-dialog-title"));
            app.tap("alert-dialog-cancel");
            assert!(!app.has("alert-dialog-result"));

            app.tap("alert-dialog-session");
            assert!(!app.has("alert-dialog-cancel"));
            app.tap("alert-dialog-confirm");
            assert_eq!(
                app.text("alert-dialog-result"),
                Some("Redirecting to login...")
            );
            app.tap("alert-dialog-reset");

            app.tap("alert-dialog-update");
            app.tap("alert-dialog-cancel");
            assert_eq!(app.text("alert-dialog-result"), Some("Update postponed"));
            app.tap("alert-dialog-reset");

            // Keyboard card omits CancelButton so Escape cannot dismiss it.
            app.tap("alert-dialog-notice");
            assert!(!app.has("alert-dialog-cancel"));
            assert!(!app.has("alert-dialog-cross"));
            app.tap("alert-dialog-confirm");
            assert!(!app.has("alert-dialog-modal"));

            // Confirm mode opens with OK and Cancel and closes cleanly.
            app.tap("alert-dialog-confirmation");
            assert_eq!(app.text("alert-dialog-title"), Some("Are you sure?"));
            app.tap("alert-dialog-confirm");
            assert!(!app.has("alert-dialog-modal"));

            // Prevent close keeps modal open on Wait and closes on Close or header Cross.
            app.tap("alert-dialog-sync");
            assert_eq!(app.node("alert-dialog-cancel").kind, NodeKind::BUTTON);
            assert_eq!(app.node("alert-dialog-cross").kind, NodeKind::CANCEL_BUTTON);
            app.tap("alert-dialog-cancel");
            assert!(app.has("alert-dialog-modal"));
            assert_eq!(app.text("alert-dialog-result"), Some("Waiting..."));
            app.tap("alert-dialog-cross");
            assert!(!app.has("alert-dialog-modal"));
            assert_eq!(app.text("alert-dialog-result"), Some("Sync cancelled"));
            app.tap("alert-dialog-reset");
            assert!(!app.has("alert-dialog-notification"));
        }
    }
}
