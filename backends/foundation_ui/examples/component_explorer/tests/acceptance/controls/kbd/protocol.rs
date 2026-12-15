//! Capture shortcut evidence for each keyboard layout.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Hint {
    Plus,
    Minus,
    Escape,
    ShiftP,
    ControlT,
    Backspace,
    Slash,
    Enter,
    OutlinedShiftP,
    OutlinedControlT,
    OutlinedEnter,
    Abbreviation,
    Range,
    Arrows,
    Choice,
}

pub(crate) struct Keycap {
    pub(crate) text: String,
    pub(crate) outlined: Option<bool>,
    pub(crate) readable: bool,
}

pub(crate) enum Keyboard {
    Apple,
    Other,
}

pub(crate) struct Shortcuts {
    pub(crate) keyboard: Keyboard,
    pub(crate) caps: BTreeMap<Hint, Keycap>,
}

pub(crate) trait ShortcutReader {
    async fn gallery_title(&mut self) -> String;
    async fn open_shortcuts(&mut self, hints: &[Hint]) -> Shortcuts;
    async fn find_preview(&mut self, title: &str, hints: &[Hint]) -> Shortcuts;
}
