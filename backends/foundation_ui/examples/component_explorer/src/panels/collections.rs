//! Demonstrate named collection selection, bounded views, and row layout.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_context::{
    env::{EntropySourceExt, Env},
    Ctx,
};
use foundation_errstacks::ErrorTrace;
use foundation_ui::components::collections::{
    DataTable, Empty, List, Pagination, Scrollbar, ScrollbarAxis, ScrollbarPlacement, Table,
    TableHeader, Tree, TreeEntry, VirtualList,
};
use foundation_ui::components::menus::{Menu, MenuCommand, MenuEntry};
use foundation_ui::components::overlays::Popover;
use foundation_ui::components::{
    fields::FOCUS_ON_UPDATE_CLASS,
    navigation::{Separator, SeparatorAxis},
    visuals::{DrawingCommand, DrawingMark, Icon},
    Button, TextInput,
};
use foundation_ui::shared::rows::VirtualListViewport;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        template_types::{Html, HtmlText},
        typed_action_reference, RenderPlatform,
    },
};
use foundation_ui_wire::MountSurface;

use crate::document::{input_error, with_state, Document};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};

const ROW_LIMIT: NonZeroUsize = NonZeroUsize::new(8).unwrap();
const PAGE_WINDOW: NonZeroUsize = NonZeroUsize::new(10).unwrap();
mod stock;

const TABLE_VIEWPORT: &str = "data-table-viewport";
const INITIAL_TABLE_ROWS: usize = 14;
const ROW_HEIGHT: NonZeroU32 = NonZeroU32::new(28).unwrap();
const VIRTUAL_REGION: &str = "virtual-list-rows";

#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    stocks: stock::Stocks,
    sorted: bool,
    loaded: bool,
    table_selection: Option<String>,
    table_view: Option<VirtualListViewport>,
    empty_added: bool,
    empty_query: String,
    list_row: Option<usize>,
    list_query: String,
    page: usize,
    opposite_edges: bool,
    wide: bool,
    bordered: bool,
    tree_open: bool,
    tree_filter: String,
    tree_selection: Option<String>,
    tree_menu: TreeMenu,
    tree_last: Option<(TreeCommand, String)>,
    tree_command_count: usize,
    virtual_list: Option<VirtualList>,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum TreeMenu {
    #[default]
    Closed,
    Actions(String),
    Copy(String),
}

impl TreeMenu {
    fn target(&self) -> Option<&str> {
        match self {
            Self::Closed => None,
            Self::Actions(row) | Self::Copy(row) => Some(row),
        }
    }
}

#[derive(Debug)]
enum TreeCommand {
    Open,
    Rename,
    CopyName,
    CopyPath,
    Delete,
}

impl super::State {
    pub(crate) fn dismiss_tree_menu(&mut self) {
        self.collections.tree_menu = TreeMenu::Closed;
    }
}

impl State {
    fn record_tree_command(&mut self, command: TreeCommand, target: String) {
        self.tree_last = Some((command, target));
        self.tree_command_count = self.tree_command_count.saturating_add(1);
    }
}

struct Samples;

impl Family for Samples {
    const ACTION: &'static str = "change_explorer_collection_sample";

