//! Render only the visible portion of a table with named rows and cells.

use super::{
    named, Button, Html, NonZeroU32, NonZeroUsize, Range, ToString, VirtualList,
    VirtualListViewport,
};
use alloc::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

/// Sort order for an interactive `DataTableState`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DataTableSortDirection {
    /// Order rows from lowest to highest key.
    #[default]
    Ascending,
    /// Order rows from highest to lowest key.
    Descending,
}

impl DataTableSortDirection {
    /// Return the opposite sort direction.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

/// Active selection target in an interactive `DataTableState`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DataTableSelection {
    /// No active selection.
    #[default]
    None,
    /// Selected row identified by its stable row key.
    Row(usize),
    /// Selected column identified by its source column index.
    Column(usize),
    /// Selected cell identified by `(row_key, source_column)`.
    Cell(usize, usize),
}

/// Reusable state for interactive data tables with sorting, selection, and column layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataTableState {
    sort_column: Option<usize>,
    sort_direction: DataTableSortDirection,
    selection: DataTableSelection,
    column_widths: BTreeMap<usize, NonZeroU32>,
    hidden_columns: BTreeSet<usize>,
    pinned_columns: Vec<usize>,
    column_order: Vec<usize>,
    first_column: usize,
    visible_column_count: usize,
    scroll_start: usize,
    jump_to_scroll: bool,
    open_menu: Option<String>,
    flags: BTreeSet<Cow<'static, str>>,
    context_row: usize,
}

impl Default for DataTableState {
    fn default() -> Self {
        Self::new()
    }
}

impl DataTableState {
    /// Create interactive table state with ascending sort and empty selection.
    #[must_use]
    pub fn new() -> Self {
        Self {
            sort_column: None,
            sort_direction: DataTableSortDirection::Ascending,
            selection: DataTableSelection::None,
            column_widths: BTreeMap::new(),
            hidden_columns: BTreeSet::new(),
            pinned_columns: Vec::new(),
            column_order: Vec::new(),
            first_column: 0,
            visible_column_count: 4,
            scroll_start: 0,
            jump_to_scroll: false,
            open_menu: None,
            flags: BTreeSet::new(),
            context_row: 1,
        }
    }

    /// Set the initial first scrollable column position.
    #[must_use]
    pub const fn with_first_column(mut self, column: usize) -> Self {
        self.first_column = column;
        self
    }

    /// Set how many non-pinned columns appear in one horizontal page.
    #[must_use]
    pub const fn with_visible_column_count(mut self, count: usize) -> Self {
        self.visible_column_count = count;
        self
    }

    /// Seed the boolean option flags tracked by the table toolbar.
    #[must_use]
    pub fn with_flags(mut self, flags: impl IntoIterator<Item = &'static str>) -> Self {
        self.flags.extend(flags.into_iter().map(Cow::Borrowed));
        self
    }

    /// Pin a source column when building visible columns.
    #[must_use]
    pub fn with_pinned_column(mut self, column: usize) -> Self {
        self.pin_column(column, true);
        self
    }

