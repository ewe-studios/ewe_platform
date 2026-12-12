//! Verify that a fresh package consumer can inspect a live document.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use ewe_specs::{Fixture, scenario, specification};

use super::protocol_drivers::{
    browser::BrowserConsumer,
    browser_contract::{PackageDeliveryProtocol, PackageObservation},
};

struct PackageDelivery<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = package_delivery_tests, fixture)]
impl<'a, F> PackageDelivery<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: PackageDeliveryProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: An independent consumer needs access to browser observations.
    // WHAT: The installed package measures a real heading without a compiled evaluator.
    #[scenario]
    fn installed_package_imports_independently(&mut self) {
        self.given_a_consumer_without_inspection();
        let observation = self.when_i_install_inspection_and_read_the_document();
        self.then_the_package_reads_headings_independently(observation);
    }

    fn given_a_consumer_without_inspection(&mut self) {
        assert!(!self.fixture.protocol_driver().has_installed_inspection());
    }

    fn when_i_install_inspection_and_read_the_document(&mut self) -> PackageObservation {
        self.fixture
            .protocol_driver()
            .install_inspection_and_capture_headings()
    }

    fn then_the_package_reads_headings_independently(&self, observation: PackageObservation) {
        assert!(!observation.application_runtime);
        let headings = observation
            .snapshot
            .headings
            .expect("Read package measurements");
        assert_eq!(headings[0].text, "Accounts");
        assert_eq!(observation.evaluator_requests, 0);
    }
}

package_delivery_tests!(chromium, BrowserConsumer);
