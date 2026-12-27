//! Keep selection, search, folding and horizontal movement local to each source pane.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    rc::Rc,
};

use foundation_ui::components::{
    editor::{CODE_LINE_CLASS, Fold, rust_folds},
    editor_diff::PAIRED_SCROLLBARS_CLASS,
};
use gpui::{
    AnyElement, ClipboardItem, Context, Div, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Role,
    ScrollEvent, ScrollHandle, Stateful, StatefulInteractiveElement, Styled, StyledText,
    TextLayout, canvas, div, px,
};

use super::{ButtonFocusKey, DesktopNode, Surface, editor_input::Draft, viewport::ScrollKey};
use crate::desktop::keyboard::has_class;

#[derive(Default)]
pub(super) struct Documents {
    panes: BTreeMap<(String, usize), Rc<RefCell<Pane>>>,
    slots: BTreeMap<u32, Slot>,
}

#[derive(Clone)]
pub(super) struct Slot {
    pane: Rc<RefCell<Pane>>,
    part: Part,
}

#[derive(Clone, Copy)]
enum Part {
    Code(usize),
    Fold(usize),
    Gutter(usize),
    Header,
    Cell(usize),
}

#[derive(Default)]
struct Pane {
    text: String,
    starts: Vec<usize>,
    code_ids: BTreeMap<usize, u32>,
    draft: Draft,
    dragging: bool,
    offset: Pixels,
    width: Rc<Cell<Pixels>>,
    folds: Vec<Fold>,
    hidden: BTreeSet<usize>,
    comments: BTreeSet<usize>,
    find: Option<Search>,
    viewport: Option<ScrollKey>,
}

fn pane_scroll(pane: &Pane, surface: &Surface) -> Option<ScrollHandle> {
    pane.viewport
        .as_ref()
        .and_then(|key| surface.scroll_handles.get(key))
        .cloned()
}

impl Documents {
    pub(super) fn sync(&mut self, root: &DesktopNode) {
        let mut old = std::mem::take(&mut self.panes);
        self.slots.clear();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if !has_class(node, "editor-diff-frame") {
                pending.extend(node.children());
                continue;
            }
            let [headers, rows] = node.children() else {
                continue;
            };
            if !has_class(rows, PAIRED_SCROLLBARS_CLASS) {
                continue;
            }
            for (side, header) in headers.children().iter().enumerate() {
                let key = (rows.name().unwrap_or_default().to_owned(), side);
                let pane = old.remove(&key).unwrap_or_default();
                let mut source = String::new();
                let mut starts = Vec::new();
                let mut code_ids = BTreeMap::new();
                let mut register = |id, part| {
                    self.slots.insert(
                        id,
                        Slot {
                            pane: pane.clone(),
                            part,
                        },
                    );
                };
                register(header.id(), Part::Header);
                for (line, row) in rows.children().iter().enumerate() {
                    let Some(cell) = row.children().get(side) else {
                        continue;
                    };
                    register(cell.id(), Part::Cell(line));
                    if line != 0 {
                        source.push('\n');
                    }
                    starts.push(source.len());
                    for child in cell.children() {
                        if has_class(child, CODE_LINE_CLASS) {
                            register(child.id(), Part::Code(line));
                            code_ids.insert(line, child.id());
                            source.push_str(child.text().unwrap_or_default());
                        } else if has_class(child, "editor-diff-gutter") {
                            register(child.id(), Part::Gutter(line));
                        } else if has_class(child, "editor-diff-marker")
                            && child.image_source().is_none()
                        {
                            register(child.id(), Part::Fold(line));
                        }
                    }
                }
                if has_class(header, "editor-diff-final-newline") {
                    source.push('\n');
                    starts.push(source.len());
                }
                if pane.borrow().text == source {
                    pane.borrow_mut().code_ids = code_ids;
                } else {
                    *pane.borrow_mut() = Pane {
                        folds: rust_folds(&source),
                        text: source,
                        starts,
                        code_ids,
                        ..Pane::default()
                    };
                }
                pane.borrow_mut().viewport = Some(ScrollKey::in_tree(root, rows));
                self.panes.insert(key, pane);
            }
        }
    }

    pub(super) fn slot(&self, id: u32) -> Option<&Slot> {
        self.slots.get(&id)
    }
}

