//! The domain steps own the expected values for each choice.

use super::protocol::{Action, Field, SelectProtocol, Selection};

pub(super) struct SelectDsl<'a, D> {
    driver: &'a mut D,
    wanted: &'static str,
    last: Option<Selection>,
    original_height: f64,
}

impl<'a, D: SelectProtocol> SelectDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            wanted: "Pear",
            last: None,
            original_height: 0.0,
        }
    }

    pub(super) async fn given_the_list_contains_different_fruits(&mut self) {
        self.open(Field::Fruit).await;
        assert!(self.labels().contains(&self.wanted));
        assert!(self.labels().contains(&"Apple"));
        self.act(Field::Fruit, Action::FocusSearch).await;
    }

    pub(super) async fn when_i_search_for_a_fruit(&mut self) {
        self.act(Field::Fruit, Action::Search(&self.wanted.to_lowercase()))
            .await;
    }

    pub(super) fn then_i_see_only_the_matching_fruit(&self) {
        assert!(self.seen().open);
        assert_eq!(self.labels(), [self.wanted]);
    }

    pub(super) async fn given_i_find_the_fruit_i_want(&mut self) {
        self.given_the_list_contains_different_fruits().await;
        self.act(Field::Fruit, Action::Search(&self.wanted.to_lowercase()))
            .await;
        assert_eq!(self.labels(), [self.wanted]);
        assert_eq!(self.seen().results[0].selected, Some(false));
    }

    pub(super) async fn when_i_choose_that_fruit(&mut self) {
        self.act(Field::Fruit, Action::Choose(self.wanted)).await;
    }

    pub(super) fn then_the_list_closes_and_i_see_my_choice(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, self.wanted);
    }

    pub(super) async fn given_i_have_confirmed_a_fruit(&mut self) {
        self.given_i_find_the_fruit_i_want().await;
        self.act(Field::Fruit, Action::Choose(self.wanted)).await;
        self.then_the_list_closes_and_i_see_my_choice();
    }

    pub(super) fn then_the_open_list_marks_my_fruit_as_selected(&self) {
        assert!(self.seen().open);
        self.assert_selected(self.wanted);
    }

    pub(super) async fn given_i_have_a_locked_choice(&mut self) {
        self.inspect(Field::Locked).await;

        assert_eq!(self.seen().enabled, Some(false));
        assert_eq!(self.seen().title, "Apple");
    }

    pub(super) async fn when_i_try_to_open_the_locked_choice(&mut self) {
        self.act(Field::Locked, Action::TryLocked).await;
    }

    pub(super) fn then_it_stays_closed_and_keeps_its_value(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().enabled, Some(false));
        assert_eq!(self.seen().title, "Apple");
    }

    async fn inspect(&mut self, field: Field) {
        self.last = Some(self.driver.open_example_and_observe(field).await);
        assert!(!self.seen().open);
    }
    async fn act(&mut self, field: Field, action: Action<'_>) {
        self.last = Some(self.driver.act_and_observe(field, action).await);
    }
    fn seen(&self) -> &Selection {
        self.last.as_ref().expect("Observe the choice first")
    }
    fn labels(&self) -> Vec<&str> {
        self.seen()
            .results
            .iter()
            .map(|row| row.label.as_str())
            .collect()
    }

    fn assert_selected(&self, expected: &str) {
        let mut selected = Vec::new();
        for row in &self.seen().results {
            if row.selected.expect("Read the option selection state") {
                selected.push(row.label.as_str());
            }
        }
        assert_eq!(selected, [expected]);
    }

    async fn open(&mut self, field: Field) {
        self.inspect(field).await;
        self.act(field, Action::Open).await;
        assert!(self.seen().open);
    }
    pub(super) async fn given_i_see_the_saved_country(&mut self) {
        self.inspect(Field::Country).await;
        assert_eq!(self.seen().title, "Argentina (AR)");
        self.original_height = self.seen().height;
    }
    pub(super) async fn when_i_clear_the_country(&mut self) {
        self.act(Field::Country, Action::Clear).await;
    }
    pub(super) fn then_the_title_and_summary_show_no_country(&self) {
        assert_eq!(self.seen().title, "Choose a country");

        assert_eq!(self.seen().summary.as_deref(), Some("Country: None"));
    }
    pub(super) async fn given_i_open_the_country_list(&mut self) {
        self.open(Field::Country).await;
        assert!(self.labels().contains(&"Canada"));
        assert!(self.labels().iter().any(|label| *label != "Canada"));
        self.act(Field::Country, Action::FocusSearch).await;
    }
    pub(super) async fn when_i_search_for_canada(&mut self) {
        self.act(Field::Country, Action::Search("canada")).await;
    }
    pub(super) fn then_i_find_canada_under_its_initial(&self) {
        assert!(self.seen().open);
        assert_eq!(self.seen().groups, ["C"]);
        assert_eq!(self.labels(), ["Canada"]);
    }
    pub(super) async fn given_i_can_choose_a_fruit(&mut self) {
        self.inspect(Field::Fruit).await;
    }
    pub(super) async fn when_i_open_the_fruit_list(&mut self) {
        self.act(Field::Fruit, Action::Open).await;
    }
    pub(super) fn then_the_list_is_wider_than_my_choice(&self) {
        assert!(self.seen().open);
        let long_option = self
            .seen()
            .results
            .iter()
            .find(|row| row.label == "Watermelon")
            .expect("Find the long fruit name");
        assert!(long_option.width.expect("Measure the fruit row") > self.seen().width);
    }
    pub(super) async fn given_i_open_the_interface_list(&mut self) {
        self.open(Field::Interface).await;
    }
    pub(super) async fn when_i_choose_iced(&mut self) {
        self.act(Field::Interface, Action::Choose("Iced")).await;
    }
    pub(super) fn then_the_interface_title_and_summary_show_iced(&self) {
        assert_eq!(self.seen().title, "UI: Iced");
        assert_eq!(self.seen().summary.as_deref(), Some("UI: Iced"));
    }
    pub(super) async fn given_i_can_choose_an_interface(&mut self) {
        self.inspect(Field::Compact).await;
    }
    pub(super) async fn when_i_open_the_short_list(&mut self) {
        self.act(Field::Compact, Action::Open).await;
    }
    pub(super) fn then_the_short_list_shows_my_current_choice(&self) {
        assert!(self.seen().open);
        self.assert_selected("GPUI");
    }
    pub(super) async fn given_i_find_rust(&mut self) {
        self.open(Field::Language).await;
        self.act(Field::Language, Action::FocusSearch).await;
        self.act(Field::Language, Action::Search("rust")).await;
        assert_eq!(self.labels(), ["Rust"]);
    }
    pub(super) async fn when_i_choose_rust(&mut self) {
        self.act(Field::Language, Action::Choose("Rust")).await;
    }
    pub(super) fn then_i_return_to_the_named_language_choice(&self) {
        assert_eq!(self.seen().title, "Language: Rust");

        assert!(!self.seen().open);
    }
    pub(super) async fn given_i_can_open_the_empty_list(&mut self) {
        self.inspect(Field::Empty).await;
    }
    pub(super) async fn when_i_open_the_empty_list(&mut self) {
        self.act(Field::Empty, Action::Open).await;
    }
    pub(super) fn then_i_see_that_no_data_is_available(&self) {
        assert_eq!(self.seen().empty.as_deref(), Some("No Data"));
    }
    pub(super) async fn given_i_enter_a_phone_number(&mut self) {
        self.inspect(Field::Region).await;
        self.act(Field::Region, Action::EnterPhone("123456")).await;
        assert_eq!(self.seen().phone.as_deref(), Some("123456"));
        self.act(Field::Region, Action::Open).await;
        assert!(self.seen().open);
    }
    pub(super) async fn when_i_choose_japan(&mut self) {
        self.act(Field::Region, Action::Choose("JP")).await;
    }
    pub(super) fn then_i_see_japan_and_the_same_number(&self) {
        assert_eq!(self.seen().title, "JP");
        assert_eq!(self.seen().phone.as_deref(), Some("123456"));
    }
    pub(super) async fn given_i_lock_the_saved_country(&mut self) {
        self.given_i_see_the_saved_country().await;
        self.act(Field::Country, Action::Lock).await;
        assert_eq!(self.seen().enabled, Some(false));
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, "Argentina (AR)");
    }
    pub(super) async fn when_i_try_to_change_the_country(&mut self) {
        self.act(Field::Country, Action::TryLocked).await;
    }
    pub(super) fn then_the_country_stays_visible_and_locked(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().enabled, Some(false));
        assert_eq!(self.seen().title, "Argentina (AR)");
    }
    pub(super) async fn when_i_enlarge_the_choices(&mut self) {
        self.act(Field::Country, Action::Enlarge).await;
    }
    pub(super) fn then_my_country_is_larger_and_unchanged(&self) {
        assert!(self.seen().height > self.original_height);
        assert_eq!(self.seen().title, "Argentina (AR)");
    }
    pub(super) async fn given_i_have_cleared_the_country(&mut self) {
        self.given_i_see_the_saved_country().await;
        self.act(Field::Country, Action::Clear).await;
        self.then_the_title_and_summary_show_no_country();
    }
    pub(super) async fn when_i_reset_the_example(&mut self) {
        self.act(Field::Country, Action::Reset).await;
    }
    pub(super) fn then_the_saved_country_returns(&self) {
        assert_eq!(self.seen().title, "Argentina (AR)");
    }
}
