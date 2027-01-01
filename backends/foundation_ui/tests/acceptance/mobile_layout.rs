//! Verify mobile layout adaptation for Dock, Resizable, GridLayout, Diff, and EditorDiff.
//!
//! Mobile platforms (`Platform::Ios` and `Platform::Android`) adapt multi-pane desktop layouts
//! into compact single-column or single-pane flows while Desktop and Web stay unchanged.

use std::{borrow::Cow, num::NonZeroUsize};

use foundation_ui::components::{
    diff::{DiffActionConfig, DiffView, DiffViewState, Document as DiffDocument, File, Hunk, Pair},
    dock::{DockChrome, DockTabGroup, DockWorkspace, DockWorkspaceSnapshot},
    editor_diff::{render_source_comparison, render_source_comparison_for_mobile, GutterLayout},
    navigation::{
        GridBoard, GridItem, ResizableAxis, ResizableDividerSpec, ResizableGroup, ResizablePanel,
    },
};
use foundation_ui_traits::Html;

fn tag(node: &Html) -> Option<&str> {
    node.tag.as_ref().and_then(|t| t.name())
}

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn classes(node: &Html) -> Vec<&str> {
    attr(node, "class").map_or_default(|value| value.split_ascii_whitespace().collect())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn collect_ids<'a>(node: &'a Html, out: &mut Vec<&'a str>) {
    if let Some(id) = attr(node, "id") {
        out.push(id);
    }
    for child in &node.children {
        collect_ids(child, out);
    }
}

fn text_node(id: &str, text: &str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.to_owned().into())], false);
    node.children.push(Html {
        text: Some(text.to_owned().into()),
        ..Html::new()
    });
    node
}

fn sample_dock_workspace() -> DockWorkspace {
    DockWorkspace::new(DockWorkspaceSnapshot {
        left: DockTabGroup::new("left", ["explorer", "search"], "explorer"),
        left_open: true,
        left_width: 220,
        center: vec![
            DockTabGroup::new("editor", ["editor"], "editor"),
            DockTabGroup::new("preview", ["preview"], "preview").with_width(320),
        ],
        center_split_width: None,
        bottom: DockTabGroup::new("bottom", ["terminal", "problems"], "terminal"),
        bottom_open: true,
        bottom_height: 160,
        right: DockTabGroup::new("right", ["outline"], "outline"),
        right_open: true,
        right_width: 200,
    })
}

fn sample_dock_title(panel: &str) -> Cow<'static, str> {
    match panel {
        "explorer" => Cow::Borrowed("Explorer"),
        "search" => Cow::Borrowed("Search"),
        "editor" => Cow::Borrowed("Editor"),
        "preview" => Cow::Borrowed("Preview"),
        "outline" => Cow::Borrowed("Outline"),
        "terminal" => Cow::Borrowed("Terminal"),
        "problems" => Cow::Borrowed("Problems"),
        _ => Cow::Borrowed("Panel"),
    }
}

fn sample_dock_body(panel: &str) -> Html {
    text_node(&format!("dock-body-{panel}"), panel)
}

