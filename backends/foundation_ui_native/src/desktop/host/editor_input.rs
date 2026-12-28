//! Keep a named editor selection and edit history across accepted updates.

use std::ops::Range;

use foundation_ui::{
    components::messages::EDITOR_CLASS, shared::phone_mask::SELECTABLE_INPUT_CLASS,
};
use gpui::{App, ClipboardItem, KeyDownEvent};

use super::{comparison::Search, DesktopNode};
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
    pub(super) find: Option<Search>,
    typing: bool,
}

pub(super) fn accepts_selection(node: &DesktopNode) -> bool {
    node.is_text_field()
        && (has_class(node, EDITOR_CLASS) || has_class(node, SELECTABLE_INPUT_CLASS))
}

pub(super) fn contains_editor(node: &DesktopNode, name: &str) -> bool {
    if node
        .classes()
        .split_ascii_whitespace()
        .any(|class| class.strip_prefix("editor-retain-") == Some(name))
        || (node.name() == Some(name) && accepts_selection(node))
    {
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

    pub(super) fn caret(&self, text: &str) -> Option<usize> {
        (self.text == text).then_some(self.selection.caret)
    }

    pub(super) fn point(&mut self, current: &str, index: usize, extend: bool) {
        self.sync(current);
        self.typing = false;
        if current.is_char_boundary(index) {
            if extend {
                self.selection.caret = index;
            } else {
                self.selection = Selection::at(index);
            }
        }
    }

    pub(super) fn select_word(&mut self, current: &str, at: usize) {
        self.point(current, at, false);
        let separator = |ch: char| !ch.is_alphanumeric() && ch != '_';
        self.selection.anchor = current[..at]
            .rmatch_indices(separator)
            .next()
            .map_or(0, |(index, ch)| index + ch.len());
        self.selection.caret = current[at..]
            .find(separator)
            .map_or(current.len(), |len| at + len);
    }

    pub(super) fn find_action(&mut self, action: &str) {
        let Some(find) = self.find.as_mut() else {
            return;
        };
        match action {
            "Close Find" => {
                self.find = None;
                return;
            }
            "Previous match" | "Next match" => find.step(action == "Previous match"),
            _ => {
                if action == "Match case" {
                    find.sensitive = !find.sensitive;
                } else if action == "Whole word" {
                    find.words = !find.words;
                }
                find.refresh(&self.text);
            }
        }
        self.selection = find.matches.get(find.active).map_or_else(
            || Selection::at(self.selection.caret),
            |range| Selection {
                anchor: range.start,
                caret: range.end,
            },
        );
    }

    pub(super) fn lock(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.typing = false;
    }

    pub(super) fn accept_completion(&mut self, current: &str) {
        self.typing = false;
        if self.text != current {
            self.replace(0..self.text.len(), current);
        }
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

    fn search_key(
        &mut self,
        current: &str,
        source: bool,
        event: &KeyDownEvent,
        cx: &mut App,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if source && modifiers.secondary(cx) && key == "f" {
            let mut find = Search::default();
            if let Some(range) = self.visible_selection(current) {
                current[range].clone_into(&mut find.query);
                find.selected = true;
            }
            self.find = Some(find);
            self.find_action("Refresh");
            return true;
        }
        if let Some(find) = self.find.as_mut() {
            match key {
                "escape" => self.find_action("Close Find"),
                "enter" => self.find_action(if modifiers.shift {
                    "Previous match"
                } else {
                    "Next match"
                }),
                "a" if modifiers.secondary(cx) => find.selected = true,
                "c" if modifiers.secondary(cx) => {
                    if find.selected {
                        cx.write_to_clipboard(ClipboardItem::new_string(find.query.clone()));
                    }
                }
                _ => {
                    let input = match key {
                        "backspace" => Some(String::new()),
                        "space" => Some(" ".to_owned()),
                        "v" if modifiers.secondary(cx) => {
                            cx.read_from_clipboard().and_then(|item| item.text())
                        }
                        _ if !modifiers.secondary(cx) => event
                            .keystroke
                            .key_char
                            .clone()
                            .or_else(|| (key.chars().count() == 1).then(|| key.to_owned())),
                        _ => None,
                    };
                    if let Some(input) = input {
                        if find.selected {
                            find.query.clear();
                            find.selected = false;
                        } else if key == "backspace" {
                            find.query.pop();
                        }
                        find.query.push_str(&input);
                        self.find_action("Refresh");
                    }
                }
            }
            return true;
        }
        false
    }

    fn insert_input(&mut self, classes: &str, text: &str) -> bool {
        let range = self.selection.bounds();
        if classes
            .split_ascii_whitespace()
            .any(|class| class == "input-uppercase-ascii")
        {
            self.replace(range, &text.to_ascii_uppercase())
        } else {
            self.replace(range, text)
        }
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
        let fresh = self.text != current;
        self.sync(current);
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let source = classes
            .split_ascii_whitespace()
            .any(|class| class == "editor-code-surface");
        if source
            && fresh
            && classes
                .split_ascii_whitespace()
                .any(|class| class == foundation_ui::components::editor::CODE_EDITOR_CLASS)
        {
            self.selection = Selection::at(0);
        }
        if self.search_key(current, source, event, cx) {
            return KeyResult::Handled;
        }
        let typing = source && !modifiers.secondary(cx) && key.chars().count() == 1;
        if !typing {
            self.typing = false;
        }
        let changed = if modifiers.secondary(cx) && !modifiers.alt {
            match key {
                "a" if !modifiers.shift => {
                    self.selection = Selection {
                        anchor: 0,
                        caret: self.text.len(),
                    };
                    false
                }
                "z" => self.apply_history(modifiers.shift, source),
                "y" if !modifiers.shift => self.apply_history(true, source),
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
                    paste.is_some_and(|text| self.insert_input(classes, &text))
                }
                _ => return KeyResult::Unhandled,
            }
        } else if modifiers.platform || modifiers.control {
            return KeyResult::Unhandled;
        } else {
            match key {
                "up" | "down" if source => {
                    self.move_vertical(key == "up", modifiers.shift);
                    false
                }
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
                "tab" if source => self.indent(current, modifiers.shift),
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
                    self.insert_input(classes, text)
                }
            }
        };

        self.typing = typing && changed;
        if changed {
            KeyResult::Changed(self.text.clone())
        } else {
            KeyResult::Handled
        }
    }

    pub(super) fn indent(&mut self, current: &str, backwards: bool) -> bool {
        self.sync(current);
        self.typing = false;
        if !backwards {
            return self.replace(self.selection.bounds(), "    ");
        }
        let caret = self.selection.bounds().start;
        let count = self.text[..caret]
            .chars()
            .rev()
            .take(4)
            .take_while(|ch| *ch == ' ')
            .count();
        count != 0 && self.replace(caret - count..caret, "")
    }

    pub(super) fn text(&self) -> String {
        self.text.clone()
    }

    fn replace(&mut self, selected: Range<usize>, inserted: &str) -> bool {
        if self.text[selected.clone()] == *inserted {
            return false;
        }
        let after = Selection::at(selected.start + inserted.len());
        if let Some(previous) = self.undo.last_mut().filter(|previous| {
            self.typing && selected.is_empty() && previous.after.caret == selected.start
        }) {
            previous.inserted.push_str(inserted);
            previous.after = after;
        } else {
            self.undo.push(Edit {
                start: selected.start,
                removed: self.text[selected.clone()].to_owned(),
                inserted: inserted.to_owned(),
                before: self.selection,
                after,
            });
        }
        self.text.replace_range(selected, inserted);
        self.selection = after;
        self.redo.clear();
        true
    }

    fn apply_history(&mut self, forward: bool, collapse: bool) -> bool {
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
            (
                &edit.inserted,
                &edit.removed,
                if collapse {
                    Selection::at(edit.before.bounds().start)
                } else {
                    edit.before
                },
            )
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

    fn move_vertical(&mut self, up: bool, extend: bool) {
        let caret = self.selection.caret;
        let start = self.text[..caret].rfind('\n').map_or(0, |pos| pos + 1);
        let column = self.text[start..caret].chars().count();
        let target = if up {
            let Some(end) = start.checked_sub(1) else {
                return;
            };
            self.text[..end].rfind('\n').map_or(0, |pos| pos + 1)
        } else {
            let Some(end) = self.text[caret..].find('\n') else {
                return;
            };
            caret + end + 1
        };
        let line = self.text[target..].split('\n').next().unwrap_or_default();
        let offset = line
            .char_indices()
            .nth(column)
            .map_or(line.len(), |(at, _)| at);
        if extend {
            self.selection.caret = target + offset;
        } else {
            self.selection = Selection::at(target + offset);
        }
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
