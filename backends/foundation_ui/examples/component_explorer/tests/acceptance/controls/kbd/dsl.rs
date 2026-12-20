//! Check the shortcuts captured during one visit. The printed keys are the examples themselves.

use super::protocol::{Area, Hint, Keyboard, Keycap, Page, Reading, ShortcutReader, Shortcuts};

pub(super) struct ShortcutDsl<'a, D> {
    reader: &'a mut D,
    observed: Option<Shortcuts>,
}

impl<'a, D: ShortcutReader> ShortcutDsl<'a, D> {
    pub(super) fn new(reader: &'a mut D) -> Self {
        Self {
            reader,
            observed: None,
        }
    }

    pub(super) async fn given_i_can_browse_the_component_gallery(&mut self) {
        assert_eq!(
            self.reader.gallery_title().await,
            "Components",
            "The component gallery is open"
        );
    }

    pub(super) async fn when_i_look_up_the_plus_shortcut(&mut self) {
        self.observed = Some(self.reader.open_shortcuts(&[Hint::Plus]).await);
    }

    pub(super) async fn when_i_look_up_the_minus_shortcut(&mut self) {
        self.observed = Some(self.reader.open_shortcuts(&[Hint::Minus]).await);
    }

    pub(super) async fn when_i_look_up_escape(&mut self) {
        self.observed = Some(self.reader.open_shortcuts(&[Hint::Escape]).await);
    }

    pub(super) async fn when_i_look_up_the_letter_shortcuts(&mut self) {
        self.observed = Some(
            self.reader
                .open_shortcuts(&[Hint::ShiftP, Hint::ControlT])
                .await,
        );
    }

    pub(super) async fn when_i_look_up_single_keys(&mut self) {
        self.observed = Some(
            self.reader
                .open_shortcuts(&[Hint::Backspace, Hint::Slash, Hint::Enter])
                .await,
        );
    }

    pub(super) async fn when_i_look_up_the_outlined_shortcuts(&mut self) {
        self.observed = Some(
            self.reader
                .open_shortcuts(&[
                    Hint::ShiftP,
                    Hint::ControlT,
                    Hint::Enter,
                    Hint::OutlinedShiftP,
                    Hint::OutlinedControlT,
                    Hint::OutlinedEnter,
                ])
                .await,
        );
    }

    pub(super) async fn when_i_look_up_the_literal_labels(&mut self) {
        self.observed = Some(
            self.reader
                .open_shortcuts(&[Hint::Abbreviation, Hint::Range, Hint::Arrows])
                .await,
        );
    }

    pub(super) async fn when_i_look_up_the_outlined_choice(&mut self) {
        self.observed = Some(self.reader.open_shortcuts(&[Hint::Choice]).await);
    }

    pub(super) async fn when_i_find_the_shortcut_preview(&mut self) {
        self.observed = Some(
            self.reader
                .find_preview("Kbd", &[Hint::Plus, Hint::Minus, Hint::Escape])
                .await,
        );
    }

    pub(super) async fn when_i_open_kbd(&mut self, reading: Reading) -> Vec<(String, Area)> {
        let Page {
            headings,
            hints,
            unexpected,
        } = self.reader.read_page(reading).await;
        assert!(
            unexpected.is_empty(),
            "Unexpected Kbd controls, icons or text: {unexpected:?}"
        );
        self.observed = Some(hints);
        headings
    }

    pub(super) fn then_i_read_the_headings(&self, headings: &[(String, Area)]) {
        assert!(
            self.observed.is_some(),
            "Open the Kbd panel before checking headings"
        );
        assert_eq!(
            headings
                .iter()
                .map(|(text, _)| text.as_str())
                .collect::<Vec<_>>(),
            [
                "Kbd",
                "A tag style to display keyboard shortcuts",
                "Default",
                "Displays single keys and multi-key shortcuts.",
                "Outlined",
                "An outlined treatment adds emphasis on dense surfaces.",
                "Label",
                "Shows text that is not a single keystroke, such as a range or a choice of keys.",
            ]
        );
        for pair in headings.windows(2) {
            let above = pair[0].1;
            let below = pair[1].1;
            assert!(
                (above.x - below.x).abs() <= 2.,
                "Left-align the copy: {pair:?}"
            );
            assert!(
                above.y + above.height <= below.y + 1.,
                "Stack headings and descriptions in order: {pair:?}"
            );
        }
    }

