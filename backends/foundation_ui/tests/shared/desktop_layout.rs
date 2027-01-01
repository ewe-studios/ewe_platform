use std::num::NonZeroUsize;

use foundation_ui::components::navigation::{GridCell, GridLayout, GridTile, Resizable};

#[test]
fn grid_rejects_occupied_and_locked_moves_and_commits_one_available_move() {
    let mut grid = GridLayout::new("dashboard", NonZeroUsize::new(2).unwrap())
        .with_placements([
            GridTile::new("activity", GridCell::new(0, 0)),
            GridTile::new("recent", GridCell::new(1, 0)),
        ])
        .unwrap();

    assert!(!grid.move_tile("activity", GridCell::new(0, 1)));
    grid.set_editing(true);
    assert!(!grid.move_tile("activity", GridCell::new(1, 0)));
    assert!(!grid.move_tile("activity", GridCell::new(2, 0)));
    assert_eq!(grid.placement("activity"), Some(GridCell::new(0, 0)));
    assert!(grid.move_tile("activity", GridCell::new(0, 1)));
    assert!(!grid.move_tile("activity", GridCell::new(0, 1)));
    assert_eq!(grid.placement("activity"), Some(GridCell::new(0, 1)));
    assert_eq!(grid.placement("recent"), Some(GridCell::new(1, 0)));
}

#[test]
fn divider_programmatic_resize_and_reset_share_one_bounded_size() {
    let mut pane = Resizable::new("workspace", "files", 100..=350, 240).unwrap();

    assert!(pane.resize(10));
    assert_eq!(pane.size(), 100);
    assert!(!pane.resize(20));
    assert!(pane.resize(500));
    assert_eq!(pane.size(), 350);
    assert!(pane.reset());
    assert_eq!(pane.size(), 240);
    assert!(!pane.reset());
}

#[test]
fn dock_restore_checks_duplicate_panels_and_split_anchors() {
    use foundation_ui::components::dock::{DockEdge, DockGroup, DockLayout};

    let side = DockGroup::new("side", ["explorer", "search"], "explorer").unwrap();
    let editor = DockGroup::new("editor", ["document"], "document").unwrap();
    let repeated = DockGroup::new("other", ["document"], "document").unwrap();
    assert!(DockLayout::new([editor.clone(), repeated]).is_none());

    let mut dock = DockLayout::new([side, editor]).unwrap();
    assert!(dock.move_to_split("explorer", "editor", "split", DockEdge::Right));
    let saved = dock.snapshot();
    assert_eq!(DockLayout::restore(saved.clone()).unwrap(), dock);
    let mut invalid = saved;
    invalid.splits[0].anchor = "missing".into();
    assert!(DockLayout::restore(invalid).is_none());
}

#[test]
fn group_box_variants_omit_title_when_none_and_render_footer() {
    use foundation_ui::components::navigation::{GroupBox, GroupBoxVariant};
    use foundation_ui_traits::Html;

    let untitled = GroupBox::new("untitled", None)
        .with_variant(GroupBoxVariant::Outlined)
        .with_content_id("untitled-content")
        .render(vec![Html::new()], None);
    assert_eq!(untitled.children.len(), 1);

    let filled = GroupBox::new("filled", Some("Activity".into()))
        .with_variant(GroupBoxVariant::Filled)
        .with_title_id("filled-title")
        .with_content_id("filled-content")
        .render(vec![Html::new()], Some(Html::new()));
    assert_eq!(filled.children.len(), 3);
}

