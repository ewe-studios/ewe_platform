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
            wanted: "Orange",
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
        assert_eq!(self.seen().title, "Please select");
    }

    pub(super) async fn when_i_try_to_open_the_locked_choice(&mut self) {
        self.act(Field::Locked, Action::TryLocked).await;
    }

    pub(super) fn then_it_stays_closed_and_keeps_its_value(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().enabled, Some(false));
        assert_eq!(self.seen().title, "Please select");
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
        assert_eq!(self.seen().title, "Please select");

        assert!(!self.seen().open);
        self.reports("None", r#"Some("Orange")"#, GPUI, "None");
    }
    pub(super) async fn given_i_open_the_country_list(&mut self) {
        self.open(Field::Country).await;
        assert!(self.labels().iter().any(|label| *label != "Japan"));
        self.act(Field::Country, Action::FocusSearch).await;
    }
    pub(super) async fn when_i_search_for_japan(&mut self) {
        self.act(Field::Country, Action::Search("japan")).await;
    }
    pub(super) fn then_i_find_japan_under_its_initial(&self) {
        assert!(self.seen().open);
        assert_eq!(self.seen().title, "Argentina (AR)");
        self.reports(AR, "None", GPUI, "None");
        assert_eq!(self.seen().groups, ["J"]);
        assert_eq!(self.labels(), ["Japan"]);
    }
    pub(super) async fn given_i_can_choose_a_fruit(&mut self) {
        self.inspect(Field::Fruit).await;
    }
    pub(super) async fn when_i_open_the_fruit_list(&mut self) {
        self.act(Field::Fruit, Action::Open).await;
    }
    pub(super) fn then_the_list_is_wider_than_my_choice(&self) {
        assert!(self.seen().open);
        assert_eq!(
            self.labels(),
            [
                "Apple",
                "Orange",
                "Banana",
                "Grape",
                "Pineapple",
                LONG,
                "Avocado"
            ]
        );
        assert_eq!(self.seen().width, 280.);
        let long_option = self
            .seen()
            .results
            .iter()
            .find(|row| row.label == LONG)
            .expect("Find the long fruit name");
        assert!(long_option.width > self.seen().width);
    }
    pub(super) async fn given_i_open_the_interface_list(&mut self) {
        self.open(Field::Interface).await;
        assert_eq!(self.labels(), INTERFACES);
        self.assert_selected("GPUI");
    }
    pub(super) async fn when_i_choose_slint(&mut self) {
        self.act(Field::Interface, Action::Choose("Slint")).await;
    }
    pub(super) fn then_the_interface_title_and_summary_show_slint(&self) {
        assert_eq!(self.seen().title, "UI: Slint");
        assert!(!self.seen().open);
        self.reports(AR, "None", r#"Some("Slint")"#, "None");
    }
    pub(super) async fn given_i_can_choose_an_interface(&mut self) {
        self.inspect(Field::Compact).await;
    }
    pub(super) async fn when_i_open_the_short_list(&mut self) {
        self.act(Field::Compact, Action::Open).await;
    }
    pub(super) fn then_the_short_list_shows_my_current_choice(&self) {
        assert!(self.seen().open);
        assert_eq!(self.labels(), INTERFACES);
        self.assert_selected("GPUI");
    }
    pub(super) async fn given_i_find_rust(&mut self) {
        self.open(Field::Language).await;
        assert_eq!(self.labels(), ["Rust", "Go", "C++", "JavaScript"]);
        self.act(Field::Language, Action::FocusSearch).await;
        self.act(Field::Language, Action::Search("rust")).await;
        assert_eq!(self.labels(), ["Rust"]);
        self.reports(AR, "None", GPUI, "None");
    }
    pub(super) async fn when_i_choose_rust(&mut self) {
        self.act(Field::Language, Action::Choose("Rust")).await;
    }
    pub(super) fn then_i_return_to_the_named_language_choice(&self) {
        assert_eq!(self.seen().title, "Language: Rust");
        self.reports(AR, "None", GPUI, r#"Some("Rust")"#);

        assert!(!self.seen().open);
    }
    pub(super) async fn given_i_can_open_the_empty_list(&mut self) {
        self.inspect(Field::Empty).await;
    }
    pub(super) async fn when_i_open_the_empty_list(&mut self) {
        self.act(Field::Empty, Action::Open).await;
    }
    pub(super) fn then_i_see_that_no_data_is_available(&self) {
        assert!(self.seen().open && self.labels().is_empty());
        assert_eq!(self.seen().empty.as_deref(), Some("No Data"));
    }
    pub(super) async fn given_i_enter_a_phone_number(&mut self) {
        self.inspect(Field::Region).await;
        self.act(Field::Region, Action::EnterPhone("123456")).await;
        assert_eq!(self.seen().phone.as_deref(), Some("123456"));
        assert_eq!(self.seen().title, "CN");
        self.act(Field::Region, Action::Open).await;
        assert_eq!(self.labels(), ["CN", "US", "HK", "JP", "KR"]);
        self.assert_selected("CN");
        assert!(self.seen().open);
    }
    pub(super) async fn when_i_choose_japan(&mut self) {
        self.act(Field::Region, Action::Choose("JP")).await;
    }
    pub(super) fn then_i_see_japan_and_the_same_number(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().send.as_deref(), Some("Send"));
        assert_eq!(self.seen().title, "JP");
        assert_eq!(self.seen().phone.as_deref(), Some("123456"));
    }
    pub(super) async fn given_i_lock_the_saved_country(&mut self) {
        self.given_i_have_confirmed_a_fruit().await;
        self.act(Field::Country, Action::Lock).await;
        assert_eq!(self.seen().enabled, Some(false));
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, "Argentina (AR)");
    }
    pub(super) async fn when_i_enlarge_the_choices(&mut self) {
        self.act(Field::Country, Action::Enlarge).await;
    }
    pub(super) fn then_my_country_is_larger_and_unchanged(&self) {
        assert_eq!(self.original_height, 32.);
        assert_eq!(self.seen().height, 44.);
        assert_eq!(self.seen().title, "Argentina (AR)");
    }

    fn reports(&self, country: &str, fruit: &str, ui: &str, language: &str) {
        assert_eq!(
            self.seen().reports,
            [
                format!("Country: {country}"),
                format!("fruit: {fruit}"),
                format!("UI: {ui}"),
                format!("Language: {language}"),
                "This is other text.".to_owned()
            ]
        );
    }

    pub(super) fn then_i_read_all_sections(&self) {
        let pairs: Vec<_> = self
            .seen()
            .sections
            .iter()
            .map(|section| {
                let key = &section.key;
                let heading = section
                    .heading
                    .as_ref()
                    .unwrap_or_else(|| panic!("Missing Text heading for {key}"));
                let description = section
                    .description
                    .as_ref()
                    .unwrap_or_else(|| panic!("Missing Text description for {key}"));
                let (hx, hy) = heading
                    .position
                    .unwrap_or_else(|| panic!("Missing heading bounds for {key}"));
                let (dx, dy) = description
                    .position
                    .unwrap_or_else(|| panic!("Missing description bounds for {key}"));
                assert!(hy < dy && (hx - dx).abs() <= 1., "Align {key}");
                (heading.text.as_str(), description.text.as_str())
            })
            .collect();
        assert_eq!(
            pairs,
            [
                (
                    "Select",
                    "Displays a list of options for the user to pick from—triggered by a button."
                ),
                ("Search and clear", "Search options and clear the value."),
                ("Menu width", "Set trigger and menu widths independently."),
                ("Disabled", "Keep the selected value visible."),
                ("Title prefix", "Prefix the selected value."),
                ("Menu height", "Limit the popup height."),
                ("Search", "Filter options from the popup."),
                ("Empty", "Render a custom empty state."),
                (
                    "Custom appearance",
                    "Compose an appearance-free select with another control."
                ),
                ("Values", "Read selected values from state.")
            ]
        );
        let triggers: Vec<_> = self
            .seen()
            .triggers
            .iter()
            .map(|(label, enabled)| (label.as_str(), *enabled))
            .collect();
        assert_eq!(
            triggers,
            [
                ("Argentina (AR)", Some(true)),
                ("Please select", Some(true)),
                ("Please select", Some(false)),
                ("UI: GPUI", Some(true)),
                ("UI: GPUI", Some(true)),
                ("Language", Some(true)),
                ("Please select", Some(true)),
                ("CN", Some(true))
            ]
        );
        self.reports(AR, "None", GPUI, "None");
    }

    pub(super) async fn when_i_confirm_japan(&mut self) {
        self.act(Field::Country, Action::Choose("jp")).await;
    }
    pub(super) fn then_i_see_the_country_code(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, "Japan (JP)");
        self.reports(r#"Some("JP")"#, "None", GPUI, "None");
    }
    pub(super) async fn given_japan_and_orange(&mut self) {
        self.given_i_open_the_country_list().await;
        self.when_i_search_for_japan().await;
        self.then_i_find_japan_under_its_initial();
        self.when_i_confirm_japan().await;
        self.then_i_see_the_country_code();
        self.when_i_open_the_fruit_list().await;
        self.when_i_choose_that_fruit().await;
        self.then_the_list_closes_and_i_see_my_choice();
        self.reports(r#"Some("JP")"#, r#"Some("Orange")"#, GPUI, "None");
    }
    pub(super) async fn when_i_choose_the_long_title(&mut self) {
        self.act(Field::Fruit, Action::Choose("watermelon")).await;
    }
    pub(super) fn then_the_full_fruit_is_reported(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, LONG);
        assert_eq!(self.seen().width, 280.);
        self.reports(AR, &format!(r#"Some("{LONG}")"#), GPUI, "None");
    }
    pub(super) async fn when_i_choose_cocoa(&mut self) {
        self.act(Field::Compact, Action::Choose("Cocoa")).await;
    }
    pub(super) fn then_only_the_short_list_changes(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, "UI: Cocoa");
        assert_eq!(self.seen().triggers[3].0, "UI: GPUI");
        self.reports(AR, "None", GPUI, "None");
    }
    pub(super) async fn when_i_dismiss_empty(&mut self) {
        self.act(Field::Empty, Action::Dismiss).await;
    }
    pub(super) fn then_empty_stays_unset(&self) {
        assert!(!self.seen().open);
        assert_eq!(self.seen().title, "Please select");
        self.reports(AR, "None", GPUI, "None");
    }
    pub(super) async fn when_i_try_each_locked_field(&mut self) {
        for field in [
            Field::Fruit,
            Field::Interface,
            Field::Compact,
            Field::Language,
            Field::Empty,
            Field::Country,
        ] {
            self.act(field, Action::TryLocked).await;
            assert!(!self.seen().open);
            assert_eq!(self.seen().enabled, Some(false));
            self.reports(AR, r#"Some("Orange")"#, GPUI, "None");
        }
    }
    pub(super) fn then_only_region_remains_enabled(&self) {
        let entries: Vec<_> = self
            .seen()
            .triggers
            .iter()
            .map(|(text, enabled)| (text.as_str(), *enabled))
            .collect();
        assert_eq!(
            entries,
            [
                ("Argentina (AR)", Some(false)),
                ("Orange", Some(false)),
                ("Please select", Some(false)),
                ("UI: GPUI", Some(false)),
                ("UI: GPUI", Some(false)),
                ("Language", Some(false)),
                ("Please select", Some(false)),
                ("CN", Some(true))
            ]
        );
    }
}
const LONG: &str = "Watermelon & This is a long long long long long long long long long title";
const AR: &str = r#"Some("AR")"#;
const GPUI: &str = r#"Some("GPUI")"#;
const INTERFACES: [&str; 9] = [
    "GPUI", "Iced", "egui", "Makepad", "Slint", "QT", "ImGui", "Cocoa", "WinUI",
];
