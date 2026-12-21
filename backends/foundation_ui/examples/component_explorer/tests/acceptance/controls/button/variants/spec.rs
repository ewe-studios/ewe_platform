use super::protocol::{
    ButtonSize, ButtonVariantsPanel, Control, Example, GalleryOption, GroupChoice, InputResult,
    Key, Progress, Text, Variant, VariantExample, ADDITIONAL_ACTIONS, SIZES, VARIANTS,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum Unavailable {
    Disabled,
    DisabledWithOptions,
    LoadingWithOptions,
}

pub(super) struct ButtonVariantsSpec<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: ButtonVariantsPanel> ButtonVariantsSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn variant_shows_its_label(&mut self, example: &VariantExample) {
        self.then_text_is(
            Text::Label(Control::Variant(example.variant)),
            example.label,
        )
        .await;
    }

    pub(super) async fn keyboard_action_records_variant_and_count(
        &mut self,
        previous: &[VariantExample],
        example: &VariantExample,
    ) {
        self.given_previous_keyboard_actions(previous).await;
        self.given_control_has_focus(Control::Variant(example.variant))
            .await;

        self.panel.press(example.key).await;

        self.then_text_is(Text::LastAction, &format!("Activated: {}", example.label))
            .await;
        self.then_example_count_is(previous.len() + 1).await;
        self.then_text_is(Text::SaveCount, "Accepted activations: 0")
            .await;
    }

    pub(super) async fn unavailable_variant_rejects_focus(
        &mut self,
        variant: Variant,
        unavailable: Unavailable,
    ) {
        self.given_variants_are_unavailable(unavailable).await;

        let result = self.panel.focus(Control::Variant(variant)).await;

        assert_eq!(
            result,
            InputResult::Rejected,
            "{variant:?}, {unavailable:?}"
        );
    }

    pub(super) async fn unavailable_variant_rejects_invoke(
        &mut self,
        variant: Variant,
        unavailable: Unavailable,
    ) {
        self.given_variants_are_unavailable(unavailable).await;

        let result = self.panel.invoke(Control::Variant(variant)).await;

        assert_eq!(
            result,
            InputResult::Rejected,
            "{variant:?}, {unavailable:?}"
        );
        self.then_example_count_is(0).await;
    }

    pub(super) async fn primary_starts_unselected(&mut self) {
        self.then_text_is(Text::Label(Control::Variant(Variant::Primary)), "Primary")
            .await;
        self.then_selected_is(Control::Variant(Variant::Primary), false)
            .await;
    }

    pub(super) async fn shared_option_changes_independently(
        &mut self,
        previous: &[GalleryOption],
        option: GalleryOption,
    ) {
        self.given_options_are_on(previous).await;

        let result = self.panel.enter(Control::Option(option)).await;

        assert_eq!(result, InputResult::Accepted, "{option:?}");
        self.then_selected_is(Control::Option(option), true).await;
        for &previous_option in previous {
            self.then_selected_is(Control::Option(previous_option), true)
                .await;
        }
    }

    pub(super) async fn compact_preserves_selected_disabled_variants(&mut self) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};
        self.shared_option_changes_independently(&[Disabled, Loading, Selected], Compact)
            .await;
        for example in &VARIANTS {
            self.then_selected_is(Control::Variant(example.variant), true)
                .await;
        }
    }

    pub(super) async fn clearing_disabled_keeps_loading(&mut self) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};
        self.given_options_are_on(&[Disabled, Loading, Selected, Compact])
            .await;

        let result = self.panel.enter(Control::Option(Disabled)).await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Option(Loading), true).await;
    }

    pub(super) async fn clearing_loading_keeps_selected_and_compact(&mut self) {
        use GalleryOption::{Compact, Loading, Selected};
        self.given_variants_are_unavailable(Unavailable::LoadingWithOptions)
            .await;

        let result = self.panel.enter(Control::Option(Loading)).await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Option(Selected), true).await;
        self.then_selected_is(Control::Option(Compact), true).await;
    }

    pub(super) async fn enter_works_after_clearing_disabled_and_loading(&mut self) {
        self.given_loading_has_cleared().await;

        let result = self.panel.enter(Control::Variant(Variant::Primary)).await;

        assert_eq!(result, InputResult::Accepted);
        self.then_example_count_is(1).await;
    }

    pub(super) async fn reset_clears_selection_and_count(&mut self) {
        self.given_loading_has_cleared().await;
        self.given_enter_was_accepted(Control::Variant(Variant::Primary))
            .await;
        self.then_example_count_is(1).await;

        let result = self.panel.enter(Control::Reset).await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Variant(Variant::Primary), false)
            .await;
        self.then_example_count_is(0).await;
    }

    pub(super) async fn progress_shows_percentage(&mut self, progress: Progress, percent: &str) {
        self.then_text_is(Text::Label(Control::Progress(progress)), percent)
            .await;
    }

    pub(super) async fn progress_rejects_invoke(&mut self, progress: Progress) {
        let result = self.panel.invoke(Control::Progress(progress)).await;

        assert_eq!(result, InputResult::Rejected, "{progress:?}");
    }

    pub(super) async fn info_icon_accepts_focus_at_rest(&mut self) {
        let info = Control::Example(Example::Info);
        self.given_control_has_focus(info).await;
        self.panel.press(Key::ShiftTab).await;
        assert!(!self.panel.is_focused(info).await);
        self.panel.press(Key::Tab).await;
        assert!(self.panel.is_focused(info).await);
    }

    pub(super) async fn loading_info_icon_accepts_focus(&mut self) {
        self.given_options_are_on(&[GalleryOption::Loading]).await;
        let info = Control::Example(Example::Info);
        self.given_control_has_focus(info).await;
        self.panel.press(Key::ShiftTab).await;
        assert!(!self.panel.is_focused(info).await);
        self.panel.press(Key::Tab).await;
        assert!(self.panel.is_focused(info).await);
    }

    pub(super) async fn disabled_info_icon_rejects_focus(&mut self) {
        self.given_options_are_on(&[GalleryOption::Disabled]).await;
        let info = Control::Example(Example::Info);
        assert_eq!(self.panel.focus(info).await, InputResult::Rejected);
        assert!(!self.panel.is_focused(info).await);
    }

    pub(super) async fn info_icon_has_no_action(&mut self, options: &[GalleryOption]) {
        self.given_options_are_on(options).await;
        let info = Control::Example(Example::Info);
        assert_eq!(self.panel.invoke(info).await, InputResult::Rejected);
    }

    pub(super) async fn search_icon_shows_its_name(&mut self) {
        self.then_text_is(Text::Label(Control::Example(Example::Search)), "Search")
            .await;
    }

    pub(super) async fn vertical_group_follows_tab_order(
        &mut self,
        previous: &[Key],
        key: Key,
        expected: Example,
    ) {
        self.given_control_has_focus(Control::Example(Example::VerticalOne))
            .await;
        for &earlier_key in previous {
            self.panel.press(earlier_key).await;
        }

        self.panel.press(key).await;

        assert!(
            self.panel.is_focused(Control::Example(expected)).await,
            "Focus {expected:?}"
        );
    }

    pub(super) async fn shadow_starts_selected_and_can_clear(&mut self) {
        let shadow = Control::Option(GalleryOption::Shadow);
        self.then_selected_is(shadow, true).await;

        let result = self.panel.enter(shadow).await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(shadow, false).await;
    }

    pub(super) async fn reference_example_accepts_invoke(
        &mut self,
        previous: &[Example],
        example: Example,
    ) {
        self.given_earlier_reference_actions(previous).await;

        let result = self.panel.invoke(Control::Example(example)).await;

        assert_eq!(result, InputResult::Accepted, "{example:?}");
        self.then_example_count_is(previous.len() + 1).await;
    }

    pub(super) async fn pointer_activates_final_example_after_scrolling(&mut self) {
        self.given_earlier_reference_actions(&ADDITIONAL_ACTIONS)
            .await;
        self.then_example_count_is(ADDITIONAL_ACTIONS.len()).await;
        self.panel.reveal_final_example().await;

        self.panel.click_final_example().await;

        self.then_example_count_is(ADDITIONAL_ACTIONS.len() + 1)
            .await;
    }

    pub(super) async fn single_choice_selects_disabled(&mut self) {
        let result = self
            .panel
            .enter(Control::Choice(GroupChoice::Disabled))
            .await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Choice(GroupChoice::Disabled), true)
            .await;
    }

    pub(super) async fn single_choice_replaces_disabled_with_selected(&mut self) {
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Disabled))
            .await;

        let result = self
            .panel
            .enter(Control::Choice(GroupChoice::Selected))
            .await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Choice(GroupChoice::Disabled), false)
            .await;
        self.then_selected_is(Control::Choice(GroupChoice::Selected), true)
            .await;
    }

    pub(super) async fn multiple_choices_keep_selected_when_adding_compact(&mut self) {
        self.given_multiple_choices_keep_selected().await;

        let result = self
            .panel
            .enter(Control::Choice(GroupChoice::Compact))
            .await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Choice(GroupChoice::Selected), true)
            .await;
        self.then_selected_is(Control::Choice(GroupChoice::Compact), true)
            .await;
    }

    pub(super) async fn multiple_choices_keep_selected_when_clearing_compact(&mut self) {
        self.given_multiple_choices_keep_selected().await;
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Compact))
            .await;

        let result = self
            .panel
            .enter(Control::Choice(GroupChoice::Compact))
            .await;

        assert_eq!(result, InputResult::Accepted);
        self.then_selected_is(Control::Choice(GroupChoice::Compact), false)
            .await;
        self.then_selected_is(Control::Choice(GroupChoice::Selected), true)
            .await;
        self.then_selected_is(Control::Size(ButtonSize::Medium), true)
            .await;
    }

    pub(super) async fn size_choice_selects_only_its_size(
        &mut self,
        starting_size: Option<ButtonSize>,
        previous: &[ButtonSize],
        size: ButtonSize,
    ) {
        self.given_multiple_choices_keep_selected().await;
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Compact))
            .await;
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Compact))
            .await;
        for earlier_size in starting_size.into_iter().chain(previous.iter().copied()) {
            self.given_enter_was_accepted(Control::Size(earlier_size))
                .await;
        }

        let result = self.panel.enter(Control::Size(size)).await;

        assert_eq!(result, InputResult::Accepted, "{size:?}");
        for choice in SIZES {
            self.then_selected_is(Control::Size(choice), choice == size)
                .await;
        }
    }

    async fn given_control_has_focus(&mut self, control: Control) {
        assert_eq!(
            self.panel.focus(control).await,
            InputResult::Accepted,
            "{control:?}"
        );
    }

    async fn given_enter_was_accepted(&mut self, control: Control) {
        assert_eq!(
            self.panel.enter(control).await,
            InputResult::Accepted,
            "{control:?}"
        );
    }

    async fn given_previous_keyboard_actions(&mut self, examples: &[VariantExample]) {
        for example in examples {
            self.given_control_has_focus(Control::Variant(example.variant))
                .await;
            self.panel.press(example.key).await;
        }
    }

    async fn given_options_are_on(&mut self, enabled: &[GalleryOption]) {
        for &option in enabled {
            self.given_enter_was_accepted(Control::Option(option)).await;
        }
    }

    async fn given_variants_are_unavailable(&mut self, unavailable: Unavailable) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};

        self.given_enter_was_accepted(Control::Option(Disabled))
            .await;
        match unavailable {
            Unavailable::Disabled => {}
            Unavailable::DisabledWithOptions => {
                self.given_options_are_on(&[Loading, Selected, Compact])
                    .await;
            }
            Unavailable::LoadingWithOptions => {
                self.given_options_are_on(&[Loading, Selected, Compact, Disabled])
                    .await;
            }
        }
    }

    async fn given_loading_has_cleared(&mut self) {
        self.given_variants_are_unavailable(Unavailable::LoadingWithOptions)
            .await;
        self.given_enter_was_accepted(Control::Option(GalleryOption::Loading))
            .await;
    }

    async fn given_earlier_reference_actions(&mut self, examples: &[Example]) {
        self.given_enter_was_accepted(Control::Option(GalleryOption::Shadow))
            .await;
        for &example in examples {
            assert_eq!(
                self.panel.invoke(Control::Example(example)).await,
                InputResult::Accepted,
                "{example:?}"
            );
        }
    }

    async fn given_multiple_choices_keep_selected(&mut self) {
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Disabled))
            .await;
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Selected))
            .await;
        self.given_enter_was_accepted(Control::Option(GalleryOption::Multiple))
            .await;
    }

    async fn then_example_count_is(&mut self, count: usize) {
        self.then_text_is(Text::ExampleCount, &format!("Example activations: {count}"))
            .await;
    }

    async fn then_selected_is(&mut self, control: Control, selected: bool) {
        assert_eq!(
            self.panel.selection(control).await,
            Some(selected),
            "{control:?}"
        );
    }

    async fn then_text_is(&mut self, text: Text, expected: &str) {
        assert_eq!(
            self.panel.text(text).await.as_deref(),
            Some(expected),
            "{text:?}"
        );
    }
}
