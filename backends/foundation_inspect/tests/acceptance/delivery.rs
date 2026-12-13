//! Verify inspection availability on an application's two runtime profiles.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use ewe_specs::{scenario, specification, Fixture};

use super::protocol_drivers::{
    browser::Browser,
    browser_contract::{
        ApplicationProfile, BrowserScript, RuntimeDeliveryProtocol, RuntimeStartup,
    },
};

struct Delivery<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = delivery_tests, fixture)]
impl<'a, F> Delivery<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: RuntimeDeliveryProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: The production application starts without requesting browser tools.
    // WHAT: One application script opens the page and inspection stays unavailable.
    #[scenario]
    fn ordinary_browser_startup_omits_inspection(&mut self) {
        let release = self.given_an_application_packaged_for(ApplicationProfile::Production);
        let startup = self.when_i_open_the_application(release);
        self.then_the_application_opens_without_tools(startup);
    }

    // WHY: Developers can inspect an application that starts with one script.
    // WHAT: One development script opens the page and provides actual observations.
    #[scenario]
    fn tools_browser_startup_exposes_both_capabilities(&mut self) {
        let development = self.given_an_application_packaged_for(ApplicationProfile::Development);
        let startup = self.when_i_open_the_application(development);
        self.then_the_application_opens_with_inspection(startup);
    }

    fn given_an_application_packaged_for(
        &mut self,
        profile: ApplicationProfile,
    ) -> ApplicationProfile {
        assert!(self
            .fixture
            .protocol_driver()
            .application_is_packaged(profile));
        profile
    }

    fn when_i_open_the_application(&mut self, profile: ApplicationProfile) -> RuntimeStartup {
        self.fixture.protocol_driver().open_application(profile)
    }

    fn then_the_application_opens_without_tools(&self, startup: RuntimeStartup) {
        assert_eq!(startup.application_text, "Accounts");
        assert!(!startup.inspection_available);
        assert_eq!(startup.inspected_heading, None);
        assert_eq!(startup.partial_copy, None);
        assert_eq!(startup.loaded_scripts, [BrowserScript::Application]);
    }

    fn then_the_application_opens_with_inspection(&self, startup: RuntimeStartup) {
        assert_eq!(startup.application_text, "Accounts");
        assert!(startup.inspection_available);
        assert_eq!(startup.inspected_heading.as_deref(), Some("Accounts"));
        assert_eq!(startup.partial_copy, Some(true));
        assert_eq!(
            startup.loaded_scripts,
            [BrowserScript::ApplicationWithTools]
        );
    }
}

delivery_tests!(chromium, Browser);
