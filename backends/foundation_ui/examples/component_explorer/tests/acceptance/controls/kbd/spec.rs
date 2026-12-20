//! Read the keyboard shortcuts shown in the component gallery.

use super::{
    dsl::ShortcutDsl,
    protocol::{Reading, ShortcutReader},
};
use ewe_specs::{scenario, specification, AsyncFixture};

pub(super) struct KbdSpec<'a, F: AsyncFixture> {
    hints: ShortcutDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = kbd_cases, async_fixture)]
impl<'a, F> KbdSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: ShortcutReader,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            hints: ShortcutDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_kbd(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        let headings = self.hints.when_i_open_kbd(Reading::Page).await;
        self.hints.then_i_read_the_headings(&headings);
        self.hints
            .then_each_group_is_under_its_description(&headings);
    }

    #[scenario]
    #[valtron::test]
    pub async fn compare_outlined_and_label(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_open_kbd(Reading::Comparison).await;
        self.hints.then_i_compare_outlined_and_label();
    }

    #[scenario]
    #[valtron::test]
    pub async fn compare_the_visible_headings_and_descriptions(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        let headings = self.hints.when_i_open_kbd(Reading::Headings).await;
        self.hints.then_i_read_the_headings(&headings);
    }

    #[scenario]
    #[valtron::test]
    pub async fn read_the_eight_key_hints_in_order(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_open_kbd(Reading::Defaults).await;
        self.hints.then_i_read_default();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_plus_shortcut_keeps_its_plus_sign(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_the_plus_shortcut().await;
        self.hints.then_i_see_the_plus_shortcut();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_minus_shortcut_keeps_its_minus_sign(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_the_minus_shortcut().await;
        self.hints.then_i_see_the_minus_shortcut();
    }

    #[scenario]
    #[valtron::test]
    pub async fn escape_appears_on_its_own(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_escape().await;
        self.hints.then_i_see_escape_without_a_modifier();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_shortcuts_for_p_and_t_show_both_modifiers(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_the_letter_shortcuts().await;
        self.hints.then_i_see_both_modifiers_for_each_letter();
    }

    #[scenario]
    #[valtron::test]
    pub async fn single_keys_have_their_own_hints(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_single_keys().await;
        self.hints.then_i_see_backspace_slash_and_enter_separately();
    }

    #[scenario]
    #[valtron::test]
    pub async fn outlines_keep_the_same_shortcuts(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_the_outlined_shortcuts().await;
        self.hints.then_the_outlined_shortcuts_match_the_defaults();
    }

    #[scenario]
    #[valtron::test]
    pub async fn labels_keep_their_literal_text(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_the_literal_labels().await;
        self.hints.then_i_see_the_abbreviation_range_and_arrows();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_outlined_choice_names_both_keys(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_look_up_the_outlined_choice().await;
        self.hints.then_the_outlined_choice_reads_enter_or_tab();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_preview_distinguishes_the_three_shortcuts(&mut self) {
        self.hints.given_i_can_browse_the_component_gallery().await;
        self.hints.when_i_find_the_shortcut_preview().await;
        self.hints.then_i_see_the_plus_shortcut();
        self.hints.then_i_see_the_minus_shortcut();
        self.hints.then_i_see_escape_without_a_modifier();
    }
}

pub(super) use kbd_cases as cases;
