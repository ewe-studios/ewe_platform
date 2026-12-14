use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    dock::{DockEdge, DockGroup, DockLayout},
    navigation::{DockRegion, NavigationTab, Tabs},
    Button, Tab,
};
use foundation_ui_runtime::html;

use super::{mount, named};

#[valtron_test]
async fn dock_restores_a_split_panel_and_keeps_closed_group_selection() {
    let mut layout = DockLayout::new([
        DockGroup::new("side", ["explorer", "search"], "explorer").unwrap(),
        DockGroup::new("editor", ["document"], "document").unwrap(),
        DockGroup::new("bottom", ["terminal", "problems"], "problems").unwrap(),
    ])
    .unwrap();
    assert!(layout.move_to_split("explorer", "editor", "split", DockEdge::Right));
    assert!(!layout.move_to_split("search", "missing", "another", DockEdge::Right));
    assert!(layout.set_open("bottom", false));

    let mut restored = DockLayout::restore(layout.snapshot()).unwrap();
    let split = restored.group("split").expect("Restore the named split");
    assert_eq!(split.panels(), ["explorer"]);
    assert_eq!(split.selected(), Some("explorer"));
    assert_eq!(
        restored.split_at("split"),
        Some(("editor", DockEdge::Right))
    );
    assert_eq!(restored.group("side").unwrap().panels(), ["search"]);
    assert_eq!(restored.group("side").unwrap().selected(), Some("search"));
    assert!(!restored.group("bottom").unwrap().is_open());

    assert!(restored.set_open("bottom", true));
    let bottom = restored.group("bottom").unwrap();
    let selected = bottom
        .selected()
        .expect("Keep the closed selection")
        .to_owned();
    let mut region = DockRegion::new(
        "bottom",
        Tabs::new("bottom-tabs", selected),
        Button::new(
            "bottom-toggle",
            "Bottom dock",
            "host:visual_fixture_open_inbox",
        ),
    );
    region.set_open(bottom.is_open());
    let terminal = NavigationTab::new(
        "terminal",
        Tab::new("terminal-tab", "Terminal", "host:visual_fixture_open_inbox"),
    );
    let problems = NavigationTab::new(
        "problems",
        Tab::new("problems-tab", "Problems", "host:visual_fixture_open_inbox"),
    );
    let (_, view) = mount(region.render(
        &[terminal, problems],
        &[
            (
                "terminal",
                html! { <Text id="terminal-pane">Terminal</Text> },
            ),
            (
                "problems",
                html! { <Text id="problems-pane">Problems</Text> },
            ),
        ],
    ))
    .await;
    assert_eq!(
        named(view.root(), "problems-tab").unwrap().tab_selected(),
        Some(true)
    );
    assert!(named(view.root(), "problems-pane").is_some());
    assert!(named(view.root(), "terminal-pane").is_none());
}

