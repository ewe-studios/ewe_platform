//! Evaluate recorded interface facts.

use foundation_inspect::shared::{CheckResult, Snapshot};

pub(crate) trait HeadingProtocol {
    fn check_the_outline(&mut self, snapshot: &Snapshot) -> CheckResult;
}

pub(crate) trait EmDashProtocol {
    fn check_the_body_copy(&mut self, snapshot: &Snapshot) -> CheckResult;
}