    fn change(
        document: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        let state = &mut document.panel_state.collections;
        match (key, command) {
            ("DataTable", "sort-title") => state.sorted = true,
            ("DataTable", "load-more") => state.loaded = true,
            ("DataTable", "reset") => {
                state.stocks = stock::Stocks::default();
                state.sorted = false;
                state.loaded = false;
                state.table_selection = None;
                state.table_view = None;
            }
            ("Empty", "add-file") => state.empty_added = true,
            ("Empty", "clear-search") => state.empty_query.clear(),
            ("Empty", "reset") => {
                state.empty_added = false;
                state.empty_query.clear();
            }
            ("List", "go-to") => {
                state.list_row = Some(50);
                state.list_query.clear();
            }
            ("List", "reset") => {
                state.list_row = None;
                state.list_query.clear();
            }
            ("Pagination", "reset") => state.page = 0,
            ("Scrollbar", "change-side") => state.opposite_edges = !state.opposite_edges,
            ("Scrollbar", "wide") => state.wide = !state.wide,
            ("Scrollbar", "reset") => {
                state.opposite_edges = false;
                state.wide = false;
            }
            ("Table", "change-style") => state.bordered = !state.bordered,
            ("Table", "reset") => state.bordered = false,
            ("Tree", "open-documents") => {
                state.tree_open = !state.tree_open;
                state.tree_menu = TreeMenu::Closed;
            }
            ("Tree", "close-menu") => state.tree_menu = TreeMenu::Closed,
            ("Tree", "actions") => {
                let row = state
                    .tree_selection
                    .clone()
                    .ok_or_else(|| input_error("Select a tree entry"))?;
                state.tree_menu = TreeMenu::Actions(row);
            }
            ("Tree", "copy") => {
                state.tree_menu = match &state.tree_menu {
                    TreeMenu::Actions(row) => TreeMenu::Copy(row.clone()),
                    TreeMenu::Copy(row) => TreeMenu::Actions(row.clone()),
                    TreeMenu::Closed => return Err(input_error("Open the file menu")),
                };
            }
            ("Tree", action) if action != "reset" => {
                let target = state
                    .tree_menu
                    .target()
                    .ok_or_else(|| input_error("Open the file menu"))?;
                let copying = matches!(state.tree_menu, TreeMenu::Copy(_));
                let choice = match action {
                    "open" if target != "tree-select-documents" => TreeCommand::Open,
                    "rename" => TreeCommand::Rename,
                    "copy-name" if copying => TreeCommand::CopyName,
                    "copy-path" if copying => TreeCommand::CopyPath,
                    "delete" => TreeCommand::Delete,
                    _ => return Err(input_error("Choose an available tree command")),
                };
                state.record_tree_command(choice, target.to_owned());
                state.tree_menu = TreeMenu::Closed;
            }
            ("Tree", "reset") => {
                state.tree_filter.clear();
                state.tree_open = false;
                state.tree_selection = None;
                state.tree_last = None;
                state.tree_command_count = 0;
                state.tree_menu = TreeMenu::Closed;
            }
            _ => return Err(input_error("Choose a named collection command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Samples>(actions)?;
    if SERVER {
        actions.register(ServerRows)
    } else {
        actions.register(LocalRows)
    }
}

struct LocalRows;
struct ServerRows;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_collection_rows")]
impl RenderPlatform for LocalRows {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        rows::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerRows {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_collection_rows";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        rows::<true, _>(ctx, &event.state, &event)
    }
}

fn row_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerRows, String>()
    } else {
        typed_action_reference::<LocalRows, String>()
    }
}

fn update_table_viewport<const SERVER: bool>(
    ctx: &Context,
    document: &mut Document,
    value: &str,
) -> ActionResult {
    let request: VirtualListViewport = value
        .parse()
        .map_err(|_| input_error("Read a valid table range"))?;
    let site = Site::for_panel(document, "DataTable")?;
    let state = &mut document.panel_state.collections;
    if state.table_view == Some(request) {
        return Ok(());
    }
    state.table_view = Some(request);
    state.loaded |= request.end() >= INITIAL_TABLE_ROWS;
    site.replace::<SERVER>(ctx, document, "DataTable")
}

fn update_collection_search<const SERVER: bool>(
    ctx: &Context,
    document: &mut Document,
    key: &'static str,
    value: &str,
) -> ActionResult {
    let site = Site::for_panel(document, key)?;
    let state = &mut document.panel_state.collections;
    let results = match key {
        "Empty" => {
            value.clone_into(&mut state.empty_query);
            "empty-results"
        }
        "Tree" => {
            value.clone_into(&mut state.tree_filter);
            state.tree_selection = None;
            state.tree_menu = TreeMenu::Closed;
            "tree-results"
        }
        _ => {
            value.clone_into(&mut state.list_query);
            state.list_row = None;
            "list-results"
        }
    };
    crate::catalog::replace_sample_target::<SERVER>(ctx, document, key, site, results)
}

fn update_virtual_rows<const SERVER: bool>(
    state: &mut State,
    source: &str,
    event: &str,
    value: &str,
) -> Result<bool, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>> {
    if source == "virtual-list-reset" && event == "tap" {
        state.virtual_list = None;
    } else {
        let list = state
            .virtual_list
            .get_or_insert_with(virtual_list::<SERVER>);
        let keys = virtual_keys();
        if source == VIRTUAL_REGION && event == "viewport" {
            let request = value
                .parse()
                .map_err(|_| input_error("Read a valid row range"))?;
            if !list.update_viewport(&keys, request) {
                return Ok(false);
            }
        } else if event == "tap" && source == "virtual-list-top" {
            list.reveal(&keys, "virtual-list-row-1");
        } else if event == "tap" {
            let row = if source == "virtual-list-restore" {
                "virtual-list-row-50"
            } else if source == "virtual-list-next" {
                "virtual-list-row-51"
            } else {
                value
            };
            list.reveal(&keys, row);
            list.select(&keys, row);
        } else {
            return Err(input_error("Use a named row or viewport action"));
        }
    }
    Ok(true)
}

fn update_selected_row(state: &mut State, key: &str, value: &str) {
    match key {
        "DataTable" => state.table_selection = Some(value.to_owned()),
        "List" => {
            state.list_row = value
                .strip_prefix("list-item-")
                .and_then(|n| n.parse().ok());
        }
        _ => unreachable!("Validate the collection control"),
    }
}

fn tree_roots(state: &State, ctx: &Ctx) -> Vec<&'static str> {
    let filter = state.tree_filter.trim().to_lowercase();
    ["tree-select-documents", "tree-select-notes"]
        .into_iter()
        .filter(|key| {
            tree_target(ctx, key, false)
                .to_lowercase()
                .contains(&filter)
        })
        .collect()
}

fn change_tree(state: &mut State, ctx: &Ctx, value: &str) -> Result<(), ErrorTrace<ActionError>> {
    let (operation, row) = value.split_once(':').unwrap_or(("click", value));
    match operation {
        "context" => {
            state.tree_menu = TreeMenu::Actions(row.to_owned());
            return Ok(());
        }
        "rename" if state.tree_selection.as_deref() == Some(row) => {
            state.record_tree_command(TreeCommand::Rename, row.to_owned());
        }
        "expand" => state.tree_open = true,
        "collapse" => state.tree_open = false,
        "choose" => {
            let roots = tree_roots(state, ctx);
            let key = match roots.as_slice() {
                [] => return Ok(()),
                [only] => *only,
                [first, second] => {
                    let env = ctx
                        .get::<Env>()
                        .ok_or_else(|| input_error("The explorer environment is unavailable"))?;
                    let [choice] = env
                        .entropy()
                        .fill_new()
                        .map_err(|_| input_error("Cannot select a tree item"))?;
                    if choice & 1 == 0 {
                        *first
                    } else {
                        *second
                    }
                }
                _ => unreachable!("The file sample has two roots"),
            };
            state.tree_selection = Some(key.to_owned());
        }
        "click" | "select" => {
            if operation == "click" && row == "tree-select-documents" {
                state.tree_open = !state.tree_open;
            }
            state.tree_selection = Some(row.to_owned());
        }
        _ => return Err(input_error("Choose a visible tree item")),
    }
    state.tree_menu = TreeMenu::Closed;
    Ok(())
}

fn rows<const SERVER: bool, T>(ctx: &Context, token: &str, event: &Interaction<T>) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let value = event.input_value.as_str();
        let owns = |key, name: &str| {
            Site::for_panel(document, key).is_ok_and(|site| site.owns(document, name, event))
        };
        if event.event_name == "viewport" && owns("DataTable", "stock-viewport") {
            let range = value
                .parse()
                .map_err(|_| input_error("Read the stock row range"))?;
            if !document.panel_state.collections.stocks.viewport(range) {
                return Ok(());
            }
            return Site::for_panel(document, "DataTable")?.replace::<SERVER>(
                ctx,
                document,
                "DataTable",
            );
        }
        if event.event_name == "tap" {
            let (operation, name) = match value.split_once(':') {
                Some((prefix @ ("context" | "up" | "down"), name)) => (prefix, name),
                Some(("stock-export", _)) => ("export", "stock-export"),
                _ => ("tap", value),
            };
            if let Some(command) = name.strip_prefix("stock-") {
                if !owns("DataTable", name) {
                    return Err(input_error("Use the current stock control"));
                }
                return stock_command::<SERVER>(ctx, document, operation, command, value);
            }
        }
        if event.event_name == "viewport" && owns("DataTable", TABLE_VIEWPORT) {
            return update_table_viewport::<SERVER>(ctx, document, value);
        }
        if matches!(event.event_name.as_str(), "change" | "submit") {
            let key = [
                ("Empty", "empty-search"),
                ("List", "list-search"),
                ("Tree", "tree-filter"),
            ]
            .into_iter()
            .find_map(|(key, name)| owns(key, name).then_some(key))
            .ok_or_else(|| input_error("Search a named collection"))?;
            return update_collection_search::<SERVER>(ctx, document, key, value);
        }
        let key = collection_key(value, owns);
        let site = Site::for_panel(document, key)?;
        if key == "Pagination" {
            let page: usize = value
                .parse()
                .map_err(|_| input_error("Choose a valid page"))?;
            let current = document.panel_state.collections.page;
            let named_page = format!("pagination-page-{}", page.saturating_add(1));
            let next = page == current.saturating_add(1) && owns(key, "pagination-next");
            let previous = current > 0 && page == current - 1 && owns(key, "pagination-previous");
            if event.event_name != "tap"
                || page >= 50
                || !(next || previous || owns(key, &named_page))
            {
                return Err(input_error("Activate a mounted page command"));
            }
            document.panel_state.collections.page = page;
        } else if key == "VirtualList" {
            let source = [
                "virtual-list-restore",
                "virtual-list-next",
                "virtual-list-top",
                "virtual-list-reset",
                VIRTUAL_REGION,
            ]
            .into_iter()
            .find(|name| owns(key, name))
            .unwrap_or(value);
            if !update_virtual_rows::<SERVER>(
                &mut document.panel_state.collections,
                source,
                &event.event_name,
                value,
            )? {
                return Ok(());
            }
        } else {
            if event.event_name != "tap" {
                return Err(input_error("Choose a named row"));
            }
            let state = &mut document.panel_state.collections;
            if key == "Tree" {
                change_tree(state, ctx.inner(), value)?;
            } else {
                update_selected_row(state, key, value);
            }
        }
        site.replace::<SERVER>(ctx, document, key)
    })?
}

