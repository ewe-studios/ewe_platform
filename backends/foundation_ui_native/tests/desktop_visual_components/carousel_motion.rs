//! Check the displayed track before release, during spring motion and after each action.

use std::{num::NonZeroUsize, sync::Mutex, time::Duration};

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{Button, Carousel, CarouselAxis},
    shared::carousel::{CarouselDirection, CarouselState},
};
use foundation_ui_native::{
    desktop::{point, px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, ViewIds},
};
use gpui::{Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

const ACTION: &str = "host:desktop_track";
struct Fixture {
    position: Mutex<CarouselState>,
    looping: bool,
}

#[action(host)]
async fn desktop_track(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let fixture = ctx.get::<Fixture>().unwrap();
    let (state, index) = {
        let mut position = fixture.position.lock().unwrap();
        let destination = match event.event_name.as_str() {
            "carousel-first" => Some(0),
            "carousel-last" => Some(3),
            _ => match event.input_value.as_str() {
                "next" => position.destination(4, CarouselDirection::Next, fixture.looping),
                "previous" => position.destination(4, CarouselDirection::Previous, fixture.looping),
                _ => None,
            },
        };
        if let Some(target) = destination {
            position.select(target, 4);
        }
        (*position, position.current(4).unwrap())
    };
    let items = (0..4)
        .map(|i| {
            let name = format!("slide-{i}");
            html! {<Stack id={name} width="200" height="100"><Text>{i.to_string()}</Text></Stack>}
        })
        .collect();
    let mut viewport = Carousel::viewport(
        "track",
        CarouselAxis::Horizontal,
        state,
        NonZeroUsize::MIN,
        0,
        fixture.looping,
        items,
    );
    viewport.attributes.extend([
        ("width".into(), "200".into()),
        ("height".into(), "100".into()),
    ]);
    let button = |name: &str, enabled| {
        Button::new(name.to_owned(), name.to_owned(), ACTION)
            .with_value(name.to_owned())
            .with_utility_classes(format!("carousel-{name}"))
            .render(enabled || fixture.looping)
    };
    let previous = button("previous", index > 0);
    let next = button("next", index < 3);
    index_content(
        ctx,
        html! {
            <Stack class="carousel-horizontal">
                {viewport}
                <Stack axis="horizontal">{previous}{next}</Stack>
                <Text id="report">{index.to_string()}</Text>
            </Stack>
        },
    )
    .await
}

async fn open(looping: bool) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Fixture {
        position: Mutex::default(),
        looping,
    });
    let mut registry = ActionRegistry::new();
    registry.register(desktop_track).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, ACTION.into())
        .await
        .unwrap();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(360.), px(260.)));
    host.set_reduce_motion(true);
    host
}

fn offset(host: &HeadlessDesktop, name: &str) -> Pixels {
    host.named_bounds(name).unwrap().left() - host.named_bounds("track").unwrap().left()
}

#[valtron_test]
async fn held_drag_releases_from_the_visible_offset_then_settles() {
    let mut host = open(false).await;
    host.set_reduce_motion(false);
    let center = host.named_bounds("track").unwrap().center();
    let start = point(center.x + px(80.), center.y);
    let end = point(start.x - px(130.), start.y);
    host.pointer_press(start);
    host.pointer_drag(end);
    assert_eq!(offset(&host, "slide-0"), px(-130.));
    assert_eq!(host.named_text("report").as_deref(), Some("0"));
    host.pointer_release(end);
    assert_eq!(host.named_text("report").as_deref(), Some("1"));
    assert_eq!(offset(&host, "slide-0"), px(-130.));
    host.advance_animation(Duration::from_millis(60));
    assert!(offset(&host, "slide-0") < px(-130.));
    assert!(offset(&host, "slide-0") > px(-200.));
    host.advance_animation(Duration::from_millis(700));
    assert_eq!(offset(&host, "slide-1"), px(0.));
    host.set_reduce_motion(true);
    assert!(host.focus_named("track"));
    host.press_key("end");
    assert_eq!(offset(&host, "slide-3"), px(0.));
    host.press_key("home");
    assert_eq!(offset(&host, "slide-0"), px(0.));
}

#[valtron_test]
async fn primary_drag_locks_once_and_looping_wraps_at_a_quarter() {
    let mut host = open(true).await;
    let center = host.named_bounds("track").unwrap().center();
    let drag = |x, y| point(center.x + px(x), center.y + px(y));
    host.pointer_press(center);
    host.pointer_drag(drag(2., 2.));
    assert_eq!(offset(&host, "slide-0"), px(0.));
    host.pointer_drag(drag(3., 12.));
    host.pointer_drag(drag(70., 12.));
    host.pointer_release(drag(70., 12.));
    assert_eq!(host.named_text("report").as_deref(), Some("0"));
    for (x, expected) in [(49., "0"), (50., "3"), (-50., "0")] {
        host.pointer_press(center);
        host.pointer_drag(drag(x, 0.));
        host.pointer_release(drag(x, 0.));
        assert_eq!(host.named_text("report").as_deref(), Some(expected));
    }
}

#[valtron_test]
async fn cancelled_trackpad_returns_to_origin_and_wheel_bursts_step_once() {
    let mut host = open(false).await;
    let position = host.named_bounds("track").unwrap().center();
    let input = |host: &mut HeadlessDesktop, touch_phase, delta| {
        host.scroll_event(ScrollEvent {
            position,
            delta,
            touch_phase,
            source: ScrollSource::Pointer,
            ..Default::default()
        });
        host.redraw();
    };
    let zero = ScrollDelta::Pixels(point(px(0.), px(0.)));
    input(&mut host, TouchPhase::Started, zero);
    input(
        &mut host,
        TouchPhase::Moved,
        ScrollDelta::Pixels(point(px(-130.), px(0.))),
    );
    assert_eq!(offset(&host, "slide-0"), px(-130.));
    input(&mut host, TouchPhase::Cancelled, zero);
    assert_eq!(offset(&host, "slide-0"), px(0.));
    let wheel = ScrollDelta::Lines(point(-1., 0.));
    input(&mut host, TouchPhase::Moved, wheel);
    host.advance_animation(Duration::from_millis(10));
    input(&mut host, TouchPhase::Moved, wheel);
    assert_eq!(host.named_text("report").as_deref(), Some("1"));
    host.advance_animation(Duration::from_millis(29));
    input(&mut host, TouchPhase::Moved, wheel);
    assert_eq!(host.named_text("report").as_deref(), Some("2"));
}
