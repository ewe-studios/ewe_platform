//! Check the width of the rendered Rating panel at both desktop sizes.

use crate::simulated_rating::{open, resize};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn both_final_stars_stay_inside_the_panel() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            let panel = desktop
                .named_bounds("panel-content")
                .expect("Draw the panel");
            for name in ["rating-stars-5", "rating-locked-5"] {
                let star = desktop.named_bounds(name).expect("Draw the final star");
                assert!(
                    star.left() >= panel.left() && star.right() <= panel.right(),
                    "{name} {star:?} extends beyond {panel:?} at width {width}, server = {server}"
                );
            }
        }
    }
}
