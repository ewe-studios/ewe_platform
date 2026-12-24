//! Register simulated desktop chart scenarios in both delivery modes.
use crate::chart::{geometry, GallerySteps, SimulatedChart, Viewport};
use foundation_core::valtron::valtron_test;
#[valtron_test]
async fn chart_styles_change_the_painted_geometry() {
    for server in [false, true] {
        geometry::styles(GallerySteps::new(
            SimulatedChart::setup(server, Viewport::Default).await,
        ));
    }
}