    /// Return whether the named option flag is active.
    #[must_use]
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }

    /// Enable or disable a named option flag.
    pub fn set_flag(&mut self, flag: impl Into<Cow<'static, str>>, enabled: bool) -> bool {
        let flag = flag.into();
        if enabled {
            self.flags.insert(flag)
        } else {
            self.flags.remove(flag.as_ref())
        }
    }

    /// Toggle a named option flag and return the new active state.
    pub fn toggle_flag(&mut self, flag: &'static str) -> bool {
        if self.flags.remove(flag) {
            false
        } else {
            self.flags.insert(Cow::Borrowed(flag));
            true
        }
    }

    /// Return the currently open toolbar or context menu identifier.
    #[must_use]
    pub fn open_menu(&self) -> Option<&str> {
        self.open_menu.as_deref()
    }

    /// Toggle a menu identifier so opening the active menu closes it.
    pub fn toggle_menu(&mut self, name: &str) -> bool {
        if self.open_menu.as_deref() == Some(name) {
            self.open_menu = None;
            false
        } else {
            self.open_menu = Some(String::from(name));
            true
        }
    }

    /// Open the named menu and return the previously open menu identifier.
    pub fn set_open_menu(&mut self, name: Option<String>) -> Option<String> {
        core::mem::replace(&mut self.open_menu, name)
    }

    /// Return the target row key stored for row context actions.
    #[must_use]
    pub const fn context_row(&self) -> usize {
        self.context_row
    }

    /// Set the target row key for row context actions.
    pub const fn set_context_row(&mut self, row_key: usize) {
        self.context_row = row_key;
    }

    /// Return the active sort column, if any.
    #[must_use]
    pub const fn sort_column(&self) -> Option<usize> {
        self.sort_column
    }

    /// Return the active sort direction.
    #[must_use]
    pub const fn sort_direction(&self) -> DataTableSortDirection {
        self.sort_direction
    }

    /// Return whether rows are ordered descending.
    #[must_use]
    pub const fn is_descending(&self) -> bool {
        matches!(self.sort_direction, DataTableSortDirection::Descending)
    }

    /// Toggle sorting on `column`, resetting to ascending when switching columns.
    pub fn toggle_sort(&mut self, column: usize) -> DataTableSortDirection {
        if self.sort_column == Some(column) {
            self.sort_direction = self.sort_direction.toggled();
        } else {
            self.sort_column = Some(column);
            self.sort_direction = DataTableSortDirection::Ascending;
        }
        self.sort_direction
    }

    /// Set the sort column and direction explicitly.
    pub const fn set_sort(
        &mut self,
        column: Option<usize>,
        direction: DataTableSortDirection,
    ) {
        self.sort_column = column;
        self.sort_direction = direction;
    }

    /// Return the current row, column, or cell selection.
    #[must_use]
    pub const fn selection(&self) -> DataTableSelection {
        self.selection
    }

    /// Select a row by its stable key.
    pub const fn select_row(&mut self, row_key: usize) -> bool {
        let next = DataTableSelection::Row(row_key);
        if matches!(self.selection, DataTableSelection::Row(current) if current == row_key) {
            return false;
        }
        self.selection = next;
        true
    }

    /// Select a source column.
    pub const fn select_column(&mut self, column: usize) -> bool {
        let next = DataTableSelection::Column(column);
        if matches!(self.selection, DataTableSelection::Column(current) if current == column) {
            return false;
        }
        self.selection = next;
        true
    }

    /// Select a cell by its stable row key and source column index.
    pub const fn select_cell(&mut self, row_key: usize, column: usize) -> bool {
        let next = DataTableSelection::Cell(row_key, column);
        if matches!(
            self.selection,
            DataTableSelection::Cell(current_row, current_col)
                if current_row == row_key && current_col == column
        ) {
            return false;
        }
        self.selection = next;
        true
    }

    /// Clear any active selection and return whether a selection was present.
    pub const fn clear_selection(&mut self) -> bool {
        if matches!(self.selection, DataTableSelection::None) {
            return false;
        }
        self.selection = DataTableSelection::None;
        true
    }

    /// Drop out-of-range row or column selections after data dimensions shrink.
    pub const fn clamp_selection(&mut self, row_count: usize, column_count: usize) {
        let out_of_bounds = match self.selection {
            DataTableSelection::None => false,
            DataTableSelection::Row(key) => key == 0 || key > row_count,
            DataTableSelection::Column(col) => col >= column_count,
            DataTableSelection::Cell(key, col) => {
                key == 0 || key > row_count || col >= column_count
            }
        };
        if out_of_bounds {
            self.selection = DataTableSelection::None;
        }
    }

    /// Move row selection up or down from `current_index`, revealing the next row.
    pub fn step_row(
        &mut self,
        current_index: usize,
        forward: bool,
        row_count: usize,
        wrap: bool,
        key_at: impl Fn(usize) -> usize,
    ) -> Option<usize> {
        if row_count == 0 {
            return None;
        }
        let next = if forward {
            if current_index + 1 < row_count {
                Some(current_index + 1)
            } else if wrap {
                Some(0)
            } else {
                None
            }
        } else if let Some(prev) = current_index.checked_sub(1) {
            Some(prev)
        } else if wrap {
            Some(row_count - 1)
        } else {
            None
        }?;
        self.reveal_row(next, row_count);
        let key = key_at(next);
        self.selection = DataTableSelection::Row(key);
        Some(key)
    }

    /// Override the rendered width for a source column.
    pub fn set_column_width(&mut self, column: usize, width: NonZeroU32) {
        self.column_widths.insert(column, width);
    }

    /// Return the configured width for `column`, or `default` if unchanged.
    #[must_use]
    pub fn column_width(&self, column: usize, default: NonZeroU32) -> NonZeroU32 {
        self.column_widths.get(&column).copied().unwrap_or(default)
    }

    /// Show or hide a source column.
    pub fn set_column_visible(&mut self, column: usize, visible: bool) {
        if visible {
            self.hidden_columns.remove(&column);
        } else {
            self.hidden_columns.insert(column);
        }
    }

    /// Return whether a source column is visible.
    #[must_use]
    pub fn is_column_visible(&self, column: usize) -> bool {
        !self.hidden_columns.contains(&column)
    }

    /// Pin or unpin a source column so it stays visible across horizontal paging.
    pub fn pin_column(&mut self, column: usize, pinned: bool) {
        if pinned {
            if !self.pinned_columns.contains(&column) {
                self.pinned_columns.push(column);
            }
        } else {
            self.pinned_columns.retain(|&existing| existing != column);
        }
    }

    /// Return whether a source column is pinned.
    #[must_use]
    pub fn is_column_pinned(&self, column: usize) -> bool {
        self.pinned_columns.contains(&column)
    }

    /// Return all pinned source column indices in display order.
    #[must_use]
    pub fn pinned_columns(&self) -> &[usize] {
        &self.pinned_columns
    }

    /// Set an explicit column display order mapping position to source column index.
    pub fn set_column_order(&mut self, order: Vec<usize>) {
        self.column_order = order;
    }

    /// Return the explicit column order slice, or empty for identity order.
    #[must_use]
    pub fn column_order(&self) -> &[usize] {
        &self.column_order
    }

    /// Swap the columns at display positions `first` and `second`.
    pub fn swap_columns(&mut self, first: usize, second: usize, total_columns: usize) {
        let required = total_columns.max(first + 1).max(second + 1);
        if self.column_order.len() < required {
            let current_len = self.column_order.len();
            self.column_order.extend(current_len..required);
        }
        self.column_order.swap(first, second);
    }

    /// Map a display position to its source column index.
    #[must_use]
    pub fn source_column(&self, position: usize) -> usize {
        self.column_order.get(position).copied().unwrap_or(position)
    }

    /// Return the first visible scrollable column position.
    #[must_use]
    pub const fn first_column(&self) -> usize {
        self.first_column
    }

    /// Set the first visible scrollable column position.
    pub const fn set_first_column(&mut self, column: usize) {
        self.first_column = column;
    }

    /// Page horizontal columns by `delta`, clamped between `min_column` and the last page.
    pub fn page_columns(
        &mut self,
        delta: isize,
        min_column: usize,
        total_columns: usize,
    ) -> bool {
        let max_start = total_columns
            .saturating_sub(self.visible_column_count)
            .max(min_column);
        let next = if delta >= 0 {
            self.first_column
                .saturating_add(delta.unsigned_abs())
                .min(max_start)
        } else {
            self.first_column
                .saturating_sub(delta.unsigned_abs())
                .max(min_column)
        };
        let changed = next != self.first_column;
        self.first_column = next;
        changed
    }

    /// Clamp the first visible column after total columns shrink.
    pub fn clamp_columns(&mut self, min_column: usize, total_columns: usize) {
        let max_start = total_columns
            .saturating_sub(self.visible_column_count)
            .max(min_column);
        self.first_column = self.first_column.clamp(min_column, max_start);
    }

    /// Build the ordered visible `DataColumn` list including unhidden pinned columns.
    #[must_use]
    pub fn visible_columns(
        &self,
        total_columns: usize,
        map_position: impl Fn(usize) -> usize,
        default_width: impl Fn(usize) -> NonZeroU32,
    ) -> Vec<DataColumn> {
        let end = self
            .first_column
            .saturating_add(self.visible_column_count)
            .min(total_columns);
        let mut sources = Vec::new();
        for position in self.first_column..end {
            let source = map_position(self.source_column(position));
            if self.is_column_visible(source) && !sources.contains(&source) {
                sources.push(source);
            }
        }
        for &pinned in &self.pinned_columns {
            if pinned < total_columns && self.is_column_visible(pinned) && !sources.contains(&pinned)
            {
                sources.push(pinned);
            }
        }
        sources
            .into_iter()
            .map(|source| DataColumn {
                source,
                width: self.column_width(source, default_width(source)),
            })
            .collect()
    }

    /// Return the first visible row index in the vertical viewport.
    #[must_use]
    pub const fn scroll_start(&self) -> usize {
        self.scroll_start
    }

    /// Request the viewport to jump to `index`, clamped within `row_count`.
    pub fn reveal_row(&mut self, index: usize, row_count: usize) {
        self.scroll_start = index.min(row_count.saturating_sub(1));
        self.jump_to_scroll = true;
    }

    /// Accept a scroll viewport update and return `true` if the start row changed.
    pub fn update_viewport(&mut self, row_count: usize, range: VirtualListViewport) -> bool {
        if range.first() >= row_count || self.scroll_start == range.first() {
            return false;
        }
        self.scroll_start = range.first();
        self.jump_to_scroll = false;
        true
    }

    /// Build a configured `DataTableWindow` synced with the current scroll position.
    #[must_use]
    pub fn window(
        &self,
        name: impl Into<Cow<'static, str>>,
        row_count: usize,
        visible_rows: NonZeroUsize,
        row_height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> DataTableWindow {
        let mut table = DataTableWindow::new(name, row_count, visible_rows, row_height, action);
        if self.jump_to_scroll {
            table.reveal(self.scroll_start);
        } else if let Some(range) =
            VirtualListViewport::new(self.scroll_start, self.scroll_start + visible_rows.get())
        {
            table.scroll(range);
        }
        table
    }
}

