//! Verify `Spinner`, `SpinnerSize`, `SpinnerIcon`, and `SpinnerEasing` rendering, sizing, accessibility, and directionality.

use foundation_ui::components::overlays::{Spinner, SpinnerEasing, SpinnerIcon, SpinnerSize};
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
fn spinner_plain_normal_and_compact_render_status_without_tap_action() {
    let normal = Spinner::new("sync-status", "Syncing files").render();
    assert_eq!(attr(&normal, "id"), Some("sync-status"));
    assert_eq!(attr(&normal, "a11y_label"), Some("Syncing files"));
    assert_eq!(attr(&normal, "class"), Some("spinner spinner-normal"));
    assert_eq!(node_text(&normal), "Syncing files");
    assert_eq!(attr(&normal, "ewe:on:tap"), None);

    let compact = Spinner::new("mini-status", "Saving").compact().render();
    assert_eq!(attr(&compact, "id"), Some("mini-status"));
    assert_eq!(attr(&compact, "a11y_label"), Some("Saving"));
    assert_eq!(attr(&compact, "class"), Some("spinner spinner-compact"));
    assert_eq!(node_text(&compact), "Saving");
    assert_eq!(attr(&compact, "ewe:on:tap"), None);
}

#[test]
fn spinner_sizes_emit_expected_classes_and_pixel_dimensions() {
    assert_eq!(SpinnerSize::default(), SpinnerSize::Medium);

    for (size, expected_class, expected_px) in [
        (SpinnerSize::XSmall, "spinner-xsmall", "12"),
        (SpinnerSize::Small, "spinner-small", "14"),
        (SpinnerSize::Medium, "spinner-medium", "16"),
        (SpinnerSize::Large, "spinner-large", "24"),
        (SpinnerSize::Custom(64), "spinner-custom", "64"),
    ] {
        assert_eq!(size.pixels().to_string(), expected_px);
        let html = Spinner::new("sized-spinner", "Loading")
            .with_size(size)
            .render();

        assert_eq!(attr(&html, "id"), Some("sized-spinner"));
        assert_eq!(attr(&html, "width"), Some(expected_px));
        assert_eq!(attr(&html, "height"), Some(expected_px));
        assert_eq!(attr(&html, "a11y_label"), Some("Loading"));
        assert_eq!(attr(&html, "ewe:on:tap"), None);
        assert!(has_class(&html, "spinner"));
        assert!(has_class(&html, "spinner-ring"));
        assert!(has_class(&html, "icon-tint"));
        assert!(has_class(&html, "decorative-icon"));
        assert!(has_class(&html, expected_class));
    }

    let compact_indicator = Spinner::new("compact-indicator", "Working")
        .compact()
        .render_indicator();
    assert_eq!(attr(&compact_indicator, "width"), Some("12"));
    assert_eq!(attr(&compact_indicator, "height"), Some("12"));
    assert!(has_class(&compact_indicator, "spinner-xsmall"));

    let default_indicator = Spinner::new("default-indicator", "Working").render_indicator();
    assert_eq!(attr(&default_indicator, "width"), Some("16"));
    assert_eq!(attr(&default_indicator, "height"), Some("16"));
    assert!(has_class(&default_indicator, "spinner-medium"));
}

#[test]
fn spinner_icons_and_easings_emit_expected_assets_and_classes() {
    assert_eq!(SpinnerIcon::default(), SpinnerIcon::Loader);
    assert_eq!(SpinnerEasing::default(), SpinnerEasing::EaseInOut);

    for (icon, expected_asset, expected_class) in [
        (
            SpinnerIcon::Loader,
            "/explorer-media/loader.svg",
            "spinner-icon-loader",
        ),
        (
            SpinnerIcon::LoaderCircle,
            "/explorer-media/loader-circle.svg",
            "spinner-icon-loader-circle",
        ),
    ] {
        let html = Spinner::new("glyph-spinner", "Loading")
            .with_icon(icon)
            .render();
        assert_eq!(attr(&html, "source"), Some(expected_asset));
        assert!(has_class(&html, expected_class));
    }

    for (easing, expected_class) in [
        (SpinnerEasing::EaseInOut, "spinner-eased"),
        (SpinnerEasing::Linear, "spinner-linear"),
        (SpinnerEasing::BounceEaseInOut, "spinner-bounce"),
        (SpinnerEasing::EaseOutQuint, "spinner-ease-out-quint"),
    ] {
        let html = Spinner::new("eased-spinner", "Loading")
            .with_easing(easing)
            .render();
        assert!(has_class(&html, expected_class));
    }
}

#[test]
fn spinner_color_and_utility_classes_append_cleanly_without_empty_tokens() {
    let styled = Spinner::new("styled-spinner", "Loading")
        .with_size(SpinnerSize::Custom(48))
        .with_icon(SpinnerIcon::LoaderCircle)
        .with_easing(SpinnerEasing::BounceEaseInOut)
        .with_color_class("kit-spinner-cyan")
        .with_utility_classes("static-preview custom-hook")
        .render();

    assert_eq!(attr(&styled, "width"), Some("48"));
    assert_eq!(attr(&styled, "height"), Some("48"));
    assert!(has_class(&styled, "spinner-custom"));
    assert!(has_class(&styled, "spinner-icon-loader-circle"));
    assert!(has_class(&styled, "spinner-bounce"));
    assert!(has_class(&styled, "kit-spinner-cyan"));
    assert!(has_class(&styled, "static-preview"));
    assert!(has_class(&styled, "custom-hook"));

    let empty_extras = Spinner::new("clean-spinner", "Loading")
        .with_color_class("")
        .with_utility_classes("")
        .render();
    let class_str = attr(&empty_extras, "class").expect("Spinner class attribute");
    assert!(!class_str.contains("  "));
    assert!(!class_str.ends_with(' '));
}

#[test]
fn spinner_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let indicator = Spinner::new("dir-spinner", "Loading")
            .with_size(SpinnerSize::Medium)
            .with_color_class("kit-spinner-fg")
            .render();
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(indicator);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-spinner"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(child, "a11y_label"), Some("Loading"));
        assert!(has_class(child, "spinner-ring"));
    }
}
