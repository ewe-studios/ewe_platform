//! Provide a concise step runner over `LiveColorPickerSheetPanel`.

use super::live_protocol::{Check, Input, LiveColorPickerSheetPanel};

/// Pair one input action with the post-action checks to assert.
pub(super) struct Step<'a> {
    pub(super) input: Input,
    pub(super) checks: &'a [Check],
}

/// Execute ordered `ColorPickerSheet` steps against any `LiveColorPickerSheetPanel`.
pub(super) struct LiveColorPickerSheetSpec<'a, D: LiveColorPickerSheetPanel> {
    driver: &'a mut D,
}

impl<'a, D: LiveColorPickerSheetPanel> LiveColorPickerSheetSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn verify_all(&mut self, checks: &[Check]) {
        for &check in checks {
            self.driver.verify(check).await;
        }
    }

    pub(super) async fn run_steps(&mut self, steps: &[Step<'_>]) {
        for step in steps {
            self.driver.act(step.input).await;
            self.verify_all(step.checks).await;
        }
    }
}
