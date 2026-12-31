//! Verify `Table`, `DataTable`, `DataTableGrid`, and Explorer `Table` flows.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_ui::components::{
    collections::{
        data_table::{
            DataTableCellContent, DataTableColumnFixed, DataTableColumnSort, DataTableColumnSpec,
            DataTableGrid, DataTableGroupCell, DataTableSize,
        },
        DataTable, DataTableSelection, DataTableSortDirection, DataTableState, DataTableWindow,
        Table, TableCell, TableHeader, TableRow, VirtualListViewport,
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

fn find_by_class<'a>(node: &'a Html, expected: &str) -> Option<&'a Html> {
    if has_class(node, expected) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_class(child, expected))
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn text_by_id(root: &Html, id: &str) -> String {
    let node = find_by_id(root, id).unwrap_or_else(|| panic!("Missing node with id {id:?}"));
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn span(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).expect("Span must be non-zero")
}

fn cell_text(label: &str) -> Html {
    let mut text = Html::new();
    text.text = Some(label.to_owned().into());
    let mut node = Html::view_element("Text", vec![], false);
    node.children.push(text);
    node
}

#[test]
fn static_table_renders_headers_rows_spanning_headers_borders_and_empty_state() {
    let plain = Table::new(
        "plain-table",
        "Plain invoices",
        ["Invoice", "Status", "Amount"],
    )
    .render([
        ["INV001", "Paid", "$250.00"],
        ["INV002", "Pending", "$150.00"],
    ]);

    assert_eq!(plain.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&plain, "id"), Some("plain-table"));
    assert_eq!(attr(&plain, "a11y_label"), Some("Plain invoices"));
    assert!(has_class(&plain, "static-table"));
    assert!(!has_class(&plain, "static-table-bordered"));
    assert_eq!(plain.children.len(), 3);

    let header = &plain.children[0];
    assert!(has_class(header, "static-table-row"));
    assert_eq!(header.children.len(), 3);
    assert!(has_class(&header.children[0], "static-table-header"));
    assert!(has_class(&header.children[0], "table-column-0"));
    assert!(has_class(&header.children[0], "table-span-1"));

    let row1 = &plain.children[1];
    assert!(has_class(&row1.children[0], "static-table-cell"));
    assert!(has_class(&row1.children[2], "table-column-2"));
    assert_eq!(text_by_id(&plain, "plain-table").contains("INV001"), true);

    let bordered = Table::new(
        "bordered-table",
        "Bordered invoices",
        ["Invoice", "Method", "Amount", "Date"],
    )
    .with_borders(true)
    .render([["INV001", "Credit Card", "$250.00", "2024-01-15"]]);
    assert!(has_class(&bordered, "static-table"));
    assert!(has_class(&bordered, "static-table-bordered"));
    assert_eq!(
        attr(&bordered.children[0].children[0], "width"),
        Some("25%")
    );

    // Empty row iterator emits header row only without body rows.
    let empty_rows: [[&str; 3]; 0] = [];
    let empty = Table::new("empty-static", "No rows", ["A", "B", "C"]).render(empty_rows);
    assert_eq!(empty.children.len(), 1);
    assert!(has_class(&empty.children[0], "static-table-row"));

    // Spanning headers must cover all columns and use non-empty identifiers.
    let invalid_span = Table::new("bad", "Bad", ["A", "B", "C"])
        .with_spanning_headers([TableHeader::new("only-two", "Only two", span(2))]);
    assert!(invalid_span.is_none());

    let empty_name = Table::new("bad-name", "Bad", ["A", "B"])
        .with_spanning_headers([TableHeader::new("", "Blank", span(2))]);
    assert!(empty_name.is_none());

    let spanned = Table::new(
        "spanned-table",
        "Spanned",
        ["Invoice", "Status", "Method", "Amount"],
    )
    .with_spanning_headers([
        TableHeader::new("head-invoice", "Invoice", span(1)),
        TableHeader::new("head-status", "Status", span(2)),
        TableHeader::new("head-amount", "Amount", span(1)),
    ])
    .expect("Valid span sum")
    .render([["INV001", "Paid", "Card", "$250.00"]]);

    let shared = find_by_id(&spanned, "head-status").expect("Spanning header present");
    assert!(has_class(shared, "table-span-2"));
    assert!(has_class(shared, "table-column-1"));
    assert_eq!(attr(shared, "width"), Some("50%"));
}

