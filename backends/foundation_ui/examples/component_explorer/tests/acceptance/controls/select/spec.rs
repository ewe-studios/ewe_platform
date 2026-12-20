//! Search for fruit, keep the confirmed choice visible and respect a locked choice.

use ewe_specs::{scenario, specification, AsyncFixture};

use super::{dsl::SelectDsl, protocol::SelectProtocol};

pub(super) struct SelectSpec<'a, F: AsyncFixture> {
    choices: SelectDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = select_cases, async_fixture)]
impl<'a, F> SelectSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: SelectProtocol,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            choices: SelectDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn a_search_shows_only_matching_fruit(&mut self) {
        self.choices
            .given_the_list_contains_different_fruits()
            .await;
        self.choices.when_i_search_for_a_fruit().await;
        self.choices.then_i_see_only_the_matching_fruit();
    }

    #[scenario]
    #[valtron::test]
    pub async fn my_choice_stays_visible_after_confirmation(&mut self) {
        self.choices.given_i_find_the_fruit_i_want().await;
        self.choices.when_i_choose_that_fruit().await;
        self.choices.then_the_list_closes_and_i_see_my_choice();
    }

    #[scenario]
    #[valtron::test]
    pub async fn my_confirmed_fruit_is_selected_when_i_reopen_the_list(&mut self) {
        self.choices.given_i_have_confirmed_a_fruit().await;
        self.choices.when_i_open_the_fruit_list().await;
        self.choices.then_the_open_list_marks_my_fruit_as_selected();
    }

    #[scenario]
    #[valtron::test]
    pub async fn a_locked_choice_stays_closed(&mut self) {
        self.choices.given_i_have_a_locked_choice().await;
        self.choices.when_i_try_to_open_the_locked_choice().await;
        self.choices.then_it_stays_closed_and_keeps_its_value();
    }
    #[scenario]
    #[valtron::test]
    pub async fn a_country_can_be_cleared(&mut self) {
        self.choices.given_i_see_the_saved_country().await;
        self.choices.when_i_clear_the_country().await;
        self.choices.then_the_title_and_summary_show_no_country();
    }

    #[scenario]
    #[valtron::test]
    pub async fn search_keeps_the_country_group(&mut self) {
        self.choices.given_i_open_the_country_list().await;
        self.choices.when_i_search_for_canada().await;
        self.choices.then_i_find_canada_under_its_initial();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_fruit_menu_has_room_for_long_names(&mut self) {
        self.choices.given_i_can_choose_a_fruit().await;
        self.choices.when_i_open_the_fruit_list().await;
        self.choices.then_the_list_is_wider_than_my_choice();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_interface_title_and_summary_follow_my_choice(&mut self) {
        self.choices.given_i_open_the_interface_list().await;
        self.choices.when_i_choose_iced().await;
        self.choices
            .then_the_interface_title_and_summary_show_iced();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_short_list_shows_the_saved_choice(&mut self) {
        self.choices.given_i_can_choose_an_interface().await;
        self.choices.when_i_open_the_short_list().await;
        self.choices.then_the_short_list_shows_my_current_choice();
    }

    #[scenario]
    #[valtron::test]
    pub async fn the_language_choice_keeps_its_title(&mut self) {
        self.choices.given_i_find_rust().await;
        self.choices.when_i_choose_rust().await;
        self.choices.then_i_return_to_the_named_language_choice();
    }

    #[scenario]
    #[valtron::test]
    pub async fn an_empty_list_explains_why_i_cannot_choose(&mut self) {
        self.choices.given_i_can_open_the_empty_list().await;
        self.choices.when_i_open_the_empty_list().await;
        self.choices.then_i_see_that_no_data_is_available();
    }

    #[scenario]
    #[valtron::test]
    pub async fn my_phone_number_survives_a_region_change(&mut self) {
        self.choices.given_i_enter_a_phone_number().await;
        self.choices.when_i_choose_japan().await;
        self.choices.then_i_see_japan_and_the_same_number();
    }

    #[scenario]
    #[valtron::test]
    pub async fn locking_choices_keeps_my_saved_country(&mut self) {
        self.choices.given_i_lock_the_saved_country().await;
        self.choices.when_i_try_to_change_the_country().await;
        self.choices.then_the_country_stays_visible_and_locked();
    }

    #[scenario]
    #[valtron::test]
    pub async fn a_larger_choice_keeps_my_country(&mut self) {
        self.choices.given_i_see_the_saved_country().await;
        self.choices.when_i_enlarge_the_choices().await;
        self.choices.then_my_country_is_larger_and_unchanged();
    }

    #[scenario]
    #[valtron::test]
    pub async fn reset_restores_my_country(&mut self) {
        self.choices.given_i_have_cleared_the_country().await;
        self.choices.when_i_reset_the_example().await;
        self.choices.then_the_saved_country_returns();
    }
}

pub(super) use select_cases as cases;
