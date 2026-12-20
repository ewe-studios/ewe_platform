//! Measure the rendered `GridLayout` targets and row order.

use crate::simulated_grid_layout::{
    drag_to_available_cell, drag_to_occupied_cell, enable_editing, open, resize,
};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn grid_targets_fit_and_keyboard_toggle_stacks_cards() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            let panel = desktop.named_bounds("panel-content").unwrap();
            for name in ["grid-layout-target", "grid-layout-occupied"] {
                let bounds = desktop.named_bounds(name).unwrap();
                assert!(
                    bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                    "{name}: {bounds:?} extends beyond {panel:?} at width {width}, server = {server}"
                );
            }
        }

        enable_editing(&mut desktop);
        drag_to_occupied_cell(&mut desktop);
        drag_to_available_cell(&mut desktop);

        assert!(desktop.focus_named("grid-layout-columns"));
        desktop.press_key("enter");
        desktop.redraw();
        let activity = desktop.named_bounds("grid-layout-activity").unwrap();
        let status = desktop.named_bounds("grid-layout-status").unwrap();
        assert!(
            activity.top() > status.top(),
            "The Activity card follows the Status card, server = {server}"
        );
    }
}
