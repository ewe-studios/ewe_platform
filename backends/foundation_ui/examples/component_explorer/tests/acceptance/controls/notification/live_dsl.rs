//! Execute ordered `Notification` actions and observations against a live host driver.

use super::live_protocol::{Check, Input, LiveNotificationPanel};

/// Pair one live input with the observations that follow it.
pub(super) struct Step {
    pub(super) input: Input,
    pub(super) checks: &'static [Check],
}

/// Run shared `Notification` acceptance steps against a live driver.
pub(super) struct LiveNotificationSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: LiveNotificationPanel> LiveNotificationSpec<'a, D> {
    pub(super) const fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn run_steps(&mut self, steps: &[Step]) {
        for step in steps {
            self.driver.act(step.input).await;
            for &check in step.checks {
                self.driver.verify(check).await;
            }
        }
    }

    pub(super) async fn verify_check(&mut self, check: Check) {
        self.driver.verify(check).await;
    }

    pub(super) async fn perform(&mut self, input: Input) {
        self.driver.act(input).await;
    }
}
