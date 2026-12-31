//! Verify `Badge`, `BadgeContent`, `BadgeSize`, and `BadgeColor` without a host.

use foundation_ui::components::visuals::{Badge, BadgeColor, BadgeContent, BadgeSize};
use foundation_ui_traits::Html;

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

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn text_of(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn sample_child(id: &'static str, label: &'static str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.into())], false);
    node.text = Some(label.into());
    node
}

#[test]
fn count_zero_returns_child_without_badge_wrapper() {
    let child = sample_child("inbox-btn", "Inbox");
    let rendered = Badge::new("inbox-unread", "0 unread messages").render(
        child,
        BadgeContent::Count {
            value: 0,
            maximum: 99,
        },
    );

    assert_eq!(attr(&rendered, "id"), Some("inbox-btn"));
    assert_eq!(text_of(&rendered), "Inbox");
    assert!(!has_class(&rendered, "badge"));
    assert!(find_by_id(&rendered, "inbox-unread").is_none());
}

#[test]
fn count_renders_exact_value_up_to_maximum_and_caps_above_maximum() {
    let exact = Badge::new("badge-exact", "3 unread messages").render(
        sample_child("host-exact", "Mail"),
        BadgeContent::Count {
            value: 3,
            maximum: 99,
        },
    );
    assert!(has_class(&exact, "badge"));
    let exact_indicator = find_by_id(&exact, "badge-exact").expect("Exact count indicator");
    assert!(has_class(exact_indicator, "badge-count"));
    assert_eq!(
        attr(exact_indicator, "a11y_label"),
        Some("3 unread messages")
    );
    assert_eq!(text_of(exact_indicator), "3");

    let at_limit = Badge::new("badge-limit", "99 unread messages").render(
        sample_child("host-limit", "Mail"),
        BadgeContent::Count {
            value: 99,
            maximum: 99,
        },
    );
    let limit_indicator = find_by_id(&at_limit, "badge-limit").expect("Limit count indicator");
    assert_eq!(text_of(limit_indicator), "99");

    let capped = Badge::new("badge-capped", "103 unread messages").render(
        sample_child("host-capped", "Mail"),
        BadgeContent::Count {
            value: 103,
            maximum: 99,
        },
    );
    let capped_indicator = find_by_id(&capped, "badge-capped").expect("Capped count indicator");
    assert_eq!(
        attr(capped_indicator, "a11y_label"),
        Some("103 unread messages")
    );
    assert_eq!(text_of(capped_indicator), "99+");
}

#[test]
fn dot_renders_numberless_status_dot_with_accessible_label() {
    let rendered = Badge::new("badge-dot-status", "Available")
        .with_color(BadgeColor::Green)
        .render(sample_child("portrait", "Sara Li"), BadgeContent::Dot);

    assert!(has_class(&rendered, "badge"));
    assert!(find_by_id(&rendered, "portrait").is_some());
    let dot = find_by_id(&rendered, "badge-dot-status").expect("Dot indicator");
    assert!(has_class(dot, "badge-dot"));
    assert!(has_class(dot, "badge-green"));
    assert!(!has_class(dot, "badge-overlay"));
    assert_eq!(attr(dot, "a11y_label"), Some("Available"));
    assert_eq!(text_of(dot), "●");
}