fn control<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Html {
    sample_actions::button::<SERVER, Samples>(key, command, label).render(true)
}

fn data_table<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let notes = foundation_i18n::text!(ctx, "Notes");
    let brief = foundation_i18n::text!(ctx, "Project brief");
    let guide = foundation_i18n::text!(ctx, "Guide");
    let generated = state
        .table_selection
        .as_deref()
        .and_then(|key| key.strip_prefix("data-table-select-file-"))
        .map(|index| foundation_i18n::text!(ctx, "Task file {index}", index = index));
    let selection = match state.table_selection.as_deref() {
        Some("data-table-select-notes") => Some(notes.as_ref()),
        Some("data-table-select-brief") => Some(brief.as_ref()),
        Some("data-table-select-guide") => Some(guide.as_ref()),
        Some(_) => generated.as_deref(),
        None => None,
    };
    let row = |index| {
        (
            format!("data-table-select-file-{index}"),
            foundation_i18n::text!(ctx, "Task file {index}", index = index),
        )
    };
    let seed = [
        ("data-table-select-brief".to_owned(), brief.clone()),
        ("data-table-select-notes".to_owned(), notes.clone()),
    ]
    .into_iter()
    .chain((3..=INITIAL_TABLE_ROWS).map(row));
    let mut table = DataTable::new("data-table-rows", seed, row_action::<SERVER>())
        .with_sort_header(sample_actions::button::<SERVER, Samples>(
            "DataTable",
            "sort-title",
            foundation_i18n::text!(ctx, "Sort by title"),
        ))
        .with_viewport(
            TABLE_VIEWPORT,
            ROW_LIMIT,
            ROW_HEIGHT,
            row_action::<SERVER>(),
        );
    if state.loaded {
        table.append(
            [("data-table-select-guide".to_owned(), guide.clone())]
                .into_iter()
                .chain((INITIAL_TABLE_ROWS + 2..=20).map(row)),
        );
        table.finish_loading();
    }
    if let Some(viewport) = state.table_view {
        table.update_viewport(viewport);
    }
    if state.sorted {
        table.sort_by_label();
    }
    if let Some(key) = state.table_selection.as_deref() {
        table.select(key);
    }
    let rows = table.render();
    let load = sample_actions::button::<SERVER, Samples>(
        "DataTable",
        "load-more",
        foundation_i18n::text!(ctx, "Load more rows"),
    )
    .render(!state.loaded);
    let stocks = state.stocks.render::<SERVER>();
    let summary = selection.map_or_else(
        || foundation_i18n::text!(ctx, "No selected row"),
        |selection| foundation_i18n::text!(ctx, "Selected: {selection}", selection = selection),
    );
    let loaded = if state.loaded {
        foundation_i18n::text!(ctx, "Two batches loaded")
    } else {
        foundation_i18n::text!(ctx, "One batch loaded")
    };
    foundation_ui_runtime::html! {
        <Stack class="explorer-detail-flow"><Stack id="data-table-sample-viewport" class="explorer-collection-rail" height="164">{rows}</Stack>
            <Text id="data-table-selection">{summary}</Text><Text id="data-table-loading">{loaded}</Text>{load}{stocks}
        </Stack>
    }
}

