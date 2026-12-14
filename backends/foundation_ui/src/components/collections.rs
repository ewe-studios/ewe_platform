//! Named collection controls and bounded row presentation.

use alloc::{borrow::Cow, format, string::String, vec, vec::Vec};
use core::{
    num::{NonZeroU32, NonZeroUsize},
    ops::Range,
};

use foundation_ui_traits::{Html, HtmlText};

use super::Button;
use crate::shared::rows::{VIRTUAL_JUMP_CLASS, VIRTUAL_VIEWPORT_CLASS};

pub use crate::shared::rows::{InvalidVirtualListViewport, VirtualListViewport};

/// An empty result with an optional recovery action.
#[derive(Clone, Debug)]
pub struct Empty {
    name: Cow<'static, str>,
    message: HtmlText,
    action: Option<Button>,
}

impl Empty {
    /// Set the result name and the message to display.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, message: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            action: None,
        }
    }

    /// Add the command that recovers from this empty state.
    #[must_use]
    pub fn with_action(
        mut self,
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.action = Some(Button::new(name, label, action));
        self
    }

    /// Render the empty message and expose the optional recovery action.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), Some(self.message.clone()));
        group.children.push(text(self.message.clone()));
        if let Some(action) = &self.action {
            group.children.push(action.render(true));
        }
        group
    }
}

/// The current page in a collection with at least one page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pagination {
    current: usize,
    count: usize,
}

impl Pagination {
    /// Create a page position with a zero-based current page index.
    #[must_use]
    pub const fn new(current: usize, count: usize) -> Option<Self> {
        if current >= count {
            return None;
        }
        Some(Self { current, count })
    }

    /// Return the zero-based current page.
    #[must_use]
    pub const fn current(self) -> usize {
        self.current
    }

    /// Request a new page. Return false for the current page or an invalid index.
    pub fn request(&mut self, page: usize) -> bool {
        if page == self.current || page >= self.count {
            return false;
        }
        self.current = page;
        true
    }

    /// Render adjacent page commands. Disabled commands have no action binding.
    #[must_use]
    pub fn render(
        self,
        name: &str,
        previous_label: impl Into<HtmlText>,
        next_label: impl Into<HtmlText>,
        previous_action: impl Into<Cow<'static, str>>,
        next_action: impl Into<Cow<'static, str>>,
    ) -> Html {
        let mut group = named("Stack", String::from(name), None);
        group.attributes.push(("axis".into(), "horizontal".into()));
        group.children.extend([
            Button::new(format!("{name}-previous"), previous_label, previous_action)
                .render(self.current > 0),
            Button::new(format!("{name}-next"), next_label, next_action)
                .render(self.current + 1 < self.count),
        ]);
        group
    }
}

#[derive(Clone, Debug)]
struct KeyedRows {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    rows: Vec<(String, String)>,
    selected: Option<String>,
}

impl KeyedRows {
    fn new(
        name: impl Into<Cow<'static, str>>,
        items: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let mut rows = Self {
            name: name.into(),
            action: action.into(),
            rows: Vec::new(),
            selected: None,
        };
        rows.append(items);
        rows
    }

    fn append(
        &mut self,
        items: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> usize {
        let start = self.rows.len();
        for (key, label) in items {
            let key = key.into();
            if !self.rows.iter().any(|(existing, _)| existing == &key) {
                self.rows.push((key, label.into()));
            }
        }
        self.rows.len() - start
    }

    fn contains(&self, key: &str) -> bool {
        self.rows.iter().any(|(candidate, _)| candidate == key)
    }

    fn choose(&mut self, key: &str) -> bool {
        if self.selected.as_deref() == Some(key) {
            return false;
        }
        self.selected = Some(String::from(key));
        true
    }

    fn render<'a>(&self, items: impl IntoIterator<Item = &'a (String, String)>) -> Html {
        let mut list = named("List", self.name.clone(), None);
        list.children.extend(items.into_iter().map(|(key, label)| {
            row(
                key,
                label.clone().into(),
                &self.action,
                self.selected.as_deref(),
            )
        }));
        list
    }
}