/// Shared match state for editable and read-only source panes.
#[derive(Clone, Debug, Default)]
pub(super) struct Search {
    pub(super) query: String,
    pub(super) selected: bool,
    pub(super) sensitive: bool,
    pub(super) words: bool,
    pub(super) matches: Vec<Range<usize>>,
    pub(super) active: usize,
}

impl Search {
    pub(super) fn count(&self) -> (usize, usize) {
        let count = self.matches.len();
        (if count == 0 { 0 } else { self.active + 1 }, count)
    }

    pub(super) fn refresh(&mut self, text: &str) {
        self.matches.clear();
        self.active = 0;
        if self.query.is_empty() {
            return;
        }
        let mut source = text.to_owned();
        let mut query = self.query.clone();
        if !self.sensitive {
            source.make_ascii_lowercase();
            query.make_ascii_lowercase();
        }
        let word = |c: char| c.is_alphanumeric() || c == '_';
        for (start, found) in source.match_indices(&query) {
            let end = start + found.len();
            if !self.words
                || !(source[..start].chars().next_back().is_some_and(word)
                    || source[end..].chars().next().is_some_and(word))
            {
                self.matches.push(start..end);
            }
        }
    }

    pub(super) fn step(&mut self, backward: bool) {
        let n = self.matches.len();
        if n != 0 {
            self.active = (self.active + if backward { n - 1 } else { 1 }) % n;
        }
    }
}

impl Pane {
    fn line(&self, index: usize) -> usize {
        self.starts
            .partition_point(|&s| s <= index)
            .saturating_sub(1)
    }
    fn range(&self, line: usize) -> Range<usize> {
        self.starts[line]
            ..self
                .starts
                .get(line + 1)
                .map_or(self.text.len(), |end| end - 1)
    }
    fn point(&mut self, index: usize, extend: bool) {
        self.draft.point(&self.text, index, extend);
    }
    fn active_line(&self) -> Option<usize> {
        self.draft.caret(&self.text).map(|caret| self.line(caret))
    }
    fn select_click(&mut self, range: &Range<usize>, at: usize, click_count: usize, extend: bool) {
        if click_count >= 3 {
            self.point(range.start, false);
            self.point(range.end, true);
            self.dragging = false;
        } else if click_count == 2 {
            let line_text = &self.text[range.clone()];
            let word = super::code_editor::word_range(line_text, at.saturating_sub(range.start));
            self.point(range.start + word.start, false);
            self.point(range.start + word.end, true);
            self.dragging = false;
        } else {
            self.point(at, extend);
            self.dragging = true;
        }
    }
    fn folded(&self, line: usize) -> bool {
        self.folds.iter().any(|fold| {
            self.hidden.contains(&fold.first_line)
                && line > fold.first_line
                && line < fold.last_line
        })
    }

