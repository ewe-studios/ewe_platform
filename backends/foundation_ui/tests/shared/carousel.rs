use std::num::NonZeroUsize;

use foundation_ui::{
    components::{Button, Carousel, CarouselAxis, Picture, Tab},
    shared::carousel::{CarouselDirection, CarouselState},
};
use foundation_ui_traits::{Html, Part};

fn attribute<'a>(view: &'a Html, name: &str) -> Option<&'a str> {
    view.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

fn child_named<'a>(view: &'a Html, name: &str) -> Option<&'a Html> {
    if attribute(view, "id") == Some(name) {
        return Some(view);
    }
    view.children
        .iter()
        .find_map(|child| child_named(child, name))
}

// WHY: A user can browse a named sequence using the controls the host renders.
// WHAT: The initial view shows only the active item and enables only Next.
#[test]
fn carousel_renders_the_active_item_and_available_action() {
    let previous = Button::new("previous-image", "Previous", "host:previous");
    let next = Button::new("next-image", "Next", "host:next");
    let carousel = Carousel::new("charts", "Chart sequence", previous, next);
    let items = [
        Picture::new("first", "First chart").render("first.png"),
        Picture::new("second", "Second chart").render("second.png"),
    ];
    let mut position = Html::view_element("Text", vec![("id".into(), "position".into())], false);
    position.text = Some("Image 1 of 2".into());
    let view = carousel.render(CarouselState::default(), &items, position);

    assert_eq!(attribute(&view, "id"), Some("charts"));
    assert_eq!(attribute(&view, "a11y_label"), Some("Chart sequence"));
    assert_eq!(
        attribute(child_named(&view, "first").unwrap(), "source"),
        Some("first.png")
    );
    assert!(child_named(&view, "second").is_none());
    assert_eq!(
        child_named(&view, "position")
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .as_ref(),
        "Image 1 of 2"
    );
    assert_eq!(
        attribute(child_named(&view, "previous-image").unwrap(), "enabled"),
        Some("false")
    );
    assert_eq!(
        attribute(child_named(&view, "previous-image").unwrap(), "ewe:on:tap"),
        None
    );
    assert_eq!(
        attribute(child_named(&view, "next-image").unwrap(), "ewe:on:tap"),
        Some("host:next")
    );
}

// WHY: A looping carousel keeps the edge control available.
// WHAT: The first item can navigate backward to the last item.
#[test]
fn looping_carousel_enables_previous_on_the_first_item() {
    let previous = Button::new("previous-image", "Previous", "host:previous");
    let next = Button::new("next-image", "Next", "host:next");
    let carousel = Carousel::new("charts", "Chart sequence", previous, next).with_looping(true);
    let items = [Html::text("First item"), Html::text("Second item")];
    let state = CarouselState::default();
    assert_eq!(
        carousel.destination(state, items.len(), CarouselDirection::Previous),
        Some(1)
    );

    let view = carousel.render(state, &items, Html::text("Image 1 of 2"));
    assert_eq!(
        attribute(child_named(&view, "previous-image").unwrap(), "ewe:on:tap"),
        Some("host:previous")
    );
}

// WHY: A vertical multi-item layout starts at the active item in reading order.
// WHAT: Show the active and following items without rendering the previous item.
#[test]
fn vertical_carousel_places_multiple_items_from_the_active_position() {
    let previous = Button::new("previous-image", "Previous", "host:previous");
    let next = Button::new("next-image", "Next", "host:next");
    let carousel = Carousel::new("charts", "Chart sequence", previous, next)
        .with_items(CarouselAxis::Vertical, NonZeroUsize::new(2).unwrap());
    let items = ["first", "second", "third"]
        .map(|name| Html::view_element("Text", vec![("id".into(), name.into())], false));
    let mut state = CarouselState::default();
    assert!(state.select(1, items.len()));
    let view = carousel.render(state, &items, Html::text("Image 2 of 3"));
    let content = &view.children[0];

    assert_eq!(attribute(content, "axis"), Some("vertical"));
    assert_eq!(
        content
            .children
            .iter()
            .map(|item| attribute(item, "id"))
            .collect::<Vec<_>>(),
        [Some("second"), Some("third")]
    );
    assert!(child_named(&view, "first").is_none());
}

// WHY: A pagination control needs an action value and a selected state.
// WHAT: Only the active item is selected and missing items have no page control.
#[test]
fn carousel_pagination_renders_the_active_page_and_excludes_missing_items() {
    let previous = Button::new("previous-image", "Previous", "host:previous");
    let next = Button::new("next-image", "Next", "host:next");
    let carousel = Carousel::new("charts", "Chart sequence", previous, next).with_pagination(vec![
        (
            Tab::new("page-first", "1", "host:select-page"),
            "first".into(),
        ),
        (
            Tab::new("page-second", "2", "host:select-page"),
            "second".into(),
        ),
        (
            Tab::new("page-third", "3", "host:select-page"),
            "third".into(),
        ),
    ]);
    let items = [Html::text("First item"), Html::text("Second item")];
    let mut carousel_state = CarouselState::default();
    assert!(carousel_state.select(1, items.len()));
    let view = carousel.render(carousel_state, &items, Html::text("Image 2 of 2"));
    let first = child_named(&view, "page-first").unwrap();
    let second = child_named(&view, "page-second").unwrap();

    assert_eq!(attribute(first, "checked"), Some("false"));
    assert_eq!(attribute(second, "checked"), Some("true"));
    assert_eq!(attribute(second, "value"), Some("second"));
    assert_eq!(attribute(second, "ewe:on:tap"), Some("host:select-page"));
    assert!(child_named(&view, "page-third").is_none());
}

// WHY: A remote pagination action needs the signed state of its own view.
// WHAT: A pagination control retains the requested state marker inside the carousel.
#[test]
fn carousel_page_preserves_signed_action_state() {
    let previous = Button::new("previous-image", "Previous", "server:previous");
    let next = Button::new("next-image", "Next", "server:next");
    let page = Tab::new("page-first", "1", "server:select-page").with_action_state();
    let carousel = Carousel::new("charts", "Chart sequence", previous, next)
        .with_pagination(vec![(page, "first".into())]);
    let items = [Html::text("First item")];
    let view = carousel.render(CarouselState::default(), &items, Html::text("Image 1 of 1"));
    assert_eq!(
        child_named(&view, "page-first").unwrap().parts,
        [Part::state_marker(0)]
    );
}

#[test]
fn named_track_keeps_all_cards_and_bounds_the_last_visible_group() {
    let mut state = CarouselState::default();
    assert!(state.select(4, 5));
    let cards = (1..=5).map(|i| Html::text(format!("Card {i}"))).collect();
    let viewport = Carousel::viewport(
        "cards",
        CarouselAxis::Horizontal,
        state,
        NonZeroUsize::new(3).unwrap(),
        4,
        false,
        cards,
    );
    assert_eq!(attribute(&viewport, "id"), Some("cards"));
    assert_eq!(viewport.children.len(), 5);
    let classes = attribute(&viewport, "class").unwrap();
    assert!(classes.contains("carousel-position-2"));
    assert!(classes.contains("carousel-gap-4"));
    assert!(!classes.contains("carousel-loop"));
}