fn search_field<const SERVER: bool>(
    name: &'static str,
    value: &str,
    label: impl Into<HtmlText>,
) -> Html {
    sample_actions::with_class(
        TextInput::new(name, label)
            .with_change(row_action::<SERVER>())
            .render(value.to_owned()),
        "explorer-detail-field",
    )
}

fn empty<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let search = search_field::<SERVER>(
        "empty-search",
        &state.empty_query,
        foundation_i18n::text!(ctx, "Find a project"),
    );
    let missing = !state.empty_query.trim().is_empty()
        && !"project brief.pdf".contains(&state.empty_query.to_lowercase());
    let matching = !missing && (state.empty_added || !state.empty_query.is_empty());
    let content = if missing {
        let label = foundation_i18n::text!(ctx, "No projects found");
        let notice = Empty::new("empty-search-notice", label.clone()).render();
        let clear = control::<SERVER>(
            "Empty",
            "clear-search",
            foundation_i18n::text!(ctx, "Clear search"),
        );
        foundation_ui_runtime::html! { <Stack>{notice}<Text id="empty-search-status">{label}</Text>{clear}</Stack> }
    } else if matching {
        foundation_ui_runtime::html! { <Text id="empty-current-file">{"Project brief.pdf"}</Text> }
    } else {
        let add = control::<SERVER>(
            "Empty",
            "add-file",
            foundation_i18n::text!(ctx, "Add sample file"),
        );
        let empty = Empty::new(
            "empty-message",
            foundation_i18n::text!(ctx, "No saved files"),
        )
        .render();
        foundation_ui_runtime::html! { <Stack>{empty}{add}</Stack> }
    };
    foundation_ui_runtime::html! { <Stack>{search}<Stack id="empty-results">{content}</Stack></Stack> }
}

