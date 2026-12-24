//! Named collection controls and bounded row presentation.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::{
    num::{NonZeroU32, NonZeroUsize},
    ops::Range,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{visuals::Icon, Button};
use crate::shared::rows::{
    PRESERVE_VIEWPORT_CLASS, SCROLLBAR_BOTH_CLASS, SCROLLBAR_HORIZONTAL_CLASS,
    SCROLLBAR_LEFT_CLASS, SCROLLBAR_TOP_CLASS, SCROLLBAR_VERTICAL_CLASS, VIRTUAL_JUMP_CLASS,
    VIRTUAL_VIEWPORT_CLASS,
};

pub use crate::shared::rows::{InvalidVirtualListViewport, VirtualListViewport};

mod data_table;
pub use data_table::{DataColumn, DataTableWindow};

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

/// Visible page window sizing strategy around the current page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaginationWindow {
    /// Show a fixed span of neighboring pages plus the first and last pages.
    Fixed(NonZeroUsize),
    /// Expand the neighboring span when away from both ends of a large page set.
    Adaptive {
        /// Neighboring pages shown near the start or end.
        edge: NonZeroUsize,
        /// Neighboring pages shown in the middle of the range.
        middle: NonZeroUsize,
    },
}

/// Visual control size for styled pagination buttons.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PaginationSize {
    /// 20-pixel square page buttons.
    XSmall,
    /// 24-pixel square page buttons.
    Small,
    /// 32-pixel square page buttons.
    #[default]
    Medium,
    /// 32-pixel square page buttons in large density.
    Large,
}

impl PaginationSize {
    /// Return the display label for this size.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// Return the button dimension in logical pixels.
    #[must_use]
    pub const fn button_size(self) -> &'static str {
        match self {
            Self::XSmall => "20",
            Self::Small => "24",
            Self::Medium | Self::Large => "32",
        }
    }
}

/// Presentation options for styled pagination controls.
#[derive(Clone, Debug)]
pub struct PaginationOptions {
    /// Control size for page and navigation buttons.
    pub size: PaginationSize,
    /// Visible page window strategy when not in compact mode.
    pub window: PaginationWindow,
    /// Show only icon-only previous and next buttons without page numbers.
    pub compact: bool,
    /// Enable interactive controls when true.
    pub enabled: bool,
    /// Asset path prefix prepended to icon names (`chevron-left`, `chevron-right`, `ellipsis`).
    pub icon_prefix: Cow<'static, str>,
    /// Asset path suffix appended to icon names (for example `".svg"`).
    pub icon_suffix: Cow<'static, str>,
}

impl Default for PaginationOptions {
    fn default() -> Self {
        Self {
            size: PaginationSize::Medium,
            window: PaginationWindow::Fixed(NonZeroUsize::new(3).expect("Non-zero default window")),
            compact: false,
            enabled: true,
            icon_prefix: Cow::Borrowed("/explorer-media/"),
            icon_suffix: Cow::Borrowed(".svg"),
        }
    }
}

