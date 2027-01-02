//! Verify all `StatusBar` acceptance scenarios against the Kit specification.

use super::{dsl::StatusBarSteps, protocol::StatusBarPanel};

pub(super) struct StatusBarSpec<'a, P> {
    steps: StatusBarSteps<'a, P>,
}

impl<'a, P: StatusBarPanel> StatusBarSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: StatusBarSteps::new(panel),
        }
    }

    pub(super) async fn open_status_bar(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("status-bar-branch-icon", "github.svg")
            .await;
        self.steps
            .expect_text("status-bar-branch-label", "main")
            .await;
        self.steps
            .expect_icon_suffix("status-bar-ok-icon", "circle-check.svg")
            .await;
        self.steps.expect_text("status-bar-ok-count", "0").await;
        self.steps
            .expect_icon_suffix("status-bar-info-icon", "info.svg")
            .await;
        self.steps.expect_text("status-bar-info-count", "2").await;
        self.steps
            .expect_text("status-bar-position", "Ln 12, Col 34")
            .await;
        self.steps.expect_text("status-bar-encoding", "UTF-8").await;
        self.steps.expect_text("status-bar-language", "Rust").await;

        let branch_icon = self.steps.bounds("status-bar-branch-icon").await;
        let branch = self.steps.bounds("status-bar-branch").await;
        let sep_left = self.steps.bounds("status-bar-editor-sep-left").await;
        let metrics = self.steps.bounds("status-bar-editor-metrics").await;
        assert!(branch_icon.left < sep_left.left);
        assert!(branch.right() <= sep_left.left + 2.0);
        assert!(sep_left.right() <= metrics.left + 2.0);

        let pos = self.steps.bounds("status-bar-position").await;
        let sep_right = self.steps.bounds("status-bar-editor-sep-right").await;
        let encoding = self.steps.bounds("status-bar-encoding").await;
        let language = self.steps.bounds("status-bar-language").await;
        assert!(pos.right() <= sep_right.left + 2.0);
        assert!(sep_right.right() <= encoding.left + 2.0);
        assert!(encoding.right() <= language.left + 2.0);

        assert!(!self.steps.has_node("status-bar-editor-center").await);
        assert!(!self.steps.has_node("status-bar-toggle").await);
        assert!(!self.steps.has_node("status-bar-reset").await);
    }

    pub(super) async fn read_its_tooltip(&mut self) {
        self.steps.open().await;
        self.steps.hover("status-bar-branch").await;
        self.steps
            .expect_text("status-bar-branch-tip", "Git branch")
            .await;
        self.steps
            .expect_text("status-bar-branch-label", "main")
            .await;
        assert!(!self.steps.has_node("status-bar-notice-title").await);

        self.steps.hover("status-bar-position").await;
        self.steps
            .expect_text("status-bar-position-tip", "Go to Line/Column")
            .await;
        self.steps
            .expect_text("status-bar-position", "Ln 12, Col 34")
            .await;
        assert!(!self.steps.has_node("status-bar-notice-title").await);
    }

    pub(super) async fn read_its_groups(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("status-bar-connected-icon", "check.svg")
            .await;
        self.steps
            .expect_text("status-bar-connected-text", "Connected")
            .await;
        self.steps.expect_value("status-bar-sync-ring", "45").await;
        self.steps
            .expect_text("status-bar-sync-label", "Syncing…")
            .await;
        self.steps
            .expect_text("status-bar-saved-text", "All changes saved")
            .await;
        self.steps
            .expect_icon_suffix("status-bar-bell-icon", "bell.svg")
            .await;
        self.steps
            .expect_text("status-bar-notifications-label", "3")
            .await;
        assert!(!self.steps.has_node("status-bar-notice-title").await);

        let check = self.steps.bounds("status-bar-connected-icon").await;
        let connected = self.steps.bounds("status-bar-connected-text").await;
        let ring = self.steps.bounds("status-bar-sync-ring").await;
        let syncing = self.steps.bounds("status-bar-sync-label").await;
        let saved = self.steps.bounds("status-bar-saved-text").await;
        let bell = self.steps.bounds("status-bar-bell-icon").await;
        let count = self.steps.bounds("status-bar-notifications-label").await;
        assert!(check.right() <= connected.left + 2.0);
        assert!(connected.right() <= ring.left + 2.0);
        assert!(ring.right() <= syncing.left + 2.0);
        assert!(syncing.right() <= saved.left + 2.0);
        assert!(saved.right() <= bell.left + 2.0);
        assert!(bell.right() <= count.left + 2.0);

        for (passive, check_id, expected) in [
            (
                "status-bar-connected",
                "status-bar-connected-text",
                "Connected",
            ),
            (
                "status-bar-saved",
                "status-bar-saved-text",
                "All changes saved",
            ),
            ("status-bar-syncing", "status-bar-sync-label", "Syncing…"),
            ("status-bar-info-metric", "status-bar-info-count", "2"),
            ("status-bar-ok-metric", "status-bar-ok-count", "0"),
        ] {
            self.steps.click(passive).await;
            self.steps.redraw().await;
            assert!(!self.steps.has_node("status-bar-notice-title").await);
            self.steps.expect_text(check_id, expected).await;
            self.steps.expect_value("status-bar-sync-ring", "45").await;
        }
    }

    pub(super) async fn hover_over_the_count(&mut self) {
        self.steps.open().await;
        self.steps.hover("status-bar-notifications").await;
        self.steps
            .expect_text("status-bar-notifications-tip", "3 notifications")
            .await;
        self.steps
            .expect_text("status-bar-notifications-label", "3")
            .await;
        assert!(!self.steps.has_node("status-bar-notice-title").await);
    }

    pub(super) async fn compare_the_five_rows(&mut self) {
        self.steps.open().await;
        let r1 = self.steps.bounds("status-bar-align-1").await;
        let r1_center = self.steps.bounds("status-bar-align-1-center").await;
        assert!(
            r1_center.left <= r1.left + 24.0,
            "Lone center should start on left: {r1_center:?} inside {r1:?}"
        );

        let r2 = self.steps.bounds("status-bar-align-2").await;
        let r2_start = self.steps.bounds("status-bar-align-2-start").await;
        let r2_center = self.steps.bounds("status-bar-align-2-center").await;
        assert!(r2_start.left <= r2.left + 24.0);
        assert!(
            r2_center.right() >= r2.right() - 24.0,
            "Center with only left neighbor should move to end: {r2_center:?} inside {r2:?}"
        );

        let r3 = self.steps.bounds("status-bar-align-3").await;
        let r3_center = self.steps.bounds("status-bar-align-3-center").await;
        let r3_end = self.steps.bounds("status-bar-align-3-end").await;
        assert!(
            r3_center.left <= r3.left + 24.0,
            "Center with only right neighbor should stay at start: {r3_center:?} inside {r3:?}"
        );
        assert!(r3_end.right() >= r3.right() - 24.0);

        let r4_start = self.steps.bounds("status-bar-align-4-start").await;
        let r4_center = self.steps.bounds("status-bar-align-4-center").await;
        let r4_end = self.steps.bounds("status-bar-align-4-end").await;
        assert!(r4_start.right() < r4_center.left);
        assert!(r4_center.right() < r4_end.left);

        let r5_start = self.steps.bounds("status-bar-align-5-start").await;
        let r5_end = self.steps.bounds("status-bar-align-5-end").await;
        self.steps
            .expect_text("status-bar-align-5-start", "Left")
            .await;
        self.steps
            .expect_text("status-bar-align-5-end", "Right")
            .await;
        assert!(r5_start.right() < r5_end.left);
        assert!(!self.steps.has_node("status-bar-align-5-center").await);
    }

    pub(super) async fn compare_the_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "StatusBar").await;
        self.steps
            .expect_text(
                "panel-description",
                "A horizontal bar with left/center/right regions, usually placed at the bottom.",
            )
            .await;
        self.steps
            .expect_text("status-bar-editor-heading", "Editor")
            .await;
        self.steps
            .expect_text(
                "status-bar-editor-description",
                "Places repository state on the left and document state on the right.",
            )
            .await;
        self.steps
            .expect_text("status-bar-app-heading", "Application")
            .await;
        self.steps
            .expect_text(
                "status-bar-app-description",
                "Combines connectivity, progress, save state, and notifications.",
            )
            .await;
        self.steps
            .expect_text("status-bar-align-heading", "Alignment")
            .await;
        self.steps
            .expect_text(
                "status-bar-align-description",
                "Center content adapts when either side is empty or populated.",
            )
            .await;
    }

    pub(super) async fn click_main(&mut self) {
        self.steps.open().await;
        self.steps.click("status-bar-branch").await;
        self.steps
            .expect_text("status-bar-notice-title", "Switch branch")
            .await;
    }

    pub(super) async fn click_the_line_position(&mut self) {
        self.steps.open().await;
        self.steps.click("status-bar-position").await;
        self.steps
            .expect_text("status-bar-notice-title", "Go to Line/Column")
            .await;
    }

    pub(super) async fn inspect_syncing(&mut self) {
        self.steps.open().await;
        self.steps.expect_value("status-bar-sync-ring", "45").await;
        self.steps
            .expect_text("status-bar-sync-label", "Syncing…")
            .await;
        self.steps
            .expect_text("status-bar-notifications-label", "3")
            .await;
        let ring = self.steps.bounds("status-bar-sync-ring").await;
        let label = self.steps.bounds("status-bar-sync-label").await;
        assert!((ring.width - 16.0).abs() <= 2.0);
        assert!((ring.height - 16.0).abs() <= 2.0);
        assert!(ring.right() <= label.left);
    }

    pub(super) async fn activate_utf_8(&mut self) {
        self.steps.open().await;
        self.steps.click("status-bar-encoding").await;
        self.steps
            .expect_text("status-bar-notice-title", "Select encoding")
            .await;
    }

    pub(super) async fn activate_rust(&mut self) {
        self.steps.open().await;
        self.steps.click("status-bar-language").await;
        self.steps
            .expect_text("status-bar-notice-title", "Select language")
            .await;
    }

    pub(super) async fn activate_the_bell_beside_3(&mut self) {
        self.steps.open().await;
        self.steps.click("status-bar-notifications").await;
        self.steps
            .expect_text("status-bar-notice-title", "3 notifications")
            .await;
    }

    pub(super) async fn read_the_alignment_captions(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("status-bar-align-1-center", "Center only → start-aligned")
            .await;
        self.steps
            .expect_text("status-bar-align-2-center", "Center → end (only left)")
            .await;
        self.steps
            .expect_text("status-bar-align-3-center", "Center → start (only right)")
            .await;
        self.steps
            .expect_text(
                "status-bar-align-4-center",
                "Center → centered (left + right)",
            )
            .await;
    }

    pub(super) async fn dismiss_notice_after_command(&mut self) {
        self.steps.open().await;
        self.steps.click("status-bar-branch").await;
        self.steps
            .expect_text("status-bar-notice-title", "Switch branch")
            .await;
        self.steps.hover("status-bar-notice").await;
        self.steps.click("status-bar-notice-close").await;
        assert!(!self.steps.has_node("status-bar-notice-title").await);
    }

    pub(super) async fn toggle_light_and_dark_theme(&mut self) {
        self.steps.open().await;
        self.steps.toggle_theme().await;
        self.steps
            .expect_text("status-bar-editor-heading", "Editor")
            .await;
        self.steps
            .expect_text("status-bar-branch-label", "main")
            .await;
        self.steps
            .expect_text("status-bar-sync-label", "Syncing…")
            .await;

        self.steps.toggle_theme().await;
        self.steps
            .expect_text("status-bar-editor-heading", "Editor")
            .await;
        self.steps
            .expect_text("status-bar-branch-label", "main")
            .await;
        self.steps
            .expect_text("status-bar-sync-label", "Syncing…")
            .await;
    }
}