    fn reveal(&mut self, scroll: Option<&ScrollHandle>) {
        let Some(found) = self
            .find
            .as_ref()
            .and_then(|search| search.matches.get(search.active))
            .cloned()
        else {
            return;
        };
        let line = self.line(found.start);
        self.point(found.start, false);
        self.point(found.end, true);
        if let Some(scroll) = scroll {
            scroll.scroll_to_item(line);
        }
        let column = self.text[self.starts[line]..found.end].chars().count();
        #[expect(
            clippy::cast_precision_loss,
            reason = "The pixel offset uses the precision of the display coordinates"
        )]
        let column = column as f32;
        self.offset = (px(column * 8. + 12.) - self.width.get()).max(px(0.));
    }

    fn key(
        &mut self,
        event: &KeyDownEvent,
        scroll: Option<&ScrollHandle>,
        cx: &mut Context<Surface>,
    ) -> bool {
        let stroke = &event.keystroke;
        let key = stroke.key.as_str();
        let modifiers = stroke.modifiers;
        let command = modifiers.secondary(cx);
        if command && matches!(key, "f" | "h" | "r") {
            let mut find = Search::default();
            if let Some(range) = self.draft.visible_selection(&self.text) {
                self.text[range].clone_into(&mut find.query);
                find.selected = true;
            }
            find.refresh(&self.text);
            self.find = Some(find);
            return true;
        }
        if let Some(find) = self.find.as_mut() {
            match key {
                "escape" => {
                    self.find = None;
                    return true;
                }
                "enter" => {
                    find.step(modifiers.shift);
                    self.reveal(scroll);
                    return true;
                }
                "a" if command => {
                    find.selected = true;
                    return true;
                }
                _ => {}
            }
            let value = match key {
                "space" => Some(" "),
                "backspace" => None,
                _ if command => return false,
                _ => stroke
                    .key_char
                    .as_deref()
                    .or_else(|| (key.chars().count() == 1).then_some(key)),
            };
            if find.selected {
                find.query.clear();
                find.selected = false;
            }
            if key == "backspace" {
                find.query.pop();
            } else if let Some(value) = value {
                find.query.push_str(value);
            }
            find.refresh(&self.text);
            return true;
        }
        let caret = self.draft.caret(&self.text).unwrap_or_default();
        let line = self.line(caret);
        let range = self.range(line);
        let target = match key {
            "c" if command => {
                if let Some(range) = self.draft.visible_selection(&self.text) {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.text[range].to_owned()));
                }
                return true;
            }
            "a" if command => {
                self.draft.select_all(&self.text);
                return true;
            }
            "home" => range.start,
            "end" => range.end,
            "left" if command => range.start,
            "right" if command => range.end,
            "left" => self.text[..caret]
                .char_indices()
                .next_back()
                .map_or(0, |(i, _)| i),
            "right" => self.text[caret..]
                .chars()
                .next()
                .map_or(caret, |c| caret + c.len_utf8()),
            "up" | "down" => {
                let next = if key == "up" {
                    line.saturating_sub(1)
                } else {
                    (line + 1).min(self.starts.len() - 1)
                };
                let next = self.range(next);
                let col = self.text[range.start..caret].chars().count();
                self.text[next.clone()]
                    .char_indices()
                    .nth(col)
                    .map_or(next.end, |(i, _)| next.start + i)
            }
            "delete" | "backspace" | "x" | "v" => return true,
            _ => return false,
        };
        self.point(target, modifiers.shift);
        true
    }
}