#[cfg(feature = "desktop-headless-tests")]
#[derive(Clone)]
struct DockFixture {
    layout: std::sync::Arc<std::sync::Mutex<DockLayout>>,
    actions: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

#[cfg(feature = "desktop-headless-tests")]
struct DockFixtureView;

#[cfg(feature = "desktop-headless-tests")]
#[foundation_ui_runtime::view_defaults(name = "desktop_dock_split_fixture")]
impl foundation_ui_runtime::view::RenderPlatform for DockFixtureView {
    async fn web(
        &self,
        ctx: &foundation_ui_runtime::action::Context,
        event: foundation_ui_runtime::action::Interaction<()>,
    ) -> foundation_ui_runtime::action::ActionResult {
        let fixture = ctx.get::<DockFixture>().unwrap();
        let (selected, panel, split) = {
            let mut layout = fixture.layout.lock().unwrap();
            if !event.event_name.is_empty() {
                fixture
                    .actions
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                layout.move_to_split(&event.input_value, "editor", "split", DockEdge::Right);
            }
            (
                layout
                    .group("split")
                    .and_then(DockGroup::selected)
                    .map(str::to_owned),
                layout.panel_handle(
                    "explorer",
                    Button::new(
                        "explorer-drag",
                        "Explorer",
                        "host:visual_fixture_open_inbox",
                    ),
                ),
                layout.split_target(
                    "editor",
                    "explorer",
                    Button::new(
                        "editor-right",
                        "Split editor right",
                        "host:desktop_dock_split_fixture",
                    ),
                ),
            )
        };
        let content = if let Some(panel_name) = selected {
            html! { <Stack id="split-pane">{panel}<Text id="split-result">{panel_name}</Text></Stack> }
        } else {
            html! { <Stack id="side-pane">{panel}<Text id="split-result">No split</Text></Stack> }
        };
        foundation_ui_runtime::view::index_content(ctx, html! { <Stack>{content}{split}</Stack> })
            .await
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn dock_enters_named_split_after_one_real_pointer_drop() {
    use foundation_ui_native::{
        desktop::{px, size, DesktopView, HeadlessDesktop},
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::{action::ActionRegistry, view::ViewIds};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    };

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let fixture = DockFixture {
        layout: Arc::new(Mutex::new(
            DockLayout::new([
                DockGroup::new("side", ["explorer", "search"], "explorer").unwrap(),
                DockGroup::new("editor", ["document"], "document").unwrap(),
            ])
            .unwrap(),
        )),
        actions: Arc::new(AtomicUsize::new(0)),
    };
    ctx.store(fixture.clone());
    let mut actions = ActionRegistry::new();
    actions.register(DockFixtureView).unwrap();
    actions.register(super::OpenInbox).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_dock_split_fixture".into())
        .await
        .unwrap();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.0), px(200.0)));

    let panel = host.named_bounds("explorer-drag").unwrap().center();
    let target = host.named_bounds("editor-right").unwrap().center();
    host.pointer_press(panel);
    host.pointer_drag(gpui::point(panel.x + px(20.0), panel.y));
    host.pointer_drag(target);
    assert_eq!(host.named_text("split-result").as_deref(), Some("No split"));
    host.pointer_release(target);
    host.redraw();
    assert_eq!(host.named_text("split-result").as_deref(), Some("explorer"));
    assert_eq!(fixture.actions.load(Ordering::Relaxed), 1);
    assert!(host.named_bounds("split-pane").is_some());
    assert!(host.named_bounds("side-pane").is_none());
    let layout = DockLayout::restore(fixture.layout.lock().unwrap().snapshot()).unwrap();
    assert_eq!(layout.split_at("split"), Some(("editor", DockEdge::Right)));
    assert_eq!(layout.group("side").unwrap().panels(), ["search"]);
}

#[cfg(feature = "desktop-headless-tests")]
struct ResizeFixture(std::sync::Mutex<foundation_ui::components::navigation::Resizable>);

#[cfg(feature = "desktop-headless-tests")]
struct ResizeFixtureView;

