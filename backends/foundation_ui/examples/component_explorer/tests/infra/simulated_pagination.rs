//! Open Pagination on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) const EDITABLE_NEXT: &str = "pagination-next";
pub(crate) const LOCKED_NEXT: &str = "pagination-locked-next";

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut desktop = crate::explorer(server).await;
    assert!(desktop.enter_named("catalog-components"), "Open Components");
    assert!(desktop.enter_named("Pagination"), "Open Pagination");
    desktop.redraw();
    desktop
}

pub(crate) fn resize(desktop: &mut HeadlessDesktop, width: f32) {
    desktop.resize(size(px(width), px(760.)));
}
