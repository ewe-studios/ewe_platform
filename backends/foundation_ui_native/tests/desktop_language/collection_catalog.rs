#![cfg(feature = "desktop-headless-tests")]

use std::{
    num::{NonZeroU32, NonZeroUsize},
    sync::{Arc, Mutex},
};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    collections::{
        DataTable, List, Pagination, Table, TableHeader, Tree, TreeEntry, VirtualListViewport,
    },
    overlays::Popover,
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
use gpui::{point, ScrollDelta, ScrollEvent};

use super::content::mount;

const BATCH: &str = "host:desktop_collection_batch";
const GO_TO: &str = "host:desktop_collection_go_to";
const CONTEXT: &str = "host:desktop_collection_context";
const PAGE: &str = "host:desktop_collection_page";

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

fn wheel(host: &mut HeadlessDesktop, name: &str, distance: f32) {
    let viewport = host.named_bounds(name).unwrap();
    host.scroll_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.0), px(distance))),
        ..Default::default()
    });
    host.redraw();
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    let bounds = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"));
    host.pointer_press(bounds.center());
    host.pointer_release(bounds.center());
    host.redraw();
}

struct BatchFixture {
    table: DataTable,
    loads: usize,
}

struct BatchView;

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_batch")]
impl RenderPlatform for BatchView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<Mutex<BatchFixture>>().unwrap();
        let content = {
            let mut fixture = fixture.lock().unwrap();
            if event.event_name == "viewport" {
                let range = event.input_value.parse::<VirtualListViewport>().unwrap();
                if fixture.table.update_viewport(range) {
                    fixture
                        .table
                        .append([("project-16", "Project 16"), ("project-17", "Project 17")]);
                    fixture.table.finish_loading();
                    fixture.loads += 1;
                }
            }
            let loads = fixture.loads.to_string();
            let table = fixture.table.render();
            html! { <Stack><Stack height="100">{table}</Stack><Text id="batch-loads">{loads}</Text></Stack> }
        };
        index_content(ctx, content).await
    }
}

#[valtron_test]
async fn data_table_requests_one_new_batch_after_real_viewport_scroll() {
    let ctx = foundation_core::env::host();
    let mut table = DataTable::new(
        "batch-table",
        (0..16).map(|i| (format!("project-{i}"), format!("Project {i}"))),
        BATCH,
    )
    .with_viewport(
        "batch-viewport",
        NonZeroUsize::new(5).unwrap(),
        NonZeroU32::new(20).unwrap(),
        BATCH,
    );
    assert!(table.select("project-0"));
    ctx.store(Mutex::new(BatchFixture { table, loads: 0 }));
    let (core, view) = mounted(ctx, BatchView, BATCH).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(440.0), px(160.0)));
    assert_eq!(host.named_text("batch-loads").as_deref(), Some("0"));
    wheel(&mut host, "batch-viewport", -1200.0);
    assert_eq!(host.named_text("batch-loads").as_deref(), Some("1"));
    wheel(&mut host, "batch-viewport", -120.0);
    assert_eq!(host.named_text("batch-loads").as_deref(), Some("1"));
    assert!(host.named_bounds("project-17").is_some());
    wheel(&mut host, "batch-viewport", 1200.0);
    assert_eq!(host.selected_flag("project-0"), Some(true));
}

struct ListFixture(Mutex<List>);
struct ListView;

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_go_to")]
impl RenderPlatform for ListView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<ListFixture>().unwrap();
        let rows = {
            let mut list = fixture.0.lock().unwrap();
            if event.event_name == "viewport" {
                list.update_viewport(event.input_value.parse().unwrap());
            } else if let Some(key) = event.input_value.strip_prefix("go:") {
                list.reveal(key);
            } else if !event.input_value.is_empty() {
                list.select(&event.input_value);
            }
            list.render()
        };
        let jump = Button::new("go-to-person", "Go to Person 18", GO_TO)
            .with_value("go:person-18")
            .render(true);
        index_content(
            ctx,
            html! { <Stack>{jump}<Stack height="180">{rows}</Stack></Stack> },
        )
        .await
    }
}

#[valtron_test]
async fn list_go_to_reveals_the_named_item_and_keeps_selection() {
    let ctx = foundation_core::env::host();
    let mut list = List::new(
        "people",
        (0..24).map(|i| (format!("person-{i}"), format!("Person {i}"))),
        GO_TO,
    )
    .with_viewport(
        "people-viewport",
        NonZeroUsize::new(5).unwrap(),
        NonZeroU32::new(36).unwrap(),
        GO_TO,
    );
    assert!(list.select("person-0"));
    ctx.store(ListFixture(Mutex::new(list)));
    let (core, view) = mounted(ctx, ListView, GO_TO).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(440.0), px(260.0)));
    assert_eq!(host.selected_flag("person-0"), Some(true));
    click(&mut host, "go-to-person");
    let viewport = host.named_bounds("people-viewport").unwrap();
    let row = host
        .named_bounds("person-18")
        .expect("Render the named Go To item");
    assert!(
        row.top() >= viewport.top() && row.bottom() <= viewport.bottom(),
        "Reveal {row:?} inside {viewport:?}"
    );
    wheel(&mut host, "people-viewport", 1200.0);
    assert_eq!(host.selected_flag("person-0"), Some(true));
}

