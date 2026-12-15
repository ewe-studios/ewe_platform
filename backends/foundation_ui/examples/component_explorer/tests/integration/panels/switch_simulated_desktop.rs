//! Check the Switch renderer geometry and paint contracts.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::point;

use crate::{
    explorer,
    switch::infra::drivers::desktop::{click, reveal},
};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Switch"));
    host.redraw();
    host
}

fn track(host: &mut HeadlessDesktop, name: &str, width: f32, height: f32) -> gpui::Quad {
    reveal(host, name);
    let scale = host.scale_factor();
    let bounds = host.named_bounds(name).unwrap().scale(scale);
    host.painted_quads()
        .into_iter()
        .find(|quad| {
            bounds.contains(&quad.bounds.center())
                && quad.bounds.size
                    == gpui::Bounds::new(point(px(0.), px(0.)), size(px(width), px(height)))
                        .scale(scale)
                        .size
        })
        .unwrap_or_else(|| panic!("Measure {name} at {width} by {height}"))
}

#[valtron_test]
async fn sizes_keep_track_dimensions_and_semantic_colors() {
    for server in [false, true] {
        let mut host = detail(server).await;
        host.resize(size(px(640.), px(760.)));
        click(&mut host, "switch-destructive");
        for (id, width, height) in [
            ("switch-size-small", 28., 16.),
            ("switch-size-xsmall", 28., 16.),
            ("switch-size-large", 44., 24.),
            ("switch-size-medium", 36., 20.),
        ] {
            click(&mut host, id);
            track(&mut host, "switch-transcribe", width, height);
            track(&mut host, "switch-download", width, height);
            let success = track(&mut host, "switch-success", width, height);
            let danger = track(&mut host, "switch-destructive", width, height);
            assert_ne!(success.background, danger.background);
        }
    }
}

#[valtron_test]
async fn settings_fit_the_panel_at_narrow_and_wide_sizes() {
    for server in [false, true] {
        let mut host = detail(server).await;
        host.resize(size(px(640.), px(760.)));
        click(&mut host, "switch-destructive");
        for id in [
            "switch-size-small",
            "switch-size-xsmall",
            "switch-size-large",
            "switch-size-medium",
        ] {
            click(&mut host, id);
        }
        for (w, h) in [(640., 760.), (1320., 1000.)] {
            host.resize(size(px(w), px(h)));
            let panel = host.named_bounds("panel-content").unwrap();
            for id in [
                "switch-enabled",
                "switch-security",
                "switch-transcribe",
                "switch-download",
                "switch-airplane",
                "switch-disabled",
            ] {
                let row = host.named_bounds(id).unwrap();
                assert!(
                    row.left() >= panel.left() && row.right() <= panel.right(),
                    "{id}"
                );
            }
        }
    }
}

#[valtron_test]
async fn keyboard_updates_keep_each_switch_position() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for name in [
            "switch-enabled",
            "switch-security",
            "switch-transcribe",
            "switch-success",
            "switch-destructive",
        ] {
            click(&mut host, name);
            assert!(host.focus_named(name), "Focus {name}");
            let position = host.named_bounds(name).expect("Measure the focused switch");
            host.press_key("space");
            host.redraw();
            assert_eq!(
                host.named_bounds(name),
                Some(position),
                "Retain {name} position"
            );
        }
    }
}
