mod dsl;
mod infra;
mod protocol;
mod spec;

use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn change_one_product_score() {
    spec::change_one_product_score(dsl::ReportSteps::new(
        infra::drivers::HeadlessReport::default(),
    ));
}

#[valtron_test]
async fn read_signed_cash_flow_without_a_pointer() {
    spec::read_signed_cash_flow_without_a_pointer(dsl::ReportSteps::new(
        infra::drivers::HeadlessReport::default(),
    ));
}

#[valtron_test]
async fn signed_axis_policy() {
    spec::signed_axis_policy(dsl::ReportSteps::new(
        infra::drivers::HeadlessReport::default(),
    ));
}

#[cfg(feature = "web-acceptance")]
#[test]
#[serial_test::serial]
fn web_pointer_hover_and_tooltip() {
    spec::pointer_hover_and_tooltip(dsl::ChartSurfaceSteps::new(infra::drivers::WebReport::new()));
}

#[cfg(feature = "web-acceptance")]
#[test]
#[serial_test::serial]
fn web_keyboard_guide_navigation() {
    spec::keyboard_guide_navigation(dsl::ChartSurfaceSteps::new(infra::drivers::WebReport::new()));
}

#[cfg(feature = "web-acceptance")]
#[test]
#[serial_test::serial]
fn web_background_grid_and_area_gradient() {
    spec::background_grid_and_area_gradient(dsl::ChartSurfaceSteps::new(
        infra::drivers::WebReport::new(),
    ));
}

#[cfg(feature = "web-acceptance")]
#[test]
#[serial_test::serial]
fn web_replay_entrance() {
    spec::replay_entrance(dsl::ChartSurfaceSteps::new(infra::drivers::WebReport::new()));
}

#[cfg(feature = "web-acceptance")]
#[test]
#[serial_test::serial]
fn web_all_chart_families_interaction() {
    spec::all_chart_families_interaction(dsl::ChartSurfaceSteps::new(
        infra::drivers::WebReport::new(),
    ));
}
