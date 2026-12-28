#![cfg(feature = "desktop-headless-tests")]

use std::sync::{Arc, Mutex};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    collections::{DataTable, Scrollbar, Tree, TreeEntry},
    Button,
};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{Action, ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};

use super::content::mount;

const TREE: &str = "host:desktop_collection_tree_fixture";
const TABLE: &str = "host:desktop_collection_table_fixture";

async fn mounted<A: Action<String>>(
    ctx: foundation_context::Ctx,
    fixture: A,
    reference: &str,
) -> (Arc<NativeCore>, DesktopView) {
    ctx.store(ViewIds::default());
    let mut registry = ActionRegistry::new();
    registry.register(fixture).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, reference.into())
        .await
        .unwrap();
    (core, view)
}

#[valtron_test]
async fn scrollbar_drag_and_keys_move_the_named_viewport() {
    let content = Scrollbar::new("activities", 20, 5).render_rows((1..=20).map(|number| {
        let name = format!("activity-{number}");
        html! { <Stack id={name} height="24"><Text>{format!("Activity {number}")}</Text></Stack> }
    }));
    let (_, view, _) = mount(html! { <Stack height="160">{content}</Stack> }).await;
    let mut host = HeadlessDesktop::open(view, size(px(400.0), px(180.0)));
    let viewport = host.named_bounds("activities").unwrap();
    let top_row = host.named_bounds("activity-1").unwrap();
    let last_row = host.named_bounds("activity-20").unwrap();
    assert!(last_row.bottom() > viewport.bottom());
    let start = gpui::point(viewport.right() - px(8.0), viewport.top() + px(12.0));
    let end = gpui::point(start.x, viewport.bottom() - px(2.0));
    host.pointer_press(start);
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
    assert!(host.named_bounds("activity-20").unwrap().bottom() <= viewport.bottom());
    assert!(host.focus_named("activities"));
    host.press_key("home");
    assert_eq!(host.named_bounds("activity-1"), Some(top_row));
    host.scroll_event(gpui::ScrollEvent {
        position: viewport.center(),
        delta: gpui::ScrollDelta::Lines(gpui::point(0.0, -2.0)),
        ..Default::default()
    });
    assert!(host.named_bounds("activity-1").unwrap().top() < top_row.top());
    host.press_key("end");
    assert!(host.named_bounds("activity-20").unwrap().bottom() <= viewport.bottom());
}

struct TreeFixture(Mutex<Tree>);
struct TreeView;

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_tree_fixture")]
impl RenderPlatform for TreeView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx.get::<TreeFixture>().unwrap();
        let view = {
            let mut tree = state.0.lock().unwrap();
            match event.input_value.split_once(':') {
                Some(("expand", key)) => tree.expand(key),
                Some(("collapse", key)) => tree.collapse(key),
                _ => tree.select(&event.input_value),
            };
            tree.render()
        };
        index_content(ctx, view).await
    }
}

#[valtron_test]
async fn tree_keyboard_expands_navigates_selects_and_collapses_a_named_branch() {
    let ctx = foundation_core::env::host();
    ctx.store(TreeFixture(Mutex::new(
        Tree::new(
            "files",
            [
                TreeEntry::new("folder", "Projects")
                    .with_child(TreeEntry::new("locked", "Locked").with_enabled(false))
                    .with_child(TreeEntry::new("brief", "Brief")),
                TreeEntry::new("other", "Other"),
            ],
            TREE,
        )
        .with_expansion_action(TREE, "Expand folder", "Collapse folder"),
    )));
    let (core, view) = mounted(ctx, TreeView, TREE).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(400.0), px(220.0)));
    assert!(host.focus_named("folder"));
    assert!(host.named_bounds("brief").is_none());
    host.press_key("right");
    host.redraw();
    assert!(host.named_bounds("brief").is_some());
    assert_eq!(host.focused_name().as_deref(), Some("folder"));
    host.press_key("down");
    assert_eq!(host.focused_name().as_deref(), Some("brief"));
    host.press_key("space");
    host.redraw();
    assert_eq!(host.selected_flag("brief"), Some(true));
    host.press_key("left");
    assert_eq!(host.focused_name().as_deref(), Some("folder"));
    host.press_key("left");
    host.redraw();
    assert!(host.named_bounds("brief").is_none());
    host.press_key("right");
    host.redraw();
    assert_eq!(host.selected_flag("brief"), Some(true));
}

struct TableFixture(Mutex<DataTable>);
struct TableView;

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_table_fixture")]
impl RenderPlatform for TableView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx.get::<TableFixture>().unwrap();
        let view = {
            let mut table = state.0.lock().unwrap();
            match event.input_value.as_str() {
                "sort" => table.sort_by_label(),
                "append" => {
                    table.append([("beta-row", "Beta"), ("zulu-row", "Duplicate")]);
                }
                key => {
                    table.select(key);
                }
            }
            table.render()
        };
        index_content(ctx, html! { <Stack>{view}<Button id="append-projects" value="append" on:tap={TableView}>Load more</Button></Stack> }).await
    }
}