#[test]
fn dock_mobile_renders_single_pane_tab_scroll_and_bottom_while_desktop_unchanged() {
    let mut ws = sample_dock_workspace();
    let chrome = DockChrome::new("host:gesture", "host:cmd");

    let desktop =
        ws.render_workspace_for_mobile(false, &chrome, &sample_dock_title, &sample_dock_body);
    let baseline = ws.render_workspace(&chrome, &sample_dock_title, &sample_dock_body);
    assert_eq!(
        desktop, baseline,
        "Desktop dock rendering must stay unchanged"
    );
    assert_eq!(attr(&desktop, "axis"), Some("horizontal"));
    assert!(find_by_id(&desktop, "dock-pane-left").is_some());
    assert!(find_by_id(&desktop, "dock-pane-right").is_some());
    assert!(find_by_id(&desktop, "dock-center-row").is_some());

    let mobile =
        ws.render_workspace_for_mobile(true, &chrome, &sample_dock_title, &sample_dock_body);
    assert_eq!(attr(&mobile, "id"), Some("dock-workspace"));
    assert_eq!(attr(&mobile, "axis"), Some("vertical"));
    assert!(classes(&mobile).contains(&"kit-dock-mobile"));
    assert!(
        find_by_id(&mobile, "dock-pane-left").is_none(),
        "Mobile dock must not render side-by-side left column"
    );
    assert!(
        find_by_id(&mobile, "dock-pane-right").is_none(),
        "Mobile dock must not render side-by-side right column"
    );
    assert!(
        find_by_id(&mobile, "dock-center-row").is_none(),
        "Mobile dock must not render horizontal center split"
    );

    let tab_scroll = find_by_id(&mobile, "dock-mobile-tab-scroll")
        .expect("Mobile dock must render horizontally scrollable tab switcher");
    assert_eq!(tag(tab_scroll), Some("Scroll"));
    assert_eq!(attr(tab_scroll, "axis"), Some("horizontal"));
    assert!(classes(tab_scroll).contains(&"tab-scroll"));

    for panel in ["editor", "preview", "explorer", "search", "outline"] {
        assert!(
            find_by_id(tab_scroll, &format!("dock-tab-{panel}")).is_some(),
            "Mobile tab switcher must include primary panel {panel}"
        );
    }

    let active_pane = find_by_id(&mobile, "dock-mobile-active-pane")
        .expect("Mobile dock must render a single active pane");
    assert!(find_by_id(active_pane, "dock-body-editor").is_some());
    assert!(find_by_id(active_pane, "dock-body-explorer").is_none());

    let bottom = find_by_id(&mobile, "dock-mobile-bottom")
        .expect("Mobile dock must render collapsible bottom auxiliary panel");
    assert!(find_by_id(bottom, "dock-group-bottom").is_some());
    assert!(find_by_id(bottom, "dock-body-terminal").is_some());

    assert!(ws.select_tab("explorer"));
    let switched =
        ws.render_workspace_for_mobile(true, &chrome, &sample_dock_title, &sample_dock_body);
    let active_after = find_by_id(&switched, "dock-mobile-active-pane").expect("Active pane");
    assert!(find_by_id(active_after, "dock-body-explorer").is_some());
    assert!(find_by_id(active_after, "dock-body-editor").is_none());
}

#[test]
fn resizable_group_mobile_stacks_horizontal_vertically_while_desktop_unchanged() {
    let make_panels = || {
        vec![
            (
                ResizablePanel::bounded("pane-left", 150, 400, 220),
                text_node("left-text", "Left"),
            ),
            (
                ResizablePanel::grow("pane-right"),
                text_node("right-text", "Right"),
            ),
        ]
    };
    let make_dividers = || {
        vec![ResizableDividerSpec {
            id: Cow::Borrowed("divider-main"),
            label: Cow::Borrowed("Resize"),
            target_pane: Cow::Borrowed("pane-left"),
            action: Cow::Borrowed("host:resize"),
            attach_state: false,
            min: 150,
            max: 400,
            value: 220,
            reverse: false,
        }]
    };

    let desktop = ResizableGroup::new("res-group", ResizableAxis::Horizontal)
        .with_mobile(false)
        .render_with_dividers(make_panels(), make_dividers());
    let baseline = ResizableGroup::new("res-group", ResizableAxis::Horizontal)
        .render_with_dividers(make_panels(), make_dividers());
    assert_eq!(
        desktop, baseline,
        "Desktop resizable rendering must stay unchanged"
    );
    assert_eq!(attr(&desktop, "axis"), Some("horizontal"));
    let desktop_left = find_by_id(&desktop, "pane-left").expect("Desktop left pane");
    assert_eq!(attr(desktop_left, "width"), Some("220"));
    let desktop_divider = find_by_id(&desktop, "divider-main").expect("Desktop divider");
    assert!(classes(desktop_divider).contains(&"layout-splitter-horizontal"));

    let mobile = ResizableGroup::new("res-group", ResizableAxis::Horizontal)
        .with_mobile(true)
        .render_with_dividers(make_panels(), make_dividers());
    assert_eq!(attr(&mobile, "axis"), Some("vertical"));
    let mobile_left = find_by_id(&mobile, "pane-left").expect("Mobile left pane");
    assert_eq!(
        attr(mobile_left, "width"),
        None,
        "Mobile stacked pane must not carry fixed pixel width"
    );
    let mobile_divider = find_by_id(&mobile, "divider-main").expect("Mobile divider");
    assert!(classes(mobile_divider).contains(&"layout-splitter-vertical"));
}

