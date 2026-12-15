use super::protocol::{
    CheckState, Checkbox, CheckboxPanel, CheckboxReading, Input, LinkReading, OptionClickReading,
    ProjectReading, Size, SizeReading, Target, WindowDimensions,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OptionExample {
    Updates,
    Remember,
    Unlabelled,
    Automatic,
    Notify,
    Terms,
}

impl OptionExample {
    fn checkbox(self) -> Checkbox {
        match self {
            Self::Updates => Checkbox::Updates,
            Self::Remember => Checkbox::Remember,
            Self::Unlabelled => Checkbox::Unlabelled,
            Self::Automatic => Checkbox::Automatic,
            Self::Notify => Checkbox::Notify,
            Self::Terms => Checkbox::Terms,
        }
    }

    fn count_before_click(self) -> usize {
        OPTIONS
            .iter()
            .position(|example| *example == self)
            .expect("Find the option example")
            * 2
    }

    fn label(self) -> &'static str {
        match self {
            Self::Updates => "Product updates",
            Self::Remember => "Remember this device",
            Self::Unlabelled => "Select item",
            Self::Automatic => "Automatic updates",
            Self::Notify => "Notify me when a new device signs in to my account",
            Self::Terms => "Accept the terms",
        }
    }

    fn initial(self) -> bool {
        self == Self::Remember
    }
}

pub(super) const OPTIONS: [OptionExample; 6] = [
    OptionExample::Updates,
    OptionExample::Remember,
    OptionExample::Unlabelled,
    OptionExample::Automatic,
    OptionExample::Notify,
    OptionExample::Terms,
];

#[derive(Clone, Copy, Debug)]
pub(super) enum WindowExample {
    Narrow,
    Wide,
}

impl WindowExample {
    fn dimensions(self) -> WindowDimensions {
        match self {
            Self::Narrow => WindowDimensions {
                width: 640,
                height: 760,
            },
            Self::Wide => WindowDimensions {
                width: 1320,
                height: 1000,
            },
        }
    }
}

const FILES: [Checkbox; 3] = [Checkbox::Readme, Checkbox::Cargo, Checkbox::Main];
const INITIAL_PROJECT: [bool; 3] = [true, false, false];
const TERMS_LINK: &str = "terms of service";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LockedExample {
    Checked,
    Clear,
    File,
}