#[test]
fn grid_board_enforces_pinned_collision_and_min_max_bounds() {
    use foundation_ui::components::navigation::{GridBoard, GridCompact, GridItem};

    let mut board = GridBoard::new(
        "dash",
        NonZeroUsize::new(12).unwrap(),
        vec![
            GridItem::new("revenue", 0, 0, 6, 4).with_min_size(3, 2),
            GridItem::new("orders", 6, 0, 3, 2),
            GridItem::new("visitors", 9, 0, 3, 2),
            GridItem::new("conversion", 6, 2, 6, 2).with_max_size(8, 4),
            GridItem::new("notes", 8, 4, 4, 3).with_pinned(true),
        ],
    );
    assert_eq!(
        board.layout_report(),
        "Rearrange a tile to see the saved layout."
    );
    assert!(!board.move_item("notes", 0, 10));
    assert_eq!(board.layout_report(), "Selected: notes");

    board.set_compact(GridCompact::Free);
    board.set_prevent_collision(true);
    assert!(!board.move_item("orders", 9, 0));
    assert_eq!(board.item("orders").unwrap().x, 6);

    board.set_prevent_collision(false);
    assert!(board.move_item("orders", 6, 7));
    assert!(board.layout_report().contains("orders (6, 7) 3×2"));

    assert!(board.resize_item("revenue", 1, 1));
    assert_eq!(board.item("revenue").unwrap().w, 3);
    assert_eq!(board.item("revenue").unwrap().h, 2);

    assert!(board.move_item("conversion", 0, 7));
    assert!(board.resize_item("conversion", 10, 6));
    assert_eq!(board.item("conversion").unwrap().w, 8);
    assert_eq!(board.item("conversion").unwrap().h, 4);

    board.reset();
    assert_eq!(board.item("orders").unwrap().y, 0);
    assert_eq!(board.item("revenue").unwrap().w, 6);
}

#[test]
fn grid_board_compaction_modes_compact_swap_and_flow_around_pinned() {
    use foundation_ui::components::navigation::{GridBoard, GridCompact, GridItem};

    let mut board = GridBoard::new(
        "dash",
        NonZeroUsize::new(12).unwrap(),
        vec![
            GridItem::new("revenue", 0, 0, 6, 4).with_min_size(3, 2),
            GridItem::new("orders", 6, 0, 3, 2),
            GridItem::new("visitors", 9, 0, 3, 2),
            GridItem::new("conversion", 6, 2, 6, 2).with_max_size(8, 4),
            GridItem::new("refunds", 0, 4, 4, 3),
            GridItem::new("inventory", 4, 4, 4, 3),
            GridItem::new("notes", 8, 4, 4, 3).with_pinned(true),
        ],
    );

    // Free mode leaves a moved tile at its dropped row and column.
    board.set_compact(GridCompact::Free);
    assert!(board.move_item("orders", 6, 7));
    assert_eq!(
        (
            board.item("orders").unwrap().x,
            board.item("orders").unwrap().y
        ),
        (6, 7)
    );

    // Horizontal mode floats tiles leftward toward column zero.
    board.set_compact(GridCompact::Horizontal);
    assert_eq!(
        (
            board.item("orders").unwrap().x,
            board.item("orders").unwrap().y
        ),
        (0, 7)
    );
    assert_eq!(
        (
            board.item("visitors").unwrap().x,
            board.item("visitors").unwrap().y
        ),
        (6, 0)
    );

    // Horizontal mode swaps adjacent tiles cleanly on overlap.
    board.reset();
    assert!(board.move_item("orders", 9, 0));
    assert_eq!(
        (
            board.item("orders").unwrap().x,
            board.item("orders").unwrap().y
        ),
        (9, 0)
    );
    assert_eq!(
        (
            board.item("visitors").unwrap().x,
            board.item("visitors").unwrap().y
        ),
        (6, 0)
    );

    // Vertical mode floats gaps upward toward row zero without jumping over blockers.
    board.set_compact(GridCompact::Free);
    board.reset();
    assert!(board.move_item("refunds", 0, 10));
    assert_eq!(
        (
            board.item("refunds").unwrap().x,
            board.item("refunds").unwrap().y
        ),
        (0, 10)
    );
    board.set_compact(GridCompact::Vertical);
    assert_eq!(
        (
            board.item("refunds").unwrap().x,
            board.item("refunds").unwrap().y
        ),
        (0, 4)
    );

    // Moving onto a pinned tile flows around it without moving the pinned tile.
    assert!(board.move_item("orders", 8, 4));
    assert_eq!(
        (
            board.item("notes").unwrap().x,
            board.item("notes").unwrap().y
        ),
        (8, 4)
    );
    let items = board.items();
    for (i, a) in items.iter().enumerate() {
        for b in &items[i + 1..] {
            let overlaps = a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
            assert!(!overlaps, "{} overlaps {}", a.id, b.id);
        }
    }
}

