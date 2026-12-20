//! Read the alerts and dismiss the reporting banner.

use super::dsl::Alerts;
use super::protocol::AlertDriver;
use ewe_specs::{scenario, specification, AsyncFixture};

pub(super) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(super) struct AlertSpec<'a, F: AsyncFixture> {
    alerts: Alerts<'a, F::ProtocolDriver>,
}

#[specification(tests = alert_cases, async_fixture)]
impl<'a, F> AlertSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: AlertDriver,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            alerts: Alerts::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn dismiss_the_reporting_banner_once(&mut self) {
        self.alerts.given_i_see_the_reporting_banner().await;
        self.alerts.when_i_dismiss_the_reporting_banner().await;
        self.alerts.then_the_reporting_banner_is_gone();
        self.alerts.then_i_see_one_dismissal();
    }

    #[scenario]
    #[valtron::test]
    pub async fn a_second_dismissal_is_unavailable(&mut self) {
        self.alerts
            .given_i_have_dismissed_the_reporting_banner()
            .await;
        self.alerts.when_i_check_for_another_dismissal().await;
        self.alerts.then_i_cannot_dismiss_it_again();
        self.alerts.then_i_see_one_dismissal();
    }

    #[scenario]
    #[valtron::test]
    pub async fn keep_the_other_banners_after_dismissal(&mut self) {
        self.alerts.given_i_see_all_five_banners().await;
        self.alerts.when_i_dismiss_only_the_reporting_banner().await;
        self.alerts.then_the_reporting_banner_is_gone();
        self.alerts.then_the_other_four_banners_remain();
        self.alerts.then_i_see_one_dismissal();
    }

    #[scenario]
    #[valtron::test]
    pub async fn restore_the_reporting_banner(&mut self) {
        self.alerts
            .given_i_have_dismissed_the_reporting_banner()
            .await;
        self.alerts.when_i_reset_the_example().await;
        self.alerts.then_i_can_dismiss_the_reporting_banner();
    }

    #[scenario]
    #[valtron::test]
    pub async fn closing_the_maintenance_notice_keeps_its_message(&mut self) {
        self.alerts.given_i_see_the_maintenance_notice().await;
        self.alerts.when_i_close_the_maintenance_notice().await;
        self.alerts.then_the_maintenance_schedule_remains();
    }

    #[scenario]
    #[valtron::test]
    pub async fn read_the_workspace_summary(&mut self) {
        self.alerts.when_i_open_the_workspace_summary().await;
        self.alerts.then_i_see_who_has_access_and_who_pays();
    }

    #[scenario]
    #[valtron::test]
    pub async fn read_the_transfer_confirmation(&mut self) {
        self.alerts.when_i_open_the_transfer_confirmation().await;
        self.alerts.then_i_see_when_the_transfer_should_settle();
    }

    #[scenario]
    #[valtron::test]
    pub async fn read_the_recovery_code_warning(&mut self) {
        self.alerts.when_i_open_the_recovery_code_warning().await;
        self.alerts.then_i_see_how_to_replace_old_recovery_codes();
    }

    #[scenario]
    #[valtron::test]
    pub async fn read_the_payment_error(&mut self) {
        self.alerts.when_i_open_the_payment_error().await;
        self.alerts.then_i_see_the_three_payment_checks();
    }

    #[scenario]
    #[valtron::test]
    pub async fn recognise_a_calendar_conflict(&mut self) {
        self.alerts.when_i_open_the_calendar_conflict().await;
        self.alerts.then_i_see_a_calendar_and_the_overlap_duration();
    }

    #[scenario]
    #[valtron::test]
    pub async fn make_the_alerts_more_compact(&mut self) {
        self.alerts.given_i_see_the_initial_banners().await;
        self.alerts.when_i_choose_small_alerts().await;
        self.alerts.then_the_banners_are_closer_together();
    }

    #[scenario]
    #[valtron::test]
    pub async fn choose_the_smallest_alerts(&mut self) {
        self.alerts.given_i_see_small_alerts().await;
        self.alerts.when_i_choose_extra_small_alerts().await;
        self.alerts.then_the_banners_are_closer_together();
    }

    #[scenario]
    #[valtron::test]
    pub async fn enlarge_the_alerts(&mut self) {
        self.alerts.given_i_see_the_initial_banners().await;
        self.alerts.when_i_choose_large_alerts().await;
        self.alerts.then_the_banners_are_further_apart();
    }

    #[scenario]
    #[valtron::test]
    pub async fn return_to_medium_alerts(&mut self) {
        self.alerts.given_i_see_small_alerts().await;
        self.alerts.when_i_choose_medium_alerts().await;
        self.alerts.then_the_banners_return_to_the_initial_spacing();
    }
}

pub(super) use alert_cases as cases;
