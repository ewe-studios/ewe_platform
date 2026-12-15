use foundation_ui_native::desktop::HeadlessDesktop;

use crate::{explorer, type_into};

pub(crate) async fn open_preview(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"), "Open Components");
    type_into(&mut app, "component-search", "progress");
    app.redraw();
    app
}
