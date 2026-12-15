//! Keep a named editor selection and edit history across accepted updates.

use std::ops::Range;

use foundation_ui::{
    components::messages::EDITOR_CLASS, shared::phone_mask::SELECTABLE_INPUT_CLASS,
};
use gpui::{App, ClipboardItem, KeyDownEvent};

use super::DesktopNode;
use crate::desktop::keyboard::has_class;

#[derive(Clone, Copy, Default)]
struct Selection {
    anchor: usize,
    caret: usize,
}

impl Selection {
    fn at(index: usize) -> Self {
        Self {
            anchor: index,
            caret: index,
        }
    }

    fn bounds(self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
}

struct Edit {
    start: usize,
    removed: String,
    inserted: String,
    before: Selection,
    after: Selection,
}

#[derive(Default)]
pub(super) struct Draft {
    text: String,
    selection: Selection,
    tokens: Vec<Range<usize>>,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

pub(super) fn accepts_selection(node: &DesktopNode) -> bool {
    node.is_text_field()
        && (has_class(node, EDITOR_CLASS) || has_class(node, SELECTABLE_INPUT_CLASS))
}

pub(super) fn contains_editor(node: &DesktopNode, name: &str) -> bool {
    if node.name() == Some(name) && accepts_selection(node) {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_editor(child, name))
}

pub(super) enum KeyResult {
    Unhandled,
    Handled,
    Changed(String),
}

impl Draft {
    pub(super) fn visible_selection(&self, text: &str) -> Option<Range<usize>> {
        let selected = self.selection.bounds();
        (self.text == text && !selected.is_empty()).then_some(selected)
    }

    fn sync(&mut self, current: &str) {
        if self.text != current {
            current.clone_into(&mut self.text);
            self.selection = Selection::at(current.len());
            self.undo.clear();
            self.redo.clear();
        }
    }

    pub(super) fn select_all(&mut self, current: &str) {
        self.sync(current);
        self.selection = Selection {
            anchor: 0,
            caret: current.len(),
        };
    }

    pub(super) fn key(
        &mut self,
        current: &str,
        classes: &str,
        event: &KeyDownEvent,
        cx: &mut App,
    ) -> KeyResult {
        self.tokens =
            foundation_ui::shared::input_format::atomic_ranges(classes, current).collect();
        self.sync(current);
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let changed = if modifiers.secondary(cx) && !modifiers.alt {
            match key {
                "a" if !modifiers.shift => {
                    self.selection = Selection {
                        anchor: 0,
                        caret: self.text.len(),
                    };
                    false
                }
                "z" => self.apply_history(modifiers.shift),
                "y" if !modifiers.shift => self.apply_history(true),
                "c" | "x" if !modifiers.shift => {
                    let selected = self.selection.bounds();
                    if selected.is_empty() {
                        return KeyResult::Handled;
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.text[selected.clone()].to_owned(),
                    ));
                    key == "x" && self.replace(selected, "")
                }
                "v" if !modifiers.shift => {
                    let paste = cx.read_from_clipboard().and_then(|item| item.text());
                    paste.is_some_and(|text| self.replace(self.selection.bounds(), &text))
                }
                _ => return KeyResult::Unhandled,
            }
        } else if modifiers.platform || modifiers.control {
            return KeyResult::Unhandled;
        } else {
            match key {
                "left" | "right" | "home" | "end" => {
                    self.move_caret(key, modifiers.shift);
                    false
                }
                "backspace" | "delete" => {
                    let mut selected = self.selection.bounds();
                    if selected.is_empty() {
                        if key == "backspace" {
                            selected.start = self.previous_character(selected.start);
                        } else {
                            selected.end = self.next_character(selected.end);
                        }
                    }
                    self.replace(selected, "")
                }
                "enter" => self.replace(self.selection.bounds(), "\n"),
                "space" => self.replace(self.selection.bounds(), " "),
                _ => {
                    let text = event
                        .keystroke
                        .key_char
                        .as_deref()
                        .filter(|text| !text.is_empty())
                        .or_else(|| (key.chars().count() == 1).then_some(key));
                    let Some(text) = text else {
                        return KeyResult::Unhandled;
                    };
                    self.replace(self.selection.bounds(), text)
                }
            }
        };

        if changed {
            KeyResult::Changed(self.text.clone())
        } else {
            KeyResult::Handled
        }
    }

    fn replace(&mut self, selected: Range<usize>, inserted: &str) -> bool {
        if self.text[selected.clone()] == *inserted {
            return false;
        }
        let after = Selection::at(selected.start + inserted.len());
        self.undo.push(Edit {
            start: selected.start,
            removed: self.text[selected.clone()].to_owned(),
            inserted: inserted.to_owned(),
            before: self.selection,
            after,
        });
        self.text.replace_range(selected, inserted);
        self.selection = after;
        self.redo.clear();
        true
    }

    fn apply_history(&mut self, forward: bool) -> bool {
        let (source, target) = if forward {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(edit) = source.pop() else {
            return false;
        };
        let (remove, insert, selection) = if forward {
            (&edit.removed, &edit.inserted, edit.after)
        } else {
            (&edit.inserted, &edit.removed, edit.before)
        };
        self.text
            .replace_range(edit.start..edit.start + remove.len(), insert);
        self.selection = selection;
        target.push(edit);
        true
    }

    fn previous_character(&self, from: usize) -> usize {
        if let Some(token) = self.tokens.iter().find(|token| token.end == from) {
            return token.start;
        }
        self.text[..from]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index)
    }

    fn next_character(&self, from: usize) -> usize {
        if let Some(token) = self.tokens.iter().find(|token| token.start == from) {
            return token.end;
        }
        self.text[from..]
            .chars()
            .next()
            .map_or(from, |c| from + c.len_utf8())
    }

    fn move_caret(&mut self, key: &str, extend: bool) {
        let selected = self.selection.bounds();
        let caret = self.selection.caret;
        let at = match key {
            "left" if !extend && !selected.is_empty() => selected.start,
            "right" if !extend && !selected.is_empty() => selected.end,
            "left" => self.previous_character(caret),
            "right" => self.next_character(caret),
            "home" => self.text[..caret].rfind('\n').map_or(0, |index| index + 1),
            "end" => self.text[caret..]
                .find('\n')
                .map_or(self.text.len(), |index| caret + index),
            _ => caret,
        };
        if extend {
            self.selection.caret = at;
        } else {
            self.selection = Selection::at(at);
        }
    }
}
