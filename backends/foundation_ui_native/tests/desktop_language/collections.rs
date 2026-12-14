//! Check public desktop collection keys, order, and bounded view behavior.

use std::num::NonZeroUsize;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::collections::{
    DataTable, List, Scrollbar, Table, Tree, TreeEntry, VirtualList,
};
use foundation_ui_runtime::html;
use foundation_ui_wire::NodeKind;

use super::{content::mount, dialog::find};

const ACTION: &str = "host:desktop_content_reset";

// WHY: Sorting and loading must keep the chosen row by its stable key.
// WHAT: Sort the rows, append the next batch once, and decode the selected row.
#[valtron_test]
async fn data_table_keeps_selection_across_sort_and_load() {
    let mut table = DataTable::new("projects", [("z", "Zulu"), ("a", "Alpha")], ACTION);
    assert!(table.select("z"));
    table.sort_by_label();
    assert_eq!(table.append([("z", "Duplicate"), ("b", "Bravo")]), 1);
    table.sort_by_label();
    let rendered = table.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let table = find(view.root(), "projects").unwrap();
    assert_eq!(
        table
            .children()
            .iter()
            .map(|row| row.name().unwrap())
            .collect::<Vec<_>>(),
        ["a", "b", "z"]
    );
    assert_eq!(find(table, "z").unwrap().tab_selected(), Some(true));
    assert_eq!(find(table, "a").unwrap().tab_selected(), Some(false));
}

// WHY: A search result must preserve row identity without exposing hidden selections.
// WHAT: Reveal one named item, then hide all items with an unmatched query.
#[valtron_test]
async fn list_filters_results_without_reassigning_row_keys() {
    let mut list = List::new(
        "projects-list",
        [("alfa", "Alfa"), ("beta", "Beta")],
        ACTION,
    );
    assert!(list.select("beta"));
    list.filter("Bet");
    let rendered = list.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let list_view = find(view.root(), "projects-list").unwrap();
    assert_eq!(list_view.children().len(), 1);
    assert_eq!(find(list_view, "beta").unwrap().tab_selected(), Some(true));
    list.filter("missing");
    assert!(!list.select("beta"));
    let rendered = list.render();
    let (_, empty, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert!(find(empty.root(), "projects-list")
        .unwrap()
        .children()
        .is_empty());
}

// WHY: A scroll position must stay within its readable viewport range.
// WHAT: Use the named scroll region, move to its end, and then return to the start.
#[valtron_test]
async fn scrollbar_clamps_the_desktop_viewport_position() {
    let mut scrollbar = Scrollbar::new("activities", 20, 5);
    assert!(scrollbar.move_to(99));
    assert_eq!(scrollbar.visible(), 15..20);
    assert!(!scrollbar.move_to(50));
    assert!(scrollbar.move_to(0));
    assert_eq!(scrollbar.visible(), 0..5);
    let rendered = scrollbar.render(html! { <Text id="activity-one">Activity 1</Text> });
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert_eq!(
        find(view.root(), "activities").unwrap().kind(),
        NodeKind::SCROLL
    );
    assert_eq!(
        find(view.root(), "activity-one").unwrap().text(),
        Some("Activity 1")
    );
}

// WHY: A static table must keep each cell under the correct header.
// WHAT: Decode the header order, row values and the independent caption.
#[valtron_test]
async fn table_keeps_columns_in_header_order() {
    let table = Table::new("invoice", "Open invoices", ["Project", "Status", "Amount"]);
    let rendered = table.render([["Harbor", "Paid", "£30"], ["Depot", "Open", "£25"]]);
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let table = find(view.root(), "invoice").unwrap();
    assert_eq!(table.label(), Some("Open invoices"));
    let [header, first, second] = table.children() else {
        panic!("Headers and two rows")
    };
    let texts = |node: &foundation_ui_native::desktop::DesktopNode| {
        node.children()
            .iter()
            .map(|cell| cell.text().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(header), ["Project", "Status", "Amount"]);
    assert_eq!(texts(first), ["Harbor", "Paid", "£30"]);
    assert_eq!(texts(second), ["Depot", "Open", "£25"]);
}

// WHY: An expanded folder exposes its named child without changing its identity.
// WHAT: Expand the parent, select the child, and keep selection while it is hidden.
#[valtron_test]
async fn tree_keeps_child_identity_when_a_folder_closes() {
    let folder = TreeEntry::new("folder", "Projects").with_child(TreeEntry::new("brief", "Brief"));
    let mut tree = Tree::new("files", [folder], ACTION);
    assert!(!tree.select("brief"));
    assert!(tree.expand("folder"));
    assert!(tree.select("brief"));
    let rendered = tree.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert_eq!(
        find(view.root(), "brief").unwrap().tab_selected(),
        Some(true)
    );
    assert!(tree.collapse("folder"));
    assert_eq!(tree.selected(), Some("brief"));
    let rendered = tree.render();
    let (_, collapsed, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert!(find(collapsed.root(), "brief").is_none());
}

// WHY: Moving through a long list must render bounded rows and retain selection.
// WHAT: Reveal a distant key and preserve selection when returning to its page.
#[valtron_test]
async fn virtual_list_renders_only_the_current_window_and_keeps_the_key() {
    let mut list = VirtualList::new("people", NonZeroUsize::new(3).unwrap(), ACTION);
    let keys: Vec<_> = (0..100).map(|i| format!("person-{i}")).collect();
    assert!(list.reveal(&keys, "person-50"));
    assert!(list.select(&keys, "person-50"));
    list.first_page();
    let rendered = list.render(&keys, |key| key.to_owned().into());
    let (_, top, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert_eq!(find(top.root(), "people").unwrap().kind(), NodeKind::SCROLL);
    assert_eq!(find(top.root(), "people").unwrap().children().len(), 3);
    assert!(find(top.root(), "person-50").is_none());
    assert!(list.reveal(&keys, "person-50"));
    let rendered = list.render(&keys, |key| key.to_owned().into());
    let (_, distant, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert_eq!(find(distant.root(), "people").unwrap().children().len(), 3);
    assert_eq!(
        find(distant.root(), "person-50").unwrap().tab_selected(),
        Some(true)
    );
}
