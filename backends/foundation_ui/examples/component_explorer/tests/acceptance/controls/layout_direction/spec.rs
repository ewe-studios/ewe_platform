//! Verify all `LayoutDirection` acceptance scenarios against the Kit specification.

use super::{dsl::LayoutDirectionSteps, protocol::LayoutDirectionPanel};

pub(super) struct LayoutDirectionSpec<'a, P> {
    steps: LayoutDirectionSteps<'a, P>,
}

impl<'a, P: LayoutDirectionPanel> LayoutDirectionSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: LayoutDirectionSteps::new(panel),
        }
    }

    pub(super) async fn open_layout_direction(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("layout-direction-status", "Left to right")
            .await;
        self.steps
            .expect_text("layout-direction-flip", "Switch to Right to Left")
            .await;
        self.steps
            .expect_selected("layout-direction-tab-account", true)
            .await;
        self.steps
            .expect_selected("layout-direction-tab-profile", false)
            .await;
        self.steps
            .expect_selected("layout-direction-tab-settings", false)
            .await;
        assert!(!self.steps.has_node("layout-direction-overview").await);
        assert!(!self.steps.has_node("layout-direction-details").await);
        assert!(!self.steps.has_node("layout-direction-reset").await);
        assert!(!self.steps.has_node("layout-direction-result").await);
    }

    pub(super) async fn switch_to_right_to_left(&mut self) {
        self.steps.open().await;
        let ltr_save = self.steps.bounds("layout-direction-save").await;
        let ltr_cancel = self.steps.bounds("layout-direction-cancel").await;
        let ltr_account = self.steps.bounds("layout-direction-tab-account").await;
        let ltr_settings = self.steps.bounds("layout-direction-tab-settings").await;
        assert!(ltr_save.right() < ltr_cancel.left);
        assert!(ltr_account.right() < ltr_settings.left);

        self.steps.click("layout-direction-flip").await;
        self.steps
            .expect_text("layout-direction-status", "Right to left")
            .await;
        self.steps
            .expect_text("layout-direction-flip", "Switch to Left to Right")
            .await;

        let rtl_status = self.steps.bounds("layout-direction-status").await;
        let rtl_flip = self.steps.bounds("layout-direction-flip").await;
        assert!(rtl_flip.right() < rtl_status.left);

        let rtl_save = self.steps.bounds("layout-direction-save").await;
        let rtl_cancel = self.steps.bounds("layout-direction-cancel").await;
        let rtl_account = self.steps.bounds("layout-direction-tab-account").await;
        let rtl_settings = self.steps.bounds("layout-direction-tab-settings").await;
        assert!(rtl_cancel.right() < rtl_save.left);
        assert!(rtl_settings.right() < rtl_account.left);
        self.steps
            .expect_text("layout-direction-tab-account", "الحساب")
            .await;
        self.steps
            .expect_text("layout-direction-tab-profile", "الملف الشخصي")
            .await;
        self.steps
            .expect_text("layout-direction-tab-settings", "الإعدادات")
            .await;
    }

    pub(super) async fn enter_arabic_name(&mut self) {
        self.steps.open().await;
        self.steps.replace_text("layout-direction-name", "").await;
        self.steps
            .expect_placeholder("layout-direction-name", "الاسم الكامل")
            .await;
        self.steps
            .replace_text("layout-direction-name", "مرحبا بالعالم")
            .await;
        self.steps
            .expect_value("layout-direction-name", "مرحبا بالعالم")
            .await;
        self.steps
            .expect_text("layout-direction-name-label", "الاسم")
            .await;
    }

    pub(super) async fn switch_back_to_left_to_right(&mut self) {
        self.steps.open().await;
        let initial_save = self.steps.bounds("layout-direction-save").await;

        self.steps.click("layout-direction-tab-profile").await;
        self.steps.click("layout-direction-tab-settings").await;
        self.steps.click("layout-direction-notifications").await;
        self.steps.click("layout-direction-remember").await;
        self.steps.move_slider("layout-direction-volume", 0.0).await;
        self.steps.move_slider("layout-direction-volume", 1.0).await;
        self.steps
            .replace_text("layout-direction-name", "ليلى")
            .await;
        self.steps
            .replace_text("layout-direction-search", "كتاب")
            .await;

        self.steps
            .invoke_without_focus("layout-direction-flip")
            .await;
        self.steps
            .expect_text("layout-direction-status", "Right to left")
            .await;
        self.steps.expect_focused("layout-direction-search").await;
        self.steps
            .expect_value("layout-direction-search", "كتاب")
            .await;

        self.steps
            .invoke_without_focus("layout-direction-flip")
            .await;
        self.steps
            .expect_text("layout-direction-status", "Left to right")
            .await;
        self.steps.expect_focused("layout-direction-search").await;
        self.steps
            .expect_value("layout-direction-search", "كتاب")
            .await;
        self.steps
            .expect_value("layout-direction-name", "ليلى")
            .await;
        self.steps
            .expect_selected("layout-direction-tab-settings", true)
            .await;
        self.steps
            .expect_checked("layout-direction-remember", true)
            .await;
        self.steps
            .expect_checked("layout-direction-notifications", false)
            .await;
        self.steps
            .expect_value("layout-direction-volume", "100")
            .await;

        let restored_save = self.steps.bounds("layout-direction-save").await;
        assert!((restored_save.left - initial_save.left).abs() <= 2.0);
    }

    pub(super) async fn compare_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("panel-title", "Layout Direction")
            .await;
        self.steps
            .expect_text(
                "panel-description",
                "Right-to-left layout follows one global direction for the whole app.",
            )
            .await;
        self.steps
            .expect_text("layout-direction-heading", "Direction")
            .await;
        self.steps
            .expect_text(
                "layout-direction-description",
                "One global setting; components never take a per-instance direction.",
            )
            .await;
        self.steps
            .expect_text("layout-direction-form-heading", "Arabic Form")
            .await;
    }

    pub(super) async fn read_original_controls(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("layout-direction-name-label", "الاسم")
            .await;
        self.steps
            .expect_value("layout-direction-name", "مرحبا بالعالم")
            .await;
        self.steps
            .expect_placeholder("layout-direction-search", "بحث…")
            .await;
        self.steps
            .expect_text("layout-direction-notifications-label", "الإشعارات")
            .await;
        self.steps
            .expect_text(
                "layout-direction-notifications-desc",
                "تلقي التحديثات حول نشاط حسابك.",
            )
            .await;
        self.steps
            .expect_checked("layout-direction-notifications", true)
            .await;
        self.steps
            .expect_checked("layout-direction-remember", false)
            .await;
        self.steps
            .expect_text("layout-direction-volume-label", "مستوى الصوت")
            .await;
        self.steps
            .expect_value("layout-direction-volume", "30")
            .await;
        self.steps.expect_text("layout-direction-save", "حفظ").await;
        self.steps
            .expect_text("layout-direction-cancel", "إلغاء")
            .await;
        self.steps
            .expect_text("layout-direction-next", "التالي")
            .await;

        let name = self.steps.bounds("layout-direction-name").await;
        let search = self.steps.bounds("layout-direction-search").await;
        let volume = self.steps.bounds("layout-direction-volume").await;
        assert!((name.width - 560.0).abs() <= 2.0);
        assert!((search.width - 560.0).abs() <= 2.0);
        assert!((volume.width - 560.0).abs() <= 2.0);
    }

    pub(super) async fn inspect_next(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("layout-direction-next-icon", "chevron-right.svg")
            .await;
        self.steps.click("layout-direction-flip").await;
        self.steps
            .expect_icon_suffix("layout-direction-next-icon", "chevron-left.svg")
            .await;
    }

    pub(super) async fn inspect_restored_next(&mut self) {
        self.steps.open().await;
        self.steps.click("layout-direction-flip").await;
        self.steps
            .expect_icon_suffix("layout-direction-next-icon", "chevron-left.svg")
            .await;
        self.steps.click("layout-direction-flip").await;
        self.steps
            .expect_icon_suffix("layout-direction-next-icon", "chevron-right.svg")
            .await;
    }
}