#[cfg(feature = "desktop-headless-tests")]
#[foundation_ui_runtime::view_defaults(name = "desktop_resize_fixture")]
impl foundation_ui_runtime::view::RenderPlatform for ResizeFixtureView {
    async fn web(
        &self,
        ctx: &foundation_ui_runtime::action::Context,
        event: foundation_ui_runtime::action::Interaction<()>,
    ) -> foundation_ui_runtime::action::ActionResult {
        let state = ctx.get::<ResizeFixture>().unwrap();
        let (panes, count) = {
            let mut pane = state.0.lock().unwrap();
            let count = ctx.get::<std::sync::Mutex<u32>>().unwrap();
            let mut count = count.lock().unwrap();
            if let Ok(requested) = event.input_value.parse::<u32>() {
                pane.resize(requested);
                *count += 1;
            }
            let size = pane.size().to_string();
            let pane_text = html! { <Text id="pane-size">{size}</Text> };
            let panes = pane.render(pane_text, html! { <Text>Editor</Text> }, false);
            (panes, count.to_string())
        };
        foundation_ui_runtime::view::index_content(
            ctx,
            html! { <Stack>{panes}<Text id="resize-count">{count}</Text></Stack> },
        )
        .await
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn divider_drag_clamps_and_keyboard_uses_the_same_named_action() {
    use foundation_ui::components::navigation::Resizable;
    use foundation_ui_native::{
        desktop::{px, size, DesktopView, HeadlessDesktop},
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::{action::ActionRegistry, view::ViewIds};
    use std::sync::Mutex;

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(ResizeFixture(Mutex::new(
        Resizable::new("workspace", "files", 100..=350, 240)
            .unwrap()
            .with_divider(
                "pane-divider",
                "Resize files",
                "host:desktop_resize_fixture",
            ),
    )));
    ctx.store(Mutex::new(0_u32));
    let mut registry = ActionRegistry::new();
    registry.register(ResizeFixtureView).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, "host:desktop_resize_fixture".into())
        .await
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(
        &HeadlessDesktop::accessibility_tree_with_core(view.clone(), Some(core.clone())).unwrap(),
    )
    .unwrap();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(600.0), px(220.0)));

    let start = host.named_bounds("pane-divider").unwrap().center();
    let limit = gpui::point(start.x - px(170.0), start.y);
    host.pointer_press(start);
    host.pointer_drag(limit);
    assert_eq!(host.named_text("resize-count").as_deref(), Some("0"));
    assert_eq!(host.named_bounds("files").unwrap().size.width, px(100.0));
    host.pointer_release(limit);
    host.redraw();
    assert_eq!(host.named_text("pane-size").as_deref(), Some("100"));
    assert_eq!(host.named_text("resize-count").as_deref(), Some("1"));
    assert!(host.focus_named("pane-divider"));
    host.press_key("end");
    host.redraw();
    assert_eq!(host.named_text("pane-size").as_deref(), Some("350"));
    assert_eq!(host.named_text("resize-count").as_deref(), Some("2"));
    let divider = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .find(|aria| aria["label"] == "Resize files")
        .expect("Expose the named divider");
    assert_eq!(divider["role"], "Splitter");
    assert_eq!(divider["numeric_value"], 240.0);
}

#[cfg(feature = "desktop-headless-tests")]
struct GridFixture {
    grid: std::sync::Mutex<foundation_ui::components::navigation::GridLayout>,
    actions: std::sync::atomic::AtomicUsize,
}

#[cfg(feature = "desktop-headless-tests")]
struct GridFixtureView;

