//! Describe the notices that a reader can see and dismiss.

use super::protocol::{AlertDriver, AlertSize, AlertView, Notice};

pub(super) struct Alerts<'a, D> {
    driver: &'a mut D,
    observed: Option<AlertView>,
    initial_spacing: Option<f64>,
    previous_spacing: Option<f64>,
}

impl<'a, D: AlertDriver> Alerts<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            observed: None,
            initial_spacing: None,
            previous_spacing: None,
        }
    }

    fn view(&self) -> &AlertView {
        self.observed.as_ref().expect("Observe the alert examples")
    }

    fn message(&self, notice: Notice, expected: &str) {
        let actual = self.view().messages.get(&notice).expect("Read the notice");
        assert_eq!(actual, expected, "{notice:?}");
    }

    async fn open(&mut self, notices: &[Notice]) {
        self.observed = Some(self.driver.open_alerts(notices).await);
    }

    pub(super) async fn when_i_open_the_workspace_summary(&mut self) {
        self.open(&[
            Notice::WorkspaceTitle,
            Notice::Workspace,
            Notice::Members,
            Notice::Billing,
        ])
        .await;
    }

    pub(super) async fn when_i_open_the_transfer_confirmation(&mut self) {
        self.open(&[Notice::TransferTitle, Notice::Transfer]).await;
    }

    pub(super) async fn when_i_open_the_recovery_code_warning(&mut self) {
        self.open(&[Notice::Recovery]).await;
    }

    pub(super) async fn when_i_open_the_payment_error(&mut self) {
        self.open(&[
            Notice::PaymentTitle,
            Notice::Payment,
            Notice::Card,
            Notice::Funds,
            Notice::Address,
        ])
        .await;
    }

    pub(super) async fn when_i_open_the_calendar_conflict(&mut self) {
        self.open(&[Notice::Calendar, Notice::OverlapTitle, Notice::Overlap])
            .await;
    }

    pub(super) async fn given_i_see_the_reporting_banner(&mut self) {
        self.open(&[
            Notice::Reporting,
            Notice::DismissReporting,
            Notice::Dismissals,
        ])
        .await;
        self.then_i_can_dismiss_the_reporting_banner();
        self.check_no_dismissals();
    }

    pub(super) fn then_i_can_dismiss_the_reporting_banner(&self) {
        self.message(
            Notice::Reporting,
            "Reporting is read-only while the nightly ledger closes.",
        );
        self.message(Notice::DismissReporting, "Dismiss reporting banner");
    }

    pub(super) async fn when_i_dismiss_the_reporting_banner(&mut self) {
        self.observed = Some(self.driver.dismiss_reporting(&[]).await);
    }

    pub(super) fn then_the_reporting_banner_is_gone(&self) {
        assert!(self.view().absent.contains(&Notice::Reporting));
        assert!(self.view().absent.contains(&Notice::DismissReporting));
    }

    fn check_no_dismissals(&self) {
        self.message(Notice::Dismissals, "Reporting banner dismissals: 0");
    }

    pub(super) fn then_i_see_one_dismissal(&self) {
        self.message(Notice::Dismissals, "Reporting banner dismissals: 1");
    }

    pub(super) async fn when_i_check_for_another_dismissal(&mut self) {
        self.observed = Some(self.driver.check_dismissal().await);
    }

    pub(super) fn then_i_cannot_dismiss_it_again(&self) {
        assert!(self.view().absent.contains(&Notice::DismissReporting));
    }

    pub(super) async fn given_i_see_all_five_banners(&mut self) {
        self.open(&[
            Notice::Reporting,
            Notice::DismissReporting,
            Notice::Dismissals,
            Notice::Update,
            Notice::Import,
            Notice::Expiry,
            Notice::Disconnected,
        ])
        .await;
        self.then_i_can_dismiss_the_reporting_banner();
        self.check_no_dismissals();
        self.then_the_other_four_banners_remain();
    }

    pub(super) async fn when_i_dismiss_only_the_reporting_banner(&mut self) {
        self.observed = Some(
            self.driver
                .dismiss_reporting(&[
                    Notice::Update,
                    Notice::Import,
                    Notice::Expiry,
                    Notice::Disconnected,
                ])
                .await,
        );
    }

    pub(super) fn then_the_other_four_banners_remain(&self) {
        self.message(
            Notice::Update,
            "A new desktop update will install after you restart.",
        );
        self.message(Notice::Import, "All 1,284 records finished importing.");
        self.message(
            Notice::Expiry,
            "Your API key expires in 6 days. Rotate it before August 19.",
        );
        self.message(
            Notice::Disconnected,
            "Live updates are disconnected. Changes may be delayed.",
        );
    }

    pub(super) async fn given_i_have_dismissed_the_reporting_banner(&mut self) {
        self.given_i_see_the_reporting_banner().await;
        self.when_i_dismiss_the_reporting_banner().await;
        self.then_the_reporting_banner_is_gone();
        self.then_i_see_one_dismissal();
    }

    pub(super) async fn when_i_reset_the_example(&mut self) {
        self.observed = Some(self.driver.reset_alerts().await);
    }

    pub(super) async fn given_i_see_the_maintenance_notice(&mut self) {
        self.open(&[
            Notice::MaintenanceTitle,
            Notice::Maintenance,
            Notice::CloseMaintenance,
        ])
        .await;
        self.check_schedule();
        self.message(Notice::CloseMaintenance, "Close maintenance notice");
    }

    pub(super) async fn when_i_close_the_maintenance_notice(&mut self) {
        self.observed = Some(self.driver.close_maintenance().await);
    }

    fn check_schedule(&self) {
        self.message(Notice::MaintenanceTitle, "Scheduled maintenance");
        self.message(
            Notice::Maintenance,
            "Maintenance starts Friday at 22:00 UTC.",
        );
    }

    pub(super) fn then_the_maintenance_schedule_remains(&self) {
        self.check_schedule();
    }

    pub(super) fn then_i_see_who_has_access_and_who_pays(&self) {
        self.message(Notice::WorkspaceTitle, "Workspace settings saved");
        self.message(Notice::Workspace, "Your workspace is ready for the team.");
        self.message(Notice::Members, "12 members have access");
        self.message(Notice::Billing, "Billing remains with the workspace owner");
    }

    pub(super) fn then_i_see_when_the_transfer_should_settle(&self) {
        self.message(Notice::TransferTitle, "Transfer submitted");
        self.message(
            Notice::Transfer,
            "The transfer is queued and usually settles within one business day.",
        );
    }

    pub(super) fn then_i_see_how_to_replace_old_recovery_codes(&self) {
        self.message(Notice::Recovery, "Two teammates still use recovery codes generated more than a year ago.\nAsk them to generate a fresh set in Security settings.");
    }

    pub(super) fn then_i_see_the_three_payment_checks(&self) {
        self.message(Notice::PaymentTitle, "Unable to process your payment.");
        self.message(
            Notice::Payment,
            "Please verify your billing information and try again.",
        );
        self.message(Notice::Card, "Check your card details");
        self.message(Notice::Funds, "Ensure sufficient funds");
        self.message(Notice::Address, "Verify billing address");
    }

    pub(super) fn then_i_see_a_calendar_and_the_overlap_duration(&self) {
        self.message(Notice::Calendar, "Calendar");
        self.message(Notice::OverlapTitle, "Two events overlap by 30 minutes");
        self.message(Notice::Overlap, "The quarterly planning review overlaps with the APAC operations call. Move one event or invite another owner before sending the agenda.");
    }

    fn spacing(&self) -> f64 {
        self.view().banner_spacing.expect("Measure the two banners")
    }

    pub(super) async fn given_i_see_the_initial_banners(&mut self) {
        self.open(&[Notice::Update, Notice::Import]).await;
        let spacing = self.spacing();
        assert!(
            spacing.is_finite() && spacing > 0.,
            "Initial banner spacing"
        );
        self.initial_spacing = Some(spacing);
    }

    pub(super) async fn given_i_see_small_alerts(&mut self) {
        self.given_i_see_the_initial_banners().await;
        self.when_i_choose_small_alerts().await;
        self.then_the_banners_are_closer_together();
    }

    async fn choose(&mut self, size: AlertSize) {
        let previous = self.spacing();
        self.previous_spacing = Some(previous);
        self.observed = Some(self.driver.choose_size(size, previous).await);
    }

    pub(super) async fn when_i_choose_small_alerts(&mut self) {
        self.choose(AlertSize::Small).await;
    }

    pub(super) async fn when_i_choose_extra_small_alerts(&mut self) {
        self.choose(AlertSize::ExtraSmall).await;
    }

    pub(super) async fn when_i_choose_medium_alerts(&mut self) {
        self.choose(AlertSize::Medium).await;
    }

    pub(super) async fn when_i_choose_large_alerts(&mut self) {
        self.choose(AlertSize::Large).await;
    }

    pub(super) fn then_the_banners_are_closer_together(&self) {
        assert!(self.spacing() < self.previous_spacing.expect("Read the previous spacing"));
    }

    pub(super) fn then_the_banners_return_to_the_initial_spacing(&self) {
        assert_eq!(
            self.spacing(),
            self.initial_spacing
                .expect("Measure the initial Medium spacing"),
            "Medium banner spacing"
        );
    }

    pub(super) fn then_the_banners_are_further_apart(&self) {
        assert!(self.spacing() > self.previous_spacing.expect("Read the previous spacing"));
    }
}