fn list<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let search = search_field::<SERVER>(
        "list-search",
        &state.list_query,
        foundation_i18n::text!(ctx, "Find a list item"),
    );
    let first = state.list_row.map_or(1, |row| row.saturating_sub(2).max(1));
    let range = if state.list_query.is_empty() {
        first..=(first + 4).min(100)
    } else {
        1..=100
    };
    let mut list = List::new(
        "list-rows",
        range.map(|n| {
            (
                format!("list-item-{n}"),
                foundation_i18n::text!(ctx, "Item {n}", n = n),
            )
        }),
        row_action::<SERVER>(),
    );
    list.filter(&state.list_query);
    if let Some(n) = state.list_row {
        list.select(&format!("list-item-{n}"));
    }
    let rows = list.render();
    let summary = state.list_row.map_or_else(
        || foundation_i18n::text!(ctx, "No selected row"),
        |n| foundation_i18n::text!(ctx, "Selected: Item {n}", n = n),
    );
    let go = control::<SERVER>(
        "List",
        "go-to",
        foundation_i18n::text!(ctx, "Go to item 50"),
    );
    foundation_ui_runtime::html! {
        <Stack>{search}{go}<Stack id="list-results"><Text id="list-current">{summary}</Text>{rows}</Stack></Stack>
    }
}

fn pagination<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let page = Pagination::new(state.page, 50).expect("Keep an in-range page");
    let available = page.render_numbered(
        "pagination",
        PAGE_WINDOW,
        foundation_i18n::text!(ctx, "Previous page"),
        foundation_i18n::text!(ctx, "Next page"),
        row_action::<SERVER>(),
        true,
    );
    let unavailable = page.render_numbered(
        "pagination-locked",
        PAGE_WINDOW,
        foundation_i18n::text!(ctx, "Previous page"),
        foundation_i18n::text!(ctx, "Next page"),
        row_action::<SERVER>(),
        false,
    );
    let available = sample_actions::with_class(available, "explorer-wrapping-row");
    let unavailable = sample_actions::with_class(unavailable, "explorer-wrapping-row");
    let number = page.current() + 1;
    let summary = foundation_i18n::text!(ctx, "Page {number} of 50", number = number);
    foundation_ui_runtime::html! {
        <Stack><Text id="pagination-current">{summary}</Text>{available}{unavailable}</Stack>
    }
}

fn scrollbar<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let (placement, side) = if state.opposite_edges {
        (
            ScrollbarPlacement::TopLeft,
            foundation_i18n::text!(ctx, "Top and left"),
        )
    } else {
        (
            ScrollbarPlacement::BottomRight,
            foundation_i18n::text!(ctx, "Bottom and right"),
        )
    };
    let row_width = if state.wide { "540" } else { "230" };
    let rows = (1..=14).map(|n| {
        foundation_ui_runtime::html! {
            <Stack id={format!("scrollbar-row-{n}")} width={row_width} height="24">
                <Text>{foundation_i18n::text!(ctx, "File row {n}", n = n)}</Text>
            </Stack>
        }
    });
    let region = Scrollbar::new("scrollbar-rows", 14, 6)
        .with_axis(ScrollbarAxis::Both)
        .with_placement(placement)
        .render_rows(rows);
    let change = control::<SERVER>(
        "Scrollbar",
        "change-side",
        foundation_i18n::text!(ctx, "Move scrollbars"),
    );
    let wide = control::<SERVER>(
        "Scrollbar",
        "wide",
        foundation_i18n::text!(ctx, "Wide rows"),
    );
    foundation_ui_runtime::html! {
        <Stack>{wide}{change}<Text id="scrollbar-side">{side}</Text><Stack width="300" height="144">{region}</Stack></Stack>
    }
}

fn table<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let file = foundation_i18n::text!(ctx, "File");
    let access = foundation_i18n::text!(ctx, "Status");
    let table = Table::new(
        "table-sample-grid",
        file.clone(),
        [file.clone(), access.clone(), access.clone()],
    )
    .with_spanning_headers([
        TableHeader::new("table-header-file", file, NonZeroUsize::MIN),
        TableHeader::new("table-header-shared", access, NonZeroUsize::new(2).unwrap()),
    ])
    .expect("Cover three columns")
    .with_borders(state.bordered)
    .render([["Project brief.pdf", "Morgan Lee", "Can view"]]);
    let style = if state.bordered {
        foundation_i18n::text!(ctx, "Bordered")
    } else {
        foundation_i18n::text!(ctx, "Plain")
    };
    let change = control::<SERVER>(
        "Table",
        "change-style",
        foundation_i18n::text!(ctx, "Change table style"),
    );
    foundation_ui_runtime::html! { <Stack class="explorer-collection-rail explorer-detail-flow">{table}<Text id="table-style">{style}</Text>{change}</Stack> }
}

