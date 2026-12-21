//! Open Date Picker routes and deliver desktop input.

use foundation_ui_native::desktop::HeadlessDesktop;

async fn open_catalog(server: bool) -> HeadlessDesktop {
    let mut host = crate::explorer(server).await;
    enter(&mut host, "catalog-components");
    host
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
