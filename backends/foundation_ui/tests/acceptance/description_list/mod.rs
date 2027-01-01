//! Verify `DescriptionList`, `DescriptionEntry`, and `DescriptionItem` rendering and layout.

use core::num::NonZeroUsize;

use foundation_ui::components::visuals::{DescriptionEntry, DescriptionItem, DescriptionList};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn node_text(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn text_node(id: &'static str, text: &'static str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.into())], false);
    node.text = Some(text.into());
    node
}

#[test]
fn description_list_render_default_horizontal_unbordered_wraps_rows_and_separators() {
    let entries = [
        DescriptionEntry::Pair {
            name: "pair-name".into(),
            label: "Name".into(),
            value: "GPUI Component".into(),
            span: NonZeroUsize::new(1).unwrap(),
        },
        DescriptionEntry::Pair {
            name: "pair-desc".into(),
            label: "Description".into(),
            value: "Desktop UI library".into(),
            span: NonZeroUsize::new(5).unwrap(),
        },
        DescriptionEntry::Pair {
            name: "pair-version".into(),
            label: "Version".into(),
            value: "0.1.0".into(),
            span: NonZeroUsize::new(1).unwrap(),
        },
        DescriptionEntry::Separator(text_node("sep-1", "Details")),
        DescriptionEntry::Pair {
            name: "pair-repo".into(),
            label: "Repository".into(),
            value: "longbridge/gpui-kit".into(),
            span: NonZeroUsize::new(2).unwrap(),
        },
        DescriptionEntry::Pair {
            name: "pair-license".into(),
            label: "License".into(),
            value: "Apache-2.0".into(),
            span: NonZeroUsize::new(1).unwrap(),
        },
    ];

    let rendered =
        DescriptionList::new("summary-list", NonZeroUsize::new(3).unwrap()).render(&entries);

    assert_eq!(
        rendered.tag.as_ref().and_then(|tag| tag.name()),
        Some("Stack")
    );
    assert_eq!(attr(&rendered, "id"), Some("summary-list"));
    assert_eq!(attr(&rendered, "class"), Some("description-list"));
    // Row 1: pair-name (1/3); Row 2: pair-desc (clamped 3/3); Row 3: pair-version (1/3);
    // Separator: sep-1; Row 4: pair-repo (2/3) + pair-license (1/3).
    assert_eq!(rendered.children.len(), 5);

    let row1 = &rendered.children[0];
    assert_eq!(attr(row1, "axis"), Some("horizontal"));
    assert_eq!(row1.children.len(), 1);
    let pair_name = &row1.children[0];
    assert_eq!(attr(pair_name, "id"), Some("pair-name"));
    assert_eq!(attr(pair_name, "axis"), Some("horizontal"));
    assert_eq!(attr(pair_name, "spacing"), Some("8"));
    assert_eq!(attr(pair_name, "width"), Some("33.33%"));
    assert_eq!(node_text(&pair_name.children[0]), "Name");
    assert_eq!(node_text(&pair_name.children[1]), "GPUI Component");

    let row2 = &rendered.children[1];
    assert_eq!(row2.children.len(), 1);
    assert_eq!(attr(&row2.children[0], "id"), Some("pair-desc"));
    assert_eq!(attr(&row2.children[0], "width"), Some("100.00%"));

    let row3 = &rendered.children[2];
    assert_eq!(row3.children.len(), 1);
    assert_eq!(attr(&row3.children[0], "id"), Some("pair-version"));

    let separator = &rendered.children[3];
    assert_eq!(attr(separator, "id"), Some("sep-1"));
    assert_eq!(node_text(separator), "Details");

    let row4 = &rendered.children[4];
    assert_eq!(row4.children.len(), 2);
    assert_eq!(attr(&row4.children[0], "id"), Some("pair-repo"));
    assert_eq!(attr(&row4.children[0], "width"), Some("66.66%"));
    assert_eq!(attr(&row4.children[1], "id"), Some("pair-license"));
    assert_eq!(attr(&row4.children[1], "width"), Some("33.33%"));
}

