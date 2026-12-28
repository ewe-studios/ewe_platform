//! Register simulated desktop chart scenarios in both delivery modes.
use crate::chart::{geometry, GallerySteps, SimulatedChart, Viewport};
use foundation_core::valtron::valtron_test;
#[valtron_test]
async fn chart_cards_have_bounds_and_follow_group_order() {
    for server in [false, true] {
        geometry::card_order(GallerySteps::new(
            SimulatedChart::setup(server, Viewport::Default).await,
        ));
    }
}
#[valtron_test]
async fn chart_signed_bars_extend_from_the_same_zero() {
    for server in [false, true] {
        geometry::signed_bars(GallerySteps::new(
            SimulatedChart::setup(server, Viewport::Default).await,
        ));
    }
}
#[valtron_test]
async fn chart_radar_keeps_both_series_when_preview_visits_change() {
    for server in [false, true] {
        geometry::radar(GallerySteps::new(
            SimulatedChart::setup(server, Viewport::Default).await,
        ));
    }
}
#[valtron_test]
async fn chart_annual_reports_have_positive_node_and_ribbon_geometry() {
    for server in [false, true] {
        geometry::annual(GallerySteps::new(
            SimulatedChart::setup(server, Viewport::Default).await,
        ));
    }
}
