//! Check the four Stepper examples with local and signed server actions.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::explorer;

const GROUPS: [&[&str]; 4] = [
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

fn activate(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.enter_named(name), "Activate {name}");
    host.redraw();
    assert_eq!(host.surface_error(), None, "{name}");
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    let center = host.named_bounds(name).unwrap().center();
    host.pointer_press(center);
    host.pointer_release(center);
    host.redraw();
    assert_eq!(host.surface_error(), None, "{name}");
}

fn selections(host: &mut HeadlessDesktop, current: [usize; 4], disabled: bool) {
    for (group, selected) in GROUPS.into_iter().zip(current) {
        for (index, name) in group.iter().enumerate() {
            assert_eq!(host.checked_flag(name), Some(index == selected), "{name}");
            assert_eq!(
                host.checked_control_accessibility_disabled(name),
                Some(disabled),
                "{name}"
            );
        }
    }
}

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    activate(&mut host, "catalog-components");
    activate(&mut host, "Stepper");
    host.resize(size(px(1320.), px(1200.)));
    host.redraw();
    host
}

#[valtron_test]
async fn stepper_groups_keep_independent_choices_across_orientation_and_disabled_input() {
    for server in [false, true] {
        let mut host = detail(server).await;
        selections(&mut host, [1, 0, 2, 0], false);
        for (group, prefix) in [(GROUPS[2], "Description"), (GROUPS[3], "Desc")] {
            for (i, name) in group.iter().enumerate() {
                assert_eq!(
                    host.named_text(&format!("{name}-description")),
                    Some(format!("{prefix} for step {}.", i + 1))
                );
            }
        }
        let first = host.named_bounds("stepper-first").unwrap();
        assert!(first.right() <= host.named_bounds("stepper-second").unwrap().left());
        click(&mut host, "stepper-third");
        selections(&mut host, [2, 0, 2, 0], false);
        activate(&mut host, "stepper-second");
        activate(&mut host, "stepper-axis");
        assert!(
            host.named_bounds("stepper-first").unwrap().bottom()
                <= host.named_bounds("stepper-second").unwrap().top()
        );
        selections(&mut host, [1, 0, 2, 0], false);
        activate(&mut host, "stepper-first");
        activate(&mut host, "stepper-axis");
        selections(&mut host, [0, 0, 2, 0], false);
        click(&mut host, "stepper-shipping");
        click(&mut host, "stepper-check");
        click(&mut host, "stepper-center-3");
        selections(&mut host, [0, 1, 3, 2], false);
        activate(&mut host, "stepper-disabled");
        for name in [
            "stepper-second",
            "stepper-order",
            "stepper-folder",
            "stepper-center-1",
        ] {
            click(&mut host, name);
            assert!(!host.enter_named(name));
        }
        selections(&mut host, [0, 1, 3, 2], true);
        activate(&mut host, "stepper-disabled");
        for name in [
            "stepper-preview",
            "stepper-finish",
            "stepper-building",
            "stepper-asterisk",
            "stepper-center-2",
        ] {
            activate(&mut host, name);
        }
        selections(&mut host, [0, 3, 1, 1], false);
        activate(&mut host, "stepper-reset");
        selections(&mut host, [1, 0, 2, 0], false);
    }
}

#[valtron_test]
async fn stepper_sizes_keep_the_current_step_at_both_widths() {
    for server in [false, true] {
        let mut host = detail(server).await;
        assert_eq!(host.selected_flag("stepper-size-medium"), Some(true));
        activate(&mut host, "stepper-third");
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            host.resize(size(px(width), px(height)));
            for (variant, diameter) in [
                ("xsmall", 12.),
                ("small", 14.),
                ("medium", 16.),
                ("large", 18.),
            ] {
                let name = format!("stepper-size-{variant}");
                activate(&mut host, &name);
                assert_eq!(host.selected_flag(&name), Some(true));
                selections(&mut host, [2, 0, 2, 0], false);
                let panel = host.named_bounds("panel-content").unwrap();
                for group in GROUPS {
                    for id in group {
                        let bounds = host.named_bounds(id).unwrap();
                        assert!(
                            bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                            "{id} {width} {variant} {bounds:?} {panel:?}"
                        );
                    }
                }
                let bounds = host.named_bounds("stepper-first").unwrap();
                let scale = host.scale_factor();
                let expected =
                    gpui::Bounds::new(bounds.origin, size(px(diameter), px(diameter))).scale(scale);
                assert!(
                    host.painted_quads()
                        .iter()
                        .any(|quad| bounds.scale(scale).contains(&quad.bounds.center())
                            && quad.bounds.size == expected.size),
                    "{variant}"
                );
            }
        }
    }
}
