//! Shared native desktop inputs for the Calendar example.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, size, Pixels, Point, ScrollDelta, ScrollEvent};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    use foundation_ui::components::fields::CalendarDate;
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).unwrap(),
    ));
    let mut catalog =
        crate::simulated_owned_outcomes::FrameCatalog::setup_with_context(server, ctx).await;
    catalog.tap("catalog-components").await;
    catalog.tap("Calendar").await;
    let (view, core) = catalog.into_view();
    let desktop = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(1000.)),
        crate::native_theme().unwrap(),
        &crate::launch_assets(),
        !server,
    );
    assert_eq!(desktop.surface_error(), None);
    desktop
}

pub(crate) fn center(desktop: &HeadlessDesktop, control: &str) -> Point<Pixels> {
    desktop
        .named_bounds(control)
        .unwrap_or_else(|| panic!("Measure {control}"))
        .center()
}

pub(crate) fn click(desktop: &mut HeadlessDesktop, control: &str) {
    let position = center(desktop, control);
    let page = desktop
        .named_bounds("panel-detail-scroll")
        .expect("Measure Calendar viewport");
    assert!(
        page.contains(&position),
        "Click inside the Calendar viewport at {control}"
    );
    desktop.pointer_press(position);
    desktop.pointer_release(position);
    desktop.redraw();
}

pub(crate) fn scroll(desktop: &mut HeadlessDesktop, position: Point<Pixels>, x: Pixels, y: Pixels) {
    desktop.scroll_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(x, y)),
        modifiers: gpui::Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    desktop.redraw();
}

pub(crate) fn narrow(desktop: &mut HeadlessDesktop) {
    desktop.resize(size(px(640.), px(760.)));
}

pub(crate) fn reveal(desktop: &mut HeadlessDesktop, heading: &str) {
    let viewport = desktop
        .named_bounds("panel-detail-scroll")
        .expect("Measure example viewport");
    let heading = desktop
        .named_bounds(heading)
        .expect("Measure example heading");
    let distance = (viewport.top() + px(8.) - heading.top()).min(px(0.));
    let position = point(viewport.left() + px(8.), viewport.top() + px(8.));
    scroll(desktop, position, px(0.), distance);
}