fn tree_icon(name: &'static str, folder: Option<bool>) -> Html {
    use DrawingCommand::{Line as L, Move as M};
    let mut commands = match folder {
        None => vec![
            M([0.22, 0.08]),
            L([0.58, 0.08]),
            L([0.8, 0.3]),
            L([0.8, 0.92]),
            L([0.22, 0.92]),
            L([0.22, 0.08]),
            M([0.58, 0.08]),
            L([0.58, 0.3]),
            L([0.8, 0.3]),
        ],
        Some(_) => vec![
            M([0.09, 0.82]),
            L([0.09, 0.18]),
            L([0.38, 0.18]),
            L([0.49, 0.29]),
            L([0.85, 0.29]),
            L([0.85, 0.47]),
        ],
    };
    match folder {
        Some(true) => commands.extend([
            M([0.09, 0.82]),
            L([0.22, 0.47]),
            L([0.95, 0.47]),
            L([0.82, 0.82]),
            L([0.09, 0.82]),
        ]),
        Some(false) => commands.extend([L([0.85, 0.82]), L([0.09, 0.82])]),
        None => {}
    }
    Icon::new(name, "")
        .render_inline(vec![DrawingMark {
            name: name.into(),
            color: 0x7286_a3ff,
            stroke_width: 0.06,
            commands,
        }])
        .expect("Use finite file icon geometry")
}

fn tree<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let roots = tree_roots(state, ctx);
    let entries = roots.iter().map(|&key| {
        let root = TreeEntry::new(key, tree_target(ctx, key, false));
        if key == "tree-select-documents" {
            let icon = if state.tree_open {
                "tree-folder-open"
            } else {
                "tree-folder-closed"
            };
            root.with_icon(tree_icon(icon, Some(state.tree_open)))
                .with_child(
                    TreeEntry::new("tree-select-brief", "Project brief.pdf")
                        .with_icon(tree_icon("tree-brief-icon", None)),
                )
        } else {
            root.with_icon(tree_icon("tree-notes-icon", None))
        }
    });
    let mut tree = Tree::new("tree-rows", entries, row_action::<SERVER>())
        .with_file_rows()
        .with_expansion_action(
            row_action::<SERVER>(),
            foundation_i18n::text!(ctx, "Open Documents"),
            foundation_i18n::text!(ctx, "Close Documents"),
        )
        .with_context_action(row_action::<SERVER>());
    if state.tree_open {
        tree.expand("tree-select-documents");
    }
    if let Some(row) = state.tree_selection.as_deref() {
        tree.select(row);
    }
    let rows = tree.render();
    let summary = tree.selected().map_or_else(
        || foundation_i18n::text!(ctx, "No selected file"),
        |row| foundation_i18n::text!(ctx, "Selected: {name}", name = tree_target(ctx, row, false)),
    );
    let instructions = foundation_i18n::text!(ctx, "Press Space to select. Press Enter to rename a selected item. Right-click for actions. The border shows keyboard focus.");
    let filter = search_field::<SERVER>(
        "tree-filter",
        &state.tree_filter,
        foundation_i18n::text!(ctx, "Filter root items"),
    );
    let choose = Button::new(
        "tree-select-item",
        foundation_i18n::text!(ctx, "Select Item"),
        row_action::<SERVER>(),
    )
    .with_value("choose:root");
    let choose = if SERVER {
        choose.with_action_state()
    } else {
        choose
    }
    .render(true);
    let open = control::<SERVER>(
        "Tree",
        "open-documents",
        foundation_i18n::text!(ctx, "Toggle Documents"),
    );
    let context = tree.selected().map(|row| {
        let path = tree_target(ctx, row, true);
        let index = tree
            .selected_index()
            .expect("A visible selection has a row index");
        let position = foundation_i18n::text!(ctx, "Selected Index: {index}", index = index);
        let actions = control::<SERVER>("Tree", "actions", foundation_i18n::text!(ctx, "Actions"));
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="12">
                <Text id="tree-index">{position}</Text>
                <Text id="tree-path" class="tree-file-secondary">{path}</Text>{actions}
            </Stack>
        }
    });
    let popup = state
        .tree_menu
        .target()
        .and_then(|row| tree_actions::<SERVER>(state, ctx, row));
    let count = foundation_i18n::text!(ctx, "Commands: {count}", count = state.tree_command_count);
    let result = tree_result(state, ctx);
    foundation_ui_runtime::html! {
        <Stack spacing="6">
            <Text id="tree-instructions">{instructions}</Text>
            <Stack axis="horizontal" spacing="8">{choose}{filter}{open}</Stack>
            <Stack id="tree-results" spacing="6">
                {rows}{context}{popup}<Text id="tree-current">{summary}</Text>
                <Text id="tree-action-count">{count}</Text>{result}
            </Stack>
        </Stack>
    }
}

fn tree_target(ctx: &Ctx, row: &str, path: bool) -> String {
    let folder = foundation_i18n::text!(ctx, "Documents");
    match row {
        "tree-select-notes" => "Notes.txt".to_owned(),
        "tree-select-brief" if path => format!("{folder}/Project brief.pdf"),
        "tree-select-brief" => "Project brief.pdf".to_owned(),
        _ => folder.to_string(),
    }
}