#[cfg(feature = "desktop-headless-tests")]
#[foundation_ui_runtime::view_defaults(name = "desktop_edit_grid_fixture")]
impl foundation_ui_runtime::view::RenderPlatform for GridFixtureView {
    async fn web(
        &self,
        ctx: &foundation_ui_runtime::action::Context,
        event: foundation_ui_runtime::action::Interaction<()>,
    ) -> foundation_ui_runtime::action::ActionResult {
        use foundation_ui::components::navigation::GridCell;
        use std::sync::atomic::Ordering;
        let state = ctx.get::<GridFixture>().unwrap();
        let view = {
            let mut grid = state.grid.lock().unwrap();
            if event.input_value == "lock" {
                grid.set_editing(false);
            }
            let first = GridCell::new(0, 0);
            let second = GridCell::new(0, 1);
            let target = if grid.placement("activity") == Some(first) {
                second
            } else {
                first
            };
            if event.input_value == "activity" {
                state.actions.fetch_add(1, Ordering::Relaxed);
                grid.move_tile("activity", target);
            }
            let empty = if grid.placement("activity") == Some(first) {
                second
            } else {
                first
            };
            let tile = grid.tile_handle(
                "activity",
                Button::new("activity", "Activity", "host:visual_fixture_open_inbox"),
            );
            let cell = grid.cell_target(
                empty,
                Button::new("empty-cell", "Move here", "host:desktop_edit_grid_fixture"),
            );
            let recent = html! { <Text id="occupied-cell">Recent</Text> };
            if grid.placement("activity") == Some(GridCell::new(0, 1)) {
                grid.render(vec![cell, recent, tile])
            } else {
                grid.render(vec![tile, recent, cell])
            }
        };
        let count = state.actions.load(Ordering::Relaxed).to_string();
        let draft = Button::new("lock-grid", "Lock grid", "host:desktop_edit_grid_fixture")
            .with_value("lock")
            .render(true);
        foundation_ui_runtime::view::index_content(
            ctx,
            html! { <Stack>{view}{draft}<Text id="grid-count">{count}</Text></Stack> },
        )
        .await
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn grid_pointer_drop_rejects_occupied_cells_and_locked_edits() {
    use foundation_ui::components::navigation::{GridCell, GridLayout, GridTile};
    use foundation_ui_native::{
        desktop::{px, size, DesktopView, HeadlessDesktop},
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::{action::ActionRegistry, view::ViewIds};
    use std::{
        num::NonZeroUsize,
        sync::{atomic::AtomicUsize, Mutex},
    };

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut grid = GridLayout::new("dashboard", NonZeroUsize::new(2).unwrap())
        .with_placements([
            GridTile::new("activity", GridCell::new(0, 0)),
            GridTile::new("recent", GridCell::new(1, 0)),
        ])
        .unwrap();
    grid.set_editing(true);
    ctx.store(GridFixture {
        grid: Mutex::new(grid),
        actions: AtomicUsize::new(0),
    });
    let mut registry = ActionRegistry::new();
    registry.register(GridFixtureView).unwrap();
    registry.register(super::OpenInbox).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, "host:desktop_edit_grid_fixture".into())
        .await
        .unwrap();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(440.0), px(280.0)));
    let before = host.named_bounds("activity").unwrap();
    drag_to(&mut host, "activity", "occupied-cell");
    assert_eq!(host.named_text("grid-count").as_deref(), Some("0"));
    assert_eq!(host.named_bounds("activity"), Some(before));
    drag_to(&mut host, "activity", "empty-cell");
    assert_eq!(host.named_text("grid-count").as_deref(), Some("1"));
    assert!(host.named_bounds("activity").unwrap().top() > before.top());
    assert!(host.focus_named("lock-grid"));
    host.press_key("enter");
    host.redraw();
    drag_to(&mut host, "activity", "empty-cell");
    assert_eq!(host.named_text("grid-count").as_deref(), Some("1"));
}

#[cfg(feature = "desktop-headless-tests")]
fn drag_to(host: &mut foundation_ui_native::desktop::HeadlessDesktop, from: &str, to: &str) {
    let start = host.named_bounds(from).unwrap().center();
    let end = host.named_bounds(to).unwrap().center();
    host.pointer_press(start);
    host.pointer_drag(gpui::point(start.x + gpui::px(5.0), start.y));
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn resizable_keeps_the_bounded_pane_size_in_a_narrow_window() {
    use foundation_ui::components::navigation::Resizable;
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    let panes = Resizable::new("workspace", "files", 160..=350, 240)
        .unwrap()
        .with_fixed_pane();
    let (_, view) = mount(panes.render(
        html! { <Text>Files</Text> },
        html! { <Stack id="editor" width="240"><Text>Editor</Text></Stack> },
        false,
    ))
    .await;
    let wide = HeadlessDesktop::open(view.clone(), size(px(620.0), px(240.0)));
    let narrow = HeadlessDesktop::open(view, size(px(360.0), px(240.0)));
    assert_eq!(wide.named_bounds("files").unwrap().size.width, px(240.0));
    assert_eq!(narrow.named_bounds("files").unwrap().size.width, px(240.0));
}
