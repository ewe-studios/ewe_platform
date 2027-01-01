//! Verify `Picture` rendering, sources, utility classes, fallback descriptions, accessibility, and directionality.

use foundation_ui::components::Picture;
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
fn picture_renders_image_element_with_source_alt_and_no_tap_handler() {
    let html =
        Picture::new("image-svg", "Python and Rust artwork").render("/explorer-media/sdk.svg");

    assert_eq!(html.tag.as_ref().and_then(|t| t.name()), Some("Image"));
    assert_eq!(attr(&html, "id"), Some("image-svg"));
    assert_eq!(attr(&html, "a11y_label"), Some("Python and Rust artwork"));
    assert_eq!(attr(&html, "source"), Some("/explorer-media/sdk.svg"));
    assert_eq!(attr(&html, "class"), None);
    assert_eq!(attr(&html, "ewe:on:tap"), None);
    assert_eq!(html.children.len(), 0);
}

#[test]
fn picture_applies_fit_radius_and_dimension_utility_classes() {
    let html = Picture::new("hero-photo", "Mountain landscape")
        .with_utility_classes("kit-image-svg object-contain rounded-lg w-64 h-40")
        .render("https://example.invalid/assets/yosemite.png");

    assert_eq!(attr(&html, "id"), Some("hero-photo"));
    assert_eq!(attr(&html, "a11y_label"), Some("Mountain landscape"));
    assert_eq!(
        attr(&html, "source"),
        Some("https://example.invalid/assets/yosemite.png")
    );
    assert!(has_class(&html, "kit-image-svg"));
    assert!(has_class(&html, "object-contain"));
    assert!(has_class(&html, "rounded-lg"));
    assert!(has_class(&html, "w-64"));
    assert!(has_class(&html, "h-40"));
    assert_eq!(attr(&html, "ewe:on:tap"), None);
}

#[test]
fn picture_with_description_renders_image_and_caption_when_source_exists() {
    let html = Picture::new("image-sample", "Blue magnifying glass")
        .with_utility_classes("explorer-image-svg")
        .render_with_description(
            Some("/explorer-media/search.svg".into()),
            "image-description",
        );

    assert_eq!(html.tag.as_ref().and_then(|t| t.name()), Some("Stack"));
    assert_eq!(attr(&html, "class"), Some("picture-with-description"));
    assert_eq!(html.children.len(), 2);

    let image = &html.children[0];
    assert_eq!(image.tag.as_ref().and_then(|t| t.name()), Some("Image"));
    assert_eq!(attr(image, "id"), Some("image-sample"));
    assert_eq!(attr(image, "a11y_label"), Some("Blue magnifying glass"));
    assert_eq!(attr(image, "source"), Some("/explorer-media/search.svg"));
    assert!(has_class(image, "explorer-image-svg"));

    let description = &html.children[1];
    assert_eq!(
        description.tag.as_ref().and_then(|t| t.name()),
        Some("Text")
    );
    assert_eq!(attr(description, "id"), Some("image-description"));
    assert_eq!(node_text(description), "Blue magnifying glass");
}

#[test]
fn picture_with_description_omits_image_when_source_is_missing_as_fallback() {
    let html = Picture::new("missing-sample", "Fallback artwork description")
        .with_utility_classes("kit-image-svg")
        .render_with_description(None, "missing-description");

    assert_eq!(html.tag.as_ref().and_then(|t| t.name()), Some("Stack"));
    assert_eq!(attr(&html, "class"), Some("picture-with-description"));
    assert_eq!(html.children.len(), 1);

    let description = &html.children[0];
    assert_eq!(
        description.tag.as_ref().and_then(|t| t.name()),
        Some("Text")
    );
    assert_eq!(attr(description, "id"), Some("missing-description"));
    assert_eq!(node_text(description), "Fallback artwork description");
}

#[test]
fn picture_supports_empty_decorative_alt_and_reusable_builder() {
    let picture = Picture::new("decorative-img", "").with_utility_classes("kit-image-preview");

    let first = picture.render("/explorer-media/sdk.svg");
    let second = picture.render("/explorer-media/search.svg");

    assert_eq!(attr(&first, "a11y_label"), Some(""));
    assert_eq!(attr(&first, "source"), Some("/explorer-media/sdk.svg"));
    assert!(has_class(&first, "kit-image-preview"));

    assert_eq!(attr(&second, "a11y_label"), Some(""));
    assert_eq!(attr(&second, "source"), Some("/explorer-media/search.svg"));
    assert!(has_class(&second, "kit-image-preview"));
}

#[test]
fn picture_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let image = Picture::new("dir-image", "Artwork preview")
            .with_utility_classes("kit-image-svg")
            .render("/explorer-media/sdk.svg");
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(image);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-image"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(child, "a11y_label"), Some("Artwork preview"));
        assert_eq!(attr(child, "source"), Some("/explorer-media/sdk.svg"));
        assert!(has_class(child, "kit-image-svg"));
    }
}