/// The result of handling a pagination button suffix command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PaginationCommandResult {
    /// The current page changed to the new zero-based index.
    PageChanged(usize),
    /// The user toggled the hidden-page ellipsis range (1-based half-open `start..end`).
    EllipsisToggled(Range<usize>),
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

    /// Return the one-based current page number.
    #[must_use]
    pub const fn current_page(self) -> usize {
        self.current + 1
    }

    /// Return the total number of pages.
    #[must_use]
    pub const fn total(self) -> usize {
        self.count
    }

    /// Request a new page. Return false for the current page or an invalid index.
    pub fn request(&mut self, page: usize) -> bool {
        if page == self.current || page >= self.count {
            return false;
        }
        self.current = page;
        true
    }

    /// Return the one-based visible page numbers for the configured window strategy.
    #[must_use]
    pub fn visible_pages(self, window: PaginationWindow) -> Vec<usize> {
        let total = self.count;
        let page = self.current_page();
        let span = match window {
            PaginationWindow::Fixed(span) => span.get(),
            PaginationWindow::Adaptive { edge, middle } => {
                let edge_span = edge.get();
                let near_start = page <= edge_span.saturating_sub(1);
                let near_end = page >= total.saturating_sub(edge_span.saturating_sub(2));
                if near_start || near_end {
                    edge_span
                } else {
                    middle.get()
                }
            }
        }
        .min(total);
        let first = page.saturating_sub(span / 2).clamp(1, total + 1 - span);
        (1..=total)
            .filter(|value| *value == 1 || *value == total || (first..first + span).contains(value))
            .collect()
    }

    /// Return the one-based half-open hidden page ranges between non-adjacent visible pages.
    #[must_use]
    pub fn ellipsis_gaps(self, window: PaginationWindow) -> Vec<Range<usize>> {
        let links = self.visible_pages(window);
        let mut gaps = Vec::new();
        for pair in links.windows(2) {
            let start = pair[0] + 1;
            let end = pair[1];
            if start < end {
                gaps.push(start..end);
            }
        }
        gaps
    }

    /// Apply a command suffix (`previous`, `next`, `page-{n}`, `ellipsis-{start}-{end}`, or
    /// `hidden-{n}`) against this pagination state.
    pub fn apply_command(
        &mut self,
        window: PaginationWindow,
        compact: bool,
        suffix: &str,
        open_gap: Option<Range<usize>>,
    ) -> Option<PaginationCommandResult> {
        let current = self.current_page();
        if suffix.starts_with("ellipsis-") && !compact {
            for gap in self.ellipsis_gaps(window) {
                if suffix == format!("ellipsis-{}-{}", gap.start, gap.end) {
                    return Some(PaginationCommandResult::EllipsisToggled(gap));
                }
            }
            return None;
        }
        let destination = match suffix {
            _ if suffix.starts_with("hidden-") => {
                let gap = open_gap?;
                let number = suffix[7..].parse::<usize>().ok()?;
                if !gap.contains(&number) {
                    return None;
                }
                number
            }
            "previous" => current.checked_sub(1)?,
            "next" => current.checked_add(1)?,
            _ if !compact => {
                let number = suffix.strip_prefix("page-")?.parse::<usize>().ok()?;
                if !self.visible_pages(window).contains(&number) {
                    return None;
                }
                number
            }
            _ => return None,
        };
        if destination > 0 && self.request(destination - 1) {
            Some(PaginationCommandResult::PageChanged(self.current))
        } else {
            None
        }
    }

    /// Render the scrollable list of hidden page buttons for an open ellipsis gap.
    #[must_use]
    pub fn render_gap_menu(
        prefix: &str,
        gap: Range<usize>,
        action: impl Into<Cow<'static, str>>,
    ) -> Html {
        let action = action.into();
        let items = gap
            .clone()
            .map(|number| {
                let id = format!("{prefix}-hidden-{number}");
                Button::new(id.clone(), number.to_string(), action.clone())
                    .with_value(id)
                    .render(true)
            })
            .collect::<Vec<_>>();
        let height = (gap.len().saturating_mul(36)).min(240).to_string();
        let mut scroll = Html::view_element(
            "Scroll",
            vec![
                ("height".into(), height.into()),
                ("class".into(), "choice-fixed-results".into()),
            ],
            false,
        );
        scroll.children = items;
        scroll
    }

    /// Render styled pagination controls with icon navigation, ellipsis gaps, and numbered pages.
    #[must_use]
    pub fn render_controls(
        self,
        prefix: &str,
        action: impl Into<Cow<'static, str>>,
        options: &PaginationOptions,
    ) -> Html {
        let action = action.into();
        let page = self.current_page();
        let total = self.count;
        let mut items = vec![render_pagination_button(
            prefix,
            "previous",
            "Previous",
            &action,
            options,
            page > 1,
            false,
        )];
        if !options.compact {
            let mut prior = 0;
            for number in self.visible_pages(options.window) {
                if number > prior + 1 {
                    items.push(render_pagination_button(
                        prefix,
                        &format!("ellipsis-{}-{number}", prior + 1),
                        "More pages",
                        &action,
                        options,
                        true,
                        false,
                    ));
                }
                items.push(render_pagination_button(
                    prefix,
                    &format!("page-{number}"),
                    &number.to_string(),
                    &action,
                    options,
                    number != page,
                    number == page,
                ));
                prior = number;
            }
        }
        items.push(render_pagination_button(
            prefix,
            "next",
            "Next",
            &action,
            options,
            page < total,
            false,
        ));

        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), String::from(prefix).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "4".into()),
                ("class".into(), "example-wrap".into()),
            ],
            false,
        );
        group.children = items;
        group
    }

    /// Render a bounded window of numbered page controls and adjacent actions.
    #[must_use]
    pub fn render_numbered(
        self,
        name: &str,
        visible: NonZeroUsize,
        previous_label: impl Into<HtmlText>,
        next_label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        enabled: bool,
    ) -> Html {
        let action = action.into();
        let count = visible.get().min(self.count);
        let first = self
            .current
            .saturating_sub(count / 2)
            .min(self.count - count);
        let mut group = named("Stack", String::from(name), None);
        group.attributes.push(("axis".into(), "horizontal".into()));
        group.children.push(
            Button::new(format!("{name}-previous"), previous_label, action.clone())
                .with_value(self.current.saturating_sub(1).to_string())
                .render(enabled && self.current > 0),
        );
        group.children.extend((first..first + count).map(|page| {
            let current = page == self.current;
            Button::new(
                format!("{name}-page-{}", page + 1),
                (page + 1).to_string(),
                action.clone(),
            )
            .append_class("pagination-page")
            .with_selected(current)
            .with_value(page.to_string())
            .render(enabled && !current)
        }));
        group.children.push(
            Button::new(format!("{name}-next"), next_label, action)
                .with_value(self.current.saturating_add(1).to_string())
                .render(enabled && self.current + 1 < self.count),
        );
        group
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

fn render_pagination_button(
    prefix: &str,
    suffix: &str,
    label: &str,
    action: &Cow<'static, str>,
    options: &PaginationOptions,
    available: bool,
    selected: bool,
) -> Html {
    let size = options.size.button_size();
    let compact = options.compact;
    let enabled = options.enabled;
    let id = format!("{prefix}-{suffix}");
    let button = Button::new(id.clone(), String::from(label), action.clone())
        .with_value(id.clone())
        .with_selected(selected)
        .with_utility_classes(if selected {
            "pagination-page input-gallery-page input-gallery-current"
        } else {
            "pagination-page input-gallery-page"
        });
    let icon = match label {
        "Previous" => Some(("chevron-left", "ChevronLeft")),
        "Next" => Some(("chevron-right", "ChevronRight")),
        "More pages" => Some(("ellipsis", "Ellipsis")),
        _ => None,
    };
    if let Some((asset, description)) = icon {
        let mut symbol = Icon::new(format!("{id}-icon"), description).render(format!(
            "{}{asset}{}",
            options.icon_prefix, options.icon_suffix
        ));
        for key in ["height", "width"] {
            symbol.attributes.push((key.into(), "16".into()));
        }
        let face = match label {
            "Previous" if !compact => {
                let mut row = Html::view_element(
                    "Stack",
                    vec![
                        ("axis".into(), "horizontal".into()),
                        ("spacing".into(), "8".into()),
                        ("align".into(), "center".into()),
                    ],
                    false,
                );
                row.children.extend([symbol, text("Previous".into())]);
                row
            }
            "Next" if !compact => {
                let mut row = Html::view_element(
                    "Stack",
                    vec![
                        ("axis".into(), "horizontal".into()),
                        ("spacing".into(), "8".into()),
                        ("align".into(), "center".into()),
                    ],
                    false,
                );
                row.children.extend([text("Next".into()), symbol]);
                row
            }
            _ => symbol,
        };
        let mut layout = button.render_with_content(face, enabled && available);
        layout.children[0]
            .attributes
            .push(("height".into(), size.into()));
        if compact || label == "More pages" {
            layout.children[0]
                .attributes
                .push(("width".into(), size.into()));
        }
        return layout;
    }
    let mut view = button.render(enabled && available);
    view.attributes.push(("height".into(), size.into()));
    view.attributes.push(("width".into(), size.into()));
    view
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
                self.action.clone(),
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
    viewport: Option<VirtualList>,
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
            viewport: None,
        }
    }

    /// Keep this list in a named viewport and bind its range action.
    #[must_use]
    pub fn with_viewport(
        mut self,
        name: impl Into<Cow<'static, str>>,
        length: NonZeroUsize,
        height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.viewport = Some(
            VirtualList::new(name, length, self.rows.action.clone()).with_viewport(height, action),
        );
        self
    }

    /// Reveal the named visible row without changing selection.
    pub fn reveal(&mut self, key: &str) -> bool {
        let index = self.filtered().position(|(candidate, _)| candidate == key);
        self.viewport
            .as_mut()
            .zip(index)
            .is_some_and(|(viewport, index)| viewport.reveal_index(index))
    }

    /// Apply the measured viewport range to this list.
    pub fn update_viewport(&mut self, request: VirtualListViewport) -> bool {
        let count = self.filtered().count();
        self.viewport
            .as_mut()
            .is_some_and(|viewport| viewport.update_range(count, request))
    }

    /// Show only rows whose label contains the query without regard to case.
    pub fn filter(&mut self, query: &str) {
        let query = query.to_lowercase();
        if self.query != query {
            self.query = query;
            if let Some(viewport) = self.viewport.as_mut() {
                viewport.first_page();
            }
        }
    }

    /// Select a different row if it is visible.
    pub fn select(&mut self, key: &str) -> bool {
        let visible = self.filtered().any(|(candidate, _)| candidate == key);
        visible && self.rows.choose(key)
    }

    /// Render the visible rows in input order.
    #[must_use]
    pub fn render(&self) -> Html {
        if let Some(viewport) = self.viewport.as_ref() {
            let rows = self.filtered().collect::<Vec<_>>();
            viewport.render_window(rows.len(), |index| {
                let (key, label) = rows[index];
                Button::new(key.clone(), label.clone(), self.rows.action.clone())
                    .with_value(key.clone())
                    .with_selected(self.rows.selected.as_ref() == Some(key))
                    .render(true)
            })
        } else {
            self.rows.render(self.filtered())
        }
    }

    fn filtered(&self) -> impl Iterator<Item = &(String, String)> {
        self.rows
            .rows
            .iter()
            .filter(|(_, label)| label.to_lowercase().contains(&self.query))
    }
}

