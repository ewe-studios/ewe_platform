//! Evaluate shared examples through the native inspection core.

use ewe_specs::Fixture;
use foundation_inspect::shared::{evaluate, CheckResult, RuleSettings, Snapshot};

use super::inspection::{EmDashProtocol, HeadingProtocol};

pub(crate) struct Native;

impl HeadingProtocol for Native {
    fn check_the_outline(&mut self, snapshot: &Snapshot) -> CheckResult {
        evaluate("skipped-heading", snapshot, &RuleSettings::default())
    }
}

impl EmDashProtocol for Native {
    fn check_the_body_copy(&mut self, snapshot: &Snapshot) -> CheckResult {
        evaluate("em-dash-overuse", snapshot, &RuleSettings::default())
    }
}

impl Fixture for Native {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        self
    }

    fn shutdown(self) {}
}
