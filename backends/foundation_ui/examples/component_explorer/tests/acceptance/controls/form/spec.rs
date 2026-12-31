//! Define the Form acceptance scenarios shared across desktop modes.

use super::{
    dsl::FormSteps,
    protocol::{FormPanel, FormSizeOption, Input},
};

pub(super) struct FormSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: FormPanel> FormSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_and_inspect_initial_values(&mut self) {
        let mut s = FormSteps::new(self.panel);
        s.open().await;

        s.expect_text("form-size", "Size: Medium").await;
        s.expect_text("form-options", "Options").await;
        let size_rect = s.bounds("form-size").await;
        let options_rect = s.bounds("form-options").await;
        assert!(size_rect.left < options_rect.left);

        s.expect_text("form-title-select-trigger", "Mr.").await;
        s.expect_draft("form-name", "Jason Lee").await;
        s.expect_placeholder("form-email", "Enter text here...")
            .await;
        s.expect_text("form-email-field-required", "*").await;
        s.expect_present("form-name-field-required", false).await;
        s.expect_present("form-email-field-error", false).await;
        s.expect_draft("form-bio", "Hello 世界，this is GPUI component.")
            .await;
        s.expect_text(
            "form-bio-field-helper",
            "Use at most 100 words to describe yourself.",
        )
        .await;
        s.expect_text("form-full-width-text", "This is a full width form field.")
            .await;
        s.expect_text("form-birthday-value", "Select date").await;
        s.expect_text(
            "form-birthday-field-helper",
            "Select your birthday, we will send you a gift.",
        )
        .await;
        s.expect_checked("form-newsletter", false).await;
        s.expect_text("form-theme-color-value", "#6366F1").await;
        s.expect_checked("form-future-events", false).await;

        let name_field = s.bounds("form-name-field").await;
        let email_field = s.bounds("form-email-field").await;
        let bio_field = s.bounds("form-bio-field").await;
        let full_width = s.bounds("form-full-width-field").await;
        let birthday_field = s.bounds("form-birthday-field").await;
        let newsletter_field = s.bounds("form-newsletter-field").await;
        let color_field = s.bounds("form-color-field").await;
        let future_field = s.bounds("form-future-events-field").await;
        assert!(name_field.top < email_field.top);
        assert!(email_field.top < bio_field.top);
        assert!(bio_field.top < full_width.top);
        assert!(full_width.top < birthday_field.top);
        assert!(birthday_field.top < newsletter_field.top);
        assert!(newsletter_field.top < color_field.top);
        assert!(color_field.top < future_field.top);

        if s.panel.enforces_desktop_px() {
            let name_group = s.bounds("form-name-group").await;
            let email_box = s.bounds("form-email").await;
            assert!((name_group.height - 32.0).abs() <= 1.0);
            assert!((email_box.height - 32.0).abs() <= 1.0);
        }

