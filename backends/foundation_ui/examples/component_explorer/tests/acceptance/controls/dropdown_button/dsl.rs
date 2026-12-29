//! Run ordered `DropdownButton` actions and observations against a host driver.

use super::protocol::{Check, DropdownButtonPanel, Input};

/// Pair one user input with the observations that follow it.
pub(super) struct Step {
    pub(super) input: Input,
    pub(super) checks: &'static [Check],
}

/// Execute `DropdownButton` specification steps through a driver.
pub(super) struct DropdownButtonSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: DropdownButtonPanel> DropdownButtonSpec<'a, D> {
    pub(super) const fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn run(&mut self, steps: &[Step]) {
        for step in steps {
            self.driver.act(step.input).await;
            for &check in step.checks {
                self.driver.verify(check).await;
            }
        }
    }
}
