//! Check the shortcuts captured during one visit. The printed keys are the examples themselves.

use super::protocol::{Hint, Keyboard, Keycap, ShortcutReader, Shortcuts};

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

    fn cap(&self, hint: Hint) -> &Keycap {
        let page = self
            .observed
            .as_ref()
            .expect("Read the shortcut examples first");
        page.caps
            .get(&hint)
            .unwrap_or_else(|| panic!("Show the {hint:?} hint"))
    }

    fn check(&self, hint: Hint, expected: &str) {
        let cap = self.cap(hint);
        assert_eq!(cap.text, expected, "Read the complete {hint:?} hint");
        assert!(cap.readable, "Expose {expected} as a readable label");
    }

    pub(super) fn then_i_see_the_plus_shortcut(&self) {
        self.check(Hint::Plus, self.platform("⌘+", "ctrl-+"));
    }

    pub(super) fn then_i_see_the_minus_shortcut(&self) {
        self.check(Hint::Minus, self.platform("⌘-", "ctrl--"));
    }

    pub(super) fn then_i_see_escape_without_a_modifier(&self) {
        self.check(Hint::Escape, self.platform("⎋", "escape"));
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
