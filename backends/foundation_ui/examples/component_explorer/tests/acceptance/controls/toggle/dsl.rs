//! Set up Toggle examples and compare their observed state with the user outcomes.

use super::protocol::{Choice, PressedButton, Route, Size, Summary, TogglePanel};

use Choice::*;

const PERIODS: [Choice; 3] = [Day, Week, Month];
const DENSITIES: [Choice; 3] = [Compact, Comfortable, Spacious];
const INDEPENDENT: [Choice; 10] = [
    Bold,
    Italic,
    Code,
    GhostBell,
    GhostInbox,
    GhostCheck,
    OutlineBell,
    OutlineInbox,
    OutlineCheck,
    Favorite,
];
const SIZES: [Size; 4] = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large];

pub(super) type Values = Vec<(Choice, Option<bool>)>;

#[derive(Clone, Copy)]
pub(super) enum Group {
    Period,
    Density,
}

impl Group {
    fn choices(self) -> [Choice; 3] {
        match self {
            Self::Period => PERIODS,
            Self::Density => DENSITIES,
        }
    }

    fn other(self) -> (Group, Option<Choice>) {
        match self {
            Self::Period => (Self::Density, None),
            Self::Density => (Self::Period, Some(Month)),
        }
    }
}

pub(super) struct Example {
    values: Values,
    buttons: Vec<PressedButton>,
}

pub(super) struct Detail {
    example: Example,
    size: Option<bool>,
}

pub(super) struct IndependentChoices {
    example: Example,
    formatting: Option<String>,
}

