//! Provide a small step runner over `LiveHoverCardPanel` for shared acceptance scenarios.

use super::live_protocol::{Check, Input, LiveHoverCardPanel};

/// Pair one user action with the checks that must hold after it completes.
pub(super) struct Step {
    pub(super) input: Input,
    pub(super) checks: &'static [Check],
}

/// Execute ordered steps against any live `HoverCard` panel driver.
pub(super) struct LiveHoverCardSpec<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: LiveHoverCardPanel> LiveHoverCardSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn perform(&mut self, input: Input) {
        self.panel.act(input).await;
    }

    pub(super) async fn verify_check(&mut self, check: Check) {
        self.panel.verify(check).await;
    }

    pub(super) async fn run_steps(&mut self, steps: &[Step]) {
        for step in steps {
            self.panel.act(step.input).await;
            for &check in step.checks {
                self.panel.verify(check).await;
            }
        }
    }
}
