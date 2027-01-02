//! Demonstrate named collection selection, bounded views, and row layout.

use std::num::{NonZeroU32, NonZeroUsize};

use crate::components::collections::{
    DataTable, Empty, List, Pagination, Scrollbar, ScrollbarAxis, ScrollbarPlacement, Table,
    TableHeader, VirtualList,
};
use crate::components::{Button, TextInput, menus::MenuCommand};
use crate::shared::rows::VirtualListViewport;
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        RenderPlatform,
        template_types::{Html, HtmlText},
        typed_action_reference,
    },
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::document::{Document, input_error, with_state};

use super::{
    Category, Panel, Site,
    sample_actions::{self, Family, Update},
};

const ROW_LIMIT: NonZeroUsize = NonZeroUsize::new(8).unwrap();
mod empty_gallery;
mod list_gallery;
mod pages;
mod scrollbar_gallery;
mod stock;
mod table_gallery;
mod tree;
mod virtual_list_gallery;

pub use list_gallery::ListSeed;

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
    stock_gallery: stock::Gallery,
    sorted: bool,
    loaded: bool,
    table_selection: Option<String>,
    table_view: Option<VirtualListViewport>,
    empty_added: bool,
    empty_query: String,
    list_row: Option<usize>,
    list_query: String,
    pages: pages::Pages,
    opposite_edges: bool,
    wide: bool,
    bordered: bool,
    empty_gallery: empty_gallery::Gallery,
    list_gallery: Option<list_gallery::Gallery>,
    scrollbar_gallery: scrollbar_gallery::Gallery,
    virtual_list_gallery: virtual_list_gallery::Gallery,
    table_gallery: table_gallery::Gallery,
    tree: tree::State,
    virtual_list: Option<VirtualList>,
}

