//! Verify `Breadcrumb` and `BreadcrumbItem` rendering, direction, separators, and states.

use foundation_ui::components::{
    navigation::{Breadcrumb, BreadcrumbItem},
    Button,
};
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

#[test]
fn breadcrumb_renders_default_text_separators_ltr_and_rtl() {
    for (rtl, expected_dir, expected_sep) in [(false, "ltr", "›"), (true, "rtl", "‹")] {
        let trail = Breadcrumb::new("nav-path", rtl);
        let html = trail.render(&[
            BreadcrumbItem::Location("loc-home".into(), "Home".into()),
            BreadcrumbItem::Route(Button::new("route-docs", "Documents", "nav:docs"), true),
            BreadcrumbItem::Location("loc-report".into(), "Report".into()),
        ]);

        assert_eq!(attr(&html, "id"), Some("nav-path"));
        assert!(has_class(&html, "breadcrumb"));
        assert_eq!(attr(&html, "axis"), Some("horizontal"));
        assert_eq!(attr(&html, "dir"), Some(expected_dir));
        assert_eq!(attr(&html, "spacing"), None);
        assert_eq!(html.children.len(), 5);

        assert_eq!(attr(&html.children[0], "id"), Some("loc-home"));
        assert_eq!(node_text(&html.children[0]), "Home");
        assert_eq!(attr(&html.children[0], "class"), None);
        assert_eq!(attr(&html.children[0], "ewe:on:tap"), None);

        assert_eq!(node_text(&html.children[1]), expected_sep);

        assert_eq!(attr(&html.children[2], "id"), Some("route-docs"));
        assert_eq!(node_text(&html.children[2]), "Documents");
        assert!(has_class(&html.children[2], "breadcrumb-route"));
        assert_eq!(attr(&html.children[2], "ewe:on:tap"), Some("nav:docs"));

        assert_eq!(node_text(&html.children[3]), expected_sep);

        assert_eq!(attr(&html.children[4], "id"), Some("loc-report"));
        assert_eq!(node_text(&html.children[4]), "Report");
        assert_eq!(attr(&html.children[4], "class"), None);
    }
}

#[test]
fn breadcrumb_empty_and_single_item_paths_omit_separators() {
    let plain = Breadcrumb::new("plain-trail", false);
    assert_eq!(plain.render(&[]).children.len(), 0);

    let single = plain.render(&[BreadcrumbItem::Location("only".into(), "Only".into())]);
    assert_eq!(single.children.len(), 1);
    assert_eq!(attr(&single.children[0], "id"), Some("only"));
    assert_eq!(node_text(&single.children[0]), "Only");

    let with_icons = Breadcrumb::new("icon-trail", false)
        .with_chevrons("/left.svg", "/right.svg")
        .render(&[BreadcrumbItem::Location("solo".into(), "Solo".into())]);
    assert_eq!(with_icons.children.len(), 1);
    assert_eq!(
        attr(&with_icons.children[0], "class"),
        Some("breadcrumb-location breadcrumb-current")
    );
}

#[test]
fn breadcrumb_with_chevrons_renders_icons_spacing_and_current_emphasis() {
    for (rtl, expected_dir, expected_src) in [
        (false, "ltr", "/explorer-media/chevron-right.svg"),
        (true, "rtl", "/explorer-media/chevron-left.svg"),
    ] {
        let trail = Breadcrumb::new("interactive-trail", rtl).with_chevrons(
            "/explorer-media/chevron-left.svg",
            "/explorer-media/chevron-right.svg",
        );
        let html = trail.render(&[
            BreadcrumbItem::Location("bc-home".into(), "Home".into()),
            BreadcrumbItem::Route(Button::new("bc-docs", "Documents", "nav:docs"), true),
            BreadcrumbItem::Route(Button::new("bc-projects", "Projects", "nav:projects"), true),
            BreadcrumbItem::Route(Button::new("bc-current", "Current", "nav:current"), true),
        ]);

        assert_eq!(attr(&html, "id"), Some("interactive-trail"));
        assert_eq!(attr(&html, "dir"), Some(expected_dir));
        assert_eq!(attr(&html, "spacing"), Some("6"));
        assert_eq!(attr(&html, "align"), Some("center"));
        assert_eq!(html.children.len(), 7);

        // Non-final items carry muted emphasis.
        assert_eq!(
            attr(&html.children[0], "class"),
            Some("breadcrumb-location breadcrumb-muted")
        );
        assert!(has_class(&html.children[2], "breadcrumb-route"));
        assert!(has_class(&html.children[2], "breadcrumb-muted"));
        assert!(has_class(&html.children[4], "breadcrumb-route"));
        assert!(has_class(&html.children[4], "breadcrumb-muted"));

        // Final item carries current emphasis even when interactive.
        assert!(has_class(&html.children[6], "breadcrumb-route"));
        assert!(has_class(&html.children[6], "breadcrumb-current"));
        assert!(!has_class(&html.children[6], "breadcrumb-muted"));
        assert_eq!(attr(&html.children[6], "ewe:on:tap"), Some("nav:current"));

        // Separators are 14x14 tinted chevron images with indexed IDs.
        for (sep_idx, child_idx) in [1_usize, 3, 5].into_iter().enumerate() {
            let sep = &html.children[child_idx];
            assert_eq!(
                attr(sep, "id"),
                Some(format!("interactive-trail-separator-{sep_idx}").as_str())
            );
            assert_eq!(attr(sep, "source"), Some(expected_src));
            assert_eq!(attr(sep, "width"), Some("14"));
            assert_eq!(attr(sep, "height"), Some("14"));
            assert!(has_class(sep, "breadcrumb-separator"));
            assert!(has_class(sep, "icon-tint"));
        }
    }
}

#[test]
fn breadcrumb_preserves_route_enabled_and_disabled_states() {
    let trail = Breadcrumb::new("states", false).with_chevrons("/l.svg", "/r.svg");
    let html = trail.render(&[
        BreadcrumbItem::Route(Button::new("enabled-route", "Active", "nav:active"), true),
        BreadcrumbItem::Route(Button::new("disabled-route", "Locked", "nav:locked"), false),
    ]);

    assert_eq!(html.children.len(), 3);
    let enabled = &html.children[0];
    let disabled = &html.children[2];

    assert_eq!(attr(enabled, "id"), Some("enabled-route"));
    assert_eq!(attr(enabled, "ewe:on:tap"), Some("nav:active"));
    assert_eq!(attr(enabled, "enabled"), Some("true"));

    assert_eq!(attr(disabled, "id"), Some("disabled-route"));
    assert_eq!(attr(disabled, "ewe:on:tap"), None);
    assert_eq!(attr(disabled, "enabled"), Some("false"));
    assert!(has_class(disabled, "breadcrumb-current"));
}