    pub(super) fn then_i_read_default(&self) -> Area {
        use Hint::*;
        self.then_i_see_both_modifiers_for_each_letter();
        self.then_i_see_the_minus_shortcut();
        self.then_i_see_the_plus_shortcut();
        self.then_i_see_escape_without_a_modifier();
        self.then_i_see_backspace_slash_and_enter_separately();
        self.group(&[
            ShiftP, ControlT, Minus, Plus, Escape, Backspace, Slash, Enter,
        ])
    }

    pub(super) fn then_i_compare_outlined_and_label(&self) -> [Area; 2] {
        use Hint::*;
        self.check(OutlinedShiftP, self.platform("⇧⌘P", "Shift+Win+P"));
        self.check(OutlinedControlT, self.platform("⌃⌘T", "Ctrl+Win+T"));
        self.check(OutlinedEnter, self.platform("⏎", "Enter"));
        self.then_i_see_the_abbreviation_range_and_arrows();
        self.then_the_outlined_choice_reads_enter_or_tab();
        let chords = self.group(&[OutlinedShiftP, OutlinedControlT, OutlinedEnter]);
        let labels = self.group(&[Abbreviation, Range, Arrows, Choice]);
        assert!(
            chords.y + chords.height <= labels.y,
            "Outlined precedes Label"
        );
        [chords, labels]
    }

    pub(super) fn then_each_group_is_under_its_description(&self, headings: &[(String, Area)]) {
        let defaults = self.then_i_read_default();
        let [outlined, labels] = self.then_i_compare_outlined_and_label();
        if cfg!(target_os = "macos") && (self.window().width - 1141.).abs() <= 1. {
            for (group, width, height) in [
                (defaults, 267., 16.),
                (outlined, 120., 18.),
                (labels, 191., 18.),
            ] {
                assert!(
                    (group.width - width).abs() <= 3. && (group.height - height).abs() <= 1.,
                    "Keep the reference group on one row: {group:?}"
                );
            }
            assert!((outlined.y - defaults.y - 149.).abs() <= 2.);
            assert!((labels.y - outlined.y - 151.).abs() <= 2.);
            assert!(
                (defaults.x - headings[2].1.x - 293.).abs() <= 2.,
                "Center Default in the reference frame"
            );
        }
        for (index, group) in [defaults, outlined, labels].into_iter().enumerate() {
            let description = 3 + 2 * index;
            let above = headings[description].1;
            assert!(
                above.y + above.height <= group.y,
                "Hints follow their description"
            );
            if let Some((_, below)) = headings.get(description + 1) {
                assert!(
                    group.y + group.height <= below.y,
                    "Hints end before the next section"
                );
            }
            let center = |a: Area| a.x + a.width / 2.;
            assert!(
                (center(group) - center(defaults)).abs() <= 2.,
                "Center the three groups"
            );
        }
    }

    fn group(&self, order: &[Hint]) -> Area {
        let first = self.cap(order[0]).area;
        let mut previous = first;
        let mut left = first.x;
        let mut right = first.x + first.width;
        let mut bottom = first.y + first.height;
        for (index, &hint) in order.iter().enumerate() {
            let cap = self.cap(hint);
            let outlined = matches!(
                hint,
                Hint::OutlinedShiftP | Hint::OutlinedControlT | Hint::OutlinedEnter | Hint::Choice
            );
            assert_eq!(cap.outlined, Some(outlined), "Check the edge of {hint:?}");
            let a = cap.area;
            // The Mac reference uses logical pixels at the default text scale.
            if cfg!(target_os = "macos") {
                let width = match hint {
                    Hint::ShiftP => 39.,
                    Hint::ControlT => 38.,
                    Hint::Minus => 25.,
                    Hint::Plus | Hint::Arrows => 27.,
                    Hint::Escape | Hint::Slash => 20.,
                    Hint::Backspace | Hint::Enter => 21.,
                    Hint::OutlinedShiftP => 41.,
                    Hint::OutlinedControlT | Hint::Range => 40.,
                    Hint::OutlinedEnter => 23.,
                    Hint::Abbreviation => 29.,
                    Hint::Choice => 71.,
                };
                let height = if outlined { 18. } else { 16. };
                assert!(
                    (a.width - width).abs() <= 2. && (a.height - height).abs() <= 1.,
                    "Match the Kit size of {hint:?}: {a:?}"
                );
            }
            if index > 0 {
                if (a.y - previous.y).abs() <= 2. {
                    assert!(
                        if cfg!(target_os = "macos") {
                            (a.x - previous.x - previous.width - 8.).abs() <= 1.
                        } else {
                            a.x > previous.x + previous.width
                        },
                        "Separate {hint:?} from the previous hint"
                    );
                } else {
                    assert!(a.y > bottom, "Wrap {hint:?} below the previous row");
                }
            }
            left = left.min(a.x);
            right = right.max(a.x + a.width);
            bottom = bottom.max(a.y + a.height);
            previous = a;
        }
        Area {
            x: left,
            y: first.y,
            width: right - left,
            height: bottom - first.y,
        }
    }