#[test]
fn grouped_table_renders_custom_cells_stripes_totals_and_empty_or_invalid_rows() {
    let table = Table::new(
        "grouped-invoices",
        "Recent invoices",
        ["Invoice", "Status", "Method", "Amount", "Date"],
    )
    .with_spanning_headers([
        TableHeader::new("g-head-invoice", "Invoice", span(1)),
        TableHeader::new("g-head-status", "Status", span(2)),
        TableHeader::new("g-head-amount", "Amount", span(1)),
        TableHeader::new("g-head-date", "Date", span(1)),
    ])
    .expect("Span covers five columns")
    .with_borders(true);

    let badge = Html::view_element("Stack", vec![("id".into(), "status-badge".into())], false);
    let striped_row = TableRow::new(
        "g-row-1",
        [
            TableCell::new("g-row-1-inv", "INV001"),
            TableCell::content("g-row-1-status", badge),
            TableCell::new("g-row-1-method", "Credit Card"),
            TableCell::new("g-row-1-amount", "$250.00"),
            TableCell::new("g-row-1-date", "2024-01-15"),
        ],
    )
    .with_utility_classes("stripe-even hover-group");

    let total_row = TableRow::new(
        "g-total",
        [
            TableCell::new("g-total-label", "Total")
                .with_span(span(3))
                .with_cell_style("total-label-col"),
            TableCell::new("g-total-amount", "$250.00")
                .with_span(span(2))
                .with_cell_style("total-amount-col"),
        ],
    )
    .with_utility_classes("total-row");

    let rendered = table
        .render_grouped(
            "g-header",
            "header-row",
            ["col-inv", "col-st", "col-m", "col-amt", "col-dt"],
            [striped_row, total_row],
        )
        .expect("Valid grouped table");

    assert!(has_class(&rendered, "static-table"));
    assert!(has_class(&rendered, "grouped-table"));
    assert!(has_class(&rendered, "grouped-table-bordered"));
    assert_eq!(rendered.children.len(), 3);

    let row_node = find_by_id(&rendered, "g-row-1").expect("Body row present");
    assert!(has_class(row_node, "stripe-even"));
    assert!(has_class(row_node, "hover-group"));
    assert!(find_by_id(row_node, "status-badge").is_some());

    let total_label = find_by_id(&rendered, "g-total-label").expect("Total label present");
    assert!(has_class(total_label, "table-span-3"));
    assert!(has_class(total_label, "grouped-span-3"));
    assert!(has_class(total_label, "total-label-col"));

    let total_amount = find_by_id(&rendered, "g-total-amount").expect("Total amount present");
    assert!(has_class(total_amount, "table-span-2"));
    assert!(has_class(total_amount, "table-column-3"));
    assert!(has_class(total_amount, "total-amount-col"));

    // Empty row list renders header only.
    let empty = table
        .render_grouped("g-empty-head", "", [""; 5], std::iter::empty::<TableRow>())
        .expect("Empty grouped rows still render header");
    assert_eq!(empty.children.len(), 1);

    // Empty row identifier or column mismatch fails cleanly.
    let nameless = TableRow::new("", [TableCell::new("c", "x").with_span(span(5))]);
    assert!(table.render_grouped("h", "", [""; 5], [nameless]).is_none());

    let incomplete = TableRow::new("bad", [TableCell::new("c", "x").with_span(span(4))]);
    assert!(table
        .render_grouped("h", "", [""; 5], [incomplete])
        .is_none());
}

