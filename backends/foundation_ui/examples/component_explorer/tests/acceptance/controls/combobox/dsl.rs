//! Run ordered Combobox actions and observations against a host driver.

use super::protocol::{Check, ComboboxPanel, Input};

/// Pair one user input with the observations that follow it.
pub(super) struct Step {
    pub(super) input: Input,
    pub(super) checks: &'static [Check],
}

/// Execute Combobox specification steps through a driver.
pub(super) struct ComboboxSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: ComboboxPanel> ComboboxSpec<'a, D> {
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