struct ContextFixture {
    tree: Tree,
    target: Option<String>,
    renamed: Option<String>,
}

struct ContextView;

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_context")]
impl RenderPlatform for ContextView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<ContextFixture>>().unwrap();
        let content = {
            let mut state = state.lock().unwrap();
            if let Some(key) = event.input_value.strip_prefix("context:") {
                state.target = Some(key.to_owned());
            } else if let Some(key) = event.input_value.strip_prefix("rename:") {
                state.renamed = Some(key.to_owned());
                state.target = None;
            } else {
                state.tree.select(&event.input_value);
            }
            let popup = state.target.as_ref().and_then(|target| {
                let mut menu =
                    Popover::new("file-commands", "File commands").with_anchor(target.clone());
                menu.open();
                menu.render(
                    Button::new("rename-file", "Rename", CONTEXT)
                        .with_value(format!("rename:{target}"))
                        .render(true),
                )
            });
            let renamed = state.renamed.as_deref().unwrap_or("None").to_owned();
            let rows = state.tree.render();
            html! { <Stack>{rows}{popup}<Text id="renamed-file">{renamed}</Text></Stack> }
        };
        index_content(ctx, content).await
    }
}

#[valtron_test]
async fn tree_context_shortcut_passes_the_selected_file_to_the_command() {
    let ctx = foundation_core::env::host();
    let mut tree = Tree::new(
        "files",
        [TreeEntry::new("folder", "Projects")
            .with_child(TreeEntry::new("brief", "Brief"))
            .with_child(TreeEntry::new("notes", "Notes"))],
        CONTEXT,
    )
    .with_expansion_action(CONTEXT, "Expand folder", "Collapse folder")
    .with_context_action(CONTEXT);
    tree.expand("folder");
    ctx.store(Mutex::new(ContextFixture {
        tree,
        target: None,
        renamed: None,
    }));
    let (core, view) = mounted(ctx, ContextView, CONTEXT).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(440.0), px(260.0)));
    assert!(host.focus_named("brief"));
    host.press_key("space");
    host.redraw();
    assert_eq!(host.selected_flag("brief"), Some(true));
    host.press_key("shift-f10");
    host.redraw();
    click(&mut host, "rename-file");
    assert_eq!(host.named_text("renamed-file").as_deref(), Some("brief"));
    assert_eq!(host.selected_flag("brief"), Some(true));
}

struct PageFixture(Mutex<(Pagination, Pagination, usize)>);
struct PageView;

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_page")]
impl RenderPlatform for PageView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<PageFixture>().unwrap();
        let view = {
            let mut state = fixture.0.lock().unwrap();
            if !event.event_name.is_empty() {
                state.2 += 1;
                if let Ok(index) = event.input_value.parse() {
                    state.0.request(index);
                }
            }
            let visible = NonZeroUsize::new(10).unwrap();
            let page = state
                .0
                .render_numbered("pages", visible, "Previous", "Next", PAGE, true);
            let locked =
                state
                    .1
                    .render_numbered("locked-pages", visible, "Previous", "Next", PAGE, false);
            let selected = (state.0.current() + 1).to_string();
            let locked_page = (state.1.current() + 1).to_string();
            let requests = state.2.to_string();
            html! { <Stack>{page}{locked}
                <Text id="selected-page">{selected}</Text>
                <Text id="locked-current">{locked_page}</Text>
                <Text id="page-requests">{requests}</Text>
            </Stack> }
        };
        index_content(ctx, view).await
    }
}

#[valtron_test]
async fn pagination_moves_within_a_fifty_page_window_and_refuses_disabled_input() {
    let ctx = foundation_core::env::host();
    ctx.store(PageFixture(Mutex::new((
        Pagination::new(41, 50).unwrap(),
        Pagination::new(3, 50).unwrap(),
        0,
    ))));
    let (core, view) = mounted(ctx, PageView, PAGE).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(820.0), px(240.0)));
    assert_eq!(host.named_text("selected-page").as_deref(), Some("42"));
    assert_eq!(
        (1..=50)
            .filter(|page| host.named_bounds(&format!("pages-page-{page}")).is_some())
            .count(),
        10
    );
    click(&mut host, "pages-page-46");
    assert_eq!(host.named_text("selected-page").as_deref(), Some("46"));
    assert_eq!(host.named_text("page-requests").as_deref(), Some("1"));
    click(&mut host, "locked-pages-page-5");
    assert_eq!(host.named_text("locked-current").as_deref(), Some("4"));
    assert_eq!(host.named_text("page-requests").as_deref(), Some("1"));
}

