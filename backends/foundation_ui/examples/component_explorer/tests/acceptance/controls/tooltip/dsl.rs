//! Describe the two choices available before and after removal.

use super::protocol::{ButtonObservation, TooltipProtocol};

pub(super) struct TooltipDsl<'a, D> {
    driver: &'a mut D,
    observed: Option<ButtonObservation>,
}

impl<'a, D: TooltipProtocol> TooltipDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            observed: None,
        }
    }

    fn expect_visible_button(&self, label: &str) {
        let button = self.observed.as_ref().expect("Observe the button");
        assert_eq!(button.label, label);
        assert!(button.width > 0. && button.height > 0., "Show {label}");
    }

    pub(super) async fn given_i_see_remove_me(&mut self) {
        self.observed = Some(self.driver.open_and_observe().await);
        self.expect_visible_button("Remove me");
    }

    pub(super) async fn when_i_remove_the_button(&mut self) {
        self.observed = Some(self.driver.remove_and_observe().await);
    }

    pub(super) fn then_restore_button_replaces_remove_me(&self) {
        self.expect_visible_button("Restore button");
    }

    pub(super) async fn given_i_have_removed_the_button(&mut self) {
        self.given_i_see_remove_me().await;
        self.when_i_remove_the_button().await;
        self.then_restore_button_replaces_remove_me();
    }

    pub(super) async fn when_i_restore_the_button(&mut self) {
        self.observed = Some(self.driver.restore_and_observe().await);
    }

    pub(super) fn then_remove_me_replaces_restore_button(&self) {
        self.expect_visible_button("Remove me");
    }
}