        if s.panel.supports_paint_inspection() {
            let light_fill = s.panel.fill_color("form-email").await.expect("Light fill");
            assert!(light_fill[0] > 0.9 && light_fill[1] > 0.9 && light_fill[2] > 0.9);
        }
        s.act(Input::ToggleTheme).await;
        assert!(s.panel.is_dark().await);
        if s.panel.supports_paint_inspection() {
            let dark_fill = s.panel.fill_color("form-email").await.expect("Dark fill");
            let dark_border = s
                .panel
                .border_color("form-email")
                .await
                .expect("Dark border");
            assert!(dark_fill[0] < 0.25 && dark_fill[1] < 0.25);
            assert!(dark_border[0] > dark_fill[0]);
        }
        s.expect_draft("form-name", "Jason Lee").await;
        s.act(Input::ToggleTheme).await;
        assert!(!s.panel.is_dark().await);
    }

    pub(super) async fn title_options_and_selection(&mut self) {
        let mut s = FormSteps::new(self.panel);
        s.open().await;
        s.act(Input::OpenTitleSelect).await;
        let mr = s.bounds("form-title-select-mr").await;
        let mrs = s.bounds("form-title-select-mrs").await;
        let ms = s.bounds("form-title-select-ms").await;
        let dr = s.bounds("form-title-select-dr").await;
        assert!(mr.top < mrs.top && mrs.top < ms.top && ms.top < dr.top);

        s.act(Input::SelectTitle("dr")).await;
        s.expect_text("form-title-select-trigger", "Dr.").await;
        s.expect_draft("form-name", "Jason Lee").await;
    }

    pub(super) async fn horizontal_and_multiple_columns(&mut self) {
        let mut s = FormSteps::new(self.panel);
        s.open().await;
        let (year, month) = s.select_day_15_from_open_calendar().await;
        let expected_date = format!("{year:04}/{month:02}/15");
        s.expect_text("form-birthday-value", &expected_date).await;

        s.act(Input::TypeInto("form-email", "pat@example.test"))
            .await;
        s.act(Input::AppendInto("form-bio", " Pat")).await;

        s.act(Input::OpenOptions).await;
        s.act(Input::ToggleHorizontal).await;
        if s.panel.enforces_desktop_px() {
            let name_slot = s.bounds("form-name-field-label-slot").await;
            let email_slot = s.bounds("form-email-field-label-slot").await;
            assert!((name_slot.width - 140.0).abs() <= 1.0);
            assert!((email_slot.width - 140.0).abs() <= 1.0);
        }
        s.expect_draft("form-email", "pat@example.test").await;
        s.expect_draft("form-bio", "Hello 世界，this is GPUI component. Pat")
            .await;

        s.act(Input::OpenOptions).await;
        s.act(Input::ToggleColumns).await;
        if s.panel.enforces_desktop_px() {
            let name_slot_col = s.bounds("form-name-field-label-slot").await;
            assert!((name_slot_col.width - 100.0).abs() <= 1.0);
            let name_field = s.bounds("form-name-field").await;
            let email_field = s.bounds("form-email-field").await;
            let full_width = s.bounds("form-full-width-field").await;
            assert!((name_field.top - email_field.top).abs() <= 4.0);
            let gap = email_field.left - (name_field.left + name_field.width);
            assert!((gap - 24.0).abs() <= 2.0);
            assert!(full_width.width > name_field.width + 100.0);
        } else {
            let name_field = s.bounds("form-name-field").await;
            let email_field = s.bounds("form-email-field").await;
            let full_width = s.bounds("form-full-width-field").await;
            assert!(email_field.left > name_field.left);
            assert!(full_width.width > name_field.width);
        }
        s.expect_draft("form-email", "pat@example.test").await;
        s.expect_draft("form-bio", "Hello 世界，this is GPUI component. Pat")
            .await;

        s.act(Input::OpenOptions).await;
        s.act(Input::ToggleHorizontal).await;
        let name_two_col = s.bounds("form-name-field").await;
        let email_two_col = s.bounds("form-email-field").await;
        if s.panel.enforces_desktop_px() {
            assert!((name_two_col.top - email_two_col.top).abs() <= 4.0);
        } else {
            assert!(email_two_col.left > name_two_col.left);
        }
        let email_label = s.bounds("form-email-field-label").await;
        let email_input = s.bounds("form-email").await;
        assert!(email_label.top < email_input.top);

        s.act(Input::OpenOptions).await;
        s.act(Input::ToggleColumns).await;
        let name_single = s.bounds("form-name-field").await;
        let email_single = s.bounds("form-email-field").await;
        assert!(name_single.top < email_single.top);
        s.expect_draft("form-name", "Jason Lee").await;
        s.expect_draft("form-email", "pat@example.test").await;
        s.expect_draft("form-bio", "Hello 世界，this is GPUI component. Pat")
            .await;
    }

    pub(super) async fn linked_choices_birthday_and_color(&mut self) {
        let mut s = FormSteps::new(self.panel);
        s.open().await;
        let (year, month) = s.select_day_15_from_open_calendar().await;
        let expected_date = format!("{year:04}/{month:02}/15");
        s.expect_text("form-birthday-value", &expected_date).await;

        s.act(Input::ToggleNewsletter).await;
        s.expect_checked("form-newsletter", true).await;
        s.expect_checked("form-future-events", true).await;
        s.expect_text("form-birthday-value", &expected_date).await;

        s.act(Input::OpenColor).await;
        s.act(Input::SelectColorSwatch("form-color-shade-ef4444"))
            .await;
        s.expect_present("form-color-popup", false).await;
        s.expect_text("form-theme-color-value", "#EF4444").await;
        if s.panel.supports_paint_inspection() {
            let swatch = s
                .panel
                .fill_color("form-theme-color-swatch")
                .await
                .expect("Swatch fill");
            assert!(swatch[0] > 0.85 && swatch[1] < 0.35 && swatch[2] < 0.35);
        }

        s.act(Input::ToggleFutureEvents).await;
        s.expect_checked("form-newsletter", false).await;
        s.expect_checked("form-future-events", false).await;
        s.expect_text("form-birthday-value", &expected_date).await;
        s.expect_text("form-theme-color-value", "#EF4444").await;

        s.act(Input::ToggleFutureEvents).await;
        s.expect_checked("form-newsletter", true).await;
        s.expect_checked("form-future-events", true).await;
    }

    pub(super) async fn sizes_scale_email_height(&mut self) {
        let mut s = FormSteps::new(self.panel);
        s.open().await;
        let mut heights = Vec::with_capacity(4);
        for (size, expected_height) in [
            (FormSizeOption::XSmall, 20.0),
            (FormSizeOption::Small, 24.0),
            (FormSizeOption::Medium, 32.0),
            (FormSizeOption::Large, 44.0),
        ] {
            s.select_size(size).await;
            let email = s.bounds("form-email").await;
            if s.panel.enforces_desktop_px() {
                assert!(
                    (email.height - expected_height).abs() <= 1.0,
                    "Expected {size:?} email height {expected_height}, got {}",
                    email.height
                );
            }
            heights.push(email.height);
        }
        if !s.panel.enforces_desktop_px() {
            assert!(
                heights[0] <= heights[1] && heights[1] <= heights[2] && heights[2] <= heights[3],
                "Form email height must scale monotonically across sizes: {heights:?}"
            );
            assert!(
                heights[3] > heights[0],
                "Large email field must be taller than XSmall: {heights:?}"
            );
        }
    }

    pub(super) async fn headings_and_descriptions(&mut self) {
        let mut s = FormSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "Form").await;
        s.expect_text("panel-description", "Form to collect multiple inputs.")
            .await;
        s.expect_text("form-name-field-label", "Name").await;
        s.expect_text("form-email-field-label", "Email").await;
        s.expect_text("form-bio-field-label", "Bio").await;
        s.expect_text("form-birthday-field-label", "Please select your birthday")
            .await;
        s.expect_text("form-newsletter-label", "Subscribe our newsletter")
            .await;
        s.expect_text("form-color-field-label", "Theme color").await;
        s.expect_text("form-future-events", "Use this color for future events")
            .await;
    }
}