#[test]
fn grid_board_mobile_defaults_to_one_column_while_desktop_unchanged() {
    let mut board = GridBoard::new(
        "grid-canvas",
        NonZeroUsize::new(12).expect("12 columns"),
        vec![
            GridItem::new("revenue", 0, 0, 6, 4),
            GridItem::new("orders", 6, 0, 6, 4),
        ],
    );

    let desktop = board.render_for_mobile(false, "host:grid", false, "tile-", |item, _, _| {
        text_node(&format!("card-{}", item.id), &item.id)
    });
    let baseline = board.render("host:grid", false, "tile-", |item, _, _| {
        text_node(&format!("card-{}", item.id), &item.id)
    });
    assert_eq!(
        desktop, baseline,
        "Desktop GridBoard rendering must stay unchanged"
    );
    assert!(!classes(&desktop).contains(&"grid-one-column"));
    assert!(find_by_id(&desktop, "tile-revenue-resize").is_some());

    let mobile = board.render_for_mobile(true, "host:grid", false, "tile-", |item, _, _| {
        text_node(&format!("card-{}", item.id), &item.id)
    });
    assert!(
        classes(&mobile).contains(&"grid-one-column"),
        "Mobile GridBoard must default to single-column stack"
    );
    assert!(
        find_by_id(&mobile, "tile-revenue-resize").is_none(),
        "Mobile single-column GridBoard must omit corner resize handles"
    );
    assert!(board.is_one_column_for_mobile(true));
    assert!(!board.is_one_column_for_mobile(false));

    board.set_one_column(false);
    assert!(!board.is_one_column_for_mobile(true));
}

#[test]
fn diff_view_mobile_defaults_to_unified_with_wrapping_toolbar_while_desktop_unchanged() {
    let file = File::new(
        "src/lib.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,2 +1,2 @@",
            vec![
                Pair::same("fn main() {"),
                Pair::edit("    let x = 1;", "    let x = 2;"),
            ],
        )],
    );
    let mut doc = DiffDocument::new(vec![file]);
    doc.split = true;
    let mut state = DiffViewState::new(doc);
    let actions = DiffActionConfig::new("host:diff", "host:field");

    let desktop = DiffView::new("diff-root", actions.clone())
        .with_mobile(false)
        .render(&state);
    let baseline = DiffView::new("diff-root", actions.clone()).render(&state);
    assert_eq!(
        desktop, baseline,
        "Desktop DiffView rendering must stay unchanged"
    );
    assert!(
        find_by_id(&desktop, "diff-split-0-0-0").is_some(),
        "Desktop DiffView must keep split rows when doc.split is true"
    );
    let desktop_toolbar = find_by_id(&desktop, "diff-toolbar").expect("Desktop toolbar");
    assert_eq!(attr(desktop_toolbar, "axis"), Some("horizontal"));

    let mobile = DiffView::new("diff-root", actions.clone())
        .with_mobile(true)
        .render(&state);
    assert!(
        find_by_id(&mobile, "diff-split-0-0-0").is_none(),
        "Mobile DiffView must default to unified inline rows instead of split"
    );
    let mobile_toolbar = find_by_id(&mobile, "diff-toolbar").expect("Mobile toolbar");
    assert_eq!(attr(mobile_toolbar, "axis"), Some("vertical"));
    assert!(classes(mobile_toolbar).contains(&"kit-diff-toolbar-mobile"));
    assert!(find_by_id(mobile_toolbar, "diff-toolbar-controls").is_some());
    let unified_btn = find_by_id(&mobile, "diff-mode-unified").expect("Unified button");
    assert_eq!(attr(unified_btn, "checked"), Some("true"));

    state.apply_command("mode-split").expect("Switch to split");
    let mobile_explicit_split = DiffView::new("diff-root", actions)
        .with_mobile(true)
        .render(&state);
    assert!(
        find_by_id(&mobile_explicit_split, "diff-split-0-0-0").is_some(),
        "Explicit split toggle must remain functional on mobile"
    );
}

#[test]
fn editor_diff_mobile_renders_single_column_unified_while_desktop_unchanged() {
    let original = "fn main() {\n    let a = 1;\n}\n";
    let modified = "fn main() {\n    let a = 2;\n}\n";

    let desktop = render_source_comparison_for_mobile(
        "ed-diff",
        original,
        modified,
        "Original",
        "Modified",
        GutterLayout::default(),
        false,
    );
    let baseline = render_source_comparison(
        "ed-diff",
        original,
        modified,
        "Original",
        "Modified",
        GutterLayout::default(),
    );
    assert_eq!(
        desktop, baseline,
        "Desktop EditorDiff rendering must stay unchanged"
    );
    let desktop_row = find_by_id(&desktop, "ed-diff-row-1").expect("Desktop split row");
    assert_eq!(attr(desktop_row, "axis"), Some("horizontal"));
    assert_eq!(desktop_row.children.len(), 2);

    let mobile = render_source_comparison_for_mobile(
        "ed-diff",
        original,
        modified,
        "Original",
        "Modified",
        GutterLayout::default(),
        true,
    );
    assert!(classes(&mobile).contains(&"editor-diff-mobile"));
    let heading = find_by_id(&mobile, "ed-diff-heading").expect("Mobile heading");
    assert_ne!(
        attr(heading, "axis"),
        Some("horizontal"),
        "Mobile EditorDiff headings must stack vertically"
    );
    assert!(
        find_by_id(&mobile, "ed-diff-row-1").is_none(),
        "Mobile EditorDiff must not render side-by-side two-column rows"
    );
    let mut ids = Vec::new();
    collect_ids(&mobile, &mut ids);
    assert!(ids.contains(&"ed-diff-before-1"));
    assert!(ids.contains(&"ed-diff-after-1"));
}