#[test]
fn dock_workspace_supports_join_split_lock_close_and_restore() {
    use foundation_ui::components::dock::{
        DockEdge, DockPanelStyle, DockTabGroup, DockWorkspace, DockWorkspaceSnapshot,
    };

    let mut ws = DockWorkspace::new(DockWorkspaceSnapshot {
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
    });
    assert!(!ws.has_saved_layout());
    assert!(!ws.close_panel("editor"));

    assert!(ws.select_tab("search"));
    assert!(ws.select_tab("problems"));
    assert!(ws.resize_center_primary(260));
    ws.save_layout();
    assert!(ws.has_saved_layout());

    ws.options.lock_layout = true;
    assert!(!ws.drop_panel("explorer", "editor", None));
    ws.options.lock_layout = false;

    assert!(ws.drop_panel("explorer", "editor", None));
    assert_eq!(ws.state().center[0].tabs, vec!["editor", "explorer"]);
    assert!(ws.drop_panel("explorer", "editor", Some(DockEdge::Right)));
    assert_eq!(ws.state().center.len(), 3);

    ws.options.panel_style = DockPanelStyle::TabBar;
    assert!(ws.close_panel("preview"));
    assert!(ws.restore_layout());
    assert_eq!(ws.state().center.len(), 2);
    assert_eq!(ws.state().left.active, "search");
    assert_eq!(ws.state().bottom.active, "problems");
    assert_eq!(ws.state().center_split_width, Some(260));
}

fn find_html_id<'a>(
    node: &'a foundation_ui_traits::Html,
    id: &str,
) -> Option<&'a foundation_ui_traits::Html> {
    if node
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("id") && value.as_ref() == id)
    {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_html_id(child, id))
}

fn html_attr<'a>(node: &'a foundation_ui_traits::Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn sample_dock_workspace() -> foundation_ui::components::dock::DockWorkspace {
    use foundation_ui::components::dock::{DockTabGroup, DockWorkspace, DockWorkspaceSnapshot};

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

fn sample_dock_title(panel: &str) -> std::borrow::Cow<'static, str> {
    use std::borrow::Cow;

    match panel {
        "explorer" => Cow::Borrowed("Explorer"),
        "search" => Cow::Borrowed("Search"),
        "editor" => Cow::Borrowed("Editor"),
        "preview" => Cow::Borrowed("Preview"),
        "outline" => Cow::Borrowed("Outline"),
        "terminal" => Cow::Borrowed("Terminal"),
        "problems" => Cow::Borrowed("Problems"),
        other => Cow::Owned(other.to_owned()),
    }
}

fn sample_dock_body(panel: &str) -> foundation_ui_traits::Html {
    foundation_ui_traits::Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("dock-body-{panel}").into()),
            ("class".into(), "kit-dock-body".into()),
        ],
        false,
    )
}

