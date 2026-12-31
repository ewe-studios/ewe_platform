//! Verify that components emit layout classes and attributes directly without explorer walkers.

use std::num::NonZeroUsize;

use foundation_ui::components::{
    collections::{
        Pagination, PaginationOptions, PaginationWindow, Table, TableCell, TableHeader, TableRow,
        Tree, TreeEntry, TreeIcons,
    },
    fields::{
        CalendarDate, DatePicker, DatePickerDropdownLabels, OtpInput, Question, Questionnaire,
        QuestionnaireRenderOptions, TimeFieldLabels,
    },
};
use foundation_ui_traits::Html;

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

fn collect_all<'a>(node: &'a Html, out: &mut Vec<&'a Html>) {
    out.push(node);
    for child in &node.children {
        collect_all(child, out);
    }
}

#[test]
fn pagination_emits_selected_nav_ellipsis_compact_and_disabled_classes_directly() {
    let pager = Pagination::new(4, 10).expect("valid page");
    let normal = pager.render_controls("pg", "act", &PaginationOptions::default());

    let current = find_by_id(&normal, "pg-page-5").expect("current page button");
    let current_classes = classes(current);
    assert!(current_classes.contains(&"selected-face"));
    assert!(!current_classes.contains(&"kit-pagination-disabled"));

    let prev = find_by_id(&normal, "pg-previous").expect("previous button");
    let next = find_by_id(&normal, "pg-next").expect("next button");
    assert!(classes(prev).contains(&"kit-pagination-nav"));
    assert!(classes(next).contains(&"kit-pagination-nav"));

    let mut nodes = Vec::new();
    collect_all(&normal, &mut nodes);
    let ellipsis = nodes
        .iter()
        .find(|node| attr(node, "id").is_some_and(|id| id.contains("-ellipsis-")))
        .expect("ellipsis button");
    assert!(classes(ellipsis).contains(&"kit-pagination-ellipsis-btn"));

    let first_page = Pagination::new(0, 10).expect("first page");
    let at_start = first_page.render_controls("pg-start", "act", &PaginationOptions::default());
    let start_prev = find_by_id(&at_start, "pg-start-previous").expect("disabled prev");
    assert!(classes(start_prev).contains(&"kit-pagination-disabled"));

    let compact_opts = PaginationOptions {
        compact: true,
        ..PaginationOptions::default()
    };
    let compact = pager.render_controls("pg-compact", "act", &compact_opts);
    let compact_prev = find_by_id(&compact, "pg-compact-previous").expect("compact prev");
    assert!(classes(compact_prev).contains(&"kit-pagination-compact-btn"));
    assert!(!classes(compact_prev).contains(&"kit-pagination-nav"));

    let disabled_opts = PaginationOptions {
        enabled: false,
        window: PaginationWindow::Fixed(NonZeroUsize::new(3).expect("nonzero")),
        ..PaginationOptions::default()
    };
    let locked = pager.render_controls("pg-locked", "act", &disabled_opts);
    let locked_current = find_by_id(&locked, "pg-locked-page-5").expect("locked current page");
    assert!(classes(locked_current).contains(&"selected-face"));
    assert!(classes(locked_current).contains(&"kit-pagination-disabled"));
}

#[test]
fn tree_emits_center_alignment_on_row_face_stack_directly() {
    let tree = Tree::new(
        "file-tree",
        [TreeEntry::new("row-main", "main.rs")],
        "tree-action",
    )
    .with_file_rows()
    .with_icons(TreeIcons {
        folder: "/folder.svg".into(),
        folder_open: "/folder-open.svg".into(),
        file: "/file.svg".into(),
        classes: "tree-icon".into(),
        size: 16,
    });

    let rendered = tree.render();
    let mut nodes = Vec::new();
    collect_all(&rendered, &mut nodes);
    let row_layout = nodes
        .iter()
        .find(|node| {
            classes(node).contains(&"button-with-content")
                && node
                    .children
                    .iter()
                    .any(|child| classes(child).contains(&"tree-file-row"))
        })
        .expect("file row button layout");
    let face = row_layout
        .children
        .iter()
        .find(|child| child.tag.as_ref().and_then(|tag| tag.name()) == Some("Stack"))
        .expect("inner face stack");
    assert_eq!(attr(face, "align"), Some("center"));
}

