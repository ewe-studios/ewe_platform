//! Provide domain steps for the Form acceptance specification.

use super::protocol::{FormPanel, FormSizeOption, Input, Rect};

pub(super) struct FormSteps<'a, P> {
    pub(super) panel: &'a mut P,
}

impl<'a, P: FormPanel> FormSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenForm).await, "Open Form");
    }

    pub(super) async fn act(&mut self, input: Input) {
        assert!(self.panel.act(input).await, "Run {input:?}");
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Match text on {name}"
        );
    }

    pub(super) async fn expect_draft(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.draft(name).await.as_deref(),
            Some(expected),
            "Match draft on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Match placeholder on {name}"
        );
    }

    pub(super) async fn expect_present(&mut self, name: &str, present: bool) {
        assert_eq!(
            self.panel.has_node(name).await,
            present,
            "Presence of {name}"
        );
    }

    pub(super) async fn expect_checked(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.is_checked(name).await,
            Some(expected),
            "Checked state on {name}"
        );
    }

    pub(super) async fn select_size(&mut self, size: FormSizeOption) {
        self.act(Input::OpenSizeMenu).await;
        self.act(Input::SelectSize(size)).await;
    }

    pub(super) async fn select_day_15_from_open_calendar(&mut self) -> (u16, u8) {
        self.act(Input::OpenBirthday).await;
        self.expect_present("form-birthday-popup", true).await;
        let month_name = self
            .panel
            .text("form-birthday-month-label")
            .await
            .expect("Month label");
        let year_str = self
            .panel
            .text("form-birthday-year-label")
            .await
            .expect("Year label");
        let year: u16 = year_str.parse().expect("Numeric year");
        let month = month_number(&month_name);
        self.act(Input::SelectBirthdayDay(year, month, 15)).await;
        self.expect_present("form-birthday-popup", false).await;
        (year, month)
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }
}

fn month_number(name: &str) -> u8 {
    match name {
        "January" => 1,
        "February" => 2,
        "March" => 3,
        "April" => 4,
        "May" => 5,
        "June" => 6,
        "July" => 7,
        "August" => 8,
        "September" => 9,
        "October" => 10,
        "November" => 11,
        "December" => 12,
        other => panic!("Unexpected month name {other}"),
    }
}