impl LockedExample {
    fn checkbox(self) -> Checkbox {
        match self {
            Self::Checked => Checkbox::DisabledOn,
            Self::Clear => Checkbox::DisabledOff,
            Self::File => Checkbox::Locked,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Checked => "Checked",
            Self::Clear => "Unchecked",
            Self::File => "Locked file",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProjectStep {
    SelectAll,
    ClearAll,
    SelectCargo,
    SelectMain,
    SelectReadme,
}

const PROJECT_STEPS: [ProjectStep; 5] = [
    ProjectStep::SelectAll,
    ProjectStep::ClearAll,
    ProjectStep::SelectCargo,
    ProjectStep::SelectMain,
    ProjectStep::SelectReadme,
];

impl ProjectStep {
    fn action(self) -> (Checkbox, Input) {
        match self {
            Self::SelectAll => (Checkbox::Project, Input::Pointer),
            Self::ClearAll => (Checkbox::Project, Input::Space),
            Self::SelectCargo => (Checkbox::Cargo, Input::Pointer),
            Self::SelectMain => (Checkbox::Main, Input::Space),
            Self::SelectReadme => (Checkbox::Readme, Input::Pointer),
        }
    }

    fn expected(self) -> (CheckState, [bool; 3], usize) {
        match self {
            Self::SelectAll => (CheckState::Checked, [true; 3], 2),
            Self::ClearAll => (CheckState::Clear, [false; 3], 3),
            Self::SelectCargo => (CheckState::Mixed, [false, true, false], 4),
            Self::SelectMain => (CheckState::Mixed, [false, true, true], 5),
            Self::SelectReadme => (CheckState::Checked, [true; 3], 6),
        }
    }
}

const SIZES: [Size; 4] = [Size::Small, Size::Medium, Size::Large, Size::ExtraSmall];

pub(super) struct CheckboxDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: CheckboxPanel> CheckboxDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_the_detail_is_open(&mut self) {
        self.require_enter(Target::Components).await;
        let title = self.when_i_open_detail().await;
        check_title(title.as_deref());
    }

    pub(super) async fn given_the_option_is_ready_in_the_window(
        &mut self,
        example: OptionExample,
        window: WindowExample,
    ) {
        self.given_the_detail_is_open().await;
        self.panel.resize_window(window.dimensions()).await;
        check_title(self.panel.title().await.as_deref());
        self.given_the_option_has_its_default(example).await;
        check_count(self.panel.count().await.as_deref(), 0);
    }

    pub(super) async fn when_i_click_the_option_in_the_window(
        &mut self,
        example: OptionExample,
    ) -> OptionClickReading {
        let checkbox = example.checkbox();
        let placement = self.panel.click_option_in_window(checkbox).await;
        OptionClickReading {
            placement,
            checked: self.panel.checked(checkbox).await,
            count: self.panel.count().await,
        }
    }

    pub(super) fn then_the_option_is_visible_and_accepts_the_click(
        &self,
        example: OptionExample,
        window: WindowExample,
        reading: &OptionClickReading,
    ) {
        let placement = reading
            .placement
            .as_ref()
            .unwrap_or_else(|| panic!("Find {example:?} in the {window:?} window"));
        assert!(
            placement.visible,
            "Keep the checkbox visible for {example:?} in the {window:?} window"
        );
        assert!(
            placement.reachable,
            "Reach the checkbox for {example:?} in the {window:?} window"
        );
        check_flag(reading.checked, !example.initial(), example.checkbox());
        check_count(reading.count.as_deref(), 1);
    }

    pub(super) async fn given_prior_options_changed_twice(&mut self, example: OptionExample) {
        self.given_the_detail_is_open().await;
        check_count(self.panel.count().await.as_deref(), 0);
        for other in OPTIONS.into_iter().take_while(|other| *other != example) {
            self.given_the_option_has_its_default(other).await;
            self.given_the_option_changed_and_has_focus(other).await;
            let reading = self.when_i_press_space_on_the_option(other).await;
            self.then_the_option_returns(other, &reading);
        }
    }

    pub(super) async fn given_the_option_has_its_default(&mut self, example: OptionExample) {
        let checkbox = example.checkbox();
        check_flag(
            self.panel.checked(checkbox).await,
            example.initial(),
            checkbox,
        );
        let label = self.panel.label(checkbox).await;
        if example == OptionExample::Unlabelled {
            assert!(
                label.unwrap_or_default().is_empty(),
                "Keep Select item without a visible label"
            );
        } else {
            assert_eq!(
                label.as_deref(),
                Some(example.label()),
                "Show the label for {checkbox:?}"
            );
        }
    }

    pub(super) async fn given_the_option_changed_and_has_focus(&mut self, example: OptionExample) {
        let (reading, choices) = self.when_i_click_the_option(example).await;
        self.then_only_the_clicked_option_changes(example, &reading, choices);
        self.focus(Target::Checkbox(example.checkbox())).await;
    }

    pub(super) async fn when_i_click_the_option(
        &mut self,
        example: OptionExample,
    ) -> (CheckboxReading, [Option<bool>; OPTIONS.len()]) {
        self.panel.click(Target::Checkbox(example.checkbox())).await;
        let mut choices = [None; OPTIONS.len()];
        for (value, other) in choices.iter_mut().zip(OPTIONS) {
            *value = self.panel.checked(other.checkbox()).await;
        }
        (self.read_checkbox(example.checkbox()).await, choices)
    }

    pub(super) async fn when_i_press_space_on_the_option(
        &mut self,
        example: OptionExample,
    ) -> CheckboxReading {
        self.panel.press_space().await;
        self.read_checkbox(example.checkbox()).await
    }

    pub(super) fn then_only_the_clicked_option_changes(
        &self,
        example: OptionExample,
        reading: &CheckboxReading,
        choices: [Option<bool>; OPTIONS.len()],
    ) {
        check_accessibility(
            reading,
            example.label(),
            boolean_state(!example.initial()),
            false,
        );
        check_count(reading.count.as_deref(), example.count_before_click() + 1);
        for (other, checked) in OPTIONS.into_iter().zip(choices) {
            check_flag(
                checked,
                other.initial() ^ (example == other),
                other.checkbox(),
            );
        }
    }

    pub(super) fn then_the_option_returns(
        &self,
        example: OptionExample,
        reading: &CheckboxReading,
    ) {
        check_flag(reading.checked, example.initial(), example.checkbox());
        check_count(reading.count.as_deref(), example.count_before_click() + 2);
    }

    pub(super) async fn given_notes_are_selected_in_the_gallery(&mut self) {
        self.require_enter(Target::Components).await;
        self.panel.filter_catalog("check").await;
        let values = self.read_gallery().await;
        self.then_the_gallery_selection_is(values, [false, false]);
        self.focus(Target::Checkbox(Checkbox::PreviewNotes)).await;
        self.panel.press_space().await;
        let values = self.read_gallery().await;
        self.then_the_gallery_selection_is(values, [true, false]);
    }

    pub(super) async fn when_i_open_detail(&mut self) -> Option<String> {
        self.require_enter(Target::Detail).await;
        self.panel.title().await
    }

    pub(super) async fn when_i_open_detail_with_notes_selected(
        &mut self,
    ) -> (Option<String>, CheckboxReading) {
        let title = self.when_i_open_detail().await;
        (title, self.read_checkbox(Checkbox::All).await)
    }

    pub(super) fn then_all_files_are_mixed(&self, title: Option<String>, all: &CheckboxReading) {
        check_title(title.as_deref());
        check_accessibility(all, "All files", CheckState::Mixed, false);
        check_count(all.count.as_deref(), 1);
    }

    async fn given_the_project_has_its_initial_selection(&mut self) {
        self.given_notes_are_selected_in_the_gallery().await;
        let (title, all) = self.when_i_open_detail_with_notes_selected().await;
        self.then_all_files_are_mixed(title, &all);
        let reading = self.read_project().await;
        check_project(&reading, CheckState::Mixed, INITIAL_PROJECT, 1);
    }

    pub(super) async fn given_the_project_is_ready_for(&mut self, next: ProjectStep) {
        self.given_the_project_has_its_initial_selection().await;
        for prior in PROJECT_STEPS.into_iter().take_while(|step| *step != next) {
            self.focus_for_project_step(prior).await;
            let reading = self.when_i_change_the_project(prior).await;
            self.then_the_project_shows_the_new_selection(prior, &reading);
        }
        self.focus_for_project_step(next).await;
    }

    pub(super) async fn given_all_project_files_are_selected(&mut self) {
        self.given_the_project_is_ready_for(ProjectStep::SelectReadme)
            .await;
        let reading = self
            .when_i_change_the_project(ProjectStep::SelectReadme)
            .await;
        self.then_the_project_shows_the_new_selection(ProjectStep::SelectReadme, &reading);
    }

    pub(super) async fn given_i_reopened_the_project(&mut self) {
        self.given_all_project_files_are_selected().await;
        let values = self.when_i_go_back_to_the_gallery().await;
        self.then_the_gallery_selection_is(values, [true, false]);
        let title = self.when_i_open_detail().await;
        check_title(title.as_deref());
        let reading = self.read_project().await;
        self.then_the_project_shows_the_new_selection(ProjectStep::SelectReadme, &reading);
    }

    async fn focus_for_project_step(&mut self, step: ProjectStep) {
        let (checkbox, input) = step.action();
        if let Input::Space = input {
            self.focus(Target::Checkbox(checkbox)).await;
        }
    }

    pub(super) async fn when_i_change_the_project(&mut self, step: ProjectStep) -> ProjectReading {
        let (checkbox, input) = step.action();
        self.act(Target::Checkbox(checkbox), input).await;
        self.read_project().await
    }

    pub(super) fn then_the_project_shows_the_new_selection(
        &self,
        step: ProjectStep,
        reading: &ProjectReading,
    ) {
        let (state, files, count) = step.expected();
        check_project(reading, state, files, count);
    }

    pub(super) async fn when_i_go_back_to_the_gallery(&mut self) -> [Option<bool>; 2] {
        self.require_enter(Target::Back).await;
        self.read_gallery().await
    }

    pub(super) fn then_the_gallery_keeps_only_notes_selected(&self, values: [Option<bool>; 2]) {
        self.then_the_gallery_selection_is(values, [true, false]);
    }

    pub(super) async fn when_i_reset_the_project(&mut self) -> (ProjectReading, Option<bool>) {
        self.require_enter(Target::Reset).await;
        (
            self.read_project().await,
            self.panel.checked(Checkbox::Notes).await,
        )
    }

    pub(super) fn then_the_initial_files_are_restored(
        &self,
        reading: &ProjectReading,
        notes: Option<bool>,
    ) {
        check_project(reading, CheckState::Mixed, INITIAL_PROJECT, 0);
        check_flag(notes, false, Checkbox::Notes);
    }

    pub(super) async fn given_the_checkbox_is_locked(&mut self, example: LockedExample) {
        self.given_the_detail_is_open().await;
        let reading = self.read_checkbox(example.checkbox()).await;
        self.then_the_locked_value_remains(example, &reading);
    }

    pub(super) async fn given_i_clicked_a_locked_checkbox(&mut self, example: LockedExample) {
        self.given_the_checkbox_is_locked(example).await;
        let reading = self.when_i_click_the_locked_checkbox(example).await;
        self.then_the_locked_value_remains(example, &reading);
    }

    pub(super) async fn when_i_click_the_locked_checkbox(
        &mut self,
        example: LockedExample,
    ) -> CheckboxReading {
        self.panel.click(Target::Checkbox(example.checkbox())).await;
        self.read_checkbox(example.checkbox()).await
    }

    pub(super) async fn when_i_try_enter_on_the_locked_checkbox(
        &mut self,
        example: LockedExample,
    ) -> (bool, CheckboxReading) {
        let accepted = self.panel.enter(Target::Checkbox(example.checkbox())).await;
        (accepted, self.read_checkbox(example.checkbox()).await)
    }

    pub(super) fn then_enter_is_rejected(&self, accepted: bool) {
        assert!(
            !accepted,
            "Reject keyboard activation of the locked checkbox"
        );
    }

    pub(super) fn then_the_locked_value_remains(
        &self,
        example: LockedExample,
        reading: &CheckboxReading,
    ) {
        let checked = example != LockedExample::Clear;
        check_flag(reading.checked, checked, example.checkbox());
        check_accessibility(reading, example.label(), boolean_state(checked), true);
        check_count(reading.count.as_deref(), 0);
    }

    pub(super) async fn given_the_size_example_is_ready_for(&mut self, next: Size) {
        self.given_the_detail_is_open().await;
        let reading = self.read_size(Size::Medium).await;
        self.then_the_default_size_and_value_return(&reading);
        self.focus(Target::Checkbox(Checkbox::Unlabelled)).await;
        self.panel.press_space().await;
        let reading = self.read_size(Size::Medium).await;
        self.then_the_size_is_selected_and_the_value_stays_checked(Size::Medium, &reading);
        for prior in SIZES.into_iter().take_while(|size| *size != next) {
            let reading = self.when_i_choose_size(prior).await;
            self.then_the_size_is_selected_and_the_value_stays_checked(prior, &reading);
        }
    }

    pub(super) async fn given_i_chose_all_sizes(&mut self) {
        self.given_the_size_example_is_ready_for(Size::ExtraSmall)
            .await;
        let reading = self.when_i_choose_size(Size::ExtraSmall).await;
        self.then_the_size_is_selected_and_the_value_stays_checked(Size::ExtraSmall, &reading);
    }

    pub(super) async fn when_i_choose_size(&mut self, size: Size) -> SizeReading {
        self.require_enter(Target::Size(size)).await;
        self.read_size(size).await
    }

    pub(super) async fn when_i_reset_the_size_example(&mut self) -> SizeReading {
        self.require_enter(Target::Reset).await;
        self.read_size(Size::Medium).await
    }

    pub(super) fn then_the_size_is_selected_and_the_value_stays_checked(
        &self,
        size: Size,
        reading: &SizeReading,
    ) {
        assert_eq!(reading.selected, Some(true), "Select {size:?}");
        check_flag(reading.checked, true, Checkbox::Unlabelled);
        check_count(reading.count.as_deref(), 1);
    }

    pub(super) fn then_the_default_size_and_value_return(&self, reading: &SizeReading) {
        assert_eq!(reading.selected, Some(true), "Select Medium");
        check_flag(reading.checked, false, Checkbox::Unlabelled);
        check_count(reading.count.as_deref(), 0);
    }

    pub(super) async fn when_i_read_the_automatic_updates_help(&mut self) -> Option<String> {
        self.panel.automatic_help().await
    }

    pub(super) fn then_the_help_explains_when_updates_download(&self, help: Option<String>) {
        assert_eq!(
            help.as_deref(),
            Some("Download updates when the application is idle.")
        );
    }

    pub(super) async fn when_i_read_the_terms_description(&mut self) -> [Option<String>; 3] {
        self.panel.terms_copy().await
    }

    pub(super) fn then_the_description_includes_the_link(&self, description: [Option<String>; 3]) {
        let text = description
            .map(|part| part.expect("Show each part of the terms description"))
            .join(" ");
        assert_eq!(text, "Read the terms of service before continuing.");
    }

    pub(super) async fn given_the_terms_link_is_available(&mut self) {
        self.given_the_detail_is_open().await;
        let links = self.panel.accessible_links().await;
        assert_eq!(
            links
                .iter()
                .filter(|name| name.as_str() == TERMS_LINK)
                .count(),
            1,
            "Expose one terms link"
        );
        assert!(
            self.panel.take_link_requests().await.is_empty(),
            "Start without link requests"
        );
        check_flag(
            self.panel.checked(Checkbox::Terms).await,
            false,
            Checkbox::Terms,
        );
        check_count(self.panel.count().await.as_deref(), 0);
    }

    pub(super) async fn given_i_opened_the_link_and_accepted_terms(&mut self) {
        self.given_the_terms_link_is_available().await;
        let reading = self.when_i_follow_the_terms_link(Input::Pointer).await;
        self.then_the_link_opens_without_changing_terms(&reading, false);
        self.focus(Target::Checkbox(Checkbox::Terms)).await;
        self.panel.press_space().await;
        check_flag(
            self.panel.checked(Checkbox::Terms).await,
            true,
            Checkbox::Terms,
        );
        check_count(self.panel.count().await.as_deref(), 1);
    }

    pub(super) async fn when_i_follow_the_terms_link(&mut self, input: Input) -> LinkReading {
        self.act(Target::TermsLink, input).await;
        LinkReading {
            destinations: self.panel.take_link_requests().await,
            terms: self.panel.checked(Checkbox::Terms).await,
            count: self.panel.count().await,
        }
    }

    pub(super) fn then_the_link_opens_without_changing_terms(
        &self,
        reading: &LinkReading,
        accepted: bool,
    ) {
        assert_eq!(reading.destinations, ["https://github.com"]);
        check_flag(reading.terms, accepted, Checkbox::Terms);
        check_count(reading.count.as_deref(), usize::from(accepted));
    }

    async fn act(&mut self, target: Target, input: Input) {
        match input {
            Input::Pointer => self.panel.click(target).await,
            Input::Space => self.panel.press_space().await,
            Input::Enter => self.require_enter(target).await,
        }
    }

    async fn require_enter(&mut self, target: Target) {
        assert!(self.panel.enter(target).await, "Activate {target:?}");
    }

    async fn focus(&mut self, target: Target) {
        assert!(self.panel.focus(target).await, "Focus {target:?}");
    }

    async fn read_checkbox(&mut self, checkbox: Checkbox) -> CheckboxReading {
        CheckboxReading {
            checked: self.panel.checked(checkbox).await,
            disabled: self.panel.disabled(checkbox).await,
            accessible: self.panel.accessible_checkboxes().await,
            count: self.panel.count().await,
        }
    }

    async fn read_project(&mut self) -> ProjectReading {
        let mut files = [None; FILES.len()];
        for (value, file) in files.iter_mut().zip(FILES) {
            *value = self.panel.checked(file).await;
        }
        ProjectReading {
            parent: self.read_checkbox(Checkbox::Project).await,
            files,
        }
    }

    async fn read_gallery(&mut self) -> [Option<bool>; 2] {
        [
            self.panel.checked(Checkbox::PreviewNotes).await,
            self.panel.checked(Checkbox::PreviewPhotos).await,
        ]
    }

    fn then_the_gallery_selection_is(&self, values: [Option<bool>; 2], expected: [bool; 2]) {
        check_flag(values[0], expected[0], Checkbox::PreviewNotes);
        check_flag(values[1], expected[1], Checkbox::PreviewPhotos);
    }

    async fn read_size(&mut self, size: Size) -> SizeReading {
        SizeReading {
            selected: self.panel.selected(size).await,
            checked: self.panel.checked(Checkbox::Unlabelled).await,
            count: self.panel.count().await,
        }
    }
}

fn boolean_state(value: bool) -> CheckState {
    if value {
        CheckState::Checked
    } else {
        CheckState::Clear
    }
}

fn check_title(title: Option<&str>) {
    assert_eq!(title, Some("Checkbox"), "Open the Checkbox panel");
}

fn check_count(actual: Option<&str>, expected: usize) {
    assert_eq!(
        actual,
        Some(format!("Checkbox activations: {expected}").as_str()),
        "Show the accepted activation count"
    );
}

fn check_flag(actual: Option<bool>, expected: bool, checkbox: Checkbox) {
    assert_eq!(actual, Some(expected), "Show the value of {checkbox:?}");
}

fn check_accessibility(reading: &CheckboxReading, label: &str, state: CheckState, disabled: bool) {
    let item = reading
        .accessible
        .iter()
        .find(|item| item.name == label)
        .unwrap_or_else(|| panic!("Expose {label} as a checkbox"));
    assert_eq!(item.state, Some(state), "Expose the state of {label}");
    assert_eq!(
        reading.disabled,
        Some(disabled),
        "Expose whether {label} is disabled"
    );
}

fn check_project(reading: &ProjectReading, state: CheckState, files: [bool; 3], count: usize) {
    check_accessibility(&reading.parent, "All project files", state, false);
    for ((file, actual), expected) in FILES.into_iter().zip(reading.files).zip(files) {
        check_flag(actual, expected, file);
    }
    check_count(reading.parent.count.as_deref(), count);
}
