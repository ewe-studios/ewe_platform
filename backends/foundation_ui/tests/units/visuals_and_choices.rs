//! Verify `AvatarGroup`, `Carousel`, `Rating`, and `Stepper` extended rendering APIs.

use std::num::NonZeroUsize;

use foundation_ui::{
    components::{
        visuals::{Avatar, AvatarGroup, AvatarSize, DrawingCommand, DrawingMark},
        Button, Carousel, CarouselAxis, RadioSize, Rating, Step, Stepper,
    },
    shared::carousel::CarouselState,
};
use foundation_ui_traits::{Html, Part};

fn attribute<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| &**value)
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attribute(node, "id") == Some(id) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_id(child, id))
}

fn text_of(node: &Html) -> Option<&str> {
    node.children
        .first()
        .and_then(|child| child.text.as_deref())
}

#[test]
fn avatar_supports_size_utility_classes_and_fallback_icon() {
    let mark = DrawingMark {
        name: "user".to_owned(),
        color: 0xFFFF_FFFF,
        stroke_width: 0.05,
        commands: vec![
            DrawingCommand::Move([0.2, 0.2]),
            DrawingCommand::Line([0.8, 0.8]),
        ],
    };
    let icon_avatar = Avatar::new("user-avatar", "User")
        .with_size(AvatarSize::Small)
        .with_fallback_icon(vec![mark])
        .render(None);
    assert_eq!(attribute(&icon_avatar, "id"), Some("user-avatar"));
    assert_eq!(attribute(&icon_avatar, "a11y_label"), Some("User"));
    assert_eq!(
        attribute(&icon_avatar, "class"),
        Some("icon avatar-placeholder avatar-sm")
    );

    // Invalid or empty marks fall back to initials.
    let initials = Avatar::new("initials-avatar", "Jason Lee")
        .with_size(AvatarSize::Large)
        .with_utility_classes("avatar-initials")
        .with_fallback_icon(Vec::new())
        .render(None);
    assert_eq!(
        attribute(&initials, "class"),
        Some("avatar avatar-fallback avatar-lg avatar-initials")
    );
    assert_eq!(text_of(&initials), Some("JL"));
}

#[test]
fn avatar_group_supports_size_overlap_ellipsis_reversed_and_fallback_icon() {
    let mark = DrawingMark {
        name: "placeholder".to_owned(),
        color: 0xFFFF_FFFF,
        stroke_width: 0.05,
        commands: vec![
            DrawingCommand::Move([0.2, 0.2]),
            DrawingCommand::Line([0.8, 0.8]),
        ],
    };
    let members = [
        (Avatar::new("m-1", "Ada Lee"), Some("a.png".into())),
        (Avatar::new("m-2", "Ben Ray"), None),
        (Avatar::new("m-3", "Cam Wu"), Some("c.png".into())),
        (Avatar::new("m-4", "Dan Yu"), None),
    ];
    let view = AvatarGroup::new("team", NonZeroUsize::new(3).expect("Non-zero"))
        .with_size(AvatarSize::Medium)
        .with_overlap()
        .with_ellipsis("team-ellipsis")
        .with_reversed()
        .with_fallback_icon(vec![mark])
        .with_utility_classes("avatar-portraits")
        .render(&members);

    assert_eq!(attribute(&view, "id"), Some("team"));
    assert_eq!(attribute(&view, "class"), Some("avatar-group avatar-portraits"));
    let ids = view
        .children
        .iter()
        .map(|child| attribute(child, "id"))
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        vec![
            Some("team-ellipsis"),
            Some("m-3"),
            Some("m-2"),
            Some("m-1"),
        ]
    );

    let ellipsis = find_by_id(&view, "team-ellipsis").expect("Ellipsis item");
    assert_eq!(
        attribute(ellipsis, "class"),
        Some("avatar avatar-fallback avatar-md avatar-dots")
    );
    assert_eq!(text_of(ellipsis), Some("⋯"));

    let first = find_by_id(&view, "m-1").expect("First member");
    assert_eq!(attribute(first, "class"), Some("avatar avatar-md"));

    let second = find_by_id(&view, "m-2").expect("Second member");
    assert_eq!(
        attribute(second, "class"),
        Some("icon avatar-placeholder avatar-md avatar-overlap-md")
    );

    let third = find_by_id(&view, "m-3").expect("Third member");
    assert_eq!(
        attribute(third, "class"),
        Some("avatar avatar-md avatar-overlap-md")
    );
}