impl Slot {
    fn decorate_fold(
        &self,
        view: Stateful<Div>,
        line: usize,
        folded: bool,
        active: bool,
        dark: bool,
        cx: &Context<Surface>,
    ) -> Stateful<Div> {
        let target = self.pane.clone();
        let color = gpui::rgb(if dark { 0x0096_9AA4 } else { 0x006C_7079 });
        let mut view = view
            .flex()
            .items_center()
            .justify_center()
            .role(Role::Button)
            .aria_label(format!(
                "{} line {}",
                if folded { "Expand" } else { "Fold" },
                line + 1
            ))
            .aria_expanded(!folded)
            .cursor_pointer()
            .child(super::code_editor::fold_chevron(folded, color))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |_, _: &MouseDownEvent, _, cx| {
                    let mut pane = target.borrow_mut();
                    if !pane.hidden.remove(&line) {
                        pane.hidden.insert(line);
                    }
                    cx.notify();
                    cx.stop_propagation();
                }),
            );
        if !folded && !active {
            // Show unfolded chevrons on hover or on the active line to match GPUI Kit.
            view = view.opacity(0.).hover(|style| style.opacity(1.));
        }
        view
    }

    fn decorate_cell(
        &self,
        view: Stateful<Div>,
        line: usize,
        pane: &Pane,
        is_active: bool,
        dark: bool,
        cx: &Context<Surface>,
    ) -> Stateful<Div> {
        let has_comment = pane.comments.contains(&line);
        let mut cell = view.relative().group("editor-diff-row");
        if pane.find.is_some() {
            cell = cell.top(px(28.));
        }
        if is_active {
            // Paint a faded active-line wash across the selected row in both themes.
            cell = cell.child(div().absolute().inset_0().bg(gpui::rgba(if dark {
                0xffff_ff14
            } else {
                0x0000_000b
            })));
        }
        let plus_target = self.pane.clone();
        let button_fill = gpui::rgb(if dark { 0x00fa_fafa } else { 0x0017_1717 });
        let glyph_ink = gpui::rgb(if dark { 0x0017_1717 } else { 0x00fa_fafa });
        let mut plus = div()
            .id(("editor-diff-add", line))
            .absolute()
            .left(px(2.))
            .top(px(2.))
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .bg(button_fill)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(format!("Add comment on line {}", line + 1))
            .child(plus_glyph(glyph_ink))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |surface, _: &MouseDownEvent, window, cx| {
                    let code_id = {
                        let mut pane = plus_target.borrow_mut();
                        let range = pane.range(line);
                        pane.point(range.start, false);
                        pane.point(range.end, true);
                        if !pane.comments.remove(&line) {
                            pane.comments.insert(line);
                        }
                        pane.code_ids.get(&line).copied()
                    };
                    if let Some(code_id) = code_id {
                        surface.focus_node(code_id, window, cx);
                    }
                    cx.notify();
                    cx.stop_propagation();
                }),
            );
        if !has_comment {
            plus = plus
                .opacity(0.)
                .group_hover("editor-diff-row", |style| style.opacity(1.));
        }
        cell.child(plus)
    }

    fn decorate_gutter(
        &self,
        view: Stateful<Div>,
        line: usize,
        is_active: bool,
        dark: bool,
        cx: &Context<Surface>,
    ) -> Stateful<Div> {
        let target = self.pane.clone();
        let mut gutter = view.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, window, cx| {
                let code_id = {
                    let mut pane = target.borrow_mut();
                    let range = pane.range(line);
                    if event.modifiers.shift {
                        pane.point(range.end, true);
                    } else {
                        pane.point(range.start, false);
                    }
                    pane.dragging = false;
                    pane.code_ids.get(&line).copied()
                };
                if let Some(code_id) = code_id {
                    surface.focus_node(code_id, window, cx);
                }
                cx.notify();
                cx.stop_propagation();
            }),
        );
        if is_active {
            gutter = gutter.text_color(gpui::rgb(if dark { 0x00ee_eeee } else { 0x0025_2525 }));
        }
        gutter
    }

    pub(super) fn decorate(
        &self,
        view: Stateful<Div>,
        surface: &Surface,
        dark: bool,
        cx: &Context<Surface>,
    ) -> Stateful<Div> {
        let pane = self.pane.borrow();
        let active_line = pane.active_line();
        match self.part {
            Part::Cell(line) if pane.folded(line) => view.invisible(),
            Part::Cell(line) => {
                self.decorate_cell(view, line, &pane, active_line == Some(line), dark, cx)
            }
            Part::Gutter(line) => {
                self.decorate_gutter(view, line, active_line == Some(line), dark, cx)
            }
            Part::Fold(line) if pane.folds.iter().any(|f| f.first_line == line) => self
                .decorate_fold(
                    view,
                    line,
                    pane.hidden.contains(&line),
                    active_line == Some(line),
                    dark,
                    cx,
                ),
            Part::Header if pane.find.is_some() => {
                let search = pane.find.as_ref().expect("Open search");
                let (_, count) = search.count();
                let mut bar = div()
                    .absolute()
                    .left_0()
                    .top(px(40.))
                    .w_full()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .bg(gpui::rgb(if dark { 0x0029_2932 } else { 0x00f4_f4f4 }))
                    .text_size(px(12.));
                bar = search.with_query(bar);
                for (name, label, active) in [
                    ("Aa", "Match case", search.sensitive),
                    ("W", "Whole word", search.words),
                    ("‹", "Previous match", false),
                    ("›", "Next match", false),
                    ("×", "Close Find", false),
                ] {
                    let target = self.pane.clone();
                    let scroll = pane_scroll(&pane, surface);
                    let mut button = div()
                        .id(label)
                        .role(Role::Button)
                        .aria_label(label)
                        .w(px(24.))
                        .text_center()
                        .child(name);
                    if active {
                        button = button.bg(gpui::rgba(0x5294_ea77));
                    }
                    if count == 0 && matches!(name, "‹" | "›") {
                        button = button.aria_disabled(true).opacity(0.4);
                    } else {
                        button = button.cursor_pointer().on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_, _: &MouseDownEvent, _, cx| {
                                let mut pane = target.borrow_mut();
                                if name == "×" {
                                    pane.find = None;
                                } else {
                                    let Pane { find, text, .. } = &mut *pane;
                                    if let Some(find) = find {
                                        match name {
                                            "Aa" => {
                                                find.sensitive = !find.sensitive;
                                                find.refresh(text);
                                            }
                                            "W" => {
                                                find.words = !find.words;
                                                find.refresh(text);
                                            }
                                            _ => find.step(name == "‹"),
                                        }
                                    }
                                    pane.reveal(scroll.as_ref());
                                }
                                cx.notify();
                                cx.stop_propagation();
                            }),
                        );
                    }
                    bar = bar.child(button);
                }
                view.relative().child(bar)
            }
            _ => view,
        }
    }

    pub(super) fn code(&self) -> bool {
        matches!(self.part, Part::Code(_))
    }

    pub(super) fn render(
        &self,
        view: Stateful<Div>,
        node: &DesktopNode,
        surface: &Surface,
        dark: bool,
        cx: &Context<Surface>,
    ) -> AnyElement {
        let Part::Code(line) = self.part else {
            unreachable!()
        };
        let pane = self.pane.borrow();
        let range = pane.range(line);
        let (source, styled) = pane.styled_line(&range, dark);
        let layout = styled.layout().clone();
        let press = layout.clone();
        let drag = layout.clone();
        let id = node.id();
        let view = if let Some(handle) = surface.button_focus.get(&ButtonFocusKey::from(node)) {
            view.track_focus(handle)
        } else {
            view
        };
        let width = pane.width.clone();
        let offset = pane.offset;
        let scroll = pane_scroll(&pane, surface);
        let target = self.pane.clone();
        let start = self.pane.clone();
        let movement = self.pane.clone();
        let release = self.pane.clone();
        let outside = self.pane.clone();
        let keyboard = self.pane.clone();
        let press_range = range.clone();
        view.role(Role::Label)
            .aria_label(source.to_owned())
            .aria_value(source.to_owned())
            .flex()
            .flex_row()
            .flex_1()
            .min_w_0()
            .relative()
            .overflow_hidden()
            .whitespace_nowrap()
            .cursor_text()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), _, _| width.set(bounds.size.width),
                )
                .absolute()
                .size_full(),
            )
            .child(div().flex_none().ml(-offset).child(styled))
            .on_scroll(cx.listener(move |_, event: &ScrollEvent, window, cx| {
                let delta = event.delta.pixel_delta(window.line_height());
                if delta.x.abs() <= delta.y.abs() {
                    return;
                }
                let mut pane = target.borrow_mut();
                let maximum = (layout.bounds().size.width + px(6.) - pane.width.get()).max(px(0.));
                pane.offset = (pane.offset - delta.x).clamp(px(0.), maximum);
                cx.notify();
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |surface, event: &MouseDownEvent, window, cx| {
                    let mut pane = start.borrow_mut();
                    let at = position(&pane.text, &press, press_range.clone(), event.position);
                    pane.select_click(&press_range, at, event.click_count, event.modifiers.shift);
                    surface.focus_node(id, window, cx);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |_, event: &MouseMoveEvent, _, cx| {
                let mut pane = movement.borrow_mut();
                if event.dragging() && pane.dragging {
                    let at = position(&pane.text, &drag, range.clone(), event.position);
                    pane.point(at, true);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |_, _: &MouseUpEvent, _, _| release.borrow_mut().dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(move |_, _: &MouseUpEvent, _, _| outside.borrow_mut().dragging = false),
            )
            .on_key_down(cx.listener(move |_, event: &KeyDownEvent, _, cx| {
                if keyboard.borrow_mut().key(event, scroll.as_ref(), cx) {
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .into_any_element()
    }
}

impl Search {
    pub(super) fn with_query(&self, bar: Div) -> Div {
        let (current, count) = self.count();
        bar.child(
            div()
                .id("search-query")
                .role(Role::SearchInput)
                .aria_label("Find")
                .aria_value(self.query.clone())
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(if self.query.is_empty() {
                    "Find".to_owned()
                } else {
                    self.query.clone()
                }),
        )
        .child(
            div()
                .id("match-count")
                .role(Role::Label)
                .aria_label(format!("{current}/{count}"))
                .child(format!("{current}/{count}")),
        )
    }
}

impl Pane {
    fn styled_line(&self, range: &Range<usize>, dark: bool) -> (&str, StyledText) {
        let source = &self.text[range.clone()];
        let mut highlights = super::code_editor::syntax(source, dark);
        if let Some(find) = &self.find {
            for (i, span) in find.matches.iter().enumerate() {
                let start = span.start.max(range.start);
                let end = span.end.min(range.end);
                if start < end {
                    let bg = if i == find.active {
                        gpui::rgba(0x5689_dd88).into()
                    } else {
                        gpui::rgba(0xeab3_0855).into()
                    };
                    highlights = super::code_editor::apply_background(
                        highlights,
                        source.len(),
                        start - range.start..end - range.start,
                        bg,
                    );
                }
            }
        } else if let Some(span) = self.draft.visible_selection(&self.text) {
            let start = span.start.max(range.start);
            let end = span.end.min(range.end);
            if start < end {
                highlights = super::code_editor::apply_background(
                    highlights,
                    source.len(),
                    start - range.start..end - range.start,
                    super::code_editor::selection_background(dark),
                );
            }
        }
        let styled = StyledText::new(source.to_owned()).with_highlights(highlights);
        (source, styled)
    }
}

/// Paint a crisp vector plus icon inside the hover gutter button.
fn plus_glyph(color: gpui::Rgba) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let cx = bounds.origin.x + bounds.size.width / 2.;
            let cy = bounds.origin.y + bounds.size.height / 2.;
            let mut path = gpui::PathBuilder::stroke(px(1.4));
            path.move_to(gpui::point(cx - px(3.5), cy));
            path.line_to(gpui::point(cx + px(3.5), cy));
            path.move_to(gpui::point(cx, cy - px(3.5)));
            path.line_to(gpui::point(cx, cy + px(3.5)));
            match path.build() {
                Ok(built) => window.paint_path(built, color),
                Err(error) => tracing::warn!(%error, "Cannot draw plus glyph"),
            }
        },
    )
    .size(px(10.))
    .into_any_element()
}

fn position(
    text: &str,
    layout: &TextLayout,
    range: Range<usize>,
    at: gpui::Point<Pixels>,
) -> usize {
    range.start + super::code_editor::boundary(layout, at, &text[range])
}