#[test]
fn data_table_and_state_support_sorting_row_selection_stripes_and_paging() {
    let mut table = DataTable::new(
        "dt-list",
        [("r2", "Zeta"), ("r1", "Alpha"), ("r3", "Beta")],
        "host:select_row",
    )
    .with_sort_header(Button::new("dt-sort-btn", "Name", "host:sort_name"))
    .with_viewport(
        "dt-viewport",
        NonZeroUsize::new(2).unwrap(),
        NonZeroU32::new(32).unwrap(),
        "host:scroll",
    );

    assert!(table.select("r1"));
    assert!(!table.select("r1"));
    assert!(!table.select("missing"));

    table.sort_by_label();
    let added = table.append([("r4", "Aaron"), ("r1", "Duplicate")]);
    assert_eq!(added, 1);

    let html = table.render();
    assert!(has_class(&html, "data-table"));
    assert!(has_class(&html, "data-table-viewport"));
    let sort_btn = find_by_id(&html, "dt-sort-btn").expect("Sort header rendered");
    assert!(has_class(sort_btn, "data-table-header"));
    assert!(has_class(sort_btn, "data-table-sort-ascending"));

    // Selection persists on r1 even after sorting moved Aaron before Alpha.
    let r1 = find_by_id(&html, "r1").expect("Selected row present");
    assert_eq!(attr(r1, "checked"), Some("true"));

    // Viewport loading lifecycle.
    let end_range = VirtualListViewport::new(2, 4).expect("Valid viewport range");
    assert!(table.update_viewport(end_range));
    assert!(!table.update_viewport(end_range));
    table.retry_loading();
    assert!(table.update_viewport(end_range));
    table.finish_loading();
    assert!(!table.update_viewport(end_range));

    // Striped window row helper.
    let striped_win = DataTableWindow::row(
        "win-row-1".to_owned(),
        [Html::view_element("Text", vec![], false)],
        true,
    );
    assert!(has_class(&striped_win, "static-table-row"));
    assert!(has_class(&striped_win, "data-table-stripe"));

    // DataTableState sorting, selection, pinning, and column paging.
    let mut state = DataTableState::new()
        .with_first_column(0)
        .with_visible_column_count(2)
        .with_pinned_column(0)
        .with_flags(["striped", "bordered"]);
    assert!(state.has_flag("striped"));
    assert!(!state.toggle_flag("striped"));
    assert_eq!(state.toggle_sort(1), DataTableSortDirection::Ascending);
    assert_eq!(state.toggle_sort(1), DataTableSortDirection::Descending);
    assert_eq!(state.toggle_sort(2), DataTableSortDirection::Ascending);
    assert!(state.select_row(2));
    assert_eq!(state.selection(), DataTableSelection::Row(2));
    assert!(state.select_column(1));
    assert_eq!(state.selection(), DataTableSelection::Column(1));
    assert!(state.select_cell(1, 2));
    assert_eq!(state.selection(), DataTableSelection::Cell(1, 2));
    state.clamp_selection(1, 2);
    assert_eq!(state.selection(), DataTableSelection::None);
    assert_eq!(state.step_row(0, true, 5, false, |idx| idx + 10), Some(11));
    assert_eq!(state.selection(), DataTableSelection::Row(11));
    assert!(state.clear_selection());
}

