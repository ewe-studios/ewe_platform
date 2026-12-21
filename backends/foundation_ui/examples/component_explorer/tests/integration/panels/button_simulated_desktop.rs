//! Compare the application preview and the independent Kit Button detail.

use crate::simulated_button::open;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

#[valtron_test]
async fn preview_moves_the_primary_face_from_save_to_finish() {
    for server in [false, true] {
        for width in [1320., 640.] {
            let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
            catalog.tap("catalog-components").await;
            let (view, core) = catalog.into_view();
            let mut desktop = HeadlessDesktop::open_with_launch(
                view,
                Some(core),
                size(px(width), px(760.)),
                crate::native_theme().unwrap(),
                &crate::launch_assets(),
                !server,
            );
            let save = "gallery-button-save";
            let finish = "gallery-button-finish";
            let viewport = desktop.named_bounds("component-results-scroll").unwrap();
            let button = desktop.named_bounds(save).unwrap();
            desktop.scroll_to_offset(
                "component-results-scroll",
                viewport.center().y - button.center().y,
            );
            desktop.redraw();
            let face = |desktop: &mut HeadlessDesktop, name: &str| {
                let bounds = desktop
                    .named_bounds(name)
                    .unwrap_or_else(|| panic!("Measure {name}"))
                    .scale(desktop.scale_factor());
                assert!(
                    viewport
                        .scale(desktop.scale_factor())
                        .contains(&bounds.center()),
                    "{name} {bounds:?} viewport {viewport:?} at {width}"
                );
                desktop
                    .painted_quads()
                    .into_iter()
                    .find(|quad| quad.bounds == bounds && !quad.background.is_transparent())
                    .unwrap_or_else(|| {
                        panic!("The button {name} at {bounds:?} has no painted face at {width}")
                    })
            };
            let ready = face(&mut desktop, save);
            assert!(!desktop.enter_named(finish));
            assert!(desktop.enter_named(save));
            desktop.redraw();
            assert_eq!(desktop.named_text(save).as_deref(), Some("Saving changes"));
            assert!(!desktop.enter_named(save));
            assert_eq!(face(&mut desktop, finish).background, ready.background);
            assert!(desktop.enter_named(finish));
            desktop.redraw();
            assert_eq!(desktop.named_text(save).as_deref(), Some("Save changes"));
            assert_eq!(face(&mut desktop, save).background, ready.background);
            assert!(!desktop.enter_named(finish));
        }
    }
}

#[valtron_test]
async fn button_detail_replaces_disabled_with_loading_and_keeps_groups_available() {
    for server in [false, true] {
        for width in [1320., 640.] {
            let mut d = open(server, width).await;
            let pressed = "custom-pressed-style";
            let group = "button-one";
            assert_eq!(d.named_text(pressed).as_deref(), Some("Press me"));
            assert_eq!(d.named_text(group).as_deref(), Some("One"));
            assert!(d.enter_named("disabled-toggle-button"));
            d.redraw();
            assert_eq!(d.selected_flag("disabled-toggle-button"), Some(true));
            assert!(!d.invoke_named(pressed));
            assert!(!d.invoke_named(group));
            assert!(d.enter_named("loading-toggle-button"));
            d.redraw();
            assert_eq!(d.selected_flag("disabled-toggle-button"), Some(false));
            assert_eq!(d.selected_flag("loading-toggle-button"), Some(true));
            assert!(!d.invoke_named(pressed));
            assert!(d.invoke_named(group));
            d.redraw();
            assert_eq!(d.named_text(pressed).as_deref(), Some("Press me"));
            for name in [
                "button-save",
                "button-finish",
                "button-locked",
                "button-status",
                "button-demo-last-action",
            ] {
                assert_eq!(d.named_bounds(name), None, "Unexpected detail item {name}");
            }
        }
    }
}
