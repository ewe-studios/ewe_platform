//! Open the Stepper panel in the simulated desktop.

use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

pub(crate) const GROUPS: [&[&str]; 4] = [
    &["stepper-first", "stepper-second", "stepper-third"],
    &[
        "stepper-order",
        "stepper-shipping",
        "stepper-preview",
        "stepper-finish",
    ],
    &[
        "stepper-building",
        "stepper-asterisk",
        "stepper-folder",
        "stepper-check",
    ],
    &["stepper-center-1", "stepper-center-2", "stepper-center-3"],
];

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    for name in ["catalog-components", "Stepper"] {
        assert!(app.enter_named(name), "Open {name}");
        app.redraw();
        assert_eq!(app.surface_error(), None, "Open {name}");
    }
    app.resize(size(px(1320.), px(1200.)));
    app.redraw();
    app
}
