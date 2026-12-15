use super::protocol::{
    Control, DetailReading, PreviewReading, Setting, SettingReading, Size, SizeReading, SwitchPanel,
};

pub(super) const ENABLED: [Setting; 5] = [
    Setting::Updates,
    Setting::Security,
    Setting::Transcribe,
    Setting::Success,
    Setting::Destructive,
];

pub(super) const LOCKED: [Setting; 6] = [
    Setting::Download,
    Setting::LockedPreference,
    Setting::Airplane,
    Setting::Disabled,
    Setting::WeeklySummary,
    Setting::LockedUpdates,
];

pub(super) const SIZES: [Size; 4] = [Size::Small, Size::ExtraSmall, Size::Large, Size::Medium];

fn initial_value(setting: Setting) -> bool {
    matches!(
        setting,
        Setting::Success
            | Setting::Download
            | Setting::LockedPreference
            | Setting::Airplane
            | Setting::Disabled
    )
}

fn label(setting: Setting) -> &'static str {
    match setting {
        Setting::Updates => "Product updates",
        Setting::Security => "Security alerts",
        Setting::Transcribe => "Automatically transcribe downloaded episodes",
        Setting::Success => "Success",
        Setting::Destructive => "Destructive",
        Setting::Download => "Automatically download new episodes",
        Setting::LockedPreference => "Locked preference",
        Setting::Airplane => "Airplane mode",
        Setting::Disabled => "Disabled",
        Setting::WeeklySummary => "Send a weekly summary when a product update is ready for review",
        Setting::LockedUpdates => "Locked product updates",
    }
}

