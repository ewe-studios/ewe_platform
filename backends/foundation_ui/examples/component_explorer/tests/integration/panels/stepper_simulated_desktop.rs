//! Check Stepper layout and paint in the simulated desktop.

use crate::simulated_stepper::{GROUPS, open};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

fn activate(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.enter_named(name), "Activate {name}");
    app.redraw();
    assert_eq!(app.surface_error(), None, "{name}");
}

#[valtron_test]
async fn stepper_first_two_steps_follow_the_selected_axis() {
    for server in [false, true] {
        let mut app = open(server).await;
        let first = GROUPS[0][0];
        let second = GROUPS[0][1];
        assert!(
            app.named_bounds(first).unwrap().right() <= app.named_bounds(second).unwrap().left(),
            "Keep the first step to the left of the second step"
        );
        activate(&mut app, GROUPS[0][2]);
        activate(&mut app, second);
        activate(&mut app, "stepper-axis");
        assert!(
            app.named_bounds(first).unwrap().bottom() <= app.named_bounds(second).unwrap().top()
        );
    }
}

#[valtron_test]
async fn stepper_each_size_fits_and_paints_its_marker_at_both_widths() {
    for server in [false, true] {
        let mut app = open(server).await;
        assert_eq!(app.selected_flag("stepper-size-medium"), Some(true));
        activate(&mut app, GROUPS[0][2]);
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            app.resize(size(px(width), px(height)));
            for (variant, diameter) in [
                ("xsmall", 12.),
                ("small", 14.),
                ("medium", 16.),
                ("large", 18.),
            ] {
                let name = format!("stepper-size-{variant}");
                activate(&mut app, &name);
                assert_eq!(app.selected_flag(&name), Some(true), "{variant} at {width}");
                let panel = app.named_bounds("panel-content").unwrap();
                for (group, current) in GROUPS.into_iter().zip([2, 0, 2, 0]) {
                    for (index, id) in group.iter().enumerate() {
                        assert_eq!(
                            app.checked_flag(id),
                            Some(index == current),
                            "{id} at {width}"
                        );
                        assert_eq!(
                            app.checked_control_accessibility_disabled(id),
                            Some(false),
                            "{id} at {width}"
                        );
                        let bounds = app.named_bounds(id).unwrap();
                        assert!(
                            bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                            "{id} {width} {variant} {bounds:?} {panel:?}"
                        );
                    }
                }
                let bounds = app.named_bounds(GROUPS[0][0]).unwrap();
                let scale = app.scale_factor();
                let expected =
                    gpui::Bounds::new(bounds.origin, size(px(diameter), px(diameter))).scale(scale);
                assert!(
                    app.painted_quads()
                        .iter()
                        .any(|quad| bounds.scale(scale).contains(&quad.bounds.center())
                            && quad.bounds.size == expected.size),
                    "{variant} at {width}"
                );
            }
        }
    }
}