    fn cap(&self, hint: Hint) -> &Keycap {
        let page = self
            .observed
            .as_ref()
            .expect("Read the shortcut examples first");
        page.caps
            .get(&hint)
            .unwrap_or_else(|| panic!("Show the {hint:?} hint"))
    }

    fn window(&self) -> Area {
        self.observed.as_ref().expect("Read the hints first").window
    }

    fn check(&self, hint: Hint, expected: &str) {
        let window = self.window();
        let a = self.cap(hint).area;
        assert!(
            a.x >= window.x
                && a.y >= window.y
                && a.x + a.width <= window.x + window.width
                && a.y + a.height <= window.y + window.height,
            "Keep the whole {hint:?} hint {a:?} inside {window:?}"
        );
        let cap = self.cap(hint);
        assert_eq!(cap.text, expected, "Read the complete {hint:?} hint");
        assert!(
            cap.area.width > 0. && cap.area.height > 0.,
            "Expose {expected} as a readable label"
        );
    }

    fn check_sign(&self, hint: Hint, sign: &str, mac_width: f64) {
        let cap = self.cap(hint);
        let prefix = self.platform("⌘", "Win+");
        assert_eq!(
            cap.text.strip_prefix(prefix),
            Some(sign),
            "Read {sign} separately after {prefix}"
        );
        if cfg!(target_os = "macos") {
            assert!(
                (cap.area.width - mac_width).abs() <= 2. && (cap.area.height - 16.).abs() <= 1.,
                "Allow space for both {prefix} and {sign}: {:?}",
                cap.area
            );
        }
    }

    pub(super) fn then_i_see_the_plus_shortcut(&self) {
        self.check(Hint::Plus, self.platform("⌘+", "Win++"));
        self.check_sign(Hint::Plus, "+", 27.);
    }

    pub(super) fn then_i_see_the_minus_shortcut(&self) {
        self.check(Hint::Minus, self.platform("⌘-", "Win+-"));
        self.check_sign(Hint::Minus, "-", 25.);
    }

    pub(super) fn then_i_see_escape_without_a_modifier(&self) {
        self.check(Hint::Escape, self.platform("⎋", "Esc"));
    }

    pub(super) fn then_i_see_both_modifiers_for_each_letter(&self) {
        self.check(Hint::ShiftP, self.platform("⇧⌘P", "Shift+Win+P"));
        self.check(Hint::ControlT, self.platform("⌃⌘T", "Ctrl+Win+T"));
    }

    pub(super) fn then_i_see_backspace_slash_and_enter_separately(&self) {
        self.check(Hint::Backspace, self.platform("⌫", "Backspace"));
        self.check(Hint::Slash, "/");
        self.check(Hint::Enter, self.platform("⏎", "Enter"));
    }

    pub(super) fn then_the_outlined_shortcuts_match_the_defaults(&self) {
        for (plain, outlined) in [
            (Hint::ShiftP, Hint::OutlinedShiftP),
            (Hint::ControlT, Hint::OutlinedControlT),
            (Hint::Enter, Hint::OutlinedEnter),
        ] {
            let original = self.cap(plain);
            self.check(outlined, &original.text);
            assert_eq!(original.outlined, Some(false), "Keep {plain:?} plain");
            assert_eq!(
                self.cap(outlined).outlined,
                Some(true),
                "Draw a border around {outlined:?}"
            );
        }
    }

    pub(super) fn then_i_see_the_abbreviation_range_and_arrows(&self) {
        self.check(Hint::Abbreviation, "Esc");
        self.check(Hint::Range, "⌘1–9");
        self.check(Hint::Arrows, "↑↓");
    }

    pub(super) fn then_the_outlined_choice_reads_enter_or_tab(&self) {
        self.check(Hint::Choice, "Enter / Tab");
        assert_eq!(
            self.cap(Hint::Choice).outlined,
            Some(true),
            "Outline the choice"
        );
    }
    fn platform(&self, apple: &'static str, other: &'static str) -> &'static str {
        match self
            .observed
            .as_ref()
            .expect("Read the shortcuts first")
            .keyboard
        {
            Keyboard::Apple => apple,
            Keyboard::Other => other,
        }
    }
}