fn tree_actions<const SERVER: bool>(state: &State, ctx: &Ctx, row: &str) -> Option<Html> {
    let title = foundation_i18n::text!(
        ctx,
        "Actions for {target}",
        target = tree_target(ctx, row, false)
    );
    let item = |command, label| {
        let entry = MenuCommand::new(
            sample_actions::name("Tree", command),
            label,
            sample_actions::action::<SERVER, Samples>(),
            sample_actions::value("Tree", command),
        );
        if SERVER {
            entry.with_action_state()
        } else {
            entry
        }
    };
    let copy = foundation_i18n::text!(ctx, "Copy");
    let name = foundation_i18n::text!(ctx, "Name");
    let path = foundation_i18n::text!(ctx, "Path");
    let open = foundation_i18n::text!(ctx, "Open");
    let rename = foundation_i18n::text!(ctx, "Rename");
    let delete = foundation_i18n::text!(ctx, "Delete");
    let submenu = Menu::new(
        "tree-copy-menu",
        copy.clone(),
        sample_actions::button::<SERVER, Samples>("Tree", "copy", copy),
        vec![
            MenuEntry::Command(item("copy-name", name)),
            MenuEntry::Command(item("copy-path", path)),
        ],
    );
    let mut commands = Html::view_element(
        "Stack",
        vec![("class".into(), "menu-entries tree-file-commands".into())],
        false,
    );
    let rename = item("rename", rename).render();
    if row == "tree-select-documents" {
        commands
            .children
            .push(sample_actions::with_class(rename, FOCUS_ON_UPDATE_CLASS));
    } else {
        commands.children.push(sample_actions::with_class(
            item("open", open).render(),
            FOCUS_ON_UPDATE_CLASS,
        ));
        commands.children.push(rename);
    }
    let divider =
        Separator::new("tree-delete-divider", SeparatorAxis::Horizontal, false).render(None);
    commands.children.extend([
        submenu.render(matches!(state.tree_menu, TreeMenu::Copy(_))),
        sample_actions::with_class(divider, "tree-file-divider"),
        item("delete", delete).render(),
    ]);
    let mut close = Html::view_element(
        "CancelButton",
        vec![
            ("id".into(), "tree-close-menu".into()),
            (
                "value".into(),
                sample_actions::value("Tree", "close-menu").into(),
            ),
            (
                "ewe:on:tap".into(),
                sample_actions::action::<SERVER, Samples>().into(),
            ),
        ],
        SERVER,
    );
    let mut label = Html::new();
    label.text = Some(foundation_i18n::text!(ctx, "Close file menu").into());
    close.children.push(label);
    let mut popup = Popover::new("tree-file-menu", title.clone()).with_anchor(row.to_owned());
    popup.open();
    popup.render(foundation_ui_runtime::html! {
        <Stack width="260"><Text id="tree-menu-target">{title}</Text>{commands}{close}</Stack>
    })
}

fn virtual_list<const SERVER: bool>() -> VirtualList {
    VirtualList::new(VIRTUAL_REGION, ROW_LIMIT, row_action::<SERVER>())
        .with_viewport(ROW_HEIGHT, row_action::<SERVER>())
}

fn virtual_keys() -> Vec<String> {
    (1..=100).map(|n| format!("virtual-list-row-{n}")).collect()
}

fn virtual_sample<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let initial = virtual_list::<SERVER>();
    let list = state.virtual_list.as_ref().unwrap_or(&initial);
    let mut rows = list.render(&virtual_keys(), |key| {
        let number = key.trim_start_matches("virtual-list-row-");
        foundation_i18n::text!(ctx, "Row {number}", number = number).into()
    });
    for row in &mut rows.children {
        if let Some(id) = row
            .attributes
            .iter()
            .find(|(attr, _)| attr.name() == Some("id"))
            .map(|(_, value)| value.clone())
        {
            row.attributes.push(("value".into(), id));
        }
    }
    let summary = list.selected().map_or_else(
        || foundation_i18n::text!(ctx, "No selected row"),
        |key| {
            let number = key.trim_start_matches("virtual-list-row-");
            foundation_i18n::text!(ctx, "Selected: Row {number}", number = number)
        },
    );
    let action = row_action::<SERVER>();
    let restore = foundation_ui::components::Button::new(
        "virtual-list-restore",
        foundation_i18n::text!(ctx, "Return to row 50"),
        action.clone(),
    )
    .render(true);
    let next = foundation_ui::components::Button::new(
        "virtual-list-next",
        foundation_i18n::text!(ctx, "Select row 51"),
        action.clone(),
    )
    .render(true);
    let top = foundation_ui::components::Button::new(
        "virtual-list-top",
        foundation_i18n::text!(ctx, "Top"),
        action.clone(),
    )
    .render(true);
    let reset = foundation_ui::components::Button::new(
        "virtual-list-reset",
        foundation_i18n::text!(ctx, "Reset sample"),
        action,
    )
    .render(true);
    let viewport_height = (ROW_HEIGHT.get() as usize * ROW_LIMIT.get()).to_string();
    foundation_ui_runtime::html! {
        <Stack>{restore}{top}{next}{reset}<Text id="virtual-list-current">{summary}</Text>
            <Stack class="explorer-collection-rail" height={viewport_height}>{rows}</Stack>
        </Stack>
    }
}