#[test]
fn icon_badge_supports_inline_and_overlay_placement() {
    let icon = Html::view_element("Image", vec![("id".into(), "pin-glyph".into())], false);
    let inline = Badge::new("badge-pin", "Pinned").render(
        sample_child("doc-title", "Document"),
        BadgeContent::Icon(icon),
    );
    let inline_indicator = find_by_id(&inline, "badge-pin").expect("Inline icon badge");
    assert!(has_class(inline_indicator, "badge-icon"));
    assert!(!has_class(inline_indicator, "badge-overlay"));
    assert!(find_by_id(inline_indicator, "pin-glyph").is_some());

    let overlay_icon =
        Html::view_element("Image", vec![("id".into(), "check-glyph".into())], false);
    let overlay = Badge::new("badge-verified", "Verified")
        .with_color(BadgeColor::Cyan)
        .with_icon_overlay()
        .render(
            sample_child("avatar-sara", "Sara Li"),
            BadgeContent::Icon(overlay_icon),
        );
    let overlay_indicator = find_by_id(&overlay, "badge-verified").expect("Overlay icon badge");
    assert!(has_class(overlay_indicator, "badge-icon"));
    assert!(has_class(overlay_indicator, "badge-overlay"));
    assert!(has_class(overlay_indicator, "badge-cyan"));
    assert!(find_by_id(overlay_indicator, "check-glyph").is_some());

    // Icon overlay applies only to icon indicators, never to count or dot indicators.
    let count_with_overlay = Badge::new("badge-count-no-overlay", "5 alerts")
        .with_icon_overlay()
        .render(
            sample_child("bell", "Bell"),
            BadgeContent::Count {
                value: 5,
                maximum: 99,
            },
        );
    let count_indicator =
        find_by_id(&count_with_overlay, "badge-count-no-overlay").expect("Count indicator");
    assert!(!has_class(count_indicator, "badge-overlay"));
}

#[test]
fn sizes_and_colors_map_to_expected_classes() {
    assert_eq!(BadgeSize::default(), BadgeSize::Medium);

    let size_cases = [
        (BadgeSize::XSmall, "badge-xsmall"),
        (BadgeSize::Small, "badge-small"),
        (BadgeSize::Medium, "badge-medium"),
        (BadgeSize::Large, "badge-large"),
    ];
    for (size, expected_class) in size_cases {
        let rendered = Badge::new("sized-badge", "3 messages")
            .with_size(size)
            .render(
                sample_child("host", "Host"),
                BadgeContent::Count {
                    value: 3,
                    maximum: 99,
                },
            );
        let indicator = find_by_id(&rendered, "sized-badge").expect("Sized indicator");
        assert!(
            has_class(indicator, expected_class),
            "Expected class {expected_class} for {size:?}"
        );
    }

    let color_cases = [
        (BadgeColor::Red, "badge-red"),
        (BadgeColor::Green, "badge-green"),
        (BadgeColor::Blue, "badge-blue"),
        (BadgeColor::Cyan, "badge-cyan"),
        (BadgeColor::Yellow, "badge-yellow"),
    ];
    for (color, expected_class) in color_cases {
        let rendered = Badge::new("colored-badge", "Status")
            .with_color(color)
            .render(sample_child("host", "Host"), BadgeContent::Dot);
        let indicator = find_by_id(&rendered, "colored-badge").expect("Colored indicator");
        assert!(
            has_class(indicator, expected_class),
            "Expected class {expected_class} for {color:?}"
        );
    }
}

#[test]
fn nested_badges_preserve_inner_and_outer_indicators() {
    let icon = Html::view_element("Image", vec![("id".into(), "star-glyph".into())], false);
    let inner = Badge::new("inner-favorite", "Favorite account")
        .with_size(BadgeSize::Large)
        .with_color(BadgeColor::Yellow)
        .with_icon_overlay()
        .render(
            sample_child("mia-avatar", "Mia Chen"),
            BadgeContent::Icon(icon),
        );
    let outer = Badge::new("outer-count", "2 messages")
        .with_size(BadgeSize::Large)
        .with_color(BadgeColor::Green)
        .render(
            inner,
            BadgeContent::Count {
                value: 2,
                maximum: 99,
            },
        );

    assert!(find_by_id(&outer, "mia-avatar").is_some());
    let inner_node = find_by_id(&outer, "inner-favorite").expect("Inner icon indicator");
    assert!(has_class(inner_node, "badge-icon"));
    assert!(has_class(inner_node, "badge-overlay"));
    assert!(has_class(inner_node, "badge-yellow"));
    assert_eq!(attr(inner_node, "a11y_label"), Some("Favorite account"));

    let outer_node = find_by_id(&outer, "outer-count").expect("Outer count indicator");
    assert!(has_class(outer_node, "badge-count"));
    assert!(has_class(outer_node, "badge-green"));
    assert!(has_class(outer_node, "badge-large"));
    assert_eq!(text_of(outer_node), "2");
    assert_eq!(attr(outer_node, "a11y_label"), Some("2 messages"));
}
