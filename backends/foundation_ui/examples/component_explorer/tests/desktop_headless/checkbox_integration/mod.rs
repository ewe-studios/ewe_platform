//! Register the application link contract.
mod driver;
mod spec;
mod steps;
use foundation_core::valtron::valtron_test;
#[valtron_test]
async fn links_require_registration_and_a_successful_action() {
    spec::unavailable_links(&mut steps::Links::start().await);
}
