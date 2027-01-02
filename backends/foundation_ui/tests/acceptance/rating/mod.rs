//! Verify `Rating` contracts, star icon rendering, selection modes, and Explorer gallery state.

use foundation_ui::components::Rating;
use foundation_ui_traits::{Html, HtmlTag, Part};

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

fn five_labels() -> [&'static str; 5] {
    [
        "Rate 1 out of 5",
        "Rate 2 out of 5",
        "Rate 3 out of 5",
        "Rate 4 out of 5",
        "Rate 5 out of 5",
    ]
}

#[test]
fn rating_default_renders_horizontal_group_with_single_selected_option() {
    let view = Rating::new("score", "Score", "host:rate", five_labels().map(Into::into))
        .with_spacing(6)
        .render(3, true);

    assert_eq!(view.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&view, "id"), Some("score"));
    assert_eq!(attr(&view, "a11y_label"), Some("Score"));
    assert_eq!(attr(&view, "axis"), Some("horizontal"));
    assert_eq!(attr(&view, "spacing"), Some("6"));
    assert_eq!(view.children.len(), 5);

    for index in 1..=5 {
        let id = format!("score-{index}");
        let item = find_by_id(&view, &id).expect("Rating option");
        assert_eq!(item.tag, Some(HtmlTag::from_name("Radio")));
        assert_eq!(attr(item, "value"), Some(index.to_string().as_str()));
        assert_eq!(attr(item, "a11y_label"), Some(five_labels()[index - 1]));
        assert_eq!(attr(item, "enabled"), Some("true"));
        if index == 3 {
            assert_eq!(attr(item, "checked"), Some("true"));
            assert_eq!(attr(item, "ewe:on:tap"), None);
        } else {
            assert_eq!(attr(item, "checked"), Some("false"));
            assert_eq!(attr(item, "ewe:on:tap"), Some("host:rate"));
        }
    }
}

#[test]
fn rating_zero_value_leaves_all_options_unchecked() {
    let view = Rating::new(
        "empty-score",
        "Empty score",
        "host:rate",
        five_labels().map(Into::into),
    )
    .with_cumulative_selection()
    .render(0, true);

    for index in 1..=5 {
        let id = format!("empty-score-{index}");
        let item = find_by_id(&view, &id).expect("Rating option");
        assert_eq!(attr(item, "checked"), Some("false"));
        assert_eq!(attr(item, "ewe:on:tap"), Some("host:rate"));
    }
}

#[test]
fn rating_cumulative_id_values_property_updates_and_action_state() {
    let view = Rating::new(
        "rating-stars",
        "Default",
        "host:rate",
        five_labels().map(Into::into),
    )
    .with_spacing(0)
    .with_id_values()
    .with_property_updates()
    .with_action_state()
    .with_cumulative_selection()
    .render(3, true);

    assert_eq!(attr(&view, "spacing"), Some("0"));
    for index in 1..=5 {
        let id = format!("rating-stars-{index}");
        let item = find_by_id(&view, &id).expect("Rating star option");
        assert_eq!(attr(item, "value"), Some(id.as_str()));
        assert_eq!(
            attr(item, "checked"),
            Some(if index <= 3 { "true" } else { "false" })
        );
        assert_eq!(attr(item, "enabled"), Some("true"));
        assert_eq!(attr(item, "ewe:on:tap"), Some("host:rate"));
        assert_eq!(item.parts, [Part::state_marker(0)]);
    }
}

#[test]
fn rating_disabled_suppresses_taps_and_state_markers() {
    let view = Rating::new(
        "rating-disabled",
        "Disabled",
        "host:rate",
        five_labels().map(Into::into),
    )
    .with_id_values()
    .with_property_updates()
    .with_action_state()
    .with_cumulative_selection()
    .render(2, false);

    for index in 1..=5 {
        let id = format!("rating-disabled-{index}");
        let item = find_by_id(&view, &id).expect("Disabled rating star option");
        assert_eq!(
            attr(item, "checked"),
            Some(if index <= 2 { "true" } else { "false" })
        );
        assert_eq!(attr(item, "enabled"), Some("false"));
        assert_eq!(attr(item, "ewe:on:tap"), None);
        assert_eq!(item.parts, []);
    }
}

#[test]
fn rating_star_icons_apply_filled_empty_assets_classes_and_sizes() {
    let view = Rating::new(
        "rating-green",
        "Color",
        "host:rate",
        five_labels().map(Into::into),
    )
    .with_cumulative_selection()
    .with_star_icons(
        "/explorer-media/star-fill.svg",
        "/explorer-media/star.svg",
        "rating-green",
        "rating-outline",
        28,
    )
    .render(3, true);

    for index in 1..=5 {
        let id = format!("rating-green-{index}");
        let icon_id = format!("{id}-icon");
        let item = find_by_id(&view, &id).expect("Star item");
        assert!(has_class(item, "rating-star"));
        assert!(has_class(item, "rating-green"));
        assert_eq!(attr(item, "width"), Some("28"));
        assert_eq!(attr(item, "height"), Some("28"));

        let icon = find_by_id(item, &icon_id).expect("Star icon child");
        assert_eq!(attr(icon, "width"), Some("24"));
        assert_eq!(attr(icon, "height"), Some("24"));
        assert!(has_class(icon, "icon-tint"));
        if index <= 3 {
            assert!(has_class(icon, "rating-green"));
            assert_eq!(attr(icon, "source"), Some("/explorer-media/star-fill.svg"));
        } else {
            assert!(has_class(icon, "rating-outline"));
            assert_eq!(attr(icon, "source"), Some("/explorer-media/star.svg"));
        }
    }
}

#[test]
fn rating_render_with_icons_supplies_custom_children_for_each_index() {
    let view = Rating::new(
        "custom-rating",
        "Custom",
        "host:rate",
        ["One", "Two", "Three"].map(Into::into),
    )
    .with_spacing(4)
    .with_cumulative_selection()
    .render_with_icons(2, true, |index, filled| {
        let id = format!("custom-glyph-{}", index + 1);
        let label = if filled { "filled" } else { "empty" };
        foundation_ui_runtime::html! {<Text id={id}>{label}</Text>}
    });

    assert_eq!(attr(&view, "spacing"), Some("4"));
    assert_eq!(view.children.len(), 3);
    for (index, expected) in [(1, "filled"), (2, "filled"), (3, "empty")] {
        let item = find_by_id(&view, &format!("custom-rating-{index}")).expect("Custom option");
        let glyph = find_by_id(item, &format!("custom-glyph-{index}")).expect("Custom glyph");
        let text = glyph
            .children
            .iter()
            .find_map(|child| child.text.as_deref())
            .or(glyph.text.as_deref());
        assert_eq!(text, Some(expected));
    }
}