/// A data table with stable selection across label sorting and incremental loading.
#[derive(Clone, Debug)]
pub struct DataTable {
    rows: KeyedRows,
    sort_header: Option<Button>,
    sorted_by_label: bool,
    viewport: Option<DataTableViewport>,
}

#[derive(Clone, Debug)]
struct DataTableViewport {
    list: VirtualList,
    requested_count: Option<usize>,
    complete: bool,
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
            sort_header: None,
            sorted_by_label: false,
            viewport: None,
        }
    }

    /// Bind a named column header to the application's sort action.
    #[must_use]
    pub fn with_sort_header(mut self, header: Button) -> Self {
        self.sort_header = Some(header);
        self
    }

    /// Bind a named viewport to a fixed row height and its range action.
    #[must_use]
    pub fn with_viewport(
        mut self,
        name: impl Into<Cow<'static, str>>,
        length: NonZeroUsize,
        height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.viewport = Some(DataTableViewport {
            list: VirtualList::new(name, length, self.rows.action.clone())
                .with_viewport(height, action),
            requested_count: None,
            complete: false,
        });
        self
    }

    /// Apply the viewport range. Return true once when it reaches the loaded end.
    pub fn update_viewport(&mut self, request: VirtualListViewport) -> bool {
        let Some(viewport) = self.viewport.as_mut() else {
            return false;
        };
        let total = self.rows.rows.len();
        viewport.list.update_range(total, request);
        if viewport.complete
            || request.first() >= total
            || request.end() < total
            || viewport.requested_count == Some(total)
        {
            return false;
        }
        viewport.requested_count = Some(total);
        true
    }

    /// Stop requesting further rows after the application reaches the last batch.
    pub fn finish_loading(&mut self) {
        if let Some(viewport) = self.viewport.as_mut() {
            viewport.complete = true;
        }
    }

    /// Clear the last request after a failed load so a later range can request it again.
    pub fn retry_loading(&mut self) {
        if let Some(viewport) = self.viewport.as_mut() {
            viewport.requested_count = None;
        }
    }

    /// Select a different existing key.
    pub fn select(&mut self, key: &str) -> bool {
        self.rows.contains(key) && self.rows.choose(key)
    }

    /// Sort the current and later rows by label while keeping their keys and selection.
    pub fn sort_by_label(&mut self) {
        self.rows.rows.sort_by(|(_, a), (_, b)| a.cmp(b));
        self.sorted_by_label = true;
    }

    /// Append new rows. Return the number of previously unseen keys.
    pub fn append(
        &mut self,
        rows: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> usize {
        let added = self.rows.append(rows);
        if added != 0 && self.sorted_by_label {
            self.sort_by_label();
        }
        added
    }

    /// Render the current row order with the selected state.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut table = named("List", self.rows.name.clone(), None);
        let classes = if self.viewport.is_some() {
            "data-table data-table-viewport"
        } else {
            "data-table"
        };
        table.attributes.push(("class".into(), classes.into()));
        if let Some(header) = self.sort_header.as_ref() {
            let mut header = header.clone().append_class("data-table-header");
            if self.sorted_by_label {
                header = header.append_class("data-table-sort-ascending");
            }
            table.children.push(header.render(true));
        }
        if let Some(viewport) = self.viewport.as_ref() {
            table.children.push(
                viewport
                    .list
                    .render_window(self.rows.rows.len(), |index| self.render_row(index)),
            );
        } else {
            table
                .children
                .extend((0..self.rows.rows.len()).map(|index| self.render_row(index)));
        }
        table
    }

    fn render_row(&self, index: usize) -> Html {
        let (key, label) = &self.rows.rows[index];
        Button::new(key.clone(), label.clone(), self.rows.action.clone())
            .append_class("data-table-row")
            .with_value(key.clone())
            .with_selected(self.rows.selected.as_ref() == Some(key))
            .render(true)
    }
}