#[cfg(feature = "stories")]
mod explorer_platform_tests {
    use std::collections::BTreeMap;

    use foundation_context::Ctx;
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::stories::explorer;
    use foundation_ui_runtime::action::{
        prepare_messages, ActionRef, ActionRegistry, Context, RawInput, RawInteraction, Surface,
    };
    use foundation_ui_wire::{
        Axis, LengthUnit, MessageT, MountSurface, PlacementKind, Platform, PropId, PropValueT,
        SelectorKind, UiOperationT,
    };

    #[derive(Default)]
    struct Node {
        props: BTreeMap<PropId, String>,
        children: Vec<u32>,
        parent: Option<u32>,
    }

    struct PlatformHarness {
        ctx: Ctx,
        registry: ActionRegistry,
        nodes: BTreeMap<u32, Node>,
        mount: MountSurface,
        surface: Surface,
        platform: Platform,
    }

    impl PlatformHarness {
        fn new(platform: Platform) -> Self {
            let ctx = foundation_core::env::host();
            explorer::install(&ctx);
            let registry = explorer::registry::<false>().expect("Build local Explorer registry");
            let mut nodes = BTreeMap::new();
            nodes.insert(1, Node::default());
            let (mount, surface) = match platform {
                Platform::Web => (MountSurface::Web, Surface::Web),
                _ => (MountSurface::Native, Surface::Native),
            };
            let mut harness = Self {
                ctx,
                registry,
                nodes,
                mount,
                surface,
                platform,
            };
            harness.call(
                "host:component_catalog",
                1,
                String::new(),
                RawInput::Text(String::new()),
            );
            harness
        }

        fn open_panel(&mut self, key: &str) {
            self.call(
                "host:select_explorer_panel",
                1,
                String::new(),
                RawInput::Text(key.to_owned()),
            );
        }