impl super::State {
    pub(crate) fn dismiss_tree_menu(&mut self) {
        self.collections.tree.dismiss_menu();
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
                state.stock_gallery = stock::Gallery::default();
                state.sorted = false;
                state.loaded = false;
                state.table_selection = None;
                state.table_view = None;
            }
            ("Empty", "add-file") => {
                state.empty_added = true;
                state.empty_gallery.apply_legacy("add-file");
            }
            ("Empty", "clear-search") => {
                state.empty_query.clear();
                state.empty_gallery.apply("clear-search")?;
            }
            ("Empty", "reset") => {
                state.empty_added = false;
                state.empty_query.clear();
                state.empty_gallery.apply_legacy("reset");
            }
            ("List", "go-to") => {
                state.list_row = Some(50);
                state.list_query.clear();
                let gallery = state
                    .list_gallery
                    .get_or_insert_with(list_gallery::Gallery::default);
                gallery.apply_legacy("go-to");
            }
            ("List", "reset") => {
                state.list_row = None;
                state.list_query.clear();
                state.list_gallery = None;
            }
            ("Pagination", "reset") => state.pages = pages::Pages::default(),
            ("Scrollbar", "change-side") => {
                state.opposite_edges = !state.opposite_edges;
                state
                    .scrollbar_gallery
                    .apply::<false>("legacy-change-side")?;
            }
            ("Scrollbar", "wide") => state.wide = !state.wide,
            ("Scrollbar", "reset") => {
                state.opposite_edges = false;
                state.wide = false;
                state.scrollbar_gallery.apply::<false>("reset")?;
            }
            ("Table", "change-style") => {
                state.bordered = !state.bordered;
                state.table_gallery.change("change-style")?;
            }
            ("Table", "reset") => {
                state.bordered = false;
                state.table_gallery.change("reset")?;
            }
            ("Table", command) => return state.table_gallery.change(command),
            ("Tree", command) => state.tree.handle_sample_command(command)?,
            _ => return Err(input_error("Choose a named collection command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Samples>(actions)?;
    empty_gallery::register::<SERVER>(actions)?;
    list_gallery::register::<SERVER>(actions)?;
    scrollbar_gallery::register::<SERVER>(actions)?;
    virtual_list_gallery::register::<SERVER>(actions)?;
    stock::register::<SERVER>(actions)?;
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
    let results = if key == "Empty" {
        value.clone_into(&mut state.empty_query);
        "empty-results"
    } else {
        value.clone_into(&mut state.list_query);
        state.list_row = None;
        "list-results"
    };
    crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
        ctx, document, key, site, results,
    )
}

fn update_virtual_rows<const SERVER: bool>(
    state: &mut State,
    source: &str,
    event: &str,
    value: &str,
) -> Result<bool, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>> {
    if source == "virtual-list-reset" && matches!(event, "tap" | "click") {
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
        } else if matches!(event, "tap" | "click") && source == "virtual-list-top" {
            list.reveal(&keys, "virtual-list-row-1");
        } else if matches!(event, "tap" | "click") {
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
        if matches!(event.event_name.as_str(), "tap" | "click") {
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
            let key = [("Empty", "empty-search"), ("List", "list-search")]
                .into_iter()
                .find_map(|(key, name)| owns(key, name).then_some(key))
                .ok_or_else(|| input_error("Search a named collection"))?;
            return update_collection_search::<SERVER>(ctx, document, key, value);
        }
        let key = collection_key(value, owns);
        let site = Site::for_panel(document, key)?;
        if key == "Pagination" {
            let mobile = crate::stories::explorer::document::is_mobile_context(ctx);
            if !matches!(event.event_name.as_str(), "tap" | "click")
                || !owns(key, value)
                || !document.panel_state.collections.pages.change(value, mobile)
            {
                return Err(input_error("Activate a mounted page command"));
            }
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
            if matches!(event.event_name.as_str(), "tap" | "click") {
                let state = &mut document.panel_state.collections;
                match source {
                    "virtual-list-restore" => {
                        let _ = state.virtual_list_gallery.apply::<SERVER>("legacy-restore");
                    }
                    "virtual-list-next" => {
                        let _ = state.virtual_list_gallery.apply::<SERVER>("legacy-next");
                    }
                    "virtual-list-reset" => {
                        let _ = state.virtual_list_gallery.apply::<SERVER>("reset");
                    }
                    _ => {}
                }
            }
            if !update_virtual_rows::<SERVER>(
                &mut document.panel_state.collections,
                source,
                &event.event_name,
                value,
            )? {
                return Ok(());
            }
        } else {
            if !matches!(event.event_name.as_str(), "tap" | "click") {
                return Err(input_error("Choose a named row"));
            }
            let state = &mut document.panel_state.collections;
            if key == "Tree" {
                state.tree.change(ctx.inner(), value)?;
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
    let restore = crate::components::Button::new(
        "virtual-list-restore",
        foundation_i18n::text!(ctx, "Return to row 50"),
        action.clone(),
    )
    .render(true);
    let next = crate::components::Button::new(
        "virtual-list-next",
        foundation_i18n::text!(ctx, "Select row 51"),
        action.clone(),
    )
    .render(true);
    let top = crate::components::Button::new(
        "virtual-list-top",
        foundation_i18n::text!(ctx, "Top"),
        action.clone(),
    )
    .render(true);
    let reset = crate::components::Button::new(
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
    _surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.collections;
    let gallery = matches!(site, Site::Detail);
    let content = match key {
        "DataTable" if gallery => return state.stock_gallery.render::<SERVER>(ctx, state),
        "DataTable" => data_table::<SERVER>(state, ctx),
        "Empty" if gallery => return state.empty_gallery.render::<SERVER>(ctx),
        "Empty" => empty::<SERVER>(state, ctx),
        "List" if gallery => {
            let default_list = state.list_gallery.is_none().then(|| {
                list_gallery::Gallery::from_seed(ctx.get::<list_gallery::ListSeed>().as_deref())
            });
            let list = state
                .list_gallery
                .as_ref()
                .or(default_list.as_ref())
                .expect("List gallery is initialized");
            return list.render::<SERVER>(ctx);
        }
        "List" => list::<SERVER>(state, ctx),
        "Pagination" if gallery => {
            return state
                .pages
                .render::<SERVER>(crate::stories::explorer::document::is_mobile_platform(ctx));
        }
        "Pagination" => state
            .pages
            .render::<SERVER>(crate::stories::explorer::document::is_mobile_platform(ctx)),
        "Scrollbar" if gallery => return state.scrollbar_gallery.render::<SERVER>(ctx),
        "Scrollbar" => scrollbar::<SERVER>(state, ctx),
        "Table" if gallery => return state.table_gallery.render::<SERVER>(ctx),
        "Table" => table::<SERVER>(state, ctx),
        "Tree" => return state.tree.render::<SERVER>(ctx),
        "VirtualList" if gallery => return state.virtual_list_gallery.render::<SERVER>(ctx),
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
        "",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Empty",
        |ctx| foundation_i18n::text!(ctx, "Empty"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Compose empty states with icons, avatars, actions, and custom content."
            )
        },
        "collection-empty",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "List",
        |ctx| foundation_i18n::text!(ctx, "List"),
        |ctx| foundation_i18n::text!(ctx, "A list displays a series of items."),
        "collection-long",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Pagination",
        |ctx| foundation_i18n::text!(ctx, "Pagination"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Pagination with page navigation, next and previous links."
            )
        },
        "",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Scrollbar",
        |ctx| foundation_i18n::text!(ctx, "Scrollbar"),
        |ctx| foundation_i18n::text!(ctx, "Add scrollbar to a scrollable element."),
        "",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Table",
        |ctx| foundation_i18n::text!(ctx, "Table"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A basic table component for directly rendering tabular data."
            )
        },
        "",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Tree",
        |ctx| foundation_i18n::text!(ctx, "Tree"),
        |ctx| foundation_i18n::text!(ctx, "Open a folder and select a named file."),
        "",
        Category::Collections,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "VirtualList",
        |ctx| foundation_i18n::text!(ctx, "VirtualList"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Add vertical or horizontal, or both scrollbars to a container, and use `virtual_list` to render a large number of items."
            )
        },
        "",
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
        ("expand" | "collapse", row) if tree::is_folder(row) => {
            owns("Tree", &format!("{row}-expansion"))
        }
        (operation, row) if tree::is_known_row(row) => match operation {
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
