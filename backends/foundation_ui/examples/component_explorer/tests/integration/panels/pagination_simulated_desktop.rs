//! Measure both rendered Next controls on the simulated desktop.

use crate::simulated_pagination::{open, resize, EDITABLE_NEXT, LOCKED_NEXT};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn pagination_next_controls_fit_inside_the_panel() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            let panel = desktop
                .named_bounds("panel-content")
                .expect("Draw the panel");
            for name in [EDITABLE_NEXT, LOCKED_NEXT] {
                let control = desktop.named_bounds(name).expect("Draw the Next control");
                assert!(
                    control.left() >= panel.left() && control.right() <= panel.right(),
                    "{name}: {control:?} extends beyond {panel:?} at width {width}, server = {server}"
                );
            }
        }
    }
}