pub(super) struct SwitchDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: SwitchPanel> SwitchDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_the_detail_is_open(&mut self) {
        self.panel.open_gallery().await;
        self.enter(Control::Detail).await;
    }

    pub(super) async fn given_prior_settings_changed_twice(&mut self, settings: &[Setting]) {
        self.given_the_detail_is_open().await;
        for &setting in settings {
            self.panel.click(Control::Setting(setting)).await;
            self.focus(Control::Setting(setting)).await;
            self.panel.press_space().await;
        }
        let count = self.panel.change_count().await;
        self.then_the_count_is(count.as_deref(), settings.len() * 2);
    }

    pub(super) async fn given_the_enabled_setting_has_its_initial_value(
        &mut self,
        setting: Setting,
    ) {
        let reading = self.read_setting(setting).await;
        check_value(reading.checked, initial_value(setting), setting);
        check_accessibility(&reading, setting, initial_value(setting), false);
    }

    pub(super) async fn given_a_setting_changed_and_has_focus(&mut self, setting: Setting) {
        self.panel.click(Control::Setting(setting)).await;
        self.focus(Control::Setting(setting)).await;
        check_value(
            self.panel.checked(Control::Setting(setting)).await,
            !initial_value(setting),
            setting,
        );
    }

    pub(super) async fn given_the_setting_is_locked(&mut self, setting: Setting) {
        self.given_the_detail_is_open().await;
        let reading = self.read_setting(setting).await;
        self.then_the_locked_value_remains(setting, &reading);
    }

    pub(super) async fn given_the_size_examples_are_ready(&mut self, prior: &[Size]) {
        self.given_the_detail_is_open().await;
        check_size(self.panel.selected(Size::Medium).await, Size::Medium);
        self.panel
            .click(Control::Setting(Setting::Destructive))
            .await;
        for &size in prior {
            self.panel.click(Control::Size(size)).await;
        }
    }

    pub(super) async fn given_the_preview_has_focus(&mut self) {
        self.panel.open_gallery().await;
        self.panel.find_switch_preview().await;
        self.focus(Control::Preview).await;
        assert_eq!(
            self.panel.checked(Control::Preview).await,
            Some(false),
            "Start with the preview off"
        );
    }

    pub(super) async fn given_the_preview_is_on(&mut self) {
        self.given_the_preview_has_focus().await;
        self.panel.press_space().await;
        let preview = self.read_preview().await;
        self.then_the_preview_is_on(&preview);
    }

    pub(super) async fn given_large_is_selected_and_updates_are_on(&mut self) {
        self.given_the_preview_is_on().await;
        self.enter(Control::Detail).await;
        let reading = self.read_detail().await;
        self.then_the_detail_shows_the_preview_change(&reading);
        self.enter(Control::Size(Size::Large)).await;
        check_size(self.panel.selected(Size::Large).await, Size::Large);
    }

    pub(super) async fn given_i_have_returned_to_the_gallery_with_large_selected(&mut self) {
        self.given_large_is_selected_and_updates_are_on().await;
        self.enter(Control::Back).await;
        let preview = self.read_preview().await;
        self.then_the_preview_is_on_and_focus_returns_to_its_card(&preview);
    }

    pub(super) async fn given_i_have_reopened_the_detail(&mut self) {
        self.enter(Control::Detail).await;
        let detail = self.read_detail().await;
        self.then_large_and_the_change_count_remain(&detail);
    }

    pub(super) async fn when_i_click_the_enabled_setting(
        &mut self,
        setting: Setting,
    ) -> (SettingReading, [Option<bool>; ENABLED.len()]) {
        self.panel.click(Control::Setting(setting)).await;
        let mut enabled_values = [None; ENABLED.len()];
        for (index, other) in ENABLED.into_iter().enumerate() {
            enabled_values[index] = self.panel.checked(Control::Setting(other)).await;
        }
        (self.read_setting(setting).await, enabled_values)
    }

    pub(super) async fn when_i_click_the_locked_setting(
        &mut self,
        setting: Setting,
    ) -> SettingReading {
        self.panel.click(Control::Setting(setting)).await;
        self.read_setting(setting).await
    }

    pub(super) async fn when_i_try_keyboard_activation(
        &mut self,
        setting: Setting,
    ) -> (bool, SettingReading) {
        let activated = self.panel.enter(Control::Setting(setting)).await;
        (activated, self.read_setting(setting).await)
    }

    pub(super) async fn when_i_press_space_on_the_setting(
        &mut self,
        setting: Setting,
    ) -> SettingReading {
        self.panel.press_space().await;
        self.read_setting(setting).await
    }

    pub(super) async fn when_i_choose_size(&mut self, size: Size) -> SizeReading {
        self.panel.click(Control::Size(size)).await;
        SizeReading {
            selected: self.panel.selected(size).await,
            destructive: self
                .panel
                .checked(Control::Setting(Setting::Destructive))
                .await,
            count: self.panel.change_count().await,
        }
    }

    pub(super) async fn when_i_press_space_on_the_preview(&mut self) -> PreviewReading {
        self.panel.press_space().await;
        self.read_preview().await
    }

    pub(super) async fn when_i_open_detail(&mut self) -> DetailReading {
        self.enter(Control::Detail).await;
        self.read_detail().await
    }

    pub(super) async fn when_i_go_back(&mut self) -> PreviewReading {
        self.enter(Control::Back).await;
        self.read_preview().await
    }

    pub(super) async fn when_i_reset(&mut self) -> DetailReading {
        self.enter(Control::Reset).await;
        self.read_detail().await
    }

    pub(super) fn then_only_the_clicked_setting_changes(
        &self,
        setting: Setting,
        reading: &SettingReading,
        enabled_values: [Option<bool>; ENABLED.len()],
    ) {
        check_accessibility(reading, setting, !initial_value(setting), false);
        for (other, observed) in ENABLED.into_iter().zip(enabled_values) {
            check_value(observed, initial_value(other) ^ (other == setting), other);
        }
    }

    pub(super) fn then_the_setting_is_restored_and_keeps_focus(
        &self,
        setting: Setting,
        reading: &SettingReading,
    ) {
        check_value(reading.checked, initial_value(setting), setting);
        check_accessibility(reading, setting, initial_value(setting), false);
        assert!(reading.focused, "Keep focus on {setting:?}");
    }

    pub(super) fn then_the_locked_value_remains(&self, setting: Setting, reading: &SettingReading) {
        check_value(reading.checked, initial_value(setting), setting);
        check_accessibility(reading, setting, initial_value(setting), true);
        self.then_the_count_is(reading.count.as_deref(), 0);
    }

    pub(super) fn then_keyboard_activation_is_rejected(&self, activated: bool) {
        assert!(
            !activated,
            "Reject keyboard activation of the locked setting"
        );
    }

    pub(super) fn then_the_click_adds_one_change(&self, reading: &SettingReading, index: usize) {
        self.then_the_count_is(reading.count.as_deref(), index * 2 + 1);
    }

    pub(super) fn then_space_adds_one_change(&self, reading: &SettingReading, index: usize) {
        self.then_the_count_is(reading.count.as_deref(), index * 2 + 2);
    }

    fn then_the_count_is(&self, actual: Option<&str>, expected: usize) {
        assert_eq!(
            actual,
            Some(format!("Accepted changes: {expected}").as_str()),
            "Show the accepted change count"
        );
    }

    pub(super) fn then_the_size_is_selected_and_the_value_stays_on(
        &self,
        size: Size,
        reading: &SizeReading,
    ) {
        check_size(reading.selected, size);
        check_value(reading.destructive, true, Setting::Destructive);
        self.then_the_count_is(reading.count.as_deref(), 1);
    }

    pub(super) fn then_the_preview_is_on(&self, reading: &PreviewReading) {
        assert_eq!(
            reading.checked,
            Some(true),
            "Show the preview setting as on"
        );
    }

    pub(super) fn then_the_detail_shows_the_preview_change(&self, reading: &DetailReading) {
        assert_eq!(reading.status.as_deref(), Some("Product updates are on"));
        self.then_the_count_is(reading.count.as_deref(), 1);
    }

    pub(super) fn then_the_preview_is_on_and_focus_returns_to_its_card(
        &self,
        reading: &PreviewReading,
    ) {
        self.then_the_preview_is_on(reading);
        assert!(reading.card_focused, "Return focus to the Switch card");
    }

    pub(super) fn then_large_and_the_change_count_remain(&self, reading: &DetailReading) {
        check_size(reading.large_selected, Size::Large);
        self.then_the_count_is(reading.count.as_deref(), 1);
    }

    pub(super) fn then_the_defaults_return(&self, reading: &DetailReading) {
        self.then_the_count_is(reading.count.as_deref(), 0);
        check_value(reading.updates, false, Setting::Updates);
        check_value(reading.success, true, Setting::Success);
        check_size(reading.medium_selected, Size::Medium);
    }

    async fn read_setting(&mut self, setting: Setting) -> SettingReading {
        let control = Control::Setting(setting);
        SettingReading {
            checked: self.panel.checked(control).await,
            disabled: self.panel.disabled(setting).await,
            accessible: self.panel.accessible_switches().await,
            focused: self.panel.has_focus(control).await,
            count: self.panel.change_count().await,
        }
    }

    async fn read_detail(&mut self) -> DetailReading {
        DetailReading {
            updates: self.panel.checked(Control::Setting(Setting::Updates)).await,
            success: self.panel.checked(Control::Setting(Setting::Success)).await,
            medium_selected: self.panel.selected(Size::Medium).await,
            large_selected: self.panel.selected(Size::Large).await,
            status: self.panel.update_status().await,
            count: self.panel.change_count().await,
        }
    }

    async fn read_preview(&mut self) -> PreviewReading {
        PreviewReading {
            checked: self.panel.checked(Control::Preview).await,
            card_focused: self.panel.has_focus(Control::Detail).await,
        }
    }

    async fn enter(&mut self, control: Control) {
        assert!(self.panel.enter(control).await, "Activate {control:?}");
    }

    async fn focus(&mut self, control: Control) {
        assert!(self.panel.focus(control).await, "Focus {control:?}");
    }
}

fn check_value(observed: Option<bool>, expected: bool, setting: Setting) {
    assert_eq!(observed, Some(expected), "Show the value of {setting:?}");
}

fn check_size(observed: Option<bool>, size: Size) {
    assert_eq!(observed, Some(true), "Select {size:?}");
}

fn check_accessibility(reading: &SettingReading, setting: Setting, checked: bool, disabled: bool) {
    assert_eq!(
        reading.disabled,
        Some(disabled),
        "Expose whether {setting:?} is disabled"
    );
    let label = label(setting);
    let mut matches = reading.accessible.iter().filter(|item| item.label == label);
    let Some(item) = matches.next() else {
        panic!("Expose {label} as a switch");
    };
    assert!(matches.next().is_none(), "Expose {label} once");
    assert_eq!(
        item.checked,
        Some(checked),
        "Expose the value of {setting:?}"
    );
}