#[test]
fn carousel_render_viewport_builds_controls_tooltips_and_pagination_dots() {
    let previous = Button::new("demo-previous", "Previous", "host:act")
        .with_value("demo-previous")
        .with_utility_classes("kit-btn");
    let next = Button::new("demo-next", "Next", "host:act")
        .with_value("demo-next")
        .with_utility_classes("kit-btn");
    let prev_icon = Html::view_element("Image", vec![("id".into(), "prev-glyph".into())], false);
    let dots = (1..=3)
        .map(|index| {
            let dot = Button::new(format!("demo-page-{index}"), index.to_string(), "host:act")
                .with_value(format!("demo-page-{index}"))
                .with_utility_classes("dot");
            (dot, format!("Go to slide {index}").into())
        })
        .collect();

    let carousel = Carousel::new("demo", "Demo carousel", previous, next)
        .with_items(CarouselAxis::Horizontal, NonZeroUsize::MIN)
        .with_gap(4)
        .with_frame("kit-frame", 12)
        .with_viewport_classes("kit-track")
        .with_controls_classes("kit-controls")
        .with_arrow_wrapper_classes("hover-group")
        .with_disabled_control_class("is-dim")
        .with_previous_content(prev_icon)
        .with_previous_tooltip("Previous slide", None)
        .with_next_tooltip("Next project", Some("Next project".into()))
        .with_pagination_dots(dots, "is-current");

    let items = (1..=3)
        .map(|index| Html::view_element("Stack", vec![("id".into(), format!("slide-{index}").into())], false))
        .collect();
    let footer = Html::view_element("Text", vec![("id".into(), "demo-footer".into())], false);

    let frame = carousel.render_viewport(CarouselState::default(), items, Some(footer));
    assert_eq!(attribute(&frame, "id"), Some("demo-frame"));
    assert_eq!(
        attribute(&frame, "class"),
        Some("kit-frame carousel-horizontal")
    );
    assert_eq!(attribute(&frame, "spacing"), Some("12"));

    let group = find_by_id(&frame, "demo-group").expect("Controls group");
    assert_eq!(
        attribute(group, "class"),
        Some("carousel-controls-x kit-controls")
    );

    let viewport = find_by_id(&frame, "demo").expect("Viewport track");
    assert!(attribute(viewport, "class")
        .expect("Viewport class")
        .contains("carousel-gap-4 kit-track"));

    let prev_btn = find_by_id(&frame, "demo-previous").expect("Previous button");
    assert_eq!(attribute(prev_btn, "enabled"), Some("false"));
    let prev_class = attribute(prev_btn, "class").expect("Previous class");
    assert!(prev_class.contains("carousel-previous"));
    assert!(prev_class.contains("is-dim"));
    assert!(find_by_id(&frame, "prev-glyph").is_some());

    let next_btn = find_by_id(&frame, "demo-next").expect("Next button");
    assert_eq!(attribute(next_btn, "enabled"), Some("true"));
    assert_eq!(attribute(next_btn, "a11y_label"), Some("Next project"));
    let next_tip = find_by_id(&frame, "demo-next-tooltip").expect("Next tooltip");
    assert_eq!(text_of(next_tip), Some("Next project"));
    assert_eq!(
        attribute(next_tip, "class"),
        Some(
            "tooltip desktop-overlay-trigger popup-anchor-demo-next popup-bottom-center tooltip-delay-500"
        )
    );

    let dot_1 = find_by_id(&frame, "demo-page-1").expect("First dot");
    assert_eq!(attribute(dot_1, "checked"), Some("true"));
    assert_eq!(attribute(dot_1, "a11y_label"), Some("Go to slide 1"));
    assert_eq!(attribute(dot_1, "class"), Some("dot is-current"));

    let dot_2 = find_by_id(&frame, "demo-page-2").expect("Second dot");
    assert_eq!(attribute(dot_2, "checked"), Some("false"));
    assert_eq!(attribute(dot_2, "class"), Some("dot"));

    assert!(find_by_id(&frame, "demo-footer").is_some());
}

