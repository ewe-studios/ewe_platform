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

    fn then_variant_shows_its_label(&mut self, example: &VariantExample) {
        self.then_text_is(
            Text::Label(Control::Variant(example.variant)),
            example.label,
        );
    }

    pub(super) fn variant_labels(&mut self) {
        self.given_button_is_open();
        for example in &VARIANTS {
            self.then_variant_shows_its_label(example);
        }
    }

    pub(super) fn keyboard_actions(&mut self) {
        self.given_button_is_open();
        for example in &VARIANTS {
            self.given_control_has_focus(Control::Variant(example.variant));
            self.when_i_press(example.key);
            self.then_variant_shows_its_label(example);
            self.then_no_receipt();
        }
    }

    pub(super) fn variant_focus_matches_availability(&mut self, unavailable: Unavailable) {
        self.given_button_is_open();
        self.given_variants_are_unavailable(unavailable);
        for example in &VARIANTS {
            let result = self.when_i_request_focus(Control::Variant(example.variant));
            Self::then_focus_matches_availability(result, example.variant, unavailable);
        }
    }

    pub(super) fn unavailable_variant_rejects_invoke(&mut self, unavailable: Unavailable) {
        self.given_button_is_open();
        self.given_variants_are_unavailable(unavailable);
        for example in &VARIANTS {
            let result = self.when_i_request_invocation(Control::Variant(example.variant));
            Self::then_input_was(
                result,
                InputResult::Rejected,
                Control::Variant(example.variant),
            );
            self.then_no_receipt();
        }
    }

    pub(super) fn primary_starts_unselected(&mut self) {
        self.given_button_is_open();
        self.then_text_is(Text::Label(Control::Variant(Variant::Primary)), "Primary");
        self.then_selected_is(Control::Variant(Variant::Primary), false);
    }

    pub(super) fn shared_option_changes_independently(
        &mut self,
        previous: &[GalleryOption],
        option: GalleryOption,
    ) {
        self.given_button_is_open();
        self.when_i_add_an_option(previous, option);
    }

    fn when_i_add_an_option(&mut self, previous: &[GalleryOption], option: GalleryOption) {
        self.given_options_are_on(previous);

        let result = self.when_i_request_activation(Control::Option(option));
        Self::then_input_was(result, InputResult::Accepted, Control::Option(option));
        self.when_i_open_choices(Control::Option(option));
        self.then_selected_is(Control::Option(option), true);
        for &previous_option in previous {
            self.when_i_open_choices(Control::Option(previous_option));
            self.then_selected_is(Control::Option(previous_option), true);
        }
    }

    pub(super) fn compact_preserves_selected_disabled_variants(&mut self) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};
        self.given_button_is_open();
        self.when_i_add_an_option(&[Disabled, Loading, Selected], Compact);
        for example in &VARIANTS {
            self.then_selected_is(Control::Variant(example.variant), true);
        }
    }

    pub(super) fn clearing_disabled_keeps_loading(&mut self) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};
        self.given_button_is_open();
        self.given_options_are_on(&[Disabled, Loading, Selected, Compact]);

        let result = self.when_i_request_activation(Control::Option(Disabled));
        Self::then_input_was(result, InputResult::Accepted, Control::Option(Disabled));
        self.when_i_open_choices(Control::Option(Loading));
        self.then_selected_is(Control::Option(Loading), true);
    }

    pub(super) fn clearing_loading_keeps_selected_and_compact(&mut self) {
        use GalleryOption::{Compact, Loading, Selected};
        self.given_button_is_open();
        self.given_variants_are_unavailable(Unavailable::LoadingWithOptions);

        let result = self.when_i_request_activation(Control::Option(Loading));
        Self::then_input_was(result, InputResult::Accepted, Control::Option(Loading));
        self.when_i_open_choices(Control::Option(Selected));
        self.then_selected_is(Control::Option(Selected), true);
        self.when_i_open_choices(Control::Option(Compact));
        self.then_selected_is(Control::Option(Compact), true);
    }

    pub(super) fn enter_works_after_clearing_disabled_and_loading(&mut self) {
        self.given_button_is_open();
        self.given_loading_has_cleared();

        let result = self.when_i_request_activation(Control::Variant(Variant::Primary));
        Self::then_input_was(
            result,
            InputResult::Accepted,
            Control::Variant(Variant::Primary),
        );
        self.then_no_receipt();
    }

    pub(super) fn progress_shows_percentage(&mut self, progress: Progress, percent: &str) {
        self.given_button_is_open();
        self.when_i_reveal_progress(progress);
        self.then_the_ring_shows(progress, percent);
    }

    pub(super) fn progress_rejects_invoke(&mut self, progress: Progress) {
        self.given_button_is_open();
        let result = self.when_i_request_invocation(Control::Progress(progress));
        Self::then_input_was(result, InputResult::Rejected, Control::Progress(progress));
    }

    pub(super) fn info_icon_accepts_focus_at_rest(&mut self) {
        self.given_button_is_open();
        self.given_control_has_focus(Control::Example(Example::Info));
        self.when_i_press(Key::ShiftTab);
        self.then_info_has_focus(false);
        self.when_i_press(Key::Tab);
        self.then_info_has_focus(true);
    }

    pub(super) fn loading_info_icon_accepts_focus(&mut self) {
        self.given_button_is_open();
        self.given_options_are_on(&[GalleryOption::Loading]);
        self.given_control_has_focus(Control::Example(Example::Info));
        self.when_i_press(Key::ShiftTab);
        self.then_info_has_focus(false);
        self.when_i_press(Key::Tab);
        self.then_info_has_focus(true);
    }

    pub(super) fn disabled_info_icon_rejects_focus(&mut self) {
        self.given_button_is_open();
        self.given_options_are_on(&[GalleryOption::Disabled]);
        let result = self.when_i_request_focus(Control::Example(Example::Info));
        Self::then_input_was(
            result,
            InputResult::Rejected,
            Control::Example(Example::Info),
        );
        self.then_info_has_focus(false);
    }

    pub(super) fn info_icon_has_no_action(&mut self, options: &[GalleryOption]) {
        self.given_button_is_open();
        self.given_options_are_on(options);
        let result = self.when_i_request_invocation(Control::Example(Example::Info));
        Self::then_input_was(
            result,
            InputResult::Rejected,
            Control::Example(Example::Info),
        );
    }

    pub(super) fn search_icon_shows_its_name(&mut self) {
        self.given_button_is_open();
        self.then_text_is(Text::Label(Control::Example(Example::Search)), "Search");
    }

    pub(super) fn vertical_group_follows_tab_order(
        &mut self,
        previous: &[Key],
        key: Key,
        expected: Example,
    ) {
        self.given_button_is_open();
        self.given_control_has_focus(Control::Example(Example::VerticalOne));
        for &earlier_key in previous {
            self.when_i_press(earlier_key);
        }

        self.when_i_press(key);

        self.then_the_example_has_focus(expected);
    }

    pub(super) fn shadow_starts_selected_and_can_clear(&mut self) {
        self.given_button_is_open();

        self.when_i_open_choices(Control::Option(GalleryOption::Shadow));
        self.then_selected_is(Control::Option(GalleryOption::Shadow), true);

        let result = self.when_i_request_activation(Control::Option(GalleryOption::Shadow));
        Self::then_input_was(
            result,
            InputResult::Accepted,
            Control::Option(GalleryOption::Shadow),
        );
        self.when_i_open_choices(Control::Option(GalleryOption::Shadow));
        self.then_selected_is(Control::Option(GalleryOption::Shadow), false);
    }

    pub(super) fn reference_examples_accept_invoke(&mut self) {
        self.given_button_is_open();
        self.given_enter_was_accepted(Control::Option(GalleryOption::Shadow));
        for example in ADDITIONAL_ACTIONS {
            let result = self.when_i_request_invocation(Control::Example(example));
            Self::then_input_was(result, InputResult::Accepted, Control::Example(example));
            self.then_no_receipt();
        }
    }

    pub(super) fn pointer_activates_final_example_after_scrolling(&mut self) {
        self.given_button_is_open();
        self.given_earlier_reference_actions(&ADDITIONAL_ACTIONS);
        self.then_no_receipt();
        self.when_i_reveal_the_final_example();

        self.when_i_click_the_final_example();
        self.then_text_is(
            Text::Label(Control::Example(Example::CustomOutlineWithIcon)),
            "Icon Button",
        );

        self.then_no_receipt();
    }

    pub(super) fn single_choice_selects_disabled(&mut self) {
        self.given_button_is_open();
        let result = self.when_i_request_activation(Control::Choice(GroupChoice::Disabled));
        Self::then_input_was(
            result,
            InputResult::Accepted,
            Control::Choice(GroupChoice::Disabled),
        );
        self.then_selected_is(Control::Choice(GroupChoice::Disabled), true);
    }

    pub(super) fn single_choice_replaces_disabled_with_selected(&mut self) {
        self.given_button_is_open();
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Disabled));

        let result = self.when_i_request_activation(Control::Choice(GroupChoice::Selected));
        Self::then_input_was(
            result,
            InputResult::Accepted,
            Control::Choice(GroupChoice::Selected),
        );
        self.then_selected_is(Control::Choice(GroupChoice::Disabled), false);
        self.then_selected_is(Control::Choice(GroupChoice::Selected), true);
    }

    pub(super) fn multiple_choices_keep_selected_when_adding_compact(&mut self) {
        self.given_button_is_open();
        self.given_multiple_choices_keep_selected();

        let result = self.when_i_request_activation(Control::Choice(GroupChoice::Compact));
        Self::then_input_was(
            result,
            InputResult::Accepted,
            Control::Choice(GroupChoice::Compact),
        );
        self.then_selected_is(Control::Choice(GroupChoice::Selected), true);
        self.then_selected_is(Control::Choice(GroupChoice::Compact), true);
    }

    pub(super) fn multiple_choices_keep_selected_when_clearing_compact(&mut self) {
        self.given_button_is_open();
        self.given_multiple_choices_keep_selected();
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Compact));

        let result = self.when_i_request_activation(Control::Choice(GroupChoice::Compact));
        Self::then_input_was(
            result,
            InputResult::Accepted,
            Control::Choice(GroupChoice::Compact),
        );
        self.then_selected_is(Control::Choice(GroupChoice::Compact), false);
        self.then_selected_is(Control::Choice(GroupChoice::Selected), true);
        self.when_i_open_choices(Control::Size(ButtonSize::Medium));
        self.then_selected_is(Control::Size(ButtonSize::Medium), true);
    }

    pub(super) fn size_choice_selects_only_its_size(&mut self, starting_size: Option<ButtonSize>) {
        self.given_button_is_open();
        self.given_multiple_choices_keep_selected();
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Compact));
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Compact));
        if let Some(earlier_size) = starting_size {
            self.given_enter_was_accepted(Control::Size(earlier_size));
        }

        for size in SIZES {
            let result = self.when_i_request_activation(Control::Size(size));
            Self::then_input_was(result, InputResult::Accepted, Control::Size(size));
            for choice in SIZES {
                self.when_i_open_choices(Control::Size(choice));
                self.then_selected_is(Control::Size(choice), choice == size);
            }
        }
    }

    fn given_button_is_open(&mut self) {
        assert_eq!(self.panel.surface_error(), None);
        self.then_text_is(Text::Title, "Button");
    }
    fn when_i_press(&mut self, key: Key) {
        self.panel.press(key);
    }
    fn when_i_request_focus(&mut self, c: Control) -> InputResult {
        self.panel.focus(c)
    }
    fn when_i_request_invocation(&mut self, c: Control) -> InputResult {
        self.panel.invoke(c)
    }
    fn when_i_request_activation(&mut self, c: Control) -> InputResult {
        self.panel.enter(c)
    }
    fn then_input_was(actual: InputResult, expected: InputResult, control: Control) {
        assert_eq!(actual, expected, "{control:?}");
    }
    fn then_focus_matches_availability(
        result: InputResult,
        variant: Variant,
        unavailable: Unavailable,
    ) {
        let expected = if matches!(unavailable, Unavailable::LoadingWithOptions) {
            InputResult::Accepted
        } else {
            InputResult::Rejected
        };
        assert_eq!(result, expected, "{variant:?} {unavailable:?}");
    }
    fn when_i_reveal_progress(&mut self, value: Progress) {
        self.panel.show_progress(value);
    }
    fn then_the_ring_shows(&mut self, value: Progress, expected: &str) {
        check_ring(&self.panel.ring(value), value, expected);
    }
    fn then_info_has_focus(&mut self, expected: bool) {
        assert_eq!(
            self.panel.is_focused(Control::Example(Example::Info)),
            expected
        );
    }
    fn then_the_example_has_focus(&mut self, expected: Example) {
        assert!(
            self.panel.is_focused(Control::Example(expected)),
            "Focus {expected:?}"
        );
    }
    fn when_i_reveal_the_final_example(&mut self) {
        self.panel.reveal_final_example();
    }
    fn when_i_click_the_final_example(&mut self) {
        self.panel.click_final_example();
    }
    fn given_control_has_focus(&mut self, control: Control) {
        let result = self.when_i_request_focus(control);
        Self::then_input_was(result, InputResult::Accepted, control);
    }
    fn given_enter_was_accepted(&mut self, control: Control) {
        let result = self.when_i_request_activation(control);
        Self::then_input_was(result, InputResult::Accepted, control);
    }
    fn given_options_are_on(&mut self, enabled: &[GalleryOption]) {
        for &option in enabled {
            self.given_enter_was_accepted(Control::Option(option));
        }
    }

    fn given_variants_are_unavailable(&mut self, unavailable: Unavailable) {
        use GalleryOption::{Compact, Disabled, Loading, Selected};

        self.given_enter_was_accepted(Control::Option(Disabled));
        match unavailable {
            Unavailable::Disabled => {}
            Unavailable::DisabledWithOptions => {
                self.given_options_are_on(&[Loading, Selected, Compact]);
            }
            Unavailable::LoadingWithOptions => {
                self.given_options_are_on(&[Loading, Selected, Compact, Disabled]);
            }
        }
    }

    fn given_loading_has_cleared(&mut self) {
        self.given_variants_are_unavailable(Unavailable::LoadingWithOptions);
        self.given_enter_was_accepted(Control::Option(GalleryOption::Loading));
    }

    fn given_earlier_reference_actions(&mut self, examples: &[Example]) {
        self.given_enter_was_accepted(Control::Option(GalleryOption::Shadow));
        for &example in examples {
            let result = self.when_i_request_invocation(Control::Example(example));
            Self::then_input_was(result, InputResult::Accepted, Control::Example(example));
        }
    }

    fn given_multiple_choices_keep_selected(&mut self) {
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Disabled));
        self.given_enter_was_accepted(Control::Choice(GroupChoice::Selected));
        self.given_enter_was_accepted(Control::Option(GalleryOption::Multiple));
    }

    fn then_no_receipt(&mut self) {
        assert_eq!(self.panel.text(Text::LastAction), None);
        assert_eq!(self.panel.text(Text::ExampleCount), None);
    }

    fn when_i_open_choices(&mut self, control: Control) {
        assert!(
            self.panel.open_choices(control),
            "Open choices for {control:?}"
        );
    }
    fn then_selected_is(&mut self, control: Control, selected: bool) {
        assert_eq!(self.panel.selection(control), Some(selected), "{control:?}");
    }

    fn then_text_is(&mut self, text: Text, expected: &str) {
        assert_eq!(self.panel.text(text).as_deref(), Some(expected), "{text:?}");
    }
}

pub(super) fn check_ring(ring: &super::protocol::Ring, value: Progress, expected: &str) {
    assert!(ring.visible);
    assert_eq!(ring.percentage, expected);
    let color = match (value, ring.dark) {
        (Progress::Percent25, true)
        | (Progress::Percent35 | Progress::Percent68 | Progress::Percent85, false) => 0x1717_17ff,
        (Progress::Percent25, false) => 0xfafa_faff,
        _ => 0xf5f5_f5ff,
    };
    assert_eq!(ring.fill, Some(color));
    assert_eq!(ring.track, Some((color & 0xffff_ff00) | 0x33));
}
