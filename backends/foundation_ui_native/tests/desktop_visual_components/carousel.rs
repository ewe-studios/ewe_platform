use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{Button, Carousel, Picture},
    shared::carousel::{CarouselDirection, CarouselState},
};
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use super::named;

const ADVANCE: &str = "host:visual_fixture_next_picture";
const RETREAT: &str = "host:visual_fixture_previous_picture";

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
