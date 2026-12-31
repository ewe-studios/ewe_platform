//! Verify `Sheet` placement edges, overlay policies, close reasons, and layout structure.

use foundation_ui::components::overlays::{CloseReason, Sheet, SheetEdge, SheetTitle};
use foundation_ui_traits::Html;

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    let matches_id = node
        .attributes
        .iter()
        .any(|(key, value)| key.name() == Some("id") && value.as_ref() == id);
    if matches_id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    node.attributes.iter().any(|(key, value)| {
        key.name() == Some("class") && value.as_ref().split_whitespace().any(|c| c == expected)
    })
}

fn attr_value<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

#[test]
fn sheet_edges_overlay_policy_and_close_reasons() {
    let edges = [
        (SheetEdge::Left, "sheet-left"),
        (SheetEdge::Right, "sheet-right"),
        (SheetEdge::Top, "sheet-top"),
        (SheetEdge::Bottom, "sheet-bottom"),
        (SheetEdge::Start, "sheet-start"),
        (SheetEdge::End, "sheet-end"),
    ];

    for (edge, expected_class) in edges {
        let mut sheet = Sheet::new("edge-panel", "Edge Sheet", edge)
            .with_overlay(true)
            .with_dismiss_on_outside_click(true)
            .with_escape_dismiss(true)
            .with_auto_focus(true)
            .with_width("400")
            .with_height("540");

        assert!(!sheet.is_open());
        assert!(sheet.render(Html::new()).is_none());

        assert!(sheet.open());
        assert!(sheet.is_open());
        assert_eq!(sheet.edge(), edge);
        assert!(sheet.has_overlay());
        assert!(sheet.is_overlay_closable());

        let view = sheet
            .render(Html::new())
            .expect("Open sheet must render a modal surface");
        assert!(has_class(&view, "sheet"));
        assert!(has_class(&view, expected_class));
        assert!(has_class(&view, "sheet-overlay"));
        assert!(has_class(&view, "sheet-overlay-closable"));
        assert_eq!(attr_value(&view, "width"), Some("400"));
        assert_eq!(attr_value(&view, "height"), Some("540"));

        assert!(sheet.close(CloseReason::Backdrop));
        assert!(!sheet.is_open());
    }
}

#[test]
fn sheet_locked_backdrop_blocks_outside_close_but_allows_explicit_cancel() {
    let mut sheet = Sheet::new("locked-panel", "Locked Sheet", SheetEdge::Right)
        .with_overlay(false)
        .with_overlay_closable(false)
        .with_escape_dismiss(true);

    sheet.open();
    let view = sheet
        .render(Html::new())
        .expect("Open locked sheet must render");
    assert!(has_class(&view, "sheet-no-overlay"));
    assert!(has_class(&view, "sheet-overlay-locked"));

    assert!(!sheet.close(CloseReason::Backdrop));
    assert!(sheet.is_open());

    assert!(sheet.close(CloseReason::Cancel));
    assert!(!sheet.is_open());
}

#[test]
fn sheet_render_layout_composes_header_scrollable_body_and_footer() {
    let mut sheet = Sheet::new("details-panel", "Details", SheetEdge::Right)
        .with_width("350")
        .with_utility_classes("custom-sheet")
        .with_header_utility_classes("custom-header")
        .with_body_utility_classes("custom-body")
        .with_footer_utility_classes("custom-footer");

    assert!(sheet.render_layout(None, Html::new(), None).is_none());

    sheet.open();
    let header = SheetTitle::new("details-title", "Scrollable Sheet")
        .with_utility_classes("title-class")
        .render();
    let body = Html::view_element("Stack", vec![("id".into(), "details-lines".into())], false);
    let footer = Html::view_element("Stack", vec![("id".into(), "details-footer".into())], false);

    let view = sheet
        .render_layout(Some(header), body, Some(footer))
        .expect("Open sheet layout must render");
    assert!(has_class(&view, "custom-sheet"));

    let content = find_by_id(&view, "details-content").expect("Sheet content container must exist");
    assert!(has_class(content, "sheet-content"));

    let title = find_by_id(content, "details-title").expect("SheetTitle must render in header");
    assert!(has_class(title, "title-class"));
    assert!(has_class(title, "custom-header"));
    let mut title_text = String::new();
    collect_text(title, &mut title_text);
    assert_eq!(title_text, "Scrollable Sheet");

    let scroll_body = find_by_id(content, "details-body").expect("Scrollable body must render");
    assert!(has_class(scroll_body, "sheet-body"));
    assert!(has_class(scroll_body, "custom-body"));
    assert!(find_by_id(scroll_body, "details-lines").is_some());

    let rendered_footer = find_by_id(content, "details-footer").expect("Footer must render");
    assert!(has_class(rendered_footer, "custom-footer"));
}