#[test]
fn description_list_render_vertical_and_bordered_appearance() {
    let entries = [DescriptionEntry::Pair {
        name: "pair-owner".into(),
        label: "Owner".into(),
        value: "Platform Team".into(),
        span: NonZeroUsize::new(2).unwrap(),
    }];

    let rendered = DescriptionList::new("bordered-list", NonZeroUsize::new(2).unwrap())
        .with_appearance(true, true)
        .render(&entries);

    assert_eq!(
        attr(&rendered, "class"),
        Some("description-list description-list-bordered")
    );
    assert_eq!(rendered.children.len(), 1);
    let pair = &rendered.children[0].children[0];
    assert_eq!(attr(pair, "axis"), Some("vertical"));
    assert_eq!(attr(pair, "spacing"), Some("4"));
    assert_eq!(attr(pair, "width"), Some("100.00%"));
}

#[test]
fn description_list_render_content_horizontal_bordered_emits_rich_cells_and_dividers() {
    let entries = [
        DescriptionItem::Field {
            name: "dl-name".into(),
            label: "Name".into(),
            value: text_node("dl-name-value", "GPUI Component"),
            span: NonZeroUsize::new(1).unwrap(),
        },
        DescriptionItem::Field {
            name: "dl-version".into(),
            label: "Version".into(),
            value: text_node("dl-version-value", "0.1.0"),
            span: NonZeroUsize::new(2).unwrap(),
        },
        DescriptionItem::Divider("dl-divider".into()),
        DescriptionItem::Field {
            name: "dl-platform".into(),
            label: "Platform".into(),
            value: text_node("dl-platform-value", "macOS, Windows, Linux"),
            span: NonZeroUsize::new(3).unwrap(),
        },
    ];

    let rendered = DescriptionList::new("dl-rich", NonZeroUsize::new(3).unwrap())
        .with_appearance(false, true)
        .render_content(&entries, "medium");

    assert_eq!(attr(&rendered, "id"), Some("dl-rich"));
    assert_eq!(
        attr(&rendered, "class"),
        Some("description-grid description-outline")
    );
    assert_eq!(rendered.children.len(), 3);

    // First row: bordered, not last -> description-row description-bottom.
    let row0 = &rendered.children[0];
    assert_eq!(
        attr(row0, "class"),
        Some("description-row description-bottom")
    );
    assert_eq!(row0.children.len(), 2);

    let first_cell = &row0.children[0];
    assert_eq!(attr(first_cell, "id"), Some("dl-name"));
    assert_eq!(attr(first_cell, "axis"), Some("horizontal"));
    assert_eq!(attr(first_cell, "width"), Some("33.33%"));
    assert_eq!(
        attr(&first_cell.children[0], "class"),
        Some("description-side description-fill description-right description-pad-medium")
    );
    assert_eq!(
        attr(&first_cell.children[0].children[0], "id"),
        Some("dl-name-label")
    );
    assert_eq!(
        attr(&first_cell.children[0].children[0], "class"),
        Some("description-term")
    );
    assert_eq!(
        attr(&first_cell.children[1], "class"),
        Some("description-content description-pad-medium")
    );

    let second_cell = &row0.children[1];
    assert_eq!(attr(second_cell, "id"), Some("dl-version"));
    assert_eq!(attr(second_cell, "width"), Some("66.66%"));
    assert_eq!(
        attr(&second_cell.children[0], "class"),
        Some("description-side description-fill description-right description-left description-pad-medium")
    );

    // Second row: divider band.
    let divider_row = &rendered.children[1];
    assert_eq!(
        attr(divider_row, "class"),
        Some("description-row description-bottom")
    );
    assert_eq!(divider_row.children.len(), 1);
    assert_eq!(attr(&divider_row.children[0], "id"), Some("dl-divider"));
    assert_eq!(
        attr(&divider_row.children[0], "class"),
        Some("description-band description-fill")
    );

    // Third row: last row omits description-bottom.
    let last_row = &rendered.children[2];
    assert_eq!(attr(last_row, "class"), Some("description-row"));
    assert_eq!(attr(&last_row.children[0], "id"), Some("dl-platform"));
    assert_eq!(attr(&last_row.children[0], "width"), Some("100.00%"));
}

