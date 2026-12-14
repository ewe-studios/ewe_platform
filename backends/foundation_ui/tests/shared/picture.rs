use foundation_ui::components::Picture;

// WHY: A missing source must still leave the chart description available.
// WHAT: A known failure renders the named text without an empty image node.
#[test]
fn picture_renders_a_named_description_when_the_source_is_unavailable() {
    let picture = Picture::new("trend-chart", "Visits rise over five days.");
    let view = picture.render_with_description(None, "trend-description");

    assert_eq!(view.children.len(), 1);
    let description = &view.children[0];
    assert_eq!(
        description.tag.as_ref().and_then(|tag| tag.name()),
        Some("Text")
    );
    assert!(description
        .attributes
        .iter()
        .any(|(key, value)| { key.name() == Some("id") && value.as_ref() == "trend-description" }));
    assert_eq!(
        description.children[0].text.as_ref().unwrap().as_ref(),
        "Visits rise over five days."
    );
}

// WHY: A rendered chart needs caller-provided styling and a persistent description.
// WHAT: Keep the source, image label, and utility class when the chart is available.
#[test]
fn picture_keeps_its_source_and_visible_description_together() {
    let picture = Picture::new("trend-chart", "Visits rise over five days.")
        .with_utility_classes("chart-picture");
    let view = picture.render_with_description(Some("trend.png".into()), "trend-description");

    let [image, description] = view.children.as_slice() else {
        panic!("Expected the image and its description");
    };
    assert_eq!(image.tag.as_ref().and_then(|tag| tag.name()), Some("Image"));
    for (name, expected) in [
        ("id", "trend-chart"),
        ("source", "trend.png"),
        ("a11y_label", "Visits rise over five days."),
        ("class", "chart-picture"),
    ] {
        assert!(image
            .attributes
            .iter()
            .any(|(key, value)| { key.name() == Some(name) && value.as_ref() == expected }));
    }
    assert_eq!(
        description.children[0].text.as_ref().unwrap().as_ref(),
        "Visits rise over five days."
    );
}
