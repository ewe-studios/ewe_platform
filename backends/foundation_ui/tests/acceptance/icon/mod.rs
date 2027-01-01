//! Verify `Icon` asset glyphs, inline drawings, sizing, rotation, tones, accessibility, and direction neutrality.

use foundation_ui::components::visuals::{DrawingCommand, DrawingMark, Icon};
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

#[test]
fn icon_asset_renders_image_with_label_and_base_class() {
    let icon = Icon::new("icon-set-info", "Info").render("/explorer-media/info.svg");

    assert_eq!(icon.tag.as_ref().and_then(|tag| tag.name()), Some("Image"));
    assert_eq!(attr(&icon, "id"), Some("icon-set-info"));
    assert_eq!(attr(&icon, "a11y_label"), Some("Info"));
    assert_eq!(attr(&icon, "source"), Some("/explorer-media/info.svg"));
    assert!(has_class(&icon, "icon"));
    assert_eq!(attr(&icon, "width"), None);
    assert_eq!(attr(&icon, "height"), None);
    assert_eq!(attr(&icon, "ewe:on:tap"), None);
}

#[test]
fn icon_size_and_utility_classes_apply_to_asset_and_inline_glyphs() {
    let asset = Icon::new("icon-color-maximize", "Maximize")
        .with_size(24)
        .with_utility_classes("icon-tint kit-icon-green")
        .render("/explorer-media/maximize.svg");

    assert_eq!(attr(&asset, "width"), Some("24"));
    assert_eq!(attr(&asset, "height"), Some("24"));
    assert!(has_class(&asset, "icon"));
    assert!(has_class(&asset, "icon-tint"));
    assert!(has_class(&asset, "kit-icon-green"));
    assert_eq!(attr(&asset, "a11y_label"), Some("Maximize"));

    let inline_default = Icon::new("icon-inline-default", "Search")
        .render_inline(Icon::search_marks(0x1717_17FF))
        .expect("Valid search marks render inline");
    assert_eq!(
        inline_default.tag.as_ref().and_then(|tag| tag.name()),
        Some("DrawingSurface")
    );
    assert_eq!(attr(&inline_default, "width"), Some("24"));
    assert_eq!(attr(&inline_default, "height"), Some("24"));
    assert_eq!(attr(&inline_default, "a11y_label"), Some("Search"));
    assert!(has_class(&inline_default, "icon"));
    assert!(attr(&inline_default, "drawing").is_some());

    let inline_small = Icon::new("icon-svg-small", "")
        .with_size(14)
        .with_utility_classes("kit-icon-ink")
        .render_inline(Icon::search_marks(0x1717_17FF))
        .expect("Valid small search marks render inline");
    assert_eq!(attr(&inline_small, "width"), Some("14"));
    assert_eq!(attr(&inline_small, "height"), Some("14"));
    assert_eq!(attr(&inline_small, "a11y_label"), Some(""));
    assert!(has_class(&inline_small, "icon"));
    assert!(has_class(&inline_small, "kit-icon-ink"));
}

#[test]
fn icon_decorative_role_keeps_empty_accessibility_label() {
    let decorative_asset = Icon::new("icon-btn-muted-glyph", "")
        .with_size(24)
        .with_utility_classes("icon-tint kit-icon-muted")
        .render("/explorer-media/heart.svg");
    assert_eq!(attr(&decorative_asset, "a11y_label"), Some(""));
    assert!(has_class(&decorative_asset, "kit-icon-muted"));

    let decorative_inline = Icon::new("icon-search-glyph", "")
        .with_size(16)
        .render_inline(Icon::search_marks(0x1717_17FF))
        .expect("Decorative inline glyph renders");
    assert_eq!(attr(&decorative_inline, "a11y_label"), Some(""));
}

#[test]
fn icon_search_and_arrow_marks_produce_expected_geometry_and_rotation() {
    let search = Icon::search_marks(0x1717_17FF);
    assert_eq!(search.len(), 2);
    assert_eq!(search[0].name, "search-lens");
    assert_eq!(search[0].commands.len(), 6);
    assert_eq!(search[1].name, "search-handle");
    assert_eq!(search[1].commands.len(), 2);

    let arrow = Icon::arrow_up_marks(0x1717_17FF);
    assert_eq!(arrow.len(), 2);
    assert_eq!(arrow[0].name, "arrow-head");
    assert_eq!(arrow[1].name, "arrow-shaft");

    let rotated = Icon::rotate_marks(&arrow, 90.0);
    let DrawingCommand::Move(start) = rotated[1].commands[0] else {
        panic!("Expected Move command at start of arrow-shaft");
    };
    let DrawingCommand::Line(end) = rotated[1].commands[1] else {
        panic!("Expected Line command at end of arrow-shaft");
    };
    assert!(
        end[0] > start[0],
        "90-degree clockwise rotation points shaft to the right: {start:?} -> {end:?}"
    );
    assert!(
        (end[1] - start[1]).abs() < 1e-4,
        "90-degree rotated shaft stays horizontal: {start:?} -> {end:?}"
    );

    let unchanged_zero = Icon::rotate_marks(&arrow, 0.0);
    assert_eq!(unchanged_zero[1].commands, arrow[1].commands);
    let unchanged_nan = Icon::rotate_marks(&arrow, f32::NAN);
    assert_eq!(unchanged_nan[1].commands, arrow[1].commands);

    let rendered_rotated = Icon::new("icon-clone-arrow", "")
        .with_size(24)
        .with_rotation_deg(90.0)
        .render_inline(arrow)
        .expect("Rotated arrow renders inline");
    assert_eq!(
        rendered_rotated.tag.as_ref().and_then(|tag| tag.name()),
        Some("DrawingSurface")
    );
    assert_eq!(attr(&rendered_rotated, "width"), Some("24"));
    assert_eq!(attr(&rendered_rotated, "height"), Some("24"));
}

#[test]
fn icon_render_inline_rejects_empty_or_invalid_marks() {
    assert!(Icon::new("empty-inline", "")
        .render_inline(Vec::new())
        .is_none());

    let invalid_mark = DrawingMark {
        name: "invalid".to_owned(),
        color: 0x1717_17FF,
        stroke_width: 0.0,
        commands: vec![DrawingCommand::Move([f32::NAN, 0.5])],
    };
    assert!(Icon::new("invalid-inline", "")
        .render_inline(vec![invalid_mark])
        .is_none());
}

#[test]
fn icon_preserves_direction_neutral_output_in_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let icon = Icon::new("dir-icon", "Globe")
            .with_size(18)
            .with_utility_classes("icon-tint kit-icon-ink")
            .render("/explorer-media/globe.svg");
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(icon);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-icon"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(child, "width"), Some("18"));
        assert!(has_class(child, "icon"));
    }
}