/// One named heading for a group of neighboring columns.
#[derive(Clone, Debug)]
pub struct TableHeader {
    name: Cow<'static, str>,
    label: HtmlText,
    span: NonZeroUsize,
}

impl TableHeader {
    /// Set the heading name, translated label, and covered column count.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        span: NonZeroUsize,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            span,
        }
    }
}

/// An ordered table whose rows use the same columns as the headers.
#[derive(Clone, Debug)]
pub struct Table<const COLUMNS: usize> {
    name: Cow<'static, str>,
    caption: HtmlText,
    headers: [HtmlText; COLUMNS],
    grouped_headers: Option<Vec<TableHeader>>,
    bordered: bool,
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
            grouped_headers: None,
            bordered: false,
        }
    }

    /// Replace separate headings with named spans that cover all columns.
    #[must_use]
    pub fn with_spanning_headers(
        mut self,
        headers: impl IntoIterator<Item = TableHeader>,
    ) -> Option<Self> {
        let headers = headers.into_iter().collect::<Vec<_>>();
        let covered = headers
            .iter()
            .try_fold(0usize, |sum, header| sum.checked_add(header.span.get()))?;
        if covered != COLUMNS || headers.iter().any(|header| header.name.is_empty()) {
            return None;
        }
        self.grouped_headers = Some(headers);
        Some(self)
    }

    /// Choose a bordered presentation without changing the column positions.
    #[must_use]
    pub const fn with_borders(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Render the headers and rows. Each row has one cell per column.
    #[must_use]
    pub fn render(&self, rows: impl IntoIterator<Item = [impl Into<HtmlText>; COLUMNS]>) -> Html {
        let mut table = named("Stack", self.name.clone(), Some(self.caption.clone()));
        let classes = if self.bordered {
            "static-table static-table-bordered"
        } else {
            "static-table"
        };
        table.attributes.push(("class".into(), classes.into()));
        let mut header = table_row();
        if let Some(headers) = self.grouped_headers.as_ref() {
            let mut column = 0;
            for entry in headers {
                header.children.push(table_cell(
                    Some(entry.name.clone()),
                    entry.label.clone(),
                    column,
                    entry.span.get(),
                    COLUMNS,
                    true,
                ));
                column += entry.span.get();
            }
        } else {
            header.children.extend(
                self.headers.iter().enumerate().map(|(column, label)| {
                    table_cell(None, label.clone(), column, 1, COLUMNS, true)
                }),
            );
        }
        table.children.push(header);
        table.children.extend(rows.into_iter().map(|row| {
            let mut result = table_row();
            result.children.extend(
                row.into_iter().enumerate().map(|(column, label)| {
                    table_cell(None, label.into(), column, 1, COLUMNS, false)
                }),
            );
            result
        }));
        table
    }
}

