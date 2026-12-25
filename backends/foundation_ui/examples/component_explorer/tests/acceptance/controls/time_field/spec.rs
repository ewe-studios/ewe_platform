//! Define the `TimeField` acceptance scenarios shared across desktop modes.

use super::{
    dsl::TimeFieldSteps,
    protocol::{Input, SizeChoice, TimeFieldPanel},
};

pub(super) struct TimeFieldSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: TimeFieldPanel> TimeFieldSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_time_field(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        s.expect_text("time-field-default-hour", "09").await;
        s.expect_text("time-field-default-minute", "30").await;
        s.expect_text("time-field-default-value", "Value: 09:30:00")
            .await;
        s.expect_text("time-field-seconds-hour", "09").await;
        s.expect_text("time-field-seconds-minute", "30").await;
        s.expect_text("time-field-seconds-second", "00").await;
        s.expect_text("time-field-twelve-hour", "09").await;
        s.expect_text("time-field-twelve-minute", "30").await;
        s.expect_text("time-field-twelve-period", "AM").await;
        s.expect_text("time-field-size", "Size: Medium").await;
        assert!(!s.has_node("time-field-disabled-description").await);
        assert!(!s.has_node("time-field-reset").await);
    }

    pub(super) async fn press_up(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-default-minute")).await);
        s.act(Input::PressKey("up")).await;
        s.expect_text("time-field-default-hour", "09").await;
        s.expect_text("time-field-default-minute", "31").await;
        s.expect_text("time-field-default-value", "Value: 09:31:00")
            .await;
    }

    pub(super) async fn press_down(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-default-minute")).await);
        s.act(Input::PressKey("down")).await;
        s.expect_text("time-field-default-hour", "09").await;
        s.expect_text("time-field-default-minute", "29").await;
        s.expect_text("time-field-default-value", "Value: 09:29:00")
            .await;
    }

    pub(super) async fn type_14(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-default-hour")).await);
        s.act(Input::PressKey("1")).await;
        s.act(Input::PressKey("4")).await;
        s.expect_text("time-field-default-hour", "14").await;
        s.expect_text("time-field-default-value", "Value: 14:30:00")
            .await;
        assert_eq!(
            s.focused().await.as_deref(),
            Some("time-field-default-minute")
        );
    }

    pub(super) async fn enter_45_seconds(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-seconds-second")).await);
        s.act(Input::PressKey("4")).await;
        s.act(Input::PressKey("5")).await;
        s.expect_text("time-field-seconds-second", "45").await;
        s.expect_text("time-field-default-value", "Value: 09:30:00")
            .await;
    }

    pub(super) async fn type_p_period(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-twelve-period")).await);
        s.act(Input::PressKey("p")).await;
        s.expect_text("time-field-twelve-hour", "09").await;
        s.expect_text("time-field-twelve-minute", "30").await;
        s.expect_text("time-field-twelve-period", "PM").await;
    }

    pub(super) async fn type_a_period(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-twelve-period")).await);
        s.act(Input::PressKey("p")).await;
        s.expect_text("time-field-twelve-period", "PM").await;
        s.act(Input::PressKey("a")).await;
        s.expect_text("time-field-twelve-period", "AM").await;
    }

    pub(super) async fn disabled_refuses_edits(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert_eq!(s.enabled("time-field-disabled-hour").await, Some(false));
        assert!(!s.act(Input::Focus("time-field-disabled-hour")).await);
        s.act(Input::PressKey("up")).await;
        s.expect_text("time-field-disabled-hour", "09").await;
        s.expect_text("time-field-disabled-minute", "30").await;
    }

    pub(super) async fn compare_invalid_with_disabled(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        let invalid_border = s.border_color("time-field-invalid").await;
        let disabled_border = s.border_color("time-field-disabled").await;
        assert!(invalid_border[0] > 0.8 && invalid_border[1] < 0.4 && invalid_border[2] < 0.4);
        assert!((disabled_border[0] - disabled_border[1]).abs() < 0.05);
    }

    pub(super) async fn edit_invalid_time(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-invalid-minute")).await);
        s.act(Input::PressKey("up")).await;
        s.expect_text("time-field-invalid-hour", "09").await;
        s.expect_text("time-field-invalid-minute", "31").await;
        let invalid_border = s.border_color("time-field-invalid").await;
        assert!(invalid_border[0] > 0.8 && invalid_border[1] < 0.4);
        s.expect_text("time-field-default-value", "Value: 09:30:00")
            .await;
    }

    pub(super) async fn read_descriptions(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "panel-description",
            "Edit a time of day segment by segment, on a 24-hour or 12-hour clock.",
        )
        .await;
        for (id, heading, description) in [
            (
                "time-field-default",
                "Default",
                Some("Up/Down change the selected segment; digits type it and move to the next."),
            ),
            (
                "time-field-seconds",
                "With seconds",
                Some("Set the precision to edit seconds as well."),
            ),
            (
                "time-field-twelve",
                "12-hour clock",
                Some("An AM/PM segment follows the time; type a or p to set it."),
            ),
            ("time-field-disabled", "Disabled", None),
            (
                "time-field-invalid",
                "Invalid",
                Some("Show a validation result from the owner."),
            ),
        ] {
            s.expect_text(&format!("{id}-heading"), heading).await;
            if let Some(description) = description {
                s.expect_text(&format!("{id}-description"), description)
                    .await;
            }
        }
    }

    pub(super) async fn read_initial_times(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        for prefix in [
            "time-field-default",
            "time-field-seconds",
            "time-field-twelve",
            "time-field-disabled",
            "time-field-invalid",
        ] {
            s.expect_text(&format!("{prefix}-hour"), "09").await;
            s.expect_text(&format!("{prefix}-minute"), "30").await;
        }
        s.expect_text("time-field-seconds-second", "00").await;
    }

    pub(super) async fn seconds_up_keeps_disabled(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-seconds-second")).await);
        s.act(Input::PressKey("up")).await;
        s.expect_text("time-field-seconds-second", "01").await;
        s.expect_text("time-field-disabled-hour", "09").await;
        s.expect_text("time-field-disabled-minute", "30").await;
    }

    pub(super) async fn press_left_in_default(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-default-minute")).await);
        s.act(Input::PressKey("left")).await;
        assert_eq!(
            s.focused().await.as_deref(),
            Some("time-field-default-hour")
        );
        s.expect_text("time-field-default-hour", "09").await;
        s.expect_text("time-field-default-minute", "30").await;
    }

    pub(super) async fn press_right_in_default(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-default-hour")).await);
        s.act(Input::PressKey("right")).await;
        assert_eq!(
            s.focused().await.as_deref(),
            Some("time-field-default-minute")
        );
        s.expect_text("time-field-default-hour", "09").await;
        s.expect_text("time-field-default-minute", "30").await;
    }

    pub(super) async fn change_size(&mut self) {
        let mut s = TimeFieldSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("time-field-seconds-second")).await);
        s.act(Input::PressKey("up")).await;
        s.expect_text("time-field-seconds-second", "01").await;

        for (choice, label, height) in [
            (SizeChoice::XSmall, "Size: XSmall", 20.0),
            (SizeChoice::Small, "Size: Small", 24.0),
            (SizeChoice::Large, "Size: Large", 44.0),
            (SizeChoice::Medium, "Size: Medium", 32.0),
        ] {
            assert!(s.act(Input::OpenSizeMenu).await);
            assert!(s.act(Input::SelectSize(choice)).await);
            assert!(!s.has_node("time-field-size-choices").await);
            s.expect_text("time-field-size", label).await;
            for id in [
                "time-field-default",
                "time-field-seconds",
                "time-field-twelve",
                "time-field-disabled",
                "time-field-invalid",
            ] {
                let rect = s.bounds(id).await;
                assert!((rect.height - height).abs() <= 2.0, "{id}: {rect:?}");
            }
            s.expect_text("time-field-seconds-second", "01").await;
            s.expect_text("time-field-default-minute", "30").await;
            s.expect_text("time-field-twelve-period", "AM").await;
            s.expect_text("time-field-disabled-minute", "30").await;
            s.expect_text("time-field-invalid-minute", "30").await;
            s.expect_text("time-field-default-value", "Value: 09:30:00")
                .await;
            assert!(s.act(Input::OpenSizeMenu).await);
            assert!(s.menu_checked(choice).await);
            assert!(s.act(Input::SelectSize(choice)).await);
        }
    }
}
