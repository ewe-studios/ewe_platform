//! Check named table content through the public renderer.
use foundation_ui::components::collections::{Table, TableCell, TableHeader, TableRow};
use foundation_ui_traits::Html;
use std::num::NonZeroUsize;

fn attr<'a>(view: &'a Html, key: &str) -> Option<&'a str> {
    view.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}
fn span(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}
fn invoice() -> Table<5> {
    Table::new(
        "invoices",
        "Recent invoices",
        ["Invoice", "Status", "Method", "Amount", "Date"],
    )
    .with_spanning_headers([
        TableHeader::new("invoice", "Invoice", span(1)),
        TableHeader::new("status", "Status", span(2)),
        TableHeader::new("amount", "Amount", span(1)),
        TableHeader::new("date", "Date", span(1)),
    ])
    .unwrap()
}
fn classes(view: &Html) -> Vec<&str> {
    attr(view, "class").unwrap().split_whitespace().collect()
}
fn row() -> TableRow {
    let tag = Html::view_element("Stack", vec![("id".into(), "paid".into())], false);
    TableRow::new(
        "INV001",
        [
            TableCell::new("invoice-number", "INV001"),
            TableCell::content("invoice-status", tag),
            TableCell::new("invoice-method", "Credit Card"),
            TableCell::new("invoice-amount", "$250.00"),
            TableCell::new("invoice-date", "2024-01-15"),
        ],
    )
}
#[test]
fn named_status_spans_two_columns_and_the_total_covers_all_five() {
    let footer = TableRow::new(
        "total",
        [
            TableCell::new("label", "Total")
                .with_span(span(3))
                .with_cell_style("summary"),
            TableCell::new("sum", "$2,250.00").with_span(span(2)),
        ],
    );
    let table = invoice()
        .render_grouped(
            "head",
            "header",
            ["fixed", "", "", "right", "right"],
            [row(), footer],
        )
        .unwrap();
    let [head, first, total] = table.children.as_slice() else {
        panic!("Expected header, body and total")
    };
    assert_eq!(head.children.len(), 4);
    assert_eq!(attr(&head.children[1], "id"), Some("status"));
    assert!(classes(&head.children[1]).contains(&"table-span-2"));
    assert!(classes(&head.children[2]).contains(&"table-column-3"));
    assert_eq!(attr(&first.children[1].children[0], "id"), Some("paid"));
    assert_eq!(attr(&first.children[2], "id"), Some("invoice-method"));
    assert!(classes(&total.children[0]).contains(&"table-span-3"));
    assert!(classes(&first.children[0]).contains(&"fixed"));
    assert!(classes(&total.children[0]).contains(&"summary"));
    assert!(!classes(&total.children[0]).contains(&"fixed"));
    assert!(classes(&total.children[1]).contains(&"table-span-2"));
    assert!(classes(&total.children[1]).contains(&"right"));
}

#[test]
fn grouped_rows_reject_missing_or_excess_columns() {
    for count in [1, 4, 6, usize::MAX] {
        let invalid = TableRow::new(
            "bad",
            [TableCell::new("cell", "Missing columns").with_span(span(count))],
        );
        assert!(invoice()
            .render_grouped("header", "", [""; 5], [invalid])
            .is_none());
    }
}
#[test]
fn bordered_rows_keep_their_own_stripe_and_alignment() {
    let plain = invoice()
        .render_grouped("header", "", [""; 5], [row()])
        .unwrap();
    let rows = invoice()
        .with_borders(true)
        .render_grouped(
            "header",
            "heading",
            ["fixed", "", "", "right", "right"],
            [row().with_utility_classes("stripe hover-group")],
        )
        .unwrap();
    assert!(classes(&plain).contains(&"static-table"));
    assert!(classes(&rows).contains(&"static-table"));
    assert!(!classes(&plain).contains(&"grouped-table-bordered"));
    assert!(!classes(&plain.children[1]).contains(&"stripe"));
    assert!(classes(&rows).contains(&"grouped-table-bordered"));
    assert!(classes(&rows.children[1]).contains(&"stripe"));
    assert!(classes(&rows.children[1].children[3]).contains(&"right"));
    assert!(classes(&rows.children[1].children[4]).contains(&"right"));
}
