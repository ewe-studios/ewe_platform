//! Open and operate Button on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool, width: f32) -> HeadlessDesktop {
    let mut desktop = open_gallery(server).await;
    desktop.resize(size(px(width), px(760.)));
    desktop
}

pub(crate) async fn open_gallery(server: bool) -> HeadlessDesktop {
    let mut desktop = crate::explorer(server).await;
    assert!(desktop.enter_named("catalog-components"), "Open Components");
    assert!(desktop.enter_named("Button"), "Open Button");
    desktop.redraw();
    desktop
}

pub(crate) fn click(desktop: &mut HeadlessDesktop, control: &str) {
    let point = desktop
        .named_bounds(control)
        .unwrap_or_else(|| panic!("Measure {control}"))
        .center();
    desktop.pointer_press(point);
    desktop.pointer_release(point);
    desktop.redraw();
}