#[test]
fn grouped_table_emits_full_width_and_header_cell_styles_directly() {
    let span_one = NonZeroUsize::new(1).expect("nonzero");
    let span_two = NonZeroUsize::new(2).expect("nonzero");

    let spanning = Table::new("inv-default", "Invoices", ["Invoice", "Status", "Method"])
        .with_spanning_headers([
            TableHeader::new("h-inv", "Invoice", span_one).with_cell_style("hdr-invoice"),
            TableHeader::new("h-status", "Status", span_two).with_cell_style("hdr-status"),
        ])
        .expect("cover 3 columns")
        .render_grouped(
            "head-default",
            "hdr-row",
            ["col-a", "col-b", "col-c"],
            [TableRow::new(
                "r1",
                [
                    TableCell::new("c1", "INV001"),
                    TableCell::new("c2", "Paid"),
                    TableCell::new("c3", "Card"),
                ],
            )],
        )
        .expect("render spanning table");

    assert_eq!(attr(&spanning, "width"), Some("100%"));
    for row in &spanning.children {
        assert_eq!(attr(row, "width"), Some("100%"));
    }
    let h_inv = find_by_id(&spanning, "h-inv").expect("invoice header");
    assert!(classes(h_inv).contains(&"hdr-invoice"));
    assert!(classes(h_inv).contains(&"grouped-table-head"));
    let h_status = find_by_id(&spanning, "h-status").expect("status header");
    assert!(classes(h_status).contains(&"hdr-status"));
    assert!(classes(h_status).contains(&"table-span-2"));

    let ungrouped = Table::new("inv-bordered", "", ["Invoice", "Amount"])
        .with_borders(true)
        .with_header_styles(["hdr-col-0", "hdr-col-1 solid-end"])
        .render_grouped(
            "head-bordered",
            "hdr-row",
            ["col-a", "col-b"],
            [TableRow::new(
                "r1",
                [
                    TableCell::new("b1", "INV001"),
                    TableCell::new("b2", "$10.00"),
                ],
            )],
        )
        .expect("render bordered table");

    assert_eq!(attr(&ungrouped, "width"), Some("100%"));
    let h0 = find_by_id(&ungrouped, "head-bordered-0").expect("first header");
    let h1 = find_by_id(&ungrouped, "head-bordered-1").expect("second header");
    assert!(classes(h0).contains(&"hdr-col-0"));
    assert!(classes(h1).contains(&"hdr-col-1"));
    assert!(classes(h1).contains(&"solid-end"));
}

#[test]
fn otp_input_emits_center_face_on_enabled_cell_buttons_directly() {
    let otp = OtpInput::new(
        "otp-code",
        "Verification code",
        NonZeroUsize::new(4).expect("nonzero"),
        "otp-action",
    )
    .with_value("12");
    let rendered = otp.render_cells(true, false);

    let mut nodes = Vec::new();
    collect_all(&rendered, &mut nodes);
    let cell_buttons: Vec<&Html> = nodes
        .into_iter()
        .filter(|node| {
            node.tag.as_ref().and_then(|tag| tag.name()) == Some("Button")
                && classes(node).contains(&"kit-otp-cell")
        })
        .collect();
    assert_eq!(cell_buttons.len(), 4);
    for button in cell_buttons {
        assert!(classes(button).contains(&"center-face"));
    }
}

#[test]
fn date_picker_emits_full_width_and_custom_calendar_ids_directly() {
    let today = CalendarDate::new(2026, 12, 16).expect("valid date");
    let mut picker = DatePicker::date("form-birthday", "Birthday", "form-action")
        .with_today(today)
        .with_wrap_class("kit-form-picker-wrap")
        .with_full_width_trigger(true)
        .with_direct_day_ids(true)
        .with_selector_label_ids(true)
        .with_opener_classes("kit-form-picker-trigger kit-form-h-md");
    assert!(picker.toggle(today));

    let labels = DatePickerDropdownLabels {
        weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(Into::into),
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ]
        .map(Into::into),
        previous: "Previous".into(),
        next: "Next".into(),
        choose_month: "Month".into(),
        choose_year: "Year".into(),
        time_label: "Time".into(),
        time_fields: TimeFieldLabels {
            hour: "Hours".into(),
            minute: "Minutes".into(),
            second: "Seconds".into(),
        },
        clear: "Clear".into(),
        year_first: false,
        rtl: false,
    };

    let rendered = picker.render_dropdown(&labels, today);
    assert_eq!(attr(&rendered, "class"), Some("kit-form-picker-wrap"));

    let opener = find_by_id(&rendered, "form-birthday-open").expect("opener button");
    let opener_classes = classes(opener);
    assert!(!opener_classes.contains(&"kit-dp-trigger"));
    assert!(opener_classes.contains(&"kit-form-picker-trigger"));
    assert!(opener_classes.contains(&"center-face"));

    assert!(find_by_id(&rendered, "form-birthday-month-label").is_some());
    assert!(find_by_id(&rendered, "form-birthday-year-label").is_some());
    assert!(find_by_id(&rendered, "form-birthday-2026-12-15").is_some());
    assert!(find_by_id(&rendered, "form-birthday-calendar-2026-12-15").is_none());
}

#[test]
fn questionnaire_emits_full_column_input_class_when_configured() {
    let questionnaire = Questionnaire::new(
        "q-sample",
        "Sample questionnaire",
        [Question::required("notes", "Notes").with_freeform("Type here")],
        "q-action",
    );

    let default_step = questionnaire.render_step(false, &QuestionnaireRenderOptions::default());
    let default_input = find_by_id(&default_step, "q-sample-freeform").expect("freeform input");
    assert!(!classes(default_input).contains(&"kit-textarea-col"));

    let full_col_step = questionnaire.render_step(
        false,
        &QuestionnaireRenderOptions {
            full_column_input: true,
            ..QuestionnaireRenderOptions::default()
        },
    );
    let full_col_input = find_by_id(&full_col_step, "q-sample-freeform").expect("freeform input");
    assert!(classes(full_col_input).contains(&"q-input"));
    assert!(classes(full_col_input).contains(&"kit-textarea-col"));
}
