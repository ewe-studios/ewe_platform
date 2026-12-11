//! Check published inspection entry points and browser bundle isolation.

use ewe_specs::{scenario, specification, Fixture};

use super::browser::{Browser, DeliveryProtocol, PackageDelivery, RuntimeDelivery};

struct Delivery<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = delivery_tests, fixture)]
impl<'a, F> Delivery<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: DeliveryProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: A normal production page must avoid the tools and their requests.
    // WHAT: The production script exposes the app runtime and does not load an inspection module.
    #[scenario]
    fn ordinary_browser_startup_omits_inspection(&mut self) {
        let bundle = self.given_the_production_runtime();
        let delivery = self.when_i_start_the_application_with(bundle);
        self.then_only_the_application_runtime_is_available(delivery);
    }

    fn given_the_production_runtime(&self) -> &'static str {
        "bundle.js"
    }

    fn when_i_start_the_application_with(&mut self, bundle: &str) -> RuntimeDelivery {
        self.fixture.protocol_driver().load_runtime(bundle)
    }

    fn then_only_the_application_runtime_is_available(&self, delivery: RuntimeDelivery) {
        assert!(delivery.application_runtime);
        assert!(!delivery.inspection);
        assert_eq!(delivery.requests, ["/runtimes/bundle.js"]);
    }

    // WHY: Developers can use the tools bundle with a single script.
    // WHAT: The tools script exposes the app runtime and inspection classes.
    #[scenario]
    fn tools_browser_startup_exposes_both_capabilities(&mut self) {
        let bundle = self.given_the_development_runtime();
        let delivery = self.when_i_start_the_application_with(bundle);
        self.then_both_runtime_capabilities_are_available(delivery);
    }

    fn given_the_development_runtime(&self) -> &'static str {
        "bundle.tools.js"
    }

    fn then_both_runtime_capabilities_are_available(&self, delivery: RuntimeDelivery) {
        assert!(delivery.application_runtime);
        assert!(delivery.inspection);
        assert_eq!(delivery.requests, ["/runtimes/bundle.tools.js"]);
    }

    // WHY: An npm consumer can use inspection without the application runtime.
    // WHAT: The installed package collects headings with WebAssembly disabled.
    #[scenario]
    fn installed_package_imports_independently(&mut self) {
        let consumer = self.given_an_empty_consumer();
        let delivery = self.when_i_install_and_import_the_inspection_package(consumer);
        self.then_the_package_collects_facts_without_the_application_runtime(delivery);
    }

    fn given_an_empty_consumer(&mut self) -> <F::ProtocolDriver as DeliveryProtocol>::Consumer {
        self.fixture.protocol_driver().empty_consumer()
    }

    fn when_i_install_and_import_the_inspection_package(
        &mut self,
        consumer: <F::ProtocolDriver as DeliveryProtocol>::Consumer,
    ) -> PackageDelivery {
        self.fixture.protocol_driver().load_package(consumer)
    }

    fn then_the_package_collects_facts_without_the_application_runtime(
        &self,
        delivery: PackageDelivery,
    ) {
        assert!(!delivery.application_runtime);
        assert_eq!(
            delivery
                .snapshot
                .headings
                .expect("Read package measurements")[0]
                .text,
            "Accounts"
        );
        assert_eq!(delivery.wasm_requests, 0);
    }
}

delivery_tests!(chromium, Browser);
