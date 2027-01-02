//! Verify all `LiveRegion` acceptance scenarios against the Kit specification.

use super::{
    dsl::LiveRegionSteps,
    protocol::{LiveRegionPanel, Priority},
};

pub(super) struct LiveRegionSpec<'a, P> {
    steps: LiveRegionSteps<'a, P>,
}

impl<'a, P: LiveRegionPanel> LiveRegionSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: LiveRegionSteps::new(panel),
        }
    }

    pub(super) async fn open_live_region(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("live-region-save-status", "Not saved")
            .await;
        self.steps
            .expect_priority("live-region-save-status", Priority::Polite)
            .await;
        self.steps
            .expect_priority("live-region-error-status", Priority::Assertive)
            .await;

        let polite = self.steps.bounds("live-region-polite").await;
        let assertive = self.steps.bounds("live-region-assertive").await;
        assert!(polite.top < assertive.top);

        let save_btn = self.steps.bounds("live-region-save").await;
        let save_status = self.steps.bounds("live-region-save-status").await;
        assert!(save_btn.right() <= save_status.left + 2.0);
        assert!((save_status.left - save_btn.right() - 12.0).abs() <= 4.0);

        self.steps.expect_no_icon("live-region-save").await;
        self.steps.expect_no_icon("live-region-fail").await;
        assert!(!self.steps.has_node("live-region-reset").await);
    }

    pub(super) async fn activate_save(&mut self) {
        self.steps.open().await;
        self.steps.focus("live-region-save").await;
        self.steps.activate_keyboard("live-region-save").await;
        self.steps
            .expect_text("live-region-save-status", "Saved 1 time")
            .await;
        self.steps
            .expect_priority("live-region-save-status", Priority::Polite)
            .await;
        self.steps.expect_focused("live-region-save").await;
    }

    pub(super) async fn activate_save_second_time(&mut self) {
        self.steps.open().await;
        self.steps.activate_keyboard("live-region-save").await;
        self.steps
            .expect_text("live-region-save-status", "Saved 1 time")
            .await;
        self.steps.activate_keyboard("live-region-save").await;
        self.steps
            .expect_text("live-region-save-status", "Saved 2 times")
            .await;
        self.steps.expect_focused("live-region-save").await;
    }

    pub(super) async fn activate_fail_save(&mut self) {
        self.steps.open().await;
        self.steps.activate_keyboard("live-region-save").await;
        self.steps.activate_keyboard("live-region-fail").await;
        self.steps
            .expect_text("live-region-error-status", "Could not save: disk full")
            .await;
        self.steps
            .expect_text("live-region-save-status", "Saved 1 time")
            .await;
        self.steps
            .expect_priority("live-region-error-status", Priority::Assertive)
            .await;
        self.steps.expect_focused("live-region-fail").await;
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        for (heading_id, heading, desc_id, desc) in [
            (
                "panel-title",
                "LiveRegion",
                "panel-description",
                "Announce status changes to screen readers without moving focus.",
            ),
            (
                "live-region-polite-heading",
                "Polite",
                "live-region-polite-description",
                "Focus stays on the button; the status is announced after current speech.",
            ),
            (
                "live-region-assertive-heading",
                "Assertive",
                "live-region-assertive-description",
                "Interrupts current speech. Reserve for errors that block the task.",
            ),
        ] {
            self.steps.expect_text(heading_id, heading).await;
            self.steps.expect_text(desc_id, desc).await;
        }
    }

    pub(super) async fn read_initial_error_region(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("live-region-error-status", "")
            .await;
    }

    pub(super) async fn activate_fail_save_with_keyboard(&mut self) {
        self.steps.open().await;
        self.steps.activate_keyboard("live-region-save").await;
        self.steps.activate_keyboard("live-region-save").await;
        self.steps.activate_keyboard("live-region-fail").await;
        self.steps
            .expect_text("live-region-error-status", "Could not save: disk full")
            .await;
        self.steps
            .expect_text("live-region-save-status", "Saved 2 times")
            .await;
        self.steps.expect_focused("live-region-fail").await;
    }

    pub(super) async fn activate_save_with_pointer(&mut self) {
        self.steps.open().await;
        self.steps.activate_pointer("live-region-save").await;
        self.steps.activate_pointer("live-region-fail").await;
        self.steps
            .expect_text("live-region-error-status", "Could not save: disk full")
            .await;
        self.steps.activate_pointer("live-region-save").await;
        self.steps
            .expect_text("live-region-save-status", "Saved 2 times")
            .await;
        self.steps
            .expect_text("live-region-error-status", "")
            .await;
    }

    pub(super) async fn recover_from_failure_before_first_save(&mut self) {
        self.steps.open().await;
        self.steps.activate_pointer("live-region-fail").await;
        self.steps
            .expect_text("live-region-save-status", "Not saved")
            .await;
        self.steps
            .expect_text("live-region-error-status", "Could not save: disk full")
            .await;
        self.steps.activate_pointer("live-region-save").await;
        self.steps
            .expect_text("live-region-save-status", "Saved 1 time")
            .await;
        self.steps
            .expect_text("live-region-error-status", "")
            .await;
    }
}