/// A collection with a stable row key, caller-defined action and searchable labels.
#[derive(Clone, Debug)]
pub struct List {
    rows: KeyedRows,
    query: String,
}

impl List {
    /// Create a list with named rows in input order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        rows: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            rows: KeyedRows::new(name, rows, action),
            query: String::new(),
        }
    }

    /// Show only rows whose label contains the query without regard to case.
    pub fn filter(&mut self, query: &str) {
        self.query = query.to_lowercase();
    }

    /// Select a different row if it is visible.
    pub fn select(&mut self, key: &str) -> bool {
        let visible = self.rows.rows.iter().any(|(candidate, label)| {
            candidate == key && label.to_lowercase().contains(&self.query)
        });
        visible && self.rows.choose(key)
    }

    /// Render the visible rows in input order.
    #[must_use]
    pub fn render(&self) -> Html {
        self.rows.render(
            self.rows
                .rows
                .iter()
                .filter(|(_, label)| label.to_lowercase().contains(&self.query)),
        )
    }
}

/// A data table with stable selection across label sorting and incremental loading.
#[derive(Clone, Debug)]
pub struct DataTable {
    rows: KeyedRows,
}

impl DataTable {
    /// Create a named data table. The first value for a key defines its row.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        rows: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            rows: KeyedRows::new(name, rows, action),
        }
    }

    /// Select a different existing key.
    pub fn select(&mut self, key: &str) -> bool {
        self.rows.contains(key) && self.rows.choose(key)
    }

    /// Sort the rows by label while preserving their keys and selection.
    pub fn sort_by_label(&mut self) {
        self.rows.rows.sort_by(|(_, a), (_, b)| a.cmp(b));
    }

    /// Append new rows. Return the number of previously unseen keys.
    pub fn append(
        &mut self,
        rows: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> usize {
        self.rows.append(rows)
    }

    /// Render the current row order with the selected state.
    #[must_use]
    pub fn render(&self) -> Html {
        self.rows.render(&self.rows.rows)
    }
}

/// An ordered table whose rows use the same columns as the headers.
#[derive(Clone, Debug)]
pub struct Table<const COLUMNS: usize> {
    name: Cow<'static, str>,
    caption: HtmlText,
    headers: [HtmlText; COLUMNS],
}

impl<const COLUMNS: usize> Table<COLUMNS> {
    /// Define the caption and column headers in reading order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        caption: impl Into<HtmlText>,
        headers: [impl Into<HtmlText>; COLUMNS],
    ) -> Self {
        Self {
            name: name.into(),
            caption: caption.into(),
            headers: headers.map(Into::into),
        }
    }

    /// Render the headers and rows. Each row has one cell per column.
    #[must_use]
    pub fn render(&self, rows: impl IntoIterator<Item = [impl Into<HtmlText>; COLUMNS]>) -> Html {
        let mut table = named("Stack", self.name.clone(), Some(self.caption.clone()));
        table.children.push(cells(self.headers.clone()));
        table.children.extend(rows.into_iter().map(cells));
        table
    }
}

fn cells(cells: impl IntoIterator<Item = impl Into<HtmlText>>) -> Html {
    let mut row = Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
    row.children
        .extend(cells.into_iter().map(|cell| text(cell.into())));
    row
}

/// The permitted positions of a named desktop scroll region.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scrollbar<'a> {
    name: &'a str,
    total: usize,
    length: usize,
    start: usize,
}

impl<'a> Scrollbar<'a> {
    /// Set the scroll region name and the total and visible item counts.
    #[must_use]
    pub const fn new(name: &'a str, total: usize, length: usize) -> Self {
        Self {
            name,
            total,
            length,
            start: 0,
        }
    }

    /// Move to a valid offset. Return true if the visible range changes.
    pub fn move_to(&mut self, offset: usize) -> bool {
        let next = offset.min(self.total.saturating_sub(self.length));
        let changed = next != self.start;
        self.start = next;
        changed
    }

    /// Return the current half-open visible range.
    #[must_use]
    pub fn visible(self) -> Range<usize> {
        self.start..self.start.saturating_add(self.length).min(self.total)
    }

    /// Render content in the host's named scroll region.
    #[must_use]
    pub fn render(self, content: Html) -> Html {
        self.render_rows([content])
    }