/// A column keeps its source index when a user changes the display order.
#[derive(Clone, Copy, Debug)]
pub struct DataColumn {
    /// The index in the data source.
    pub source: usize,
    /// The displayed width in pixels.
    pub width: NonZeroU32,
}

impl DataColumn {
    /// Apply the same width to the heading and each cell.
    #[must_use]
    pub fn cell(
        self,
        button: impl core::borrow::Borrow<Button>,
        enabled: bool,
        height: NonZeroU32,
    ) -> Html {
        let mut cell = button.borrow().render(enabled);
        cell.attributes
            .push(("width".into(), self.width.to_string().into()));
        cell.attributes
            .push(("height".into(), height.to_string().into()));
        cell
    }
}

/// A table that requests rows by position and keeps the same key for each record.
#[derive(Clone, Debug)]
pub struct DataTableWindow {
    list: VirtualList,
    count: usize,
}

impl DataTableWindow {
    /// Set the viewport name, total row count, visible row limit, row height and range action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        count: usize,
        limit: NonZeroUsize,
        height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let action = action.into();
        Self {
            list: VirtualList::new(name, limit, action.clone()).with_viewport(height, action),
            count,
        }
    }

    /// Use the range from the most recent scroll event.
    pub fn scroll(&mut self, range: VirtualListViewport) {
        self.list.update_range(self.count, range);
    }

    /// Reveal this row without allocating the other rows.
    pub fn reveal(&mut self, index: usize) -> bool {
        if index >= self.count {
            return false;
        }
        self.list.start = index.min(self.count.saturating_sub(self.list.length.get()));
        self.list.jump = Some(self.list.start);
        self.list.viewport_length = None;
        true
    }

    /// Get the source positions that the next render visits.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.list.visible_range(self.count)
    }

    /// Render a row with a named selection control and its visible cells.
    #[must_use]
    pub fn row(name: String, cells: impl IntoIterator<Item = Html>, striped: bool) -> Html {
        let mut row = named("Stack", name, None);
        row.attributes.push(("axis".into(), "horizontal".into()));
        let classes = if striped {
            "static-table-row data-table-stripe"
        } else {
            "static-table-row"
        };
        row.attributes.push(("class".into(), classes.into()));
        row.children.extend(cells);
        row
    }

    /// Build the table body from the visible source positions.
    #[must_use]
    pub fn render(&self, row: impl Fn(usize) -> Html) -> Html {
        self.list.render_window(self.count, row)
    }
}
