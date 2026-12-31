//! Compare the observed Carousel outcomes with the Kit examples.
use super::protocol::{Section::*, *};

pub(super) struct Steps<D> {
    gallery: D,
    opened: Option<(String, Introduction)>,
    visit: Option<Visit>,
    menu: Option<SizeMenu>,
    size: Option<Selection>,
    current: &'static str,
}

#[track_caller]
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "Expected {expected} points, got {actual}"
    );
}
impl<D: Gallery> Steps<D> {
    pub(super) fn new(gallery: D) -> Self {
        Self {
            gallery,
            opened: None,
            visit: None,
            menu: None,
            size: None,
            current: "Medium",
        }
    }
    pub fn given_the_gallery_is_open(&self) {
        assert!(self.gallery.in_gallery(), "Start in the component gallery");
    }
    pub fn when_i_open_carousel(&mut self) {
        self.opened = self.gallery.open_carousel();
    }
    fn introduction(&self) -> &Introduction {
        let (card, intro) = self
            .opened
            .as_ref()
            .expect("Missing visible Carousel card or detail");
        assert_eq!(card, "Carousel");
        assert_eq!(intro.title, "Carousel");
        intro
    }
    fn given_carousel_is_open(&mut self) {
        self.given_the_gallery_is_open();
        self.when_i_open_carousel();
        assert_eq!(self.introduction().size, "Size: Medium");
    }
    pub fn then_i_see_the_six_examples(&mut self) {
        assert_eq!(self.introduction().examples.len(), 6);
        for s in SECTIONS {
            self.then_i_see_slide(s, if s == Controlled { 2 } else { 1 });
        }
    }
    pub fn then_i_see_the_gallery_copy(&self) {
        let expected = [
        ("Carousel", "A carousel for browsing a set of related items with keyboard and pointer navigation."),
        ("Basic", "Browse one full-width item at a time with Left and Right."),
        ("Custom controls", "Replace control content and accessibility labels while retaining navigation behavior."),
        ("Multiple items", "A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them."),
        ("Vertical", "Use Up and Down to navigate a vertical carousel."),
        ("Looping", "Looping navigation wraps from the last slide to the first."),
        ("Controlled", "The selected index is owned by application state and can be changed programmatically."),
    ];

        let page = self.introduction();
        assert_eq!(page.description, expected[0].1);
        assert_eq!(page.size, "Size: Medium");
        assert_eq!(page.examples.len(), 6);
        for (example, (title, description)) in page.examples.iter().zip(&expected[1..]) {
            assert_eq!(&example.title, title);
            assert_eq!(&example.description, description);
            assert!(
                example.title_gap >= 0.
                    && example.description_gap >= 0.
                    && example.example_gap >= 0.
            );
            near(example.indent, 0.);
            near(example.left, 271.);
            near(example.width, 854.);
        }
        let basic = &page.examples[0];
        near(basic.top, 275.);
        near(basic.height, 466.);
        near(basic.slides_start.0, 506.);
        near(basic.slides_start.1, 292.);
        near(page.examples[1].top, 832.);
        near(page.examples[1].height, 418.);
    }
    fn check_cards(section: Section, first: u8, cards: &[Card]) {
        let (width, height, steps): (f32, f32, &[(f32, f32)]) = match section {
            Vertical => (256., 88., &[(0., 0.), (0., 104.)]),
            Multiple => (125.333, 125.333, &[(0., 0.), (129.333, 0.), (258.667, 0.)]),
            _ => (384., 384., &[(0., 0.)]),
        };
        assert_eq!(cards.len(), steps.len(), "{section:?}");
        for ((card, (across, down)), number) in cards.iter().zip(steps).zip(first..) {
            assert_eq!(card.number, number);
            assert_eq!(card.caption, number.to_string());
            near(card.across, *across);
            near(card.down, *down);
            near(card.width, width);
            near(card.height, height);
            near(card.caption_offset.0, 0.);
            near(card.caption_offset.1, 0.);
        }
    }
    fn check_commands(example: &Example, first: u8, height: f32, padding: f32) {
        let last = match example.section {
            Vertical => 2,
            Looping => 4,
            _ => 3,
        };
        for (index, button) in example.directions.iter().enumerate() {
            near(button.height, height);
            near(button.offset, 0.);
            near(button.separation, 16.);
            let enabled =
                example.section == Looping || if index == 0 { first > 1 } else { first < last };
            assert_eq!(button.available, Some(enabled), "{:?}", example.section);
            if example.section == Custom {
                let (label, name) =
                    [("Back", "Previous project"), ("Forward", "Next project")][index];
                assert_eq!(button.caption.as_deref(), Some(label));
                assert_eq!(button.icon, None);
                assert_eq!(
                    example
                        .accessible_names
                        .iter()
                        .filter(|s| *s == name)
                        .count(),
                    1
                );
                near(button.inset.expect("Horizontal padding"), padding);
                assert!(button.width > 2. * padding);
            } else {
                let icon = match (example.section, index) {
                    (Vertical, 0) => Icon::Up,
                    (Vertical, _) => Icon::Down,
                    (_, 0) => Icon::Left,
                    _ => Icon::Right,
                };
                near(button.width, height);
                assert_eq!(button.icon, Some(icon));
            }
        }
    }
    fn check_choices(example: &Example, first: u8, height: f32) {
        assert_eq!(
            example.choices.len(),
            if example.section == Basic { 3 } else { 0 }
        );
        for (choice, n) in example.choices.iter().zip(1_u8..) {
            assert_eq!(choice.label.text, n.to_string());
            assert_eq!(choice.selected, Some(n == first));
            near(choice.label.height, height);
            near(choice.width, height);
            near(choice.separation, 16.);
            near(choice.offset, (f32::from(n) - 2.) * (height + 8.));
        }
        if example.section == Controlled {
            let report = example.report.as_ref().expect("Selection report");
            assert_eq!(report.text, format!("Selected slide: {first}"));
            assert!(report.gap >= 0.);
            assert_eq!(report.commands.len(), 2);
            for ((command, gap, offset), name) in
                report.commands.iter().zip(["Go to first", "Go to last"])
            {
                assert_eq!(command.text, name);
                near(command.height, 32.);
                near(*gap, 8.);
                near(*offset, 0.);
            }
        }
    }
    pub fn then_i_see_slide(&mut self, section: Section, first: u8) {
        let example = self
            .visit
            .take()
            .map_or_else(|| self.gallery.example(section), |visit| visit.example);
        assert_eq!(example.section, section);
        assert!(
            example.focus_unchanged,
            "Reading {section:?} moved keyboard focus"
        );
        let (height, padding) = match self.current {
            "XSmall" => (20., 4.),
            "Small" => (24., 8.),
            "Medium" => (32., 10.),
            "Large" => (32., 12.),
            _ => panic!("Unknown example size"),
        };
        near(example.centered_by, 0.);
        near(example.width, if section == Vertical { 256. } else { 384. });
        near(
            example.height,
            match section {
                Vertical => 192.,
                Multiple => 125.333,
                _ => 384.,
            },
        );
        Self::check_cards(section, first, &example.cards);
        Self::check_commands(&example, first, height, padding);
        Self::check_choices(&example, first, height);
    }
    pub fn given_i_see_slide(&mut self, section: Section, first: u8) {
        self.given_carousel_is_open();
        self.then_i_see_slide(section, first);
    }
    fn navigate(&mut self, s: Section, action: Navigation) {
        self.visit = Some(self.gallery.navigate(s, action));
    }
    fn effect(&self) -> &Effect {
        &self.visit.as_ref().expect("Carousel result").effect
    }
    pub fn when_i_press(&mut self, s: Section, key: Navigation) {
        self.navigate(s, key);
    }
    pub fn when_i_choose(&mut self, s: Section, choice: Navigation) {
        self.navigate(s, choice);
    }
    pub fn then_the_move_is_rejected(&self) {
        assert!(matches!(
            self.effect(),
            Effect::Attempt {
                keyboard_accepted: false
            }
        ));
    }
    pub fn when_i_return_with_left(&mut self) {
        self.navigate(Basic, Navigation::NextThenLeft);
    }
    pub fn then_the_pointer_had_selected_two(&self) {
        let Effect::PointerSelection(cards) = self.effect() else {
            panic!("Missing intermediate selection")
        };
        Self::check_cards(Basic, 2, cards);
    }
    pub fn when_i_activate_next_with_space(&mut self) {
        self.navigate(Basic, Navigation::NextWithSpace);
    }
    pub fn then_next_keeps_focus(&self) {
        assert!(matches!(self.effect(), Effect::FocusRetained(true)));
    }
    pub fn when_i_hover_over_forward(&mut self) {
        self.navigate(Custom, Navigation::InspectForward);
    }
    pub fn then_forward_keeps_its_label_and_tip(&self) {
        let Effect::Hint {
            tip,
            label,
            shown_early,
            above_and_centered,
        } = self.effect()
        else {
            panic!("Missing tooltip")
        };
        assert_eq!(tip, "Next project");
        assert_eq!(label, "Forward");
        assert!(
            !shown_early,
            "Tooltip appeared before the 500 ms show delay"
        );
        assert!(
            above_and_centered,
            "Tooltip must sit above and centered on Forward"
        );
    }
    pub fn when_i_release_a_drag(&mut self, s: Section, drag: Navigation) {
        self.navigate(s, drag);
    }
    pub fn then_the_slide_tracks_my_drag(&self, expected: Navigation) {
        let Effect::Travel {
            direction,
            distance,
        } = self.effect()
        else {
            panic!("Missing drag")
        };
        let (heading, percent) = match expected {
            Navigation::DragLeft(p) => (TravelDirection::Left, p),
            Navigation::DragRight(p) => (TravelDirection::Right, p),
            _ => panic!("Expected a drag direction"),
        };
        assert_eq!(*direction, heading);
        near(*distance, 384. * f32::from(percent) / 100.);
    }
    pub fn when_i_drag_diagonally(&mut self) {
        self.navigate(Basic, Navigation::DiagonalDrag);
    }
    pub fn when_i_scroll_twice(&mut self) {
        self.navigate(Multiple, Navigation::WheelPair);
    }
    pub fn when_i_wheel(&mut self, s: Section, action: Navigation) {
        self.navigate(s, action);
    }
    pub fn then_the_wheel_was_consumed(&self, expected: bool) {
        let Effect::Wheel { default_prevented } = self.effect() else {
            panic!("Missing wheel effect")
        };
        assert_eq!(
            *default_prevented, expected,
            "Expected wheel consumed={expected}, got {default_prevented}"
        );
    }
    pub fn when_i_cancel_the_swipe(&mut self) {
        self.navigate(Basic, Navigation::CancelSwipe);
    }
    pub fn then_the_swipe_was_active_without_page_travel(&self) {
        let Effect::Cancellation {
            progress,
            page_movement,
        } = self.effect()
        else {
            panic!("Missing cancellation")
        };
        assert_eq!(progress.len(), 2);
        assert!(progress.iter().all(|d| *d > 192.));
        near(*page_movement, 0.);
    }
    pub fn when_i_scroll_vertically(&mut self) {
        self.navigate(Vertical, Navigation::SwipeDown);
    }
    pub fn then_the_page_moves_down(&self) {
        let Effect::PageMovement(movement) = self.effect() else {
            panic!("Missing page movement")
        };
        assert!(movement.last().is_some_and(|d| *d > 0.));
    }
    pub fn then_the_page_stays_still(&self) {
        let Effect::PageMovement(movement) = self.effect() else {
            panic!("Missing page movement")
        };
        assert_eq!(movement.len(), 3);
        for distance in movement {
            near(*distance, 0.);
        }
    }
    fn check_menu(menu: &SizeMenu, current: &str) {
        assert_eq!(menu.current, format!("Size: {current}"));
        assert_eq!(menu.options.len(), 4);
        for (option, size) in menu
            .options
            .iter()
            .zip(["XSmall", "Small", "Medium", "Large"])
        {
            assert_eq!(option.name, size);
            assert_eq!(option.selected, Some(size == current));
            assert_eq!(option.mark.as_deref(), (size == current).then_some("✓"));
            assert!(option.gap.is_none_or(|gap| gap >= 0.));
        }
    }
    pub fn when_i_choose_size(&mut self, size: &'static str) {
        self.size = Some(self.gallery.choose_size(size));
    }
    pub fn then_size_is(&mut self, size: &'static str) {
        let selection = self.size.as_ref().expect("Changed size");
        assert_eq!(selection.caption, format!("Size: {size}"));
        assert!(!selection.menu_visible);
        self.current = size;
    }
    fn switch_size(&mut self, size: &'static str) {
        Self::check_menu(&self.gallery.size_options(), self.current);
        self.when_i_choose_size(size);
        self.then_size_is(size);
    }
    pub fn given_i_choose_large_from_medium(&mut self) {
        assert_eq!(self.current, "Medium");
        self.switch_size("Large");
    }
    pub fn when_i_reopen_size(&mut self) {
        self.menu = Some(self.gallery.size_options());
        self.size = Some(self.gallery.leave_size_options());
    }
    pub fn then_large_padding_is_visible(&mut self) {
        Self::check_menu(self.menu.as_ref().expect("Reopened Size"), "Large");
        self.then_size_is("Large");
        self.then_i_see_slide(Custom, 2);
    }
    pub fn given_different_positions_and_size(&mut self, current: &'static str) {
        use Navigation::{Down, Last, Next, Page, Previous};
        self.given_carousel_is_open();
        for (s, choice, first) in [
            (Basic, Page(2), 2),
            (Custom, Next, 2),
            (Multiple, Next, 2),
            (Vertical, Down, 2),
            (Looping, Previous, 4),
            (Controlled, Last, 3),
        ] {
            self.navigate(s, choice);
            self.then_i_see_slide(s, first);
        }
        if current != "Medium" {
            self.switch_size(current);
        }
        Self::check_menu(&self.gallery.size_options(), current);
    }
    pub fn then_positions_survive_the_size_change(&mut self) {
        for (s, first) in SECTIONS.into_iter().zip([2, 2, 2, 2, 4, 3]) {
            self.then_i_see_slide(s, first);
        }
    }
}