#[valtron_test]
async fn data_table_keeps_the_selected_row_during_pointer_sort_and_keyboard_load() {
    let ctx = foundation_core::env::host();
    ctx.store(TableFixture(Mutex::new(
        DataTable::new(
            "projects",
            [("zulu-row", "Zulu"), ("alpha-row", "Alpha")],
            TABLE,
        )
        .with_sort_header(Button::new("projects-sort", "Project", TABLE).with_value("sort")),
    )));

    let (core, view) = mounted(ctx, TableView, TABLE).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(460.0), px(280.0)));
    assert!(host.focus_named("zulu-row"));
    host.press_key("enter");
    host.redraw();
    assert_eq!(host.selected_flag("zulu-row"), Some(true));
    assert!(
        host.named_bounds("zulu-row").unwrap().top()
            < host.named_bounds("alpha-row").unwrap().top()
    );
    let header = host
        .named_bounds("projects-sort")
        .expect("Show a named column control");
    host.pointer_press(header.center());
    host.pointer_release(header.center());
    host.redraw();
    assert!(
        host.named_bounds("zulu-row").unwrap().top()
            > host.named_bounds("alpha-row").unwrap().top()
    );
    assert_eq!(host.selected_flag("zulu-row"), Some(true));
    assert!(host.focus_named("append-projects"));
    host.press_key("enter");
    host.redraw();
    assert!(
        host.named_bounds("beta-row").unwrap().top() < host.named_bounds("zulu-row").unwrap().top()
    );
    assert_eq!(host.selected_flag("zulu-row"), Some(true));
    assert_eq!(host.named_text("zulu-row").as_deref(), Some("Zulu"));
}

#[valtron_test]
async fn horizontal_scrollbar_moves_wide_content_on_its_own_axis() {
    use foundation_ui::components::collections::ScrollbarAxis;
    let grid = html! { <Stack id="wide-content" width="810" height="40"><Text>Wide content</Text></Stack> };
    let content = Scrollbar::new("wide", 8, 3)
        .with_axis(ScrollbarAxis::Horizontal)
        .render_rows([grid]);
    let (_, view, _) = mount(html! { <Stack width="300" height="100">{content}</Stack> }).await;
    let mut host = HeadlessDesktop::open(view, size(px(420.0), px(160.0)));
    let before = host.named_bounds("wide-content").unwrap();
    let viewport = host.named_bounds("wide").unwrap();
    assert!(
        before.right() > viewport.right(),
        "Wide content exceeds the viewport"
    );
    assert!(host.focus_named("wide"));
    host.press_key("end");
    let after = host.named_bounds("wide-content").unwrap();
    assert!(
        after.left() < before.left(),
        "Scroll horizontally from {before:?} to {after:?}"
    );
    assert_eq!(after.top(), before.top());
    host.press_key("home");
    assert_eq!(host.named_bounds("wide-content"), Some(before));
}

#[valtron_test]
async fn scrollbar_fitting_content_keeps_its_position() {
    let content = Scrollbar::new("short", 1, 5)
        .render_rows([html! { <Stack id="single-activity" height="24"><Text>One</Text></Stack> }]);
    let (_, view, _) = mount(html! { <Stack height="100">{content}</Stack> }).await;
    let mut host = HeadlessDesktop::open(view, size(px(420.0), px(160.0)));
    let viewport = host.named_bounds("short").unwrap();
    let original = host.named_bounds("single-activity").unwrap();
    assert!(original.bottom() <= viewport.bottom());
    let start = gpui::point(viewport.right() - px(8.0), viewport.top() + px(12.0));
    host.pointer_press(start);
    host.pointer_drag(gpui::point(start.x, viewport.bottom() - px(2.0)));
    host.pointer_release(gpui::point(start.x, viewport.bottom() - px(2.0)));
    assert!(host.focus_named("short"));
    host.press_key("end");
    assert_eq!(host.named_bounds("single-activity"), Some(original));
}

const PLACEMENT: &str = "host:desktop_scrollbar_placement_fixture";

struct PlacementView;