#[test]
fn data_table_grid_renders_sticky_header_sort_selection_stripes_borders_and_empty_state() {
    let columns = [
        DataTableColumnSpec::new("id", "ID")
            .fixed(DataTableColumnFixed::Left)
            .with_sort(DataTableColumnSort::Ascending),
        DataTableColumnSpec::new("name", "Name")
            .sortable()
            .with_sort(DataTableColumnSort::Descending),
        DataTableColumnSpec::new("role", "Role").fixed(DataTableColumnFixed::Right),
    ];
    let groups = vec![vec![
        DataTableGroupCell::new("Identity", 2),
        DataTableGroupCell::new("Access", 1),
    ]];

    let rendered = DataTableGrid::new("grid-full", &columns, 3, "server:grid_act")
        .with_group_headers(&groups)
        .with_size(DataTableSize::Small)
        .with_striped(true)
        .with_bordered(true)
        .with_fixed_columns(true)
        .with_sortable(true)
        .with_selection_modes(true, true, true)
        .with_selection(DataTableSelection::Row(1))
        .with_action_state()
        .render(|row_ix, col_ix| {
            DataTableCellContent::new(cell_text(&format!("r{row_ix}-c{col_ix}")))
                .with_cell_class("custom-cell")
        });

    assert!(has_class(&rendered, "kit-dt-frame"));
    assert!(has_class(&rendered, "kit-dt-frame-bordered"));

    // Sticky header sits as a separate sibling before the virtualized scrollable body.
    assert_eq!(rendered.children.len(), 2);
    let header = find_by_id(&rendered, "grid-full-header").expect("Sticky header rendered");
    assert!(has_class(header, "kit-dt-header"));
    assert!(find_by_id(&rendered, "grid-full-viewport").is_some());

    // Sort buttons reflect configured column sort state.
    let sort_col_0 = find_by_id(&rendered, "grid-full-sort-0").expect("Sort button 0");
    assert_eq!(attr(sort_col_0, "value"), Some("sort:0"));
    assert_eq!(sort_col_0.parts.len(), 1);

    // Row 1 is selected and striped; Row 0 is unselected and unstriped.
    let row0 = find_by_id(&rendered, "grid-full-row-0").expect("Row 0 rendered");
    assert!(!has_class(row0, "kit-dt-row-striped"));
    assert!(!has_class(row0, "kit-dt-selected"));

    let row1 = find_by_id(&rendered, "grid-full-row-1").expect("Row 1 rendered");
    assert!(has_class(row1, "kit-dt-row-striped"));
    assert!(has_class(row1, "kit-dt-selected"));

    // Cell selection highlights cell (2, 1) on the rendered cell wrapper.
    let cell_selected = DataTableGrid::new("grid-cell", &columns, 3, "server:grid_act")
        .with_selection_modes(false, false, true)
        .with_selection(DataTableSelection::Cell(2, 1))
        .render(|r, c| DataTableCellContent::new(cell_text(&format!("{r}:{c}"))));
    assert!(find_by_id(&cell_selected, "grid-cell-cell-2-1").is_some());
    let selected_wrap = find_by_class(&cell_selected, "kit-dt-cell-selected")
        .expect("Selected cell wrapper present");
    assert_eq!(
        selected_wrap
            .children
            .first()
            .and_then(|c| c.children.first())
            .and_then(|c| c.text.as_deref()),
        Some("2:1")
    );

    // Empty state replaces viewport with empty container while keeping sticky header.
    let empty_grid = DataTableGrid::new("grid-empty", &columns, 0, "server:grid_act")
        .render(|_, _| DataTableCellContent::new(cell_text("unused")));
    assert!(find_by_id(&empty_grid, "grid-empty-header").is_some());
    assert!(find_by_id(&empty_grid, "grid-empty-empty").is_some());
    assert!(find_by_id(&empty_grid, "grid-empty-empty-icon").is_some());
    assert!(find_by_id(&empty_grid, "grid-empty-viewport").is_none());

    // Loading state renders skeleton rows while keeping sticky header.
    let loading_grid = DataTableGrid::new("grid-loading", &columns, 3, "server:grid_act")
        .with_loading(true)
        .render(|_, _| DataTableCellContent::new(cell_text("unused")));
    assert!(find_by_id(&loading_grid, "grid-loading-header").is_some());
    assert!(find_by_id(&loading_grid, "grid-loading-skeleton-0-0").is_some());
    assert!(find_by_id(&loading_grid, "grid-loading-viewport").is_none());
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
        #[allow(dead_code)]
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
            harness.tap("gallery-side-Table");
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

        fn has_class(&self, id: &str, class: &str) -> bool {
            self.prop(id, PropId::UTILITY_CLASSES)
                .is_some_and(|classes| classes.split_whitespace().any(|token| token == class))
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
                        match &v.value {
                            PropValueT::Text(text) => {
                                if let Some(text) = &text.v {
                                    node.props.insert(v.prop, text.clone());
                                }
                            }
                            PropValueT::Bool(flag) => {
                                node.props.insert(v.prop, flag.v.to_string());
                            }
                            _ => {}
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
    fn explorer_table_covers_default_bordered_sizes_and_actions_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            assert_eq!(app.text("panel-title"), Some("Table"));
            assert_eq!(
                app.text("panel-description"),
                Some("A basic table component for directly rendering tabular data.")
            );
            assert_eq!(app.text("table-size"), Some("Size: Medium"));
            assert_eq!(app.text("table-default-heading"), Some("Default"));
            assert_eq!(app.text("table-bordered-heading"), Some("Bordered"));
            assert!(app.has("table-default-section"));
            assert!(app.has("table-default-frame"));
            assert!(app.has("table-sample-grid"));
            assert!(app.has("table-bordered-section"));
            assert!(app.has("table-bordered-frame"));
            assert!(app.has("table-bordered-inner"));
            assert!(app.has("table-bordered-grid"));

            // Grouped headers and 7 invoice rows + total + caption.
            assert_eq!(app.text("table-default-header-invoice"), Some("Invoice"));
            assert_eq!(app.text("table-header-shared"), Some("Status"));
            assert!(app.has_class("table-header-shared", "table-span-2"));
            assert_eq!(app.text("table-default-header-amount"), Some("Amount"));
            assert_eq!(app.text("table-default-header-date"), Some("Date"));
            assert_eq!(
                app.text("table-default-row-4-method"),
                Some("Credit Card\nMaster Card / Visa")
            );
            assert_eq!(app.text("table-default-row-1-tag"), Some("Paid"));
            assert_eq!(app.text("table-default-row-2-tag"), Some("Pending"));
            assert_eq!(app.text("table-default-row-3-tag"), Some("Unpaid"));
            assert_eq!(app.text("table-default-total-label"), Some("Total"));
            assert_eq!(app.text("table-default-total-amount"), Some("$2,250.00"));
            assert_eq!(
                app.text("table-default-caption"),
                Some("A list of your recent invoices.")
            );

            // Bordered table keeps 4 columns, 6 striped rows, and omits row 7 and status tags.
            assert_eq!(app.text("table-bordered-header-0"), Some("Invoice"));
            assert_eq!(app.text("table-bordered-header-1"), Some("Method"));
            assert_eq!(app.text("table-bordered-header-2"), Some("Amount"));
            assert_eq!(app.text("table-bordered-header-3"), Some("Date"));
            assert!(app.has_class("table-bordered-grid", "grouped-table-bordered"));
            assert!(app.has_class("table-bordered-row-1", "color-fill-ffffffFF-171717FF"));
            assert!(app.has_class("table-bordered-row-2", "color-fill-fafafaFF-202020FF"));
            assert!(app.has("table-bordered-row-6-invoice"));
            assert!(!app.has("table-bordered-row-7-invoice"));
            assert!(!app.has("table-bordered-row-1-tag"));

            // Medium applies scale classes; switching sizes updates padding classes.
            assert!(app.has_class("table-default-row-1", "table-row-medium"));
            assert!(app.has_class("table-default-header", "table-header-medium"));
            assert!(app.has_class("table-default-row-1-invoice", "description-pad-medium"));

            app.tap("table-size");
            assert!(app.has("table-size-menu"));
            app.tap("table-size-xsmall");
            assert!(!app.has("table-size-menu"));
            assert_eq!(app.text("table-size"), Some("Size: XSmall"));
            assert!(!app.has_class("table-default-row-1", "table-row-medium"));
            assert!(app.has_class("table-default-row-1-invoice", "accordion-tool-open"));

            app.tap("table-size");
            app.tap("table-size-small");
            assert_eq!(app.text("table-size"), Some("Size: Small"));
            assert!(app.has_class("table-default-row-1-invoice", "description-pad-small"));

            app.tap("table-size");
            app.tap("table-size-large");
            assert_eq!(app.text("table-size"), Some("Size: Large"));
            assert!(app.has_class("table-default-row-1-invoice", "accordion-header-Medium"));

            // Hidden workflow controls toggle and reset internal state cleanly.
            assert_eq!(app.text("table-style"), Some("Plain"));
            app.tap("table-change-style");
            assert_eq!(app.text("table-style"), Some("Bordered"));
            app.tap("table-reset");
            assert_eq!(app.text("table-style"), Some("Plain"));
            assert_eq!(app.text("table-size"), Some("Size: Medium"));
        }
    }
}
