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
    pub(crate) area: Area,
}

pub(crate) enum Keyboard {
    Apple,
    Other,
}

pub(crate) struct Shortcuts {
    pub(crate) window: Area,
    pub(crate) keyboard: Keyboard,
    pub(crate) caps: BTreeMap<Hint, Keycap>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub(crate) enum Reading {
    Page,
    Headings,
    Defaults,
    Comparison,
}

pub(crate) struct Page {
    pub headings: Vec<(String, Area)>,
    pub hints: Shortcuts,
    pub unexpected: Vec<String>,
}

pub(crate) trait ShortcutReader {
    async fn read_page(&mut self, reading: Reading) -> Page;
    async fn gallery_title(&mut self) -> String;
    async fn open_shortcuts(&mut self, hints: &[Hint]) -> Shortcuts;
    async fn find_preview(&mut self, title: &str, hints: &[Hint]) -> Shortcuts;
}