pub(super) struct ToggleDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: TogglePanel> ToggleDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    async fn values(&mut self, choices: &[Choice]) -> Values {
        let mut values = Vec::with_capacity(choices.len());
        for &choice in choices {
            values.push((choice, self.panel.checked(choice).await));
        }
        values
    }

    async fn example(&mut self, choices: &[Choice]) -> Example {
        Example {
            values: self.values(choices).await,
            buttons: self.panel.pressed_buttons().await,
        }
    }

    async fn detail(&mut self, size: Size) -> Detail {
        Detail {
            example: self.example(&[Preview, Favorite]).await,
            size: self.panel.selected(size).await,
        }
    }

    async fn enter(&mut self, route: Route) {
        assert!(self.panel.enter(route).await, "Open {route:?}");
    }

    async fn focus(&mut self, choice: Choice) {
        assert!(self.panel.focus_choice(choice).await, "Focus {choice:?}");
    }

    async fn open_gallery(&mut self) {
        self.enter(Route::Components).await;
        self.panel.filter_components("toggle").await;
        Self::assert_values(
            &self.values(&[GalleryPreview, GalleryFavorite]).await,
            |choice| choice == GalleryPreview,
        );
    }

    async fn open_detail(&mut self) {
        self.enter(Route::Components).await;
        self.enter(Route::Detail).await;
    }

    fn assert_values(values: &Values, expected: impl Fn(Choice) -> bool) {
        for &(choice, actual) in values {
            assert_eq!(actual, Some(expected(choice)), "{choice:?} pressed state");
        }
    }

    fn assert_button(example: &Example, label: &str, pressed: bool) {
        assert!(
            example
                .buttons
                .iter()
                .any(|button| button.label == label && button.pressed == pressed),
            "Expose {label} as a button with pressed={pressed}"
        );
    }

    fn assert_detail(detail: &Detail, preview: bool, favorite: bool) {
        assert_eq!(
            detail.size,
            Some(true),
            "Show the expected size as selected"
        );
        Self::assert_values(&detail.example.values, |choice| match choice {
            Preview => preview,
            Favorite => favorite,
            _ => unreachable!("Observe a standalone toggle"),
        });
        Self::assert_button(&detail.example, "Preview", preview);
    }

    pub(super) async fn given_week_is_pressed(&mut self) {
        self.open_detail().await;
        let example = self.example(&PERIODS).await;
        Self::assert_values(&example.values, |choice| choice == Week);
        Self::assert_button(&example, "Week", true);
    }

    pub(super) async fn when_i_click_week(&mut self) -> Option<String> {
        self.panel.click_choice(Week).await;
        self.panel.summary(Summary::Period).await
    }

    pub(super) fn then_the_period_summary_reads_none(&self, summary: Option<String>) {
        assert_eq!(summary.as_deref(), Some("None"));
    }

    pub(super) async fn given_the_previous_single_choice(&mut self, group: Group, step: usize) {
        self.open_detail().await;
        if matches!(group, Group::Period) {
            self.panel.click_choice(Week).await;
        } else {
            self.panel.click_choice(Month).await;
        }
        let choices = group.choices();
        let earlier = &choices[..step];
        for &choice in earlier {
            self.panel.click_choice(choice).await;
        }
        Self::assert_values(&self.values(&choices).await, |choice| {
            Some(choice) == earlier.last().copied()
        });
        let (other, selected) = group.other();
        Self::assert_values(&self.values(&other.choices()).await, |choice| {
            Some(choice) == selected
        });
    }

    pub(super) async fn when_i_click_the_next_single_choice(
        &mut self,
        group: Group,
        step: usize,
    ) -> (Values, Values) {
        let choices = group.choices();
        self.panel.click_choice(choices[step]).await;
        (
            self.values(&choices).await,
            self.values(&group.other().0.choices()).await,
        )
    }

    pub(super) fn then_only_the_new_choice_in_its_group_is_pressed(
        &self,
        group: Group,
        step: usize,
        (values, other_values): (Values, Values),
    ) {
        let selected = group.choices()[step];
        Self::assert_values(&values, |choice| choice == selected);
        let (_, other_selected) = group.other();
        Self::assert_values(&other_values, |choice| Some(choice) == other_selected);
    }

    pub(super) async fn given_month_and_spacious_are_pressed_and_i_focus(&mut self, group: Group) {
        self.open_detail().await;
        self.panel.click_choice(Month).await;
        self.panel.click_choice(Spacious).await;
        let selected = match group {
            Group::Period => Month,
            Group::Density => Spacious,
        };
        let example = self.example(&[Month, Spacious]).await;
        Self::assert_values(&example.values, |_| true);
        Self::assert_button(&example, "Month", true);
        self.focus(selected).await;
    }

    pub(super) async fn when_i_press_space_on_the_single_choice(&mut self) -> Example {
        self.panel.press_space().await;
        self.example(&[Day, Week, Month, Compact, Comfortable, Spacious])
            .await
    }

    pub(super) fn then_spacious_is_clear_and_month_stays_pressed(&self, example: Example) {
        Self::assert_values(&example.values, |choice| choice == Month);
        Self::assert_button(&example, "Spacious", false);
        Self::assert_button(&example, "Month", true);
    }

    pub(super) fn then_month_is_clear_and_spacious_stays_pressed(&self, example: Example) {
        Self::assert_values(&example.values, |choice| choice == Spacious);
        Self::assert_button(&example, "Month", false);
    }

    pub(super) async fn given_spacious_is_clear_and_month_is_focused(&mut self) {
        self.given_month_and_spacious_are_pressed_and_i_focus(Group::Density)
            .await;
        let observed = self.when_i_press_space_on_the_single_choice().await;
        self.then_spacious_is_clear_and_month_stays_pressed(observed);
        self.focus(Month).await;
    }

    pub(super) fn then_both_single_choice_groups_are_clear(&self, example: Example) {
        Self::assert_values(&example.values, |_| false);
        Self::assert_button(&example, "Month", false);
        Self::assert_button(&example, "Spacious", false);
    }

    async fn independent_choices(&mut self) -> IndependentChoices {
        let mut choices = INDEPENDENT.to_vec();
        choices.push(Preview);
        IndependentChoices {
            example: self.example(&choices).await,
            formatting: self.panel.summary(Summary::Formatting).await,
        }
    }

    pub(super) async fn given_the_previous_independent_choices_are_pressed(&mut self, step: usize) {
        self.open_detail().await;
        self.panel.use_narrow_window().await;
        for &choice in &INDEPENDENT[..step] {
            self.panel.click_choice(choice).await;
        }
        let previous = self.independent_choices().await;
        Self::assert_independent(&previous, &INDEPENDENT[..step]);
    }

    pub(super) async fn when_i_click_the_next_independent_choice(
        &mut self,
        step: usize,
    ) -> IndependentChoices {
        self.panel.click_choice(INDEPENDENT[step]).await;
        self.independent_choices().await
    }

    pub(super) fn then_the_new_and_previous_choices_are_pressed(
        &self,
        step: usize,
        observed: IndependentChoices,
    ) {
        Self::assert_independent(&observed, &INDEPENDENT[..=step]);
    }

    pub(super) async fn given_i_focus_the_next_pressed_independent_choice(&mut self, step: usize) {
        self.given_the_previous_independent_choices_are_pressed(INDEPENDENT.len())
            .await;
        for &choice in &INDEPENDENT[..step] {
            self.focus(choice).await;
            self.panel.press_space().await;
        }
        let previous = self.independent_choices().await;
        Self::assert_independent(&previous, &INDEPENDENT[step..]);
        self.focus(INDEPENDENT[step]).await;
    }

    pub(super) async fn when_i_press_space_on_the_independent_choice(
        &mut self,
    ) -> IndependentChoices {
        self.panel.press_space().await;
        self.independent_choices().await
    }

    pub(super) fn then_only_the_focused_choice_changes(
        &self,
        step: usize,
        observed: IndependentChoices,
    ) {
        Self::assert_independent(&observed, &INDEPENDENT[step + 1..]);
        if step == 0 {
            Self::assert_button(&observed.example, "Italic", true);
        }
        Self::assert_button(&observed.example, "Preview", true);
    }

    fn assert_independent(observed: &IndependentChoices, pressed: &[Choice]) {
        Self::assert_values(&observed.example.values, |choice| {
            choice == Preview || pressed.contains(&choice)
        });
        let labels = [(Bold, "Bold"), (Italic, "Italic"), (Code, "Code")]
            .into_iter()
            .filter_map(|(choice, label)| pressed.contains(&choice).then_some(label))
            .collect::<Vec<_>>();
        let expected = if labels.is_empty() {
            "None".into()
        } else {
            labels.join(", ")
        };
        assert_eq!(observed.formatting.as_deref(), Some(expected.as_str()));
    }

    pub(super) async fn given_the_gallery_preview_is_focused_and_pressed(&mut self) {
        self.open_gallery().await;
        self.focus(GalleryPreview).await;
    }

    pub(super) async fn when_i_press_space_on_the_gallery_preview(&mut self) -> Values {
        self.panel.press_space().await;
        self.values(&[GalleryPreview, GalleryFavorite]).await
    }

    pub(super) fn then_the_gallery_preview_is_clear(&self, observed: Values) {
        Self::assert_values(&observed, |_| false);
    }

    pub(super) async fn given_the_gallery_preview_is_clear(&mut self) {
        self.given_the_gallery_preview_is_focused_and_pressed()
            .await;
        let observed = self.when_i_press_space_on_the_gallery_preview().await;
        self.then_the_gallery_preview_is_clear(observed);
    }

    pub(super) async fn when_i_open_toggle_detail(&mut self) -> (bool, Detail) {
        let accepted = self.panel.enter(Route::Detail).await;
        (accepted, self.detail(Size::Medium).await)
    }

    pub(super) fn then_the_detail_preview_is_clear_at_medium(
        &self,
        (accepted, detail): (bool, Detail),
    ) {
        assert!(accepted, "Open the Toggle detail");
        Self::assert_detail(&detail, false, false);
    }

    async fn open_detail_with_preview_clear(&mut self) {
        self.given_the_gallery_preview_is_clear().await;
        let detail = self.when_i_open_toggle_detail().await;
        self.then_the_detail_preview_is_clear_at_medium(detail);
    }

    pub(super) async fn given_the_previous_size_is_selected(&mut self, step: usize) {
        self.open_detail_with_preview_clear().await;
        let earlier = &SIZES[..step];
        for &size in earlier {
            self.panel.click_size(size).await;
        }
        let current = earlier.last().copied().unwrap_or(Size::Medium);
        Self::assert_detail(&self.detail(current).await, false, false);
    }

    pub(super) async fn when_i_select_the_next_size(&mut self, step: usize) -> Detail {
        let size = SIZES[step];
        self.panel.click_size(size).await;
        self.detail(size).await
    }

    pub(super) fn then_the_chosen_size_is_selected_and_preview_stays_clear(&self, detail: Detail) {
        Self::assert_detail(&detail, false, false);
    }

    pub(super) async fn given_large_and_favorite_are_selected_in_detail(&mut self) {
        self.open_detail_with_preview_clear().await;
        self.panel.click_size(Size::Large).await;
        self.panel.click_choice(Favorite).await;
        Self::assert_detail(&self.detail(Size::Large).await, false, true);
    }

    pub(super) async fn when_i_go_back_to_the_gallery(&mut self) -> (bool, Values) {
        let accepted = self.panel.enter(Route::Back).await;
        (
            accepted,
            self.values(&[GalleryPreview, GalleryFavorite]).await,
        )
    }

    pub(super) fn then_gallery_shows_favorite_pressed(&self, (accepted, observed): (bool, Values)) {
        assert!(accepted, "Return to Components");
        Self::assert_values(&observed, |choice| choice == GalleryFavorite);
    }

    pub(super) async fn given_i_returned_to_the_gallery_with_favorite_pressed(&mut self) {
        self.given_large_and_favorite_are_selected_in_detail().await;
        let observed = self.when_i_go_back_to_the_gallery().await;
        self.then_gallery_shows_favorite_pressed(observed);
    }

    pub(super) async fn when_i_reopen_toggle_detail(&mut self) -> (bool, Detail) {
        let accepted = self.panel.enter(Route::Detail).await;
        (accepted, self.detail(Size::Large).await)
    }

    pub(super) fn then_large_is_still_selected(&self, (accepted, detail): (bool, Detail)) {
        assert!(accepted, "Reopen the Toggle detail");
        Self::assert_detail(&detail, false, true);
    }

    pub(super) async fn given_i_reopened_toggle_detail_with_changed_values(&mut self) {
        self.given_i_returned_to_the_gallery_with_favorite_pressed()
            .await;
        let detail = self.when_i_reopen_toggle_detail().await;
        self.then_large_is_still_selected(detail);
    }

    pub(super) async fn when_i_reset_the_toggle_example(&mut self) -> (bool, Detail) {
        let accepted = self.panel.reset().await;
        (accepted, self.detail(Size::Medium).await)
    }

    pub(super) fn then_preview_favorite_and_size_return_to_their_defaults(
        &self,
        (accepted, detail): (bool, Detail),
    ) {
        assert!(accepted, "Reset the Toggle example");
        Self::assert_detail(&detail, true, false);
    }
}
