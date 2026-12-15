//! Open the Rating panel and send pointer input on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut desktop = crate::explorer(server).await;
    assert!(desktop.enter_named("catalog-components"), "Open Components");
    assert!(desktop.enter_named("Rating"), "Open Rating");
    desktop.redraw();
    desktop
}

pub(crate) fn resize(desktop: &mut HeadlessDesktop, width: f32) {
    desktop.resize(size(px(width), px(760.)));
}

pub(crate) fn click(desktop: &mut HeadlessDesktop, name: &str) {
    let point = desktop.named_bounds(name).expect("Draw the star").center();
    desktop.pointer_press(point);
    desktop.pointer_release(point);
    desktop.redraw();
}