fn render<const SERVER: bool>(
    document: &Document,
    ctx: &Ctx,
    _: MountSurface,
    _: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.collections;
    let content = match key {
        "DataTable" => data_table::<SERVER>(state, ctx),
        "Empty" => empty::<SERVER>(state, ctx),
        "List" => list::<SERVER>(state, ctx),
        "Pagination" => pagination::<SERVER>(state, ctx),
        "Scrollbar" => scrollbar::<SERVER>(state, ctx),
        "Table" => table::<SERVER>(state, ctx),
        "Tree" => tree::<SERVER>(state, ctx),
        "VirtualList" => return virtual_sample::<SERVER>(state, ctx),
        _ => unreachable!("Render a registered collection sample"),
    };
    let reset = control::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset sample"));
    foundation_ui_runtime::html! { <Stack spacing="8">{content}{reset}</Stack> }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "DataTable",
        |ctx| foundation_i18n::text!(ctx, "DataTable"),
        |ctx| foundation_i18n::text!(ctx, "Sort and load rows while keeping the selected file."),
        "collection-insert",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Empty",
        |ctx| foundation_i18n::text!(ctx, "Empty"),
        |ctx| foundation_i18n::text!(ctx, "Read an empty collection and add a sample file."),
        "collection-empty",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "List",
        |ctx| foundation_i18n::text!(ctx, "List"),
        |ctx| foundation_i18n::text!(ctx, "Go to a distant named list item."),
        "collection-long",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Pagination",
        |ctx| foundation_i18n::text!(ctx, "Pagination"),
        |ctx| foundation_i18n::text!(ctx, "Move between pages and compare enabled commands."),
        "collection-long",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Scrollbar",
        |ctx| foundation_i18n::text!(ctx, "Scrollbar"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Move horizontal and vertical scrollbars to the opposite edges."
            )
        },
        "collection-long",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Table",
        |ctx| foundation_i18n::text!(ctx, "Table"),
        |ctx| foundation_i18n::text!(ctx, "Keep shared headings when the border style changes."),
        "collection-insert",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Tree",
        |ctx| foundation_i18n::text!(ctx, "Tree"),
        |ctx| foundation_i18n::text!(ctx, "Open a folder and select a named file."),
        "collection-insert",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "VirtualList",
        |ctx| foundation_i18n::text!(ctx, "VirtualList"),
        |ctx| foundation_i18n::text!(ctx, "Return to a selected row in a bounded viewport."),
        "collection-long",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
];

fn collection_key(value: &str, owns: impl Fn(&'static str, &str) -> bool) -> &'static str {
    if owns("VirtualList", "virtual-list-restore")
        || owns("VirtualList", "virtual-list-top")
        || owns("VirtualList", "virtual-list-next")
        || owns("VirtualList", "virtual-list-reset")
        || owns("VirtualList", VIRTUAL_REGION)
        || (value.starts_with("virtual-list-row-") && owns("VirtualList", value))
    {
        "VirtualList"
    } else if value.starts_with("data-table-select-") && owns("DataTable", value) {
        "DataTable"
    } else if value.starts_with("list-item-") && owns("List", value) {
        "List"
    } else if match value.split_once(':').unwrap_or(("click", value)) {
        ("choose", "root") => owns("Tree", "tree-select-item"),
        ("expand" | "collapse", "tree-select-documents") => {
            owns("Tree", "tree-select-documents-expansion")
        }
        (
            operation,
            row @ ("tree-select-documents" | "tree-select-brief" | "tree-select-notes"),
        ) => match operation {
            "context" => owns("Tree", &format!("{row}-context")),
            "select" | "rename" | "click" => owns("Tree", row),
            _ => false,
        },
        _ => false,
    } {
        "Tree"
    } else {
        "Pagination"
    }
}

fn tree_result(state: &State, ctx: &Ctx) -> Option<Html> {
    state.tree_last.as_ref().map(|(choice, row)| {
        let target = tree_target(ctx, row, matches!(choice, TreeCommand::CopyPath));
        let message = match choice {
            TreeCommand::Open => foundation_i18n::text!(ctx, "Open: {target}", target = target),
            TreeCommand::Rename => foundation_i18n::text!(ctx, "Rename: {target}", target = target),
            TreeCommand::CopyName => {
                foundation_i18n::text!(ctx, "Copy Name: {target}", target = target)
            }
            TreeCommand::CopyPath => {
                foundation_i18n::text!(ctx, "Copy Path: {target}", target = target)
            }
            TreeCommand::Delete => foundation_i18n::text!(ctx, "Delete: {target}", target = target),
        };
        foundation_ui_runtime::html! { <Text id="tree-last-action">{message}</Text> }
    })
}

fn stock_command<const SERVER: bool>(
    ctx: &Context,
    document: &mut Document,
    operation: &str,
    command: &str,
    value: &str,
) -> ActionResult {
    let stocks = &mut document.panel_state.collections.stocks;
    if operation == "export" {
        if stocks.on("loading") || value != stocks.data.token() {
            return Err(input_error("Export the current stock table"));
        }
    } else if !stocks.change(operation, command) {
        return Err(input_error("Choose a valid stock action"));
    }
    Site::for_panel(document, "DataTable")?.replace::<SERVER>(ctx, document, "DataTable")
}