#[test]
fn description_list_render_content_vertical_and_unbordered_sizes() {
    let entries = [
        DescriptionItem::Field {
            name: "dl-a".into(),
            label: "Alpha".into(),
            value: text_node("dl-a-val", "One"),
            span: NonZeroUsize::new(1).unwrap(),
        },
        DescriptionItem::Divider("dl-sep".into()),
    ];

    let vertical_bordered = DescriptionList::new("dl-vb", NonZeroUsize::new(2).unwrap())
        .with_appearance(true, true)
        .render_content(&entries, "small");
    assert_eq!(
        attr(&vertical_bordered, "class"),
        Some("description-grid description-outline")
    );
    let bordered_cell = &vertical_bordered.children[0].children[0];
    assert_eq!(attr(bordered_cell, "axis"), Some("vertical"));
    assert_eq!(
        attr(&bordered_cell.children[0], "class"),
        Some("description-stacked description-fill description-bottom description-pad-small")
    );
    assert_eq!(
        attr(&bordered_cell.children[1], "class"),
        Some("description-stacked description-pad-small")
    );
    // Divider is the final entry, so its row omits description-bottom.
    assert_eq!(
        attr(&vertical_bordered.children[1], "class"),
        Some("description-row")
    );

    let vertical_plain = DescriptionList::new("dl-vp", NonZeroUsize::new(2).unwrap())
        .with_appearance(true, false)
        .render_content(&entries, "large");
    assert_eq!(
        attr(&vertical_plain, "class"),
        Some("description-grid description-gap-large")
    );
    let plain_cell = &vertical_plain.children[0].children[0];
    assert_eq!(
        attr(&plain_cell.children[0], "class"),
        Some("description-stacked description-gap-large")
    );
    assert_eq!(
        attr(&plain_cell.children[1], "class"),
        Some("description-stacked description-gap-large")
    );
    assert_eq!(
        attr(&vertical_plain.children[1].children[0], "class"),
        Some("description-band")
    );

    let horizontal_plain = DescriptionList::new("dl-hp", NonZeroUsize::new(2).unwrap())
        .with_appearance(false, false)
        .render_content(&entries[..1], "medium");
    let horizontal_cell = &horizontal_plain.children[0].children[0];
    assert_eq!(
        attr(&horizontal_cell.children[0], "class"),
        Some("description-side description-gap-medium")
    );
    assert_eq!(
        attr(&horizontal_cell.children[1], "class"),
        Some("description-content description-gap-medium")
    );
}

#[test]
fn description_list_preserves_direction_neutral_output_inside_ltr_and_rtl_containers() {
    let items = [DescriptionItem::Field {
        name: "dir-item".into(),
        label: "Locale".into(),
        value: text_node("dir-item-value", "en-US"),
        span: NonZeroUsize::new(1).unwrap(),
    }];

    for dir in ["ltr", "rtl"] {
        let grid = DescriptionList::new("dir-grid", NonZeroUsize::new(2).unwrap())
            .with_appearance(false, true)
            .render_content(&items, "medium");

        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(grid);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-grid"));
        assert_eq!(attr(child, "dir"), None);
        assert!(has_class(child, "description-grid"));
        let cell = &child.children[0].children[0];
        assert_eq!(attr(cell, "id"), Some("dir-item"));
        assert_eq!(attr(cell, "dir"), None);
    }
}
