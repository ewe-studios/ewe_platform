//! Open Date Picker routes and deliver desktop input.

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_native::desktop::{size, HeadlessDesktop};
use gpui::px;

async fn open_catalog(server: bool) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).expect("Valid test date"),
    ));
    let mut catalog =
        crate::simulated_owned_outcomes::FrameCatalog::setup_with_context(server, ctx).await;
    catalog.tap("catalog-components").await;
    let (view, core) = catalog.into_view();
    let desktop = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(900.)),
        crate::native_theme().expect("Read Explorer native styles"),
        &crate::launch_assets(),
        !server,
    );
    assert_eq!(desktop.surface_error(), None);
    desktop
}

pub(crate) async fn open_detail(server: bool) -> HeadlessDesktop {
    let mut host = open_catalog(server).await;
    enter(&mut host, "DatePicker");
    host
}

pub(crate) async fn open_preview(server: bool) -> HeadlessDesktop {
    let mut host = open_catalog(server).await;
    crate::type_into(&mut host, "component-search", "datepicker");
    host
}

pub(crate) fn enter(host: &mut HeadlessDesktop, name: &str) {
    assert!(activate(host, name), "Activate {name}");
}

pub(crate) fn activate(host: &mut HeadlessDesktop, name: &str) -> bool {
    let accepted = host.enter_named(name);
    host.redraw();
    accepted
}

pub(crate) fn click(host: &mut HeadlessDesktop, name: &str) {
    let point = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"))
        .center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}