#[test]
fn rating_supports_star_icons_cumulative_selection_and_custom_icons() {
    let labels = ["One", "Two", "Three", "Four", "Five"].map(Into::into);
    let rating = Rating::new("stars", "Rate item", "host:rate", labels)
        .with_spacing(0)
        .with_id_values()
        .with_property_updates()
        .with_action_state()
        .with_cumulative_selection()
        .with_star_icons("fill.svg", "empty.svg", "rating-gold", "rating-outline", 20);

    let view = rating.render(3, true);
    assert_eq!(attribute(&view, "spacing"), Some("0"));

    let star_3 = find_by_id(&view, "stars-3").expect("Third star");
    assert_eq!(attribute(star_3, "value"), Some("stars-3"));
    assert_eq!(attribute(star_3, "checked"), Some("true"));
    assert_eq!(attribute(star_3, "ewe:on:tap"), Some("host:rate"));
    assert_eq!(attribute(star_3, "width"), Some("20"));
    assert_eq!(attribute(star_3, "height"), Some("20"));
    assert_eq!(star_3.parts, [Part::state_marker(0)]);

    let icon_3 = find_by_id(star_3, "stars-3-icon").expect("Third star icon");
    assert_eq!(attribute(icon_3, "source"), Some("fill.svg"));
    assert_eq!(attribute(icon_3, "class"), Some("icon icon-tint rating-gold"));
    assert_eq!(attribute(icon_3, "width"), Some("16"));

    let star_4 = find_by_id(&view, "stars-4").expect("Fourth star");
    assert_eq!(attribute(star_4, "checked"), Some("false"));
    let icon_4 = find_by_id(star_4, "stars-4-icon").expect("Fourth star icon");
    assert_eq!(attribute(icon_4, "source"), Some("empty.svg"));
    assert_eq!(
        attribute(icon_4, "class"),
        Some("icon icon-tint rating-outline")
    );

    let custom = Rating::new("custom", "Custom", "host:rate", ["1", "2"].map(Into::into))
        .with_cumulative_selection()
        .render_with_icons(1, true, |index, filled| {
            Html::view_element(
                "Text",
                vec![(
                    "id".into(),
                    format!("custom-icon-{index}-{}", if filled { "on" } else { "off" }).into(),
                )],
                false,
            )
        });
    assert!(find_by_id(&custom, "custom-icon-0-on").is_some());
    assert!(find_by_id(&custom, "custom-icon-1-off").is_some());
}

#[test]
fn stepper_supports_size_classes_utility_classes_and_step_descriptions() {
    let steps = vec![
        Step::new("step-1", "Order", true).with_description("Details for step 1."),
        Step::new("step-2", "Ship", false).with_description("Details for step 2."),
    ];
    let view = Stepper::new("checkout", "Checkout", "host:step", steps)
        .with_size(RadioSize::Small)
        .with_utility_classes("explorer-wrapping-row")
        .render("step-1", false);

    assert_eq!(attribute(&view, "id"), Some("checkout"));
    assert_eq!(attribute(&view, "axis"), Some("horizontal"));
    assert_eq!(
        attribute(&view, "class"),
        Some("ewe-radio-group explorer-wrapping-row")
    );

    let step_1 = find_by_id(&view, "step-1").expect("Step 1");
    assert_eq!(attribute(step_1, "checked"), Some("true"));
    assert_eq!(attribute(step_1, "enabled"), Some("true"));
    assert_eq!(attribute(step_1, "class"), Some("radio-size-small"));
    let desc_1 = find_by_id(step_1, "step-1-description").expect("Step 1 description");
    assert_eq!(text_of(desc_1), Some("Details for step 1."));

    let step_2 = find_by_id(&view, "step-2").expect("Step 2");
    assert_eq!(attribute(step_2, "checked"), Some("false"));
    assert_eq!(attribute(step_2, "enabled"), Some("false"));
    assert_eq!(attribute(step_2, "class"), Some("radio-size-small"));
    let desc_2 = find_by_id(step_2, "step-2-description").expect("Step 2 description");
    assert_eq!(text_of(desc_2), Some("Details for step 2."));
}