fn table_row() -> Html {
    Html::view_element(
        "Stack",
        vec![
            ("axis".into(), "horizontal".into()),
            ("class".into(), "static-table-row".into()),
        ],
        false,
    )
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Table width is a percentage of the column count"
)]
fn column_percentage(span: usize, count: usize) -> f64 {
    100.0 * span as f64 / count as f64
}

fn table_cell(
    name: Option<Cow<'static, str>>,
    label: HtmlText,
    column: usize,
    span: usize,
    count: usize,
    header: bool,
) -> Html {
    let role = if header {
        "static-table-header"
    } else {
        "static-table-cell"
    };
    let mut cell = text(label);
    if let Some(name) = name {
        cell.attributes.push(("id".into(), name.into()));
    }
    cell.attributes.push((
        "class".into(),
        format!("{role} table-column-{column} table-span-{span}").into(),
    ));
    cell.attributes.push((
        "width".into(),
        format!("{}%", column_percentage(span, count)).into(),
    ));
    cell
}

/// The axes that the viewport can scroll.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScrollbarAxis {
    /// Scroll from top to bottom.
    Vertical,
    /// Scroll from left to right.
    Horizontal,
    /// Scroll in both directions.
    Both,
}

/// The edges that meet at the scrollbar corner.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ScrollbarPlacement {
    /// Put the horizontal bar at the top and the vertical bar at the left.
    TopLeft,
    /// Put the horizontal bar at the top and the vertical bar at the right.
    TopRight,
    /// Put the horizontal bar at the bottom and the vertical bar at the left.
    BottomLeft,
    /// Put the horizontal bar at the bottom and the vertical bar at the right.
    #[default]
    BottomRight,
}