    /// Render named rows in the host viewport and keep their position across updates.
    #[must_use]
    pub fn render_rows(self, rows: impl IntoIterator<Item = Html>) -> Html {
        scroll_rows(String::from(self.name), rows)
    }
}

/// A selectable row in a tree. The key must be unique within the tree.
#[derive(Clone, Debug)]
pub struct TreeEntry {
    key: String,
    label: HtmlText,
    children: Vec<Self>,
    expanded: bool,
}

impl TreeEntry {
    /// Create a named tree row.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            children: Vec::new(),
            expanded: false,
        }
    }

    /// Add a child in display order.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }
}

/// A keyed tree with retained selection and explicit expansion.
#[derive(Clone, Debug)]
pub struct Tree {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    entries: Vec<TreeEntry>,
    selected: Option<String>,
}

impl Tree {
    /// Create the root entries in reading order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        entries: impl IntoIterator<Item = TreeEntry>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            action: action.into(),
            entries: entries.into_iter().collect(),
            selected: None,
        }
    }

    /// Expand the visible parent and expose its children.
    pub fn expand(&mut self, key: &str) -> bool {
        set_expanded(&mut self.entries, key, true)
    }

    /// Collapse the visible parent and keep its child's selection.
    pub fn collapse(&mut self, key: &str) -> bool {
        set_expanded(&mut self.entries, key, false)
    }

    /// Select a visible entry that differs from the current selection.
    pub fn select(&mut self, key: &str) -> bool {
        if self.selected.as_deref() == Some(key) || !visible_tree_entry(&self.entries, key) {
            return false;
        }
        self.selected = Some(String::from(key));
        true
    }

    /// Return the selected key even when its branch is closed.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Render the visible tree in depth-first order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut tree = named("List", self.name.clone(), None);
        self.render_entries(&self.entries, &mut tree.children);
        tree
    }

    fn render_entries(&self, entries: &[TreeEntry], output: &mut Vec<Html>) {
        for entry in entries {
            output.push(row(
                &entry.key,
                entry.label.clone(),
                &self.action,
                self.selected(),
            ));
            if entry.expanded {
                self.render_entries(&entry.children, output);
            }
        }
    }
}

fn visible_tree_entry(entries: &[TreeEntry], key: &str) -> bool {
    entries.iter().any(|entry| {
        entry.key == key || (entry.expanded && visible_tree_entry(&entry.children, key))
    })
}

fn set_expanded(entries: &mut [TreeEntry], key: &str, expanded: bool) -> bool {
    for entry in entries {
        if entry.key == key && !entry.children.is_empty() && entry.expanded != expanded {
            entry.expanded = expanded;
            return true;
        }
        if entry.expanded && set_expanded(&mut entry.children, key, expanded) {
            return true;
        }
    }
    false
}

/// A bounded named collection. The caller supplies unique row keys in display order.
#[derive(Clone, Debug)]
pub struct VirtualList {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    length: NonZeroUsize,
    start: usize,
    selected: Option<String>,
    viewport: Option<VirtualViewport>,
    viewport_length: Option<NonZeroUsize>,
    jump: Option<usize>,
    enabled: bool,
}

#[derive(Clone, Debug)]
struct VirtualViewport {
    row_height: NonZeroU32,
    action: Cow<'static, str>,
}

