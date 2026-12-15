//! Compare the button backgrounds at their scaled paint bounds.

use crate::simulated_button::{click, open};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::HeadlessDesktop;

#[valtron_test]
async fn button_face_background_follows_activation_state() {
    for server in [false, true] {
        for width in [1320., 640.] {
            let mut desktop = open(server, width).await;
            assert!(
                !desktop.enter_named("button-locked"),
                "Keep Locked inactive"
            );
            assert!(
                !desktop.enter_named("button-finish"),
                "Keep Finish inactive"
            );
            click(&mut desktop, "button-locked");
            click(&mut desktop, "button-finish");

            let face = |desktop: &mut HeadlessDesktop, name| {
                let bounds = desktop
                    .named_bounds(name)
                    .unwrap_or_else(|| panic!("Measure {name}"))
                    .scale(desktop.scale_factor());
                desktop
                    .painted_quads()
                    .into_iter()
                    .find(|quad| quad.bounds == bounds)
                    .unwrap_or_else(|| panic!("The button {name} has no painted face"))
            };
            let locked = face(&mut desktop, "button-locked");
            let finish = face(&mut desktop, "button-finish");
            let save = face(&mut desktop, "button-save");
            assert_eq!(
                locked.background, finish.background,
                "Locked and idle Finish use the same background at width {width}, server = {server}"
            );
            assert_ne!(
                locked.background, save.background,
                "Locked and ready Save use different backgrounds at width {width}, server = {server}"
            );

            assert!(desktop.enter_named("button-save"), "Start Save");
            desktop.redraw();
            assert!(!desktop.enter_named("button-save"), "Keep Save pending");
            let active_finish = face(&mut desktop, "button-finish");
            assert_eq!(
                active_finish.background, save.background,
                "Active Finish matches ready Save at width {width}, server = {server}"
            );
        }
    }
}