/// The permitted positions of a named desktop scroll region.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scrollbar<'a> {
    name: &'a str,
    total: usize,
    length: usize,
    start: usize,
    axis: ScrollbarAxis,
    placement: ScrollbarPlacement,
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
            axis: ScrollbarAxis::Vertical,
            placement: ScrollbarPlacement::BottomRight,
        }
    }

    /// Choose which scroll axes expose controls.
    #[must_use]
    pub const fn with_axis(mut self, axis: ScrollbarAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Set the edges for the enabled bars. The default is bottom right.
    #[must_use]
    pub const fn with_placement(mut self, placement: ScrollbarPlacement) -> Self {
        self.placement = placement;
        self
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
        let marker = match self.axis {
            ScrollbarAxis::Vertical => SCROLLBAR_VERTICAL_CLASS,
            ScrollbarAxis::Horizontal => SCROLLBAR_HORIZONTAL_CLASS,
            ScrollbarAxis::Both => SCROLLBAR_BOTH_CLASS,
        };
        let mut region = named("Scroll", String::from(self.name), None);
        let mut classes = format!("{PRESERVE_VIEWPORT_CLASS} {marker}");
        if matches!(
            self.placement,
            ScrollbarPlacement::TopLeft | ScrollbarPlacement::TopRight
        ) {
            classes.push(' ');
            classes.push_str(SCROLLBAR_TOP_CLASS);
        }
        if matches!(
            self.placement,
            ScrollbarPlacement::TopLeft | ScrollbarPlacement::BottomLeft
        ) {
            classes.push(' ');
            classes.push_str(SCROLLBAR_LEFT_CLASS);
        }
        region.attributes.push(("class".into(), classes.into()));
        region.children.extend(rows);
        region
    }
}

