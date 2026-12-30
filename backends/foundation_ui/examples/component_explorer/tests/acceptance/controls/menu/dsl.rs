//! Execute ordered `Menu` live acceptance steps against a host driver.

use super::protocol::{Check, Input, LiveMenuPanel};

/// Pair one user input with the observations that follow it.
pub(super) struct Step {
    pub(super) input: Input,
    pub(super) checks: &'static [Check],
}

/// Run `Menu` specification steps through a live host driver.
pub(super) struct LiveMenuSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: LiveMenuPanel> LiveMenuSpec<'a, D> {
    pub(super) const fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn perform(&mut self, input: Input) {
        self.driver.act(input).await;
    }

    pub(super) async fn verify_check(&mut self, check: Check) {
        self.driver.verify(check).await;
    }

    pub(super) async fn run_steps(&mut self, steps: &[Step]) {
        for step in steps {
            self.driver.act(step.input).await;
            for &check in step.checks {
                self.driver.verify(check).await;
            }
        }
    }
}
