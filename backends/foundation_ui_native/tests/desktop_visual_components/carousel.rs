use std::{num::NonZeroUsize, sync::Mutex};

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{language::LayoutDirection, Button, Carousel, CarouselAxis, Picture},
    shared::carousel::{CarouselDirection, CarouselState},
};
use foundation_ui_native::{
    desktop::{DesktopCarouselKey, DesktopView},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use super::named;

const ADVANCE: &str = "host:visual_fixture_next_picture";
const RETREAT: &str = "host:visual_fixture_previous_picture";

// WHY: Touch and trackpad users need the same adjacent items as keyboard users.
// WHAT: A completed swipe moves once. Cross-axis and cancelled swipes do not move.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn desktop_carousel_swipe_dispatches_once_on_completion() {
    use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};
    use gpui::{ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(FixtureState(Mutex::new(CarouselState::default())));
    let mut actions = ActionRegistry::new();
    actions.register(Open).unwrap();
    actions.register(Advance).unwrap();
    actions.register(Retreat).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let first = decode(core.open_index::<Open>().await.unwrap());
    let mut host = HeadlessDesktop::open_with_core(first, Some(core), size(px(320.), px(240.)));
    let input = |host: &mut HeadlessDesktop, source, touch_phase, x, y| {
        let position = host
            .named_bounds("charts")
            .expect("Measure the carousel")
            .center();
        host.scroll_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(x), px(y))),
            modifiers: gpui::Modifiers::default(),
            touch_phase,
            source,
        });
    };
    let touch = |host: &mut HeadlessDesktop, phase, x, y| {
        input(host, ScrollSource::Touch, phase, x, y);
    };
    touch(&mut host, TouchPhase::Started, 0., 0.);
    touch(&mut host, TouchPhase::Moved, 0., -180.);
    touch(&mut host, TouchPhase::Ended, 0., 0.);
    assert_eq!(
        host.named_text("image-position").as_deref(),
        Some("Image 1 of 3")
    );

    touch(&mut host, TouchPhase::Started, 0., 0.);
    touch(&mut host, TouchPhase::Moved, -210., 0.);
    touch(&mut host, TouchPhase::Cancelled, 0., 0.);
    assert_eq!(
        host.named_text("image-position").as_deref(),
        Some("Image 1 of 3")
    );

    touch(&mut host, TouchPhase::Started, 0., 0.);
    touch(&mut host, TouchPhase::Moved, -210., 0.);
    assert_eq!(
        host.named_text("image-position").as_deref(),
        Some("Image 1 of 3")
    );
    touch(&mut host, TouchPhase::Ended, 0., 0.);
    assert_eq!(
        host.named_text("image-position").as_deref(),
        Some("Image 2 of 3")
    );
    touch(&mut host, TouchPhase::Moved, -210., 0.);
    touch(&mut host, TouchPhase::Ended, 0., 0.);
    assert_eq!(
        host.named_text("image-position").as_deref(),
        Some("Image 2 of 3")
    );
    let trackpad = |host: &mut HeadlessDesktop, phase, x| {
        input(host, ScrollSource::Pointer, phase, x, 0.);
    };
    trackpad(&mut host, TouchPhase::Started, 0.);
    trackpad(&mut host, TouchPhase::Moved, 210.);
    trackpad(&mut host, TouchPhase::Ended, 0.);
    assert_eq!(
        host.named_text("image-position").as_deref(),
        Some("Image 1 of 3")
    );
}

struct FixtureState(Mutex<CarouselState>);

fn carousel() -> Carousel {
    Carousel::new(
        "charts",
        "Chart sequence",
        Button::new("previous-image", "Previous", RETREAT),
        Button::new("next-image", "Next", ADVANCE),
    )
}

fn view(state: CarouselState) -> Html {
    let items = [
        Picture::new("visits", "Visits by day.").render("charts/visits.png"),
        Picture::new("trend", "Visits rise over five days.")
            .render_with_description(None, "trend-description"),
        Picture::new("shares", "Three sources of visits.").render("charts/shares.png"),
    ];
    let index = state.current(items.len()).expect("Find a selected picture") + 1;
    let position = format!("Image {index} of {}", items.len());
    carousel().render(
        state,
        &items,
        html! { <Text id="image-position">{position}</Text> },
    )
}

struct Open;
struct Advance;
struct Retreat;

#[foundation_ui_runtime::view_defaults(name = "desktop_visual_fixture_carousel")]
impl RenderPlatform for Open {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, view(CarouselState::default())).await
    }
}

#[foundation_ui_runtime::view_defaults(name = "visual_fixture_next_picture")]
impl RenderPlatform for Advance {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        move_carousel(ctx, CarouselDirection::Next).await
    }
}

#[foundation_ui_runtime::view_defaults(name = "visual_fixture_previous_picture")]
impl RenderPlatform for Retreat {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        move_carousel(ctx, CarouselDirection::Previous).await
    }
}

async fn move_carousel(ctx: &Context, direction: CarouselDirection) -> ActionResult {
    let state = ctx.get::<FixtureState>().expect("Read the fixture state");
    let view = {
        let mut state = state.0.lock().expect("Lock the fixture state");
        if let Some(index) = carousel().destination(*state, 3, direction) {
            assert!(state.select(index, 3));
        }
        view(*state)
    };
    index_content(ctx, view).await
}