impl VirtualList {
    /// Set the maximum number of rendered items and their selection action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        length: NonZeroUsize,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            action: action.into(),
            length,
            start: 0,
            selected: None,
            viewport: None,
            viewport_length: None,
            jump: None,
            enabled: true,
        }
    }

    /// Use fixed-height rows and a named action to load the desktop viewport range.
    #[must_use]
    pub fn with_viewport(
        mut self,
        row_height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.viewport = Some(VirtualViewport {
            row_height,
            action: action.into(),
        });
        self
    }

    /// Allow or refuse row selection and viewport requests.
    pub const fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Return the current row key even when its row is outside the visible range.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Accept the viewport range, clamped to the available rows and configured limit.
    pub fn update_viewport(&mut self, keys: &[String], viewport: VirtualListViewport) -> bool {
        if !self.enabled || viewport.first() >= keys.len() {
            return false;
        }
        let first = viewport.first();
        let end = viewport
            .end()
            .min(keys.len())
            .min(first.saturating_add(self.length.get()));
        let length = end - first;
        let changed = self.start != first || self.visible(keys).len() != length;
        self.start = first;
        self.viewport_length = NonZeroUsize::new(length);
        self.jump = None;
        changed
    }

    /// Show the first group of rows without changing the selection.
    pub const fn first_page(&mut self) {
        if self.enabled {
            self.start = 0;
            self.viewport_length = None;
            self.jump = Some(0);
        }
    }

    /// Show the group that contains the requested row, if the key exists.
    pub fn reveal(&mut self, keys: &[String], key: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(index) = keys.iter().position(|candidate| candidate == key) else {
            return false;
        };
        self.start = index - index % self.length.get();
        self.viewport_length = None;
        self.jump = Some(self.start);
        true
    }

    /// Select a key only while it belongs to the current group.
    pub fn select(&mut self, keys: &[String], key: &str) -> bool {
        if !self.enabled
            || self.selected.as_deref() == Some(key)
            || !self.visible(keys).iter().any(|candidate| candidate == key)
        {
            return false;
        }
        self.selected = Some(String::from(key));
        true
    }

    /// Render the bounded rows in a viewport that preserves their named position.
    #[must_use]
    pub fn render(&self, keys: &[String], label: impl Fn(&str) -> HtmlText) -> Html {
        let rows = self.visible(keys);
        let mut list = scroll_rows(
            self.name.clone(),
            rows.iter().map(|key| {
                let button = Button::new(key.clone(), label(key), self.action.clone());
                button
                    .with_selected(self.selected() == Some(key))
                    .render(self.enabled)
            }),
        );
        if self.enabled {
            if let Some(viewport) = &self.viewport {
                let start = self.start.min(keys.len());
                let end = start + rows.len();
                let mut classes = format!(
                    "{} {VIRTUAL_VIEWPORT_CLASS}{}-{}-{start}-{end}-{}",
                    crate::shared::rows::PRESERVE_VIEWPORT_CLASS,
                    viewport.row_height,
                    keys.len(),
                    self.length,
                );
                if let Some(row) = self.jump {
                    use core::fmt::Write;
                    write!(classes, " {VIRTUAL_JUMP_CLASS}{row}").expect("Write to a string");
                }
                list.attributes
                    .retain(|(name, _)| name.name() != Some("class"));
                list.attributes.push(("class".into(), classes.into()));
                list.attributes
                    .push(("ewe:on:viewport".into(), viewport.action.clone().into()));
            }
        } else {
            list.attributes.push(("enabled".into(), "false".into()));
        }
        list
    }

    fn visible<'a>(&self, keys: &'a [String]) -> &'a [String] {
        let start = self.start.min(keys.len());
        let count = self.viewport_length.unwrap_or(self.length).get();
        let end = start.saturating_add(count).min(keys.len());
        &keys[start..end]
    }
}

fn row(key: &str, label: HtmlText, action: &Cow<'static, str>, selected: Option<&str>) -> Html {
    Button::new(String::from(key), label, action.clone())
        .with_selected(selected == Some(key))
        .render(true)
}

pub(super) fn named(
    kind: &'static str,
    name: impl Into<HtmlText>,
    label: Option<HtmlText>,
) -> Html {
    let mut attributes = vec![("id".into(), name.into())];
    if let Some(label) = label {
        attributes.push(("a11y_label".into(), label));
    }
    Html::view_element(kind, attributes, false)
}

pub(super) fn text(label: HtmlText) -> Html {
    let mut element = Html::view_element("Text", vec![], false);
    let mut child = Html::new();
    child.text = Some(label);
    element.children.push(child);
    element
}

pub(super) fn scroll_rows(name: impl Into<HtmlText>, rows: impl IntoIterator<Item = Html>) -> Html {
    let mut viewport = named("Scroll", name, None);
    viewport.attributes.push((
        "class".into(),
        crate::shared::rows::PRESERVE_VIEWPORT_CLASS.into(),
    ));
    viewport.children.extend(rows);
    viewport
}
