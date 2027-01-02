//! Verify `Marker` variants, alignments, icons, loading indicators, custom content, and trailing actions.

use foundation_ui::components::{
    overlays::{Shimmer, ShimmerStyle, Spinner, SpinnerIcon, SpinnerSize},
    visuals::{Icon, Marker, MarkerAlignment, MarkerVariant},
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

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn text_content(node: &Html) -> String {
    let mut out = String::new();
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        out.push_str(&text_content(child));
    }
    out
}

#[allow(clippy::too_many_lines)]
#[test]
fn marker_appearance_emits_alignment_variant_and_separator_lines() {
    let cases = [
        (
            MarkerAlignment::Start,
            MarkerVariant::Plain,
            "marker-start",
            "marker-plain",
            false,
            false,
        ),
        (
            MarkerAlignment::Center,
            MarkerVariant::Plain,
            "marker-center",
            "marker-plain",
            false,
            false,
        ),
        (
            MarkerAlignment::End,
            MarkerVariant::Plain,
            "marker-end",
            "marker-plain",
            false,
            false,
        ),
        (
            MarkerAlignment::Start,
            MarkerVariant::Separator,
            "marker-start",
            "marker-separator",
            false,
            true,
        ),
        (
            MarkerAlignment::Center,
            MarkerVariant::Separator,
            "marker-center",
            "marker-separator",
            true,
            true,
        ),
        (
            MarkerAlignment::End,
            MarkerVariant::Separator,
            "marker-end",
            "marker-separator",
            true,
            false,
        ),
        (
            MarkerAlignment::Start,
            MarkerVariant::Border,
            "marker-start",
            "marker-border",
            false,
            false,
        ),
        (
            MarkerAlignment::Center,
            MarkerVariant::Border,
            "marker-center",
            "marker-border",
            false,
            false,
        ),
        (
            MarkerAlignment::End,
            MarkerVariant::Border,
            "marker-end",
            "marker-border",
            false,
            false,
        ),
    ];

    for (alignment, variant, align_class, variant_class, expect_before, expect_after) in cases {
        let html = Marker::new("m-row", "m-status")
            .with_appearance(alignment, variant)
            .with_utility_classes("kit-marker-row")
            .with_status_classes("kit-marker-muted-ink")
            .with_separator_classes("kit-marker-line")
            .render("Status update", None, None);

        assert_eq!(attr(&html, "id"), Some("m-row"));
        assert_eq!(attr(&html, "axis"), Some("horizontal"));
        assert!(has_class(&html, "marker"));
        assert!(has_class(&html, align_class));
        assert!(has_class(&html, variant_class));
        assert!(has_class(&html, "kit-marker-row"));

        let status = find_by_id(&html, "m-status").expect("marker status text");
        assert!(has_class(status, "marker-status"));
        assert!(has_class(status, "kit-marker-muted-ink"));
        assert_eq!(text_content(status), "Status update");

        let before = find_by_id(&html, "m-row-line-before");
        let after = find_by_id(&html, "m-row-line-after");
        assert_eq!(before.is_some(), expect_before);
        assert_eq!(after.is_some(), expect_after);
        if let Some(line) = before {
            assert!(has_class(line, "marker-line"));
            assert!(has_class(line, "kit-marker-line"));
        }
        if let Some(line) = after {
            assert!(has_class(line, "marker-line"));
            assert!(has_class(line, "kit-marker-line"));
        }
    }
}

#[test]
fn marker_custom_icon_replaces_loading_indicator() {
    let icon = Icon::new("m-icon", "")
        .with_size(16)
        .render("/explorer-media/circle-check.svg");
    let spinner = Spinner::new("m-spinner", "Loading")
        .with_size(SpinnerSize::XSmall)
        .with_icon(SpinnerIcon::Loader)
        .render();

    let with_icon_only =
        Marker::new("m-both", "m-both-text").render("Online", Some(icon), Some(spinner.clone()));
    assert!(find_by_id(&with_icon_only, "m-icon").is_some());
    assert!(
        find_by_id(&with_icon_only, "m-spinner").is_none(),
        "Custom icon must replace the loading indicator"
    );

    let with_spinner =
        Marker::new("m-loading", "m-loading-text").render("Alice is typing…", None, Some(spinner));
    assert!(find_by_id(&with_spinner, "m-spinner").is_some());
    assert_eq!(
        text_content(find_by_id(&with_spinner, "m-loading-text").expect("loading text")),
        "Alice is typing…"
    );
}

#[test]
fn marker_render_with_content_and_trailing_preserves_child_order() {
    let shimmer = Shimmer::new("m-shimmer-text", "ChatGPT · Thinking")
        .with_style(ShimmerStyle::new())
        .with_running(true)
        .render();
    let retry = Button::new("m-retry", "Retry", "marker_action")
        .with_value("retry")
        .render(true);

    let html = Marker::new("m-failed", "m-failed-status")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Separator)
        .with_trailing(retry)
        .render_with_content(shimmer, None, None);

    let child_ids: Vec<Option<&str>> = html.children.iter().map(|c| attr(c, "id")).collect();
    assert_eq!(
        child_ids,
        vec![
            Some("m-failed-line-before"),
            Some("m-shimmer-text"),
            Some("m-retry"),
            Some("m-failed-line-after"),
        ]
    );
}