fn decode(bytes: Vec<u8>) -> DesktopView {
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Read a valid desktop frame");
    DesktopView::from_frame(&frame, &limits).expect("Mount the carousel frame")
}

async fn press(core: &NativeCore, view: &DesktopView, name: &str) -> DesktopView {
    let control = named(view.root(), name).expect("Find the named navigation control");
    let (action, event) = control
        .tap_action()
        .expect("Get the enabled navigation action");
    let bytes = core
        .trigger(action.into(), event)
        .await
        .expect("Run the action")
        .expect("Get an action reply");
    decode(bytes)
}

// WHY: People must be able to continue browsing after a picture fails to load.
// WHAT: Desktop navigation reaches the unavailable item, shows its description, and moves onward and back.
#[valtron_test]
async fn carousel_desktop_dispatch_keeps_the_failed_picture_in_the_sequence() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(FixtureState(Mutex::new(CarouselState::default())));
    let mut actions = ActionRegistry::new();
    actions.register(Open).expect("Register the starting view");
    actions.register(Advance).expect("Register Next");
    actions.register(Retreat).expect("Register Previous");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let first = decode(
        core.open_index::<Open>()
            .await
            .expect("Show the first picture"),
    );
    assert_eq!(
        named(first.root(), "visits").unwrap().image_source(),
        Some("charts/visits.png")
    );
    assert!(named(first.root(), "previous-image")
        .unwrap()
        .tap_action()
        .is_none());

    let failed = press(&core, &first, "next-image").await;
    assert!(named(failed.root(), "trend").is_none());
    assert_eq!(
        named(failed.root(), "trend-description").unwrap().text(),
        Some("Visits rise over five days.")
    );
    assert_eq!(
        named(failed.root(), "image-position").unwrap().text(),
        Some("Image 2 of 3")
    );

    let third = press(&core, &failed, "next-image").await;
    assert_eq!(
        named(third.root(), "shares").unwrap().image_source(),
        Some("charts/shares.png")
    );
    assert!(named(third.root(), "next-image")
        .unwrap()
        .tap_action()
        .is_none());
    let middle = press(&core, &third, "previous-image").await;
    let first = press(&core, &middle, "previous-image").await;
    assert_eq!(
        named(first.root(), "image-position").unwrap().text(),
        Some("Image 1 of 3")
    );
}

// WHY: Desktop arrow keys must use the same actions as the named carousel controls.
// WHAT: Right advances once, Left returns once, and the disabled end sends no action.
#[valtron_test]
async fn desktop_carousel_direction_keys_dispatch_the_named_actions() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(FixtureState(Mutex::new(CarouselState::default())));
    let mut actions = ActionRegistry::new();
    actions.register(Open).unwrap();
    actions.register(Advance).unwrap();
    actions.register(Retreat).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let first = decode(core.open_index::<Open>().await.unwrap());
    let focused = named(first.root(), "next-image").unwrap().id();
    assert!(first
        .carousel_key_action(focused, DesktopCarouselKey::Left)
        .is_none());
    let (action, event) = first
        .carousel_key_action(focused, DesktopCarouselKey::Right)
        .expect("Right can advance");
    assert_eq!(action, ADVANCE);
    let middle = decode(core.trigger(action.into(), event).await.unwrap().unwrap());
    assert_eq!(
        named(middle.root(), "image-position").unwrap().text(),
        Some("Image 2 of 3")
    );
    let focused = named(middle.root(), "previous-image").unwrap().id();
    let (action, event) = middle
        .carousel_key_action(focused, DesktopCarouselKey::Left)
        .expect("Left can return");
    assert_eq!(action, RETREAT);
    let first = decode(core.trigger(action.into(), event).await.unwrap().unwrap());
    assert_eq!(
        named(first.root(), "image-position").unwrap().text(),
        Some("Image 1 of 3")
    );
}

// WHY: Direction keys must follow the axis and reading order without taking text editing keys.
// WHAT: Left advances in Arabic, Down advances in a vertical list, and a focused field retains its key.
#[valtron_test]
async fn desktop_carousel_direction_respects_axis_language_and_text_focus() {
    let items = [
        html! { <TextInput id="carousel-search" /> },
        html! { <Text>Second</Text> },
    ];
    let position = html! { <Text id="position">{"Image 1 of 2"}</Text> };
    let content = carousel().render(CarouselState::default(), &items, position.clone());
    let (_, rtl) = super::mount(LayoutDirection::RightToLeft.apply(content, "ar")).await;
    let button = named(rtl.root(), "next-image").unwrap().id();
    assert_eq!(
        rtl.carousel_key_action(button, DesktopCarouselKey::Left)
            .unwrap()
            .0,
        ADVANCE
    );
    let field = named(rtl.root(), "carousel-search").unwrap().id();
    assert!(rtl
        .carousel_key_action(field, DesktopCarouselKey::Left)
        .is_none());

    let vertical = carousel().with_items(CarouselAxis::Vertical, NonZeroUsize::MIN);
    let (_, vertical) =
        super::mount(vertical.render(CarouselState::default(), &items, position)).await;
    let button = named(vertical.root(), "next-image").unwrap().id();
    assert_eq!(
        vertical
            .carousel_key_action(button, DesktopCarouselKey::Down)
            .unwrap()
            .0,
        ADVANCE
    );
    assert!(vertical
        .carousel_key_action(button, DesktopCarouselKey::Right)
        .is_none());
}