#[valtron_test]
async fn table_spans_two_columns_and_keeps_header_associations_across_style() {
    let table = Table::new(
        "invoice",
        "Open invoices",
        ["Project", "Status", "", "Amount"],
    )
    .with_spanning_headers([
        TableHeader::new("project-heading", "Project", NonZeroUsize::MIN),
        TableHeader::new("status-heading", "Status", NonZeroUsize::new(2).unwrap()),
        TableHeader::new("amount-heading", "Amount", NonZeroUsize::MIN),
    ])
    .unwrap();
    let plain = table.render([["Harbor", "Paid", "Cleared", "£30"]]);
    let bordered = table
        .with_borders(true)
        .render([["Harbor", "Paid", "Cleared", "£30"]]);
    let (_, plain, _) = mount(html! { <Stack>{plain}</Stack> }).await;
    let (_, bordered, _) = mount(html! { <Stack>{bordered}</Stack> }).await;
    for view in [plain, bordered] {
        let tree: serde_json::Value =
            serde_json::from_str(&HeadlessDesktop::accessibility_tree(view.clone()).unwrap())
                .unwrap();
        let nodes = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .map(|node| &node["aria"])
            .collect::<Vec<_>>();
        let status = nodes.iter().find(|node| node["label"] == "Status").unwrap();
        assert_eq!(status["role"], "ColumnHeader");
        for label in ["Paid", "Cleared"] {
            let cell = nodes.iter().find(|node| node["label"] == label).unwrap();
            assert_eq!(cell["description"], "Status");
        }
        let host = HeadlessDesktop::open(view, size(px(400.0), px(180.0)));
        let header = host
            .named_bounds("status-heading")
            .expect("Measure Status header");
        let invoice = host.named_bounds("invoice").unwrap();
        let project = host.named_bounds("project-heading").unwrap();
        assert_eq!(header.size.width, project.size.width * 2.0);
        assert!(header.size.width >= invoice.size.width / 2.0 - px(1.0));
    }
}

struct VirtualStoryFixture {
    list: foundation_ui::components::collections::VirtualList,
    keys: Vec<String>,
}

struct VirtualStoryView;

const VIRTUAL_STORY: &str = "host:desktop_collection_virtual_story";

#[foundation_ui_runtime::view_defaults(name = "desktop_collection_virtual_story")]
impl RenderPlatform for VirtualStoryView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<VirtualStoryFixture>>().unwrap();
        let list = {
            let mut state = state.lock().unwrap();
            let VirtualStoryFixture { list, keys } = &mut *state;
            match (event.event_name.as_str(), event.input_value.as_str()) {
                ("viewport", request) => {
                    list.update_viewport(keys, request.parse().unwrap());
                }
                ("tap", "top") => list.first_page(),
                ("tap", "return") => {
                    if let Some(selected) = list.selected().map(str::to_owned) {
                        list.reveal(keys, &selected);
                    }
                }
                ("tap", "next") => {
                    if let Some(next) = keys
                        .iter()
                        .position(|key| Some(key.as_str()) == list.selected())
                        .and_then(|index| keys.get(index + 1))
                    {
                        list.reveal(keys, next);
                        list.select(keys, next);
                    }
                }
                _ => {}
            }
            list.render(keys, |key| key.to_owned().into())
        };
        index_content(
            ctx,
            html! { <Stack>
                <Button id="virtual-top" value="top" on:tap={VirtualStoryView}>Top</Button>
                <Button id="virtual-return" value="return" on:tap={VirtualStoryView}>Return</Button>
                <Button id="virtual-next" value="next" on:tap={VirtualStoryView}>Next</Button>
                <Stack height="100">{list}</Stack>
            </Stack> },
        )
        .await
    }
}

#[valtron_test]
async fn virtual_list_returns_to_row_fifty_and_moves_to_fifty_one() {
    use foundation_ui::components::collections::VirtualList;
    let keys = (1..=100).map(|i| format!("row-{i}")).collect::<Vec<_>>();
    let mut list = VirtualList::new("virtual-rows", NonZeroUsize::new(5).unwrap(), VIRTUAL_STORY)
        .with_viewport(NonZeroU32::new(20).unwrap(), VIRTUAL_STORY);
    assert!(list.reveal(&keys, "row-50"));
    assert!(list.select(&keys, "row-50"));
    let ctx = foundation_core::env::host();
    ctx.store(Mutex::new(VirtualStoryFixture { list, keys }));
    let (core, view) = mounted(ctx, VirtualStoryView, VIRTUAL_STORY).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.0), px(260.0)));
    assert_eq!(host.selected_flag("row-50"), Some(true));
    click(&mut host, "virtual-top");
    assert!(host.named_bounds("row-1").is_some());
    assert!(host.named_bounds("row-50").is_none());
    click(&mut host, "virtual-return");
    assert_eq!(host.selected_flag("row-50"), Some(true));
    click(&mut host, "virtual-next");
    assert_eq!(host.selected_flag("row-51"), Some(true));
}