#[test]
fn dock_workspace_renders_headers_tabs_and_edge_toggles_without_explorer_glue() {
    use foundation_ui::components::dock::{DockChrome, DockIcons};

    let ws = sample_dock_workspace();
    let chrome = DockChrome::new("host:gesture", "host:command")
        .with_command_value_prefix("Dock/")
        .with_attach_state(true)
        .with_icons(DockIcons::from_root("/custom-icons"));

    let rendered = ws.render_workspace(&chrome, &sample_dock_title, &sample_dock_body);
    assert_eq!(
        html_attr(
            find_html_id(&rendered, "dock-header-left").unwrap(),
            "class"
        ),
        Some("kit-dock-tab-bar")
    );
    assert!(find_html_id(&rendered, "dock-tabs-left").is_some());
    assert!(find_html_id(&rendered, "dock-tab-wrap-explorer").is_some());
    assert!(find_html_id(&rendered, "dock-tab-wrap-search").is_some());
    assert_eq!(
        html_attr(
            find_html_id(&rendered, "dock-header-editor").unwrap(),
            "class"
        ),
        Some("kit-dock-title-row")
    );
    assert!(find_html_id(&rendered, "dock-title-editor").is_some());
    assert!(find_html_id(&rendered, "dock-body-editor").is_some());

    assert!(html_attr(
        find_html_id(&rendered, "dock-tab-explorer").unwrap(),
        "class"
    )
    .unwrap()
    .contains("dock-panel-drag"));
    assert!(
        html_attr(find_html_id(&rendered, "dock-tab-editor").unwrap(), "class")
            .unwrap()
            .contains("dock-panel-drag")
    );

    let editor_group = find_html_id(&rendered, "dock-group-editor").unwrap();
    assert!(html_attr(editor_group, "class")
        .unwrap()
        .contains("dock-target-editor"));
    assert_eq!(editor_group.parts.len(), 1);

    assert_eq!(
        html_attr(
            find_html_id(&rendered, "dock-toggle-left").unwrap(),
            "value"
        ),
        Some("Dock/toggle-left")
    );
    assert_eq!(
        html_attr(
            find_html_id(&rendered, "dock-toggle-left-icon").unwrap(),
            "source"
        ),
        Some("/custom-icons/panel-left.svg")
    );
    assert_eq!(
        html_attr(
            find_html_id(&rendered, "dock-toggle-right-icon").unwrap(),
            "source"
        ),
        Some("/custom-icons/panel-right.svg")
    );
    assert_eq!(
        html_attr(
            find_html_id(&rendered, "dock-toggle-bottom-icon").unwrap(),
            "source"
        ),
        Some("/custom-icons/panel-bottom.svg")
    );
    for group in ["left", "editor", "preview", "bottom", "right"] {
        assert!(find_html_id(&rendered, &format!("dock-menu-{group}")).is_some());
    }
}

#[test]
fn dock_workspace_renders_group_menus_close_buttons_and_lock_state() {
    use foundation_ui::components::dock::{DockChrome, DockEdge, DockIcons, DockPanelStyle};

    let mut ws = sample_dock_workspace();
    let chrome = DockChrome::new("host:gesture", "host:command")
        .with_command_value_prefix("Dock/")
        .with_attach_state(true)
        .with_icons(DockIcons::from_root("/custom-icons"));

    ws.toggle_group_menu("left");
    assert_eq!(ws.open_group_menu(), Some("left"));
    let with_menu = ws.render_workspace(&chrome, &sample_dock_title, &sample_dock_body);
    assert!(find_html_id(&with_menu, "dock-group-menu-left").is_some());
    let menu_close = find_html_id(&with_menu, "dock-close-explorer").unwrap();
    assert_eq!(html_attr(menu_close, "value"), Some("Dock/close-explorer"));

    ws.close_group_menu();
    ws.options.panel_style = DockPanelStyle::TabBar;
    ws.options.tab_close_buttons = true;
    ws.options.lock_layout = true;
    ws.toggle_edge(DockEdge::Right);
    let updated = ws.render_workspace(&chrome, &sample_dock_title, &sample_dock_body);
    assert!(find_html_id(&updated, "dock-tab-wrap-editor").is_some());
    assert!(find_html_id(&updated, "dock-close-editor").is_none());
    assert!(find_html_id(&updated, "dock-close-preview").is_some());
    assert!(find_html_id(&updated, "dock-close-explorer").is_some());
    assert!(!html_attr(
        find_html_id(&updated, "dock-tab-explorer").unwrap(),
        "class"
    )
    .unwrap()
    .contains("dock-panel-drag"));
    assert_eq!(
        html_attr(
            find_html_id(&updated, "dock-toggle-right-icon").unwrap(),
            "source"
        ),
        Some("/custom-icons/panel-right-open.svg")
    );

    ws.options.dock_toggle_buttons = false;
    let no_toggles = ws.render_workspace(&chrome, &sample_dock_title, &sample_dock_body);
    assert!(find_html_id(&no_toggles, "dock-toggle-left").is_none());
    assert!(find_html_id(&no_toggles, "dock-toggle-right").is_none());
    assert!(find_html_id(&no_toggles, "dock-toggle-bottom").is_none());
}