#[foundation_ui_runtime::view_defaults(name = "desktop_scrollbar_placement_fixture")]
impl RenderPlatform for PlacementView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        use foundation_ui::components::collections::{ScrollbarAxis, ScrollbarPlacement};

        let placement = if event.input_value == "top-left" {
            ScrollbarPlacement::TopLeft
        } else {
            ScrollbarPlacement::BottomRight
        };
        let rows = (1..=12).map(|number| {
            let name = format!("placement-row-{number}");
            html! { <Stack id={name} width="620" height="24"><Text>{format!("Row {number}")}</Text></Stack> }
        });
        let region = Scrollbar::new("placement-scroll", 12, 5)
            .with_axis(ScrollbarAxis::Both)
            .with_placement(placement)
            .render_rows(rows);
        index_content(ctx, html! {
            <Stack>
                <Button id="move-tracks" value="top-left" on:tap={PlacementView}>Move tracks</Button>
                <Stack width="300" height="120">{region}</Stack>
            </Stack>
        }).await
    }
}

#[valtron_test]
async fn scrollbar_changes_sides_without_moving_wide_rows() {
    let (core, view) = mounted(foundation_core::env::host(), PlacementView, PLACEMENT).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.0), px(240.0)));
    let viewport = host.named_bounds("placement-scroll").unwrap();
    let original = host.named_bounds("placement-row-1").unwrap();
    let start = gpui::point(viewport.left() + px(24.0), viewport.bottom() - px(8.0));
    let end = gpui::point(viewport.right() - px(24.0), start.y);
    host.pointer_press(start);
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
    let scrolled = host.named_bounds("placement-row-1").unwrap();
    assert!(scrolled.left() < original.left());
    assert_eq!(scrolled.top(), original.top());

    assert!(host.focus_named("move-tracks"));
    host.press_key("enter");
    host.redraw();
    assert_eq!(host.named_bounds("placement-row-1"), Some(scrolled));
    assert!(
        host.named_bounds("placement-row-1").unwrap().top()
            < host.named_bounds("placement-row-2").unwrap().top()
    );

    let start = gpui::point(viewport.right() - px(24.0), viewport.top() + px(8.0));
    let end = gpui::point(viewport.left() + px(24.0), start.y);
    host.pointer_press(start);
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
    assert_eq!(host.named_bounds("placement-row-1"), Some(original));

    let start = gpui::point(viewport.left() + px(8.0), viewport.top() + px(24.0));
    let end = gpui::point(start.x, viewport.bottom() - px(12.0));
    host.pointer_press(start);
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
    assert!(host.named_bounds("placement-row-12").unwrap().bottom() <= viewport.bottom());
    assert_eq!(
        host.named_bounds("placement-row-1").unwrap().left(),
        original.left()
    );
}

struct WideSelection;

#[foundation_ui_runtime::view_defaults(name = "desktop_wide_selection")]
impl RenderPlatform for WideSelection {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let button = Button::new("choose", "Choose", "host:desktop_wide_selection")
            .with_value("choose")
            .with_selected(event.input_value == "choose")
            .render(true);
        index_content(
            ctx,
            html! {
                <Scroll id="page" class="vertical preserve-viewport">
                    <Stack id="strip" height="100" width="300">
                        <Scroll id="wide" class="horizontal preserve-viewport">
                            <Stack id="cards" axis="horizontal" width="800" height="48">
                                <Stack width="700" height="48"/>{button}
                            </Stack>
                        </Scroll>
                    </Stack>
                    <Stack id="below" height="440"/>
                </Scroll>
            },
        )
        .await
    }
}

#[valtron_test]
async fn nested_scroll_preserves_the_horizontal_offset_after_selection_without_a_scrollbar() {
    let (core, view) = mounted(
        foundation_core::env::host(),
        WideSelection,
        "host:desktop_wide_selection",
    )
    .await;
    let theme = foundation_ui_native::desktop::GeneratedTheme::from_static("", &[])
        .with_native_manifest(
            r#"{
            "vertical": {"scroll-axis-only":["true","true"]},
            "horizontal": {"scroll-direction":["horizontal","horizontal"],"scroll-axis-only":["true","true"]}
        }"#,
        )
        .unwrap();
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(320.), px(200.)), theme);
    let origin = host.named_bounds("wide").unwrap().center();
    let before = host.named_bounds("choose").unwrap();
    let scroll = |host: &mut HeadlessDesktop, x, y| {
        host.scroll_event(gpui::ScrollEvent {
            position: origin,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
            ..Default::default()
        });
        host.redraw();
    };
    scroll(&mut host, 0., -10.);
    let vertical = host.named_bounds("choose").unwrap();
    assert_eq!(vertical.left(), before.left());
    assert!(vertical.top() < before.top());
    scroll(&mut host, -900., 0.);
    let visible = host.named_bounds("choose").unwrap();
    assert!(visible.left() < before.left());
    assert_eq!(visible.top(), vertical.top());
    assert!(host
        .named_bounds("wide")
        .unwrap()
        .contains(&visible.center()));
    host.pointer_press(visible.center());
    host.pointer_release(visible.center());
    host.redraw();
    assert_eq!(host.selected_flag("choose"), Some(true));
    assert_eq!(host.named_bounds("choose"), Some(visible));
}