/// A selectable row in a tree. The key must be unique within the tree.
#[derive(Clone, Debug)]
pub struct TreeEntry {
    key: String,
    label: HtmlText,
    children: Vec<Self>,
    icon: Option<Html>,
    expanded: bool,
    enabled: bool,
}

impl TreeEntry {
    /// Create a named tree row.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            children: Vec::new(),
            icon: None,
            expanded: false,
            enabled: true,
        }
    }

    /// Control whether this entry accepts selection and expansion.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show a decorative icon before the entry label.
    #[must_use]
    pub fn with_icon(mut self, icon: Html) -> Self {
        self.icon = Some(icon);
        self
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
    expansion: Option<TreeExpansion>,
    file_rows: bool,
    context_action: Option<Cow<'static, str>>,
}

#[derive(Clone, Debug)]
struct TreeExpansion {
    action: Cow<'static, str>,
    open_label: HtmlText,
    close_label: HtmlText,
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
            expansion: None,
            file_rows: false,
            context_action: None,
        }
    }

    /// Enable file row input. A pointer click sends the row key.
    /// Space sends `select:key`. Enter sends `rename:key` for the selected row.
    #[must_use]
    pub fn with_file_rows(mut self) -> Self {
        self.file_rows = true;
        self
    }

    /// Bind a named folder control to the application expansion action.
    #[must_use]
    pub fn with_expansion_action(
        mut self,
        action: impl Into<Cow<'static, str>>,
        open_label: impl Into<HtmlText>,
        close_label: impl Into<HtmlText>,
    ) -> Self {
        self.expansion = Some(TreeExpansion {
            action: action.into(),
            open_label: open_label.into(),
            close_label: close_label.into(),
        });
        self
    }

    /// Bind the desktop context input to a named action that receives the entry key.
    #[must_use]
    pub fn with_context_action(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.context_action = Some(action.into());
        self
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

    /// Return the zero-based position in the visible row order.
    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        fn find(rows: &[TreeEntry], key: &str, index: &mut usize) -> Option<usize> {
            for entry in rows {
                if entry.key == key {
                    return Some(*index);
                }
                *index += 1;
                if entry.expanded {
                    if let Some(position) = find(&entry.children, key, index) {
                        return Some(position);
                    }
                }
            }
            None
        }
        find(&self.entries, self.selected()?, &mut 0)
    }

    /// Render the visible tree in depth-first order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut tree = named("List", self.name.clone(), None);
        let class = if self.file_rows {
            "collection-tree file-tree"
        } else {
            "collection-tree"
        };
        tree.attributes.push(("class".into(), class.into()));
        self.render_entries(&self.entries, &mut tree.children, 0);
        tree
    }

    fn render_entries(&self, entries: &[TreeEntry], output: &mut Vec<Html>, depth: usize) {
        for entry in entries {
            let mut button =
                Button::new(entry.key.clone(), entry.label.clone(), self.action.clone())
                    .append_class("tree-item")
                    .with_value(entry.key.clone())
                    .with_selected(self.selected() == Some(entry.key.as_str()));
            if self.file_rows {
                button = button
                    .with_utility_classes(format!("tree-item tree-file-row tree-depth-{depth}"));
            }
            let mut row = if let Some(icon) = &entry.icon {
                let mut face = Html::view_element(
                    "Stack",
                    vec![
                        ("axis".into(), "horizontal".into()),
                        ("spacing".into(), "8".into()),
                    ],
                    false,
                );
                face.children
                    .extend([icon.clone(), text(entry.label.clone())]);
                button.render_with_content(face, entry.enabled)
            } else {
                button.render(entry.enabled)
            };
            let expansion = self
                .expansion
                .as_ref()
                .filter(|_| !entry.children.is_empty());
            let context = self
                .context_action
                .as_ref()
                .filter(|_| entry.enabled)
                .map(|action| {
                    let mut context = Button::new(
                        format!("{}-context", entry.key),
                        entry.label.clone(),
                        action.clone(),
                    )
                    .append_class("tree-context")
                    .with_value(format!("context:{}", entry.key))
                    .render(true);
                    context.attributes.push(("hidden".into(), "true".into()));
                    context
                });
            if expansion.is_none() && context.is_none() {
                output.push(row);
                if entry.expanded {
                    self.render_entries(&entry.children, output, depth + 1);
                }
                continue;
            }
            let mut branch =
                Html::view_element("Stack", vec![("class".into(), "tree-branch".into())], false);
            if let Some(expansion) = expansion {
                let (operation, label) = if entry.expanded {
                    ("collapse", expansion.close_label.clone())
                } else {
                    ("expand", expansion.open_label.clone())
                };
                let toggle = Button::new(
                    format!("{}-expansion", entry.key),
                    label,
                    expansion.action.clone(),
                )
                .append_class("tree-toggle")
                .with_value(format!("{operation}:{}", entry.key))
                .render(entry.enabled);
                let trigger = if entry.icon.is_some() {
                    &mut row.children[0]
                } else {
                    &mut row
                };
                trigger.attributes.push((
                    "expanded".into(),
                    if entry.expanded { "true" } else { "false" }.into(),
                ));
                branch.children.extend([row, toggle]);
            } else {
                branch.children.push(row);
            }
            branch.children.extend(context);
            if entry.expanded {
                self.render_entries(&entry.children, &mut branch.children, depth + 1);
            }
            output.push(branch);
        }
    }
}