        fn call(&mut self, action: &str, root_node: u32, event_name: String, input: RawInput) {
            let parsed = ActionRef::parse(action).expect("Parse action");
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, self.surface)
                .expect("Lookup action");
            let call = Context::for_action_on_platform(
                self.ctx.clone(),
                self.mount,
                self.platform,
                Some(root_node),
            );
            let event = RawInteraction {
                node_id: root_node,
                event_name,
                input_value: input,
                state_body: None,
            };
            block_on_future_scoped(entry.call_raw(&call, event)).unwrap_or_else(|err| {
                panic!("Action {action} failed on {:?}: {err}", self.platform)
            });
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).expect("Prepare wire messages");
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
            let Some(node) = self.nodes.remove(&node_id) else {
                return;
            };
            if let Some(parent_id) = node.parent {
                if let Some(parent) = self.nodes.get_mut(&parent_id) {
                    parent.children.retain(|&c| c != node_id);
                }
            }
            for child in node.children {
                self.remove_subtree(child);
            }
        }

        fn apply_ui_op(&mut self, op: UiOperationT) {
            match op {
                UiOperationT::CreateNode(v) => {
                    self.remove_subtree(v.node_id);
                    self.nodes.insert(v.node_id, Node::default());
                }
                UiOperationT::SetProp(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let Some(text) = prop_string(&v.value) {
                            node.props.insert(v.prop, text);
                        } else {
                            node.props.remove(&v.prop);
                        }
                    }
                }
                UiOperationT::AppendChild(v) => {
                    self.insert_child(v.parent_id, v.child_id, None);
                }
                UiOperationT::InsertBefore(v) => {
                    self.insert_child(v.parent_id, v.child_id, Some(v.before_id));
                }
                UiOperationT::Remove(v) => {
                    self.remove_subtree(v.node_id);
                }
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

        fn find_id(&self, id: &str) -> Option<u32> {
            self.nodes.iter().find_map(|(&node_id, node)| {
                (node.props.get(&PropId::ID).map(String::as_str) == Some(id)).then_some(node_id)
            })
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            let node_id = self.find_id(id)?;
            self.nodes
                .get(&node_id)?
                .props
                .get(&prop)
                .map(String::as_str)
        }
    }

    fn prop_string(value: &PropValueT) -> Option<String> {
        match value {
            PropValueT::Text(v) => v.v.clone(),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            PropValueT::Axis(v) => Some(match v.v {
                Axis::Horizontal => "horizontal".to_owned(),
                _ => "vertical".to_owned(),
            }),
            PropValueT::Length(v) => v.v.as_ref().map(|len| {
                if len.unit == LengthUnit::Percent {
                    format!("{:.2}%", len.value)
                } else {
                    format!("{}", len.value)
                }
            }),
            _ => None,
        }
    }

    #[test]
    fn explorer_multi_pane_panels_adapt_on_ios_and_android_and_stay_unchanged_on_desktop_and_web() {
        for platform in [Platform::Ios, Platform::Android] {
            let mut app = PlatformHarness::new(platform);

            app.open_panel("Dock");
            assert_eq!(app.prop("dock-workspace", PropId::AXIS), Some("vertical"));
            assert!(app.find_id("dock-mobile-tab-scroll").is_some());
            assert!(app.find_id("dock-pane-left").is_none());

            app.open_panel("Resizable");
            assert_eq!(
                app.prop("resizable-growing-group", PropId::AXIS),
                Some("vertical")
            );
            assert_eq!(app.prop("resizable-growing-left", PropId::WIDTH), None);

            app.open_panel("GridLayout");
            let canvas_class = app
                .prop("grid-dash-canvas", PropId::UTILITY_CLASSES)
                .unwrap_or_default();
            assert!(
                canvas_class
                    .split_ascii_whitespace()
                    .any(|c| c == "grid-one-column"),
                "GridLayout on {platform:?} must enable grid-one-column"
            );

            app.open_panel("Diff");
            assert!(
                app.find_id("diff-split-0-0-0").is_none(),
                "Diff on {platform:?} must default to unified inline mode"
            );
            let toolbar_class = app
                .prop("diff-toolbar", PropId::UTILITY_CLASSES)
                .unwrap_or_default();
            assert!(toolbar_class
                .split_ascii_whitespace()
                .any(|c| c == "kit-diff-toolbar-mobile"));

            app.open_panel("EditorDiff");
            let comp_class = app
                .prop("editor-diff-revision-comparison", PropId::UTILITY_CLASSES)
                .unwrap_or_default();
            assert!(comp_class
                .split_ascii_whitespace()
                .any(|c| c == "editor-diff-mobile"));
            assert!(app.find_id("editor-diff-revision-row-1").is_none());
        }

        for platform in [Platform::Desktop, Platform::Web] {
            let mut app = PlatformHarness::new(platform);

            app.open_panel("Dock");
            assert_eq!(app.prop("dock-workspace", PropId::AXIS), Some("horizontal"));
            assert!(app.find_id("dock-pane-left").is_some());
            assert!(app.find_id("dock-mobile-tab-scroll").is_none());

            app.open_panel("Resizable");
            assert_eq!(
                app.prop("resizable-growing-group", PropId::AXIS),
                Some("horizontal")
            );
            assert_eq!(
                app.prop("resizable-growing-left", PropId::WIDTH),
                Some("200")
            );

            app.open_panel("GridLayout");
            let canvas_class = app
                .prop("grid-dash-canvas", PropId::UTILITY_CLASSES)
                .unwrap_or_default();
            assert!(
                !canvas_class
                    .split_ascii_whitespace()
                    .any(|c| c == "grid-one-column"),
                "GridLayout on {platform:?} must keep multi-column default"
            );

            app.open_panel("Diff");
            assert_eq!(app.prop("diff-toolbar", PropId::AXIS), Some("horizontal"));
            let toolbar_class = app
                .prop("diff-toolbar", PropId::UTILITY_CLASSES)
                .unwrap_or_default();
            assert!(
                !toolbar_class
                    .split_ascii_whitespace()
                    .any(|c| c == "kit-diff-toolbar-mobile"),
                "Diff on {platform:?} must keep desktop horizontal toolbar"
            );

            app.open_panel("EditorDiff");
            assert!(
                app.find_id("editor-diff-revision-row-1").is_some(),
                "EditorDiff on {platform:?} must keep side-by-side rows"
            );
        }
    }
}
