//! Read the alerts and dismiss the reporting banner.

use super::dsl::{aligned, bullets, check_title, Alerts};
use super::protocol::AlertDriver;
use super::protocol::Part;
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
    pub async fn open_the_four_sections(&mut self) {
        let page = self.alerts.open().await;
        assert_eq!(page.values().filter(|i| i.kind == Part::Icon).count(), 11);
    }
    #[scenario]
    #[valtron::test]
    pub async fn read_the_four_variants(&mut self) {
        let page = self.alerts.open().await;
        self.alerts.check_status_fills(false).await;
        aligned(
            &page,
            &[
                "maintenance-title",
                "transfer-title",
                "recovery-message",
                "payment-title",
            ],
        );
    }
    #[scenario]
    #[valtron::test]
    pub async fn closing_maintenance_adds_no_message(&mut self) {
        let before = self.alerts.open().await;
        let after = self.alerts.close("maintenance-dismiss", true).await;
        assert_eq!(before["maintenance-title"].y, after["maintenance-title"].y);
    }
    #[scenario]
    #[valtron::test]
    pub async fn compare_the_five_banner_strips(&mut self) {
        let page = self.alerts.open().await;
        self.alerts.check_status_fills(true).await;
        aligned(
            &page,
            &[
                "reporting-message",
                "update-message",
                "import-message",
                "expiry-message",
                "disconnected-message",
            ],
        );
        // Wrapped messages use more lines. Compare the space between text blocks.
        let separation = |a: &str, b: &str| page[b].y - page[a].y - page[a].height;
        let gap = separation("update-message", "import-message");
        assert!(
            (gap - 30.).abs() <= 1.,
            "Two Medium insets, two borders and eight clear pixels"
        );
        for (a, b) in [
            ("reporting-message", "update-message"),
            ("import-message", "expiry-message"),
            ("expiry-message", "disconnected-message"),
        ] {
            assert!((separation(a, b) - gap).abs() <= 1.);
        }
    }
    #[scenario]
    #[valtron::test]
    pub async fn dismiss_only_reporting_and_keep_it_closed(&mut self) {
        let before = self.alerts.open().await;
        let after = self.alerts.close("reporting-dismiss", false).await;
        assert!((after["update-message"].y - before["reporting-message"].y).abs() <= 1.);
        self.alerts.close("maintenance-dismiss", false).await;
    }
    #[scenario]
    #[valtron::test]
    pub async fn wrap_calendar_details_beside_the_icon(&mut self) {
        let page = self.alerts.open().await;
        assert!(page["overlap-message"].height > page["overlap-title"].height);
    }
    #[scenario]
    #[valtron::test]
    pub async fn read_workspace_bullets(&mut self) {
        let page = self.alerts.open().await;
        bullets(&page, "workspace-message", &["members", "billing"]);
    }
    #[scenario]
    #[valtron::test]
    pub async fn compare_leading_symbols_and_close_controls(&mut self) {
        let page = self.alerts.open().await;
        aligned(
            &page,
            &[
                "workspace-icon",
                "maintenance-icon",
                "transfer-icon",
                "recovery-icon",
                "payment-icon",
                "reporting-icon",
                "update-icon",
                "import-icon",
                "expiry-icon",
                "disconnected-icon",
                "overlap-icon",
            ],
        );
        aligned(&page, &["maintenance-dismiss", "reporting-dismiss"]);
        // The toolbar ends at the right frame edge. Compare the inset on each side.
        let left = page["banner-heading"].x;
        let right = page["size"].x + page["size"].width;
        let width = right - left;
        let leading = &page["reporting-icon"];
        let trailing = &page["reporting-dismiss"];
        let start = leading.x + leading.width / 2.;
        let end = trailing.x + trailing.width / 2.;
        // Kit spans 854 pixels. The symbol center sits 178 pixels inside the frame.
        let inset = width * 178. / 854.;
        assert!(
            (start - left - inset).abs() <= leading.width,
            "Two-thirds column left inset"
        );
        assert!(
            (right - end - inset).abs() <= leading.width,
            "Two-thirds column right inset"
        );
    }
    #[scenario]
    #[valtron::test]
    pub async fn read_payment_instructions(&mut self) {
        let page = self.alerts.open().await;
        bullets(&page, "payment-message", &["card", "funds", "address"]);
    }
    #[scenario]
    #[valtron::test]
    pub async fn read_the_schedule_conflict(&mut self) {
        let page = self.alerts.open().await;
        aligned(&page, &["overlap-title", "overlap-message"]);
    }
    #[scenario]
    #[valtron::test]
    pub async fn choose_small(&mut self) {
        self.alerts.change_size("Medium", "Small").await;
    }
    #[scenario]
    #[valtron::test]
    pub async fn choose_xsmall(&mut self) {
        self.alerts.change_size("Small", "XSmall").await;
    }
    #[scenario]
    #[valtron::test]
    pub async fn choose_large(&mut self) {
        self.alerts.change_size("XSmall", "Large").await;
    }
    #[scenario]
    #[valtron::test]
    pub async fn choose_medium(&mut self) {
        self.alerts.change_size("Large", "Medium").await;
    }
    #[scenario]
    #[valtron::test]
    pub async fn compare_headings_and_descriptions(&mut self) {
        let page = self.alerts.open().await;
        check_title(&page);
        aligned(
            &page,
            &[
                "default-heading",
                "default-description",
                "variants-heading",
                "variants-description",
                "banner-heading",
                "banner-description",
                "custom-heading",
                "custom-description",
            ],
        );
    }
}
pub(super) use alert_cases as cases;
