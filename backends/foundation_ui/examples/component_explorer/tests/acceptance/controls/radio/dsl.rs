use super::protocol::{
    Choice, Control, Description, Focus, GroupReading, Key, LayoutReading, Orientation,
    PreviewReading, RadioPanel, Size,
};

pub(super) const KEYBOARD: [(Key, Choice); 6] = [
    (Key::Down, Choice::Express),
    (Key::Tab, Choice::Yearly),
    (Key::Right, Choice::Lifetime),
    (Key::ShiftTab, Choice::Express),
    (Key::Down, Choice::Standard),
    (Key::Up, Choice::Express),
];

pub(super) const BILLING: [(Choice, Choice); 3] = [
    (Choice::Yearly, Choice::Monthly),
    (Choice::Monthly, Choice::Lifetime),
    (Choice::Lifetime, Choice::Yearly),
];

pub(super) const SIZES: [Size; 4] = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large];

pub(super) struct RadioDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: RadioPanel> RadioDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_the_detail_is_open(&mut self) {
        self.activate(Control::Components).await;
        self.activate(Control::Card).await;
        self.check_current_groups(Choice::Standard, Choice::Yearly)
            .await;
    }

    pub(super) async fn given_detail_with_choices(&mut self, delivery: Choice, billing: Choice) {
        self.given_the_detail_is_open().await;
        self.panel.click_choice(delivery).await;
        if billing != Choice::Yearly {
            self.panel.click_choice(billing).await;
        }
        self.check_current_groups(delivery, billing).await;
    }

    pub(super) async fn given_keyboard_path(&mut self, prior: &[(Key, Choice)]) {
        self.given_the_detail_is_open().await;
        assert!(
            self.panel.focus_choice(Choice::Standard).await,
            "Focus Standard before using the groups"
        );
        let focused = self.panel.focus().await;
        Self::then_focus_is(focused, Focus::Choice(Choice::Standard));
        for &(key, choice) in prior {
            self.panel.press_key(key).await;
            let focused = self.panel.focus().await;
            Self::then_focus_is(focused, Focus::Choice(choice));
        }
    }

    pub(super) async fn given_both_choices_at_the_comparison_viewport(&mut self) {
        self.given_the_detail_is_open().await;
        let selected = self.panel.size_selected(Size::Medium).await;
        Self::then_size_is_selected(selected, Size::Medium);
        self.activate(Control::Choice(Choice::Express)).await;
        self.activate(Control::Choice(Choice::Monthly)).await;
        self.check_current_groups(Choice::Express, Choice::Monthly)
            .await;
        self.panel.use_comparison_viewport().await;
        self.check_current_groups(Choice::Express, Choice::Monthly)
            .await;
    }

    pub(super) async fn given_size_examples(&mut self, prior: &[Size]) {
        self.given_both_choices_at_the_comparison_viewport().await;
        for &size in prior {
            self.activate(Control::Size(size)).await;
            let selected = self.panel.size_selected(size).await;
            Self::then_size_is_selected(selected, size);
        }
        self.check_current_groups(Choice::Express, Choice::Monthly)
            .await;
    }

    pub(super) async fn given_pickup_was_clicked(&mut self) {
        self.given_detail_with_choices(Choice::Express, Choice::Yearly)
            .await;
        self.panel.click_choice(Choice::Pickup).await;
        self.check_current_groups(Choice::Express, Choice::Yearly)
            .await;
    }

    pub(super) async fn given_the_preview_has_express_selected(&mut self) {
        self.activate(Control::Components).await;
        self.panel.filter_gallery("radio").await;
        assert_eq!(
            self.panel.preview_express_checked().await,
            Some(false),
            "Start with Express clear in the preview"
        );
        self.activate(Control::PreviewExpress).await;
        assert_eq!(
            self.panel.preview_express_checked().await,
            Some(true),
            "Select Express in the preview"
        );
    }

    pub(super) async fn given_both_choices_changed_in_detail(&mut self) {
        self.given_the_preview_has_express_selected().await;
        self.activate(Control::Card).await;
        self.check_current_groups(Choice::Express, Choice::Yearly)
            .await;
        self.activate(Control::Choice(Choice::Monthly)).await;
        self.check_current_groups(Choice::Express, Choice::Monthly)
            .await;
    }

    pub(super) async fn given_i_returned_to_the_preview(&mut self) {
        self.given_both_choices_changed_in_detail().await;
        self.activate(Control::Back).await;
        let preview = self.read_preview().await;
        Self::then_the_preview_keeps_express_and_card_focus(&preview);
    }

    pub(super) async fn given_i_reopened_detail(&mut self) {
        self.given_i_returned_to_the_preview().await;
        self.activate(Control::Card).await;
        self.check_current_groups(Choice::Express, Choice::Monthly)
            .await;
    }

    pub(super) async fn given_detail_selections_changed(&mut self) {
        self.given_the_detail_is_open().await;
        self.activate(Control::Choice(Choice::Express)).await;
        self.activate(Control::Choice(Choice::Monthly)).await;
        self.check_current_groups(Choice::Express, Choice::Monthly)
            .await;
    }

    pub(super) async fn when_i_read_the_section_copy(&mut self) -> [Option<String>; 4] {
        [
            self.panel.section_text("radio-delivery-sec-heading").await,
            self.panel
                .section_text("radio-delivery-sec-description")
                .await,
            self.panel.section_text("radio-billing-sec-heading").await,
            self.panel
                .section_text("radio-billing-sec-description")
                .await,
        ]
    }

    pub(super) fn then_section_copy_matches(copy: &[Option<String>; 4]) {
        assert_eq!(copy[0].as_deref(), Some("Delivery"));
        assert_eq!(
            copy[1].as_deref(),
            Some("Choose one option from a clearly described set.")
        );
        assert_eq!(copy[2].as_deref(), Some("Billing cycle"));
        assert_eq!(
            copy[3].as_deref(),
            Some("Horizontal groups work for short, related choices.")
        );
    }

    pub(super) async fn when_i_read_the_descriptions(&mut self) -> [Description; 3] {
        self.panel.descriptions().await
    }

    pub(super) async fn when_i_compare_the_groups(&mut self) -> LayoutReading {
        self.panel.layout().await
    }

    pub(super) async fn when_i_click(&mut self, choice: Choice) -> GroupReading {
        self.panel.click_choice(choice).await;
        self.panel.groups().await
    }

    pub(super) async fn when_i_activate_detail_control(
        &mut self,
        control: Control,
    ) -> (bool, GroupReading) {
        let activated = self.panel.activate(control).await;
        (activated, self.panel.groups().await)
    }

    pub(super) async fn when_i_press(&mut self, key: Key) -> Option<Focus> {
        self.panel.press_key(key).await;
        self.panel.focus().await
    }

    pub(super) async fn when_i_press_and_read_both_groups(
        &mut self,
        key: Key,
    ) -> (Option<Focus>, GroupReading) {
        let focus = self.when_i_press(key).await;
        (focus, self.panel.groups().await)
    }

    pub(super) async fn when_i_choose_size(
        &mut self,
        size: Size,
    ) -> (bool, Option<bool>, GroupReading) {
        let activated = self.panel.activate(Control::Size(size)).await;
        let selected = self.panel.size_selected(size).await;
        (activated, selected, self.panel.groups().await)
    }

    pub(super) async fn when_i_go_back(&mut self) -> (bool, PreviewReading) {
        let activated = self.panel.activate(Control::Back).await;
        (activated, self.read_preview().await)
    }

    pub(super) fn then_the_descriptions_explain_each_delivery_option(reading: &[Description; 3]) {
        for (description, text) in reading.iter().zip([
            "Arrives in 3–5 business days.",
            "Arrives the next business day.",
            "Unavailable for this order.",
        ]) {
            assert_eq!(description.text.as_deref(), Some(text));
            assert!(description.visible, "Show the description {text}");
        }
    }

    pub(super) fn then_the_options_follow_the_group_orientations(layout: &LayoutReading) {
        assert_eq!(
            layout.delivery,
            Some(Orientation::Vertical),
            "Show delivery options in a vertical group"
        );
        assert_eq!(
            layout.billing,
            Some(Orientation::Horizontal),
            "Show billing options in a horizontal group"
        );
    }

    pub(super) fn then_billing_fits_in_the_panel(layout: &LayoutReading) {
        assert!(
            layout.billing_fits_panel,
            "Fit all billing choices in the panel"
        );
    }

    pub(super) fn then_the_groups_show(reading: &GroupReading, delivery: Choice, billing: Choice) {
        assert_eq!(reading.error, None, "Display Radio selections");
        for observed in &reading.choices {
            let label = match observed.choice {
                Choice::Standard => "Standard delivery",
                Choice::Express => "Express delivery",
                Choice::Pickup => "Store pickup",
                Choice::Monthly => "Monthly",
                Choice::Yearly => "Yearly",
                Choice::Lifetime => "Lifetime",
            };
            let checked = observed.choice == delivery || observed.choice == billing;
            assert_eq!(
                observed.disabled,
                Some(observed.choice == Choice::Pickup),
                "Expose whether {label} is disabled"
            );
            assert_eq!(observed.checked, Some(checked), "Show the value of {label}");

            let mut radios = reading
                .accessible
                .iter()
                .filter(|radio| radio.name == label);
            let radio = radios
                .next()
                .unwrap_or_else(|| panic!("Expose {label} as a radio"));
            assert_eq!(radio.checked, Some(checked), "Expose the value of {label}");
            assert!(radios.next().is_none(), "Expose {label} once");
        }
    }

    pub(super) fn then_focus_is(observed: Option<Focus>, expected: Focus) {
        assert_eq!(observed, Some(expected), "Move focus to {expected:?}");
    }

    pub(super) fn then_size_is_selected(observed: Option<bool>, size: Size) {
        assert_eq!(observed, Some(true), "Show the selected size {size:?}");
    }

    pub(super) fn then_activation_succeeds(activated: bool, control: Control) {
        assert!(activated, "Activate {control:?}");
    }

    pub(super) fn then_pickup_rejects_keyboard_activation(activated: bool) {
        assert!(!activated, "Reject keyboard activation of Store pickup");
    }

    pub(super) fn then_the_preview_keeps_express_and_card_focus(reading: &PreviewReading) {
        assert_eq!(
            reading.express_checked,
            Some(true),
            "Keep Express selected in the preview"
        );
        Self::then_focus_is(reading.focus, Focus::Card);
    }

    async fn check_current_groups(&mut self, delivery: Choice, billing: Choice) {
        let reading = self.panel.groups().await;
        Self::then_the_groups_show(&reading, delivery, billing);
    }

    async fn activate(&mut self, control: Control) {
        let activated = self.panel.activate(control).await;
        Self::then_activation_succeeds(activated, control);
    }

    async fn read_preview(&mut self) -> PreviewReading {
        PreviewReading {
            express_checked: self.panel.preview_express_checked().await,
            focus: self.panel.focus().await,
        }
    }
}