fn visible_tree_entry(entries: &[TreeEntry], key: &str) -> bool {
    entries.iter().any(|entry| {
        entry.enabled
            && (entry.key == key || (entry.expanded && visible_tree_entry(&entry.children, key)))
    })
}

fn set_expanded(entries: &mut [TreeEntry], key: &str, expanded: bool) -> bool {
    for entry in entries {
        if entry.key == key
            && entry.enabled
            && !entry.children.is_empty()
            && entry.expanded != expanded
        {
            entry.expanded = expanded;
            return true;
        }
        if entry.enabled && entry.expanded && set_expanded(&mut entry.children, key, expanded) {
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
        self.update_range(keys.len(), viewport)
    }

    fn update_range(&mut self, count: usize, viewport: VirtualListViewport) -> bool {
        if !self.enabled || viewport.first() >= count {
            return false;
        }
        let first = viewport.first();
        let end = viewport
            .end()
            .min(count)
            .min(first.saturating_add(self.length.get()));
        let length = end - first;
        let changed = self.start != first || self.visible_range(count).len() != length;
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
        let Some(index) = keys.iter().position(|candidate| candidate == key) else {
            return false;
        };
        self.reveal_index(index)
    }

    fn reveal_index(&mut self, index: usize) -> bool {
        if !self.enabled {
            return false;
        }
        self.start = index - index % self.length;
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
        self.render_window(keys.len(), |index| {
            let key = &keys[index];
            Button::new(key.clone(), label(key), self.action.clone())
                .with_selected(self.selected() == Some(key))
                .render(self.enabled)
        })
    }

    fn render_window(&self, count: usize, row: impl Fn(usize) -> Html) -> Html {
        let range = self.visible_range(count);
        let mut list = scroll_rows(self.name.clone(), range.clone().map(row));
        if self.enabled {
            if let Some(viewport) = &self.viewport {
                let start = range.start;
                let end = range.end;
                let mut classes = format!(
                    "{} {VIRTUAL_VIEWPORT_CLASS}{}-{}-{start}-{end}-{}",
                    crate::shared::rows::PRESERVE_VIEWPORT_CLASS,
                    viewport.row_height,
                    count,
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
        &keys[self.visible_range(keys.len())]
    }

    fn visible_range(&self, total: usize) -> Range<usize> {
        let start = self.start.min(total);
        let count = self.viewport_length.unwrap_or(self.length).get();
        let end = start.saturating_add(count).min(total);
        start..end
    }
}

fn row(key: &str, label: HtmlText, action: Cow<'static, str>, selected: Option<&str>) -> Html {
    Button::new(String::from(key), label, action)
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

mod grouped_table;
pub use grouped_table::{TableCell, TableRow};
