//! Open the shared Avatar panel on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    app.resize(size(px(1320.), px(1200.)));
    assert!(app.enter_named("catalog-components"), "Open Components");
    crate::type_into(&mut app, "component-search", "avatar");
    assert!(app.enter_named("Avatar"), "Open the Avatar example");
    app.redraw();
    app
}
