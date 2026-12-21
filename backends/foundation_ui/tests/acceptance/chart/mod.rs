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
