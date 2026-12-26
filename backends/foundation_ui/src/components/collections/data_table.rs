//! Render only the visible portion of a table with named rows and cells.

use super::{
    Button, Html, HtmlText, Icon, NonZeroU32, NonZeroUsize, Range, ToString, VirtualList,
    VirtualListViewport, named, text,
};
use crate::components::collections::ScrollbarAxis;
use alloc::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec,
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
    pub const fn set_sort(&mut self, column: Option<usize>, direction: DataTableSortDirection) {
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
    pub fn page_columns(&mut self, delta: isize, min_column: usize, total_columns: usize) -> bool {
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
            if pinned < total_columns
                && self.is_column_visible(pinned)
                && !sources.contains(&pinned)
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

/// Row density preset for `DataTableGrid`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DataTableSize {
    /// Extra-small 26px rows.
    XSmall,
    /// Small 30px rows.
    Small,
    /// Default 32px rows.
    #[default]
    Medium,
    /// Large 40px rows.
    Large,
    /// Explicit pixel row height.
    Custom(NonZeroU32),
}

const ROW_HEIGHT_XS: NonZeroU32 = NonZeroU32::new(26).unwrap();
const ROW_HEIGHT_SM: NonZeroU32 = NonZeroU32::new(30).unwrap();
const ROW_HEIGHT_MD: NonZeroU32 = NonZeroU32::new(32).unwrap();
const ROW_HEIGHT_LG: NonZeroU32 = NonZeroU32::new(40).unwrap();
const DEFAULT_COL_WIDTH: NonZeroU32 = NonZeroU32::new(100).unwrap();
const DEFAULT_VISIBLE_LIMIT: NonZeroUsize = NonZeroUsize::new(40).unwrap();

impl DataTableSize {
    /// Return the row height in logical pixels.
    #[must_use]
    pub const fn row_height(self) -> NonZeroU32 {
        match self {
            Self::XSmall => ROW_HEIGHT_XS,
            Self::Small => ROW_HEIGHT_SM,
            Self::Medium => ROW_HEIGHT_MD,
            Self::Large => ROW_HEIGHT_LG,
            Self::Custom(height) => height,
        }
    }

    /// Return the cell padding and font-size utility class for this preset.
    #[must_use]
    pub const fn cell_class(self) -> &'static str {
        match self {
            Self::XSmall => "kit-dt-cell-xs",
            Self::Small => "kit-dt-cell-sm",
            Self::Medium | Self::Custom(_) => "kit-dt-cell-md",
            Self::Large => "kit-dt-cell-lg",
        }
    }

    /// Return the text size utility class for this preset.
    #[must_use]
    pub const fn text_class(self) -> &'static str {
        match self {
            Self::XSmall => "kit-dt-text-xs",
            Self::Small | Self::Medium | Self::Custom(_) => "kit-dt-text-sm",
            Self::Large => "kit-dt-text-base",
        }
    }

    /// Return the human-readable size label.
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::XSmall => String::from("XSmall"),
            Self::Small => String::from("Small"),
            Self::Medium => String::from("Medium"),
            Self::Large => String::from("Large"),
            Self::Custom(height) => format!("{}px", height.get()),
        }
    }
}

/// Horizontal text alignment inside a `DataTableGrid` column.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DataTableAlign {
    /// Align cell text to the leading edge.
    #[default]
    Left,
    /// Center cell text inside the cell width.
    Center,
    /// Align cell text to the trailing edge.
    Right,
}

/// Sort state shown in a column header.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DataTableColumnSort {
    /// Column cannot be sorted.
    #[default]
    None,
    /// Column can be sorted and shows the neutral indicator.
    Default,
    /// Column sorts in ascending order.
    Ascending,
    /// Column sorts in descending order.
    Descending,
}

/// Edge where a pinned column stays fixed during horizontal scroll.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataTableColumnFixed {
    /// Pin the column to the leading edge.
    Left,
    /// Pin the column to the trailing edge.
    Right,
}

/// Column specification for `DataTableGrid`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataTableColumnSpec {
    /// Stable column identifier.
    pub key: Cow<'static, str>,
    /// Header label text.
    pub title: Cow<'static, str>,
    /// Column width in logical pixels.
    pub width: NonZeroU32,
    /// Horizontal alignment for header and body cells.
    pub align: DataTableAlign,
    /// Sort indicator state.
    pub sort: DataTableColumnSort,
    /// Optional fixed-edge pinning.
    pub fixed: Option<DataTableColumnFixed>,
    /// Whether the resize hairline renders on the trailing edge.
    pub resizable: bool,
    /// Whether clicking selects the column or its cells.
    pub selectable: bool,
    /// Whether the outer cell drops default table padding.
    pub zero_padding: bool,
}

impl DataTableColumnSpec {
    /// Build a left-aligned scrollable 100px column.
    #[must_use]
    pub fn new(key: impl Into<Cow<'static, str>>, title: impl Into<Cow<'static, str>>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: DEFAULT_COL_WIDTH,
            align: DataTableAlign::Left,
            sort: DataTableColumnSort::None,
            fixed: None,
            resizable: true,
            selectable: true,
            zero_padding: false,
        }
    }

    /// Set the column width in logical pixels.
    #[must_use]
    pub const fn with_width(mut self, width: NonZeroU32) -> Self {
        self.width = width;
        self
    }

    /// Align text to the trailing edge.
    #[must_use]
    pub const fn text_right(mut self) -> Self {
        self.align = DataTableAlign::Right;
        self
    }

    /// Align text to the center.
    #[must_use]
    pub const fn text_center(mut self) -> Self {
        self.align = DataTableAlign::Center;
        self
    }

    /// Enable sorting with the neutral indicator.
    #[must_use]
    pub const fn sortable(mut self) -> Self {
        self.sort = DataTableColumnSort::Default;
        self
    }

    /// Set an explicit sort indicator state.
    #[must_use]
    pub const fn with_sort(mut self, sort: DataTableColumnSort) -> Self {
        self.sort = sort;
        self
    }

    /// Pin the column to the left or right edge.
    #[must_use]
    pub const fn fixed(mut self, side: DataTableColumnFixed) -> Self {
        self.fixed = Some(side);
        self
    }

    /// Control whether the column shows a resize hairline.
    #[must_use]
    pub const fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Remove outer cell padding so the cell content fills the cell box.
    #[must_use]
    pub const fn zero_padding(mut self) -> Self {
        self.zero_padding = true;
        self
    }
}

/// Spanning label for one group-header row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataTableGroupCell {
    /// Group label text.
    pub label: Cow<'static, str>,
    /// Number of leaf columns covered by this group.
    pub span: usize,
}

impl DataTableGroupCell {
    /// Create a group header entry.
    #[must_use]
    pub fn new(label: impl Into<Cow<'static, str>>, span: usize) -> Self {
        Self {
            label: label.into(),
            span,
        }
    }
}

/// Asset paths used by `DataTableGrid` headers and empty state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataTableIcons {
    /// Unsorted dual-chevron icon.
    pub sort_default: Cow<'static, str>,
    /// Ascending sort icon.
    pub sort_asc: Cow<'static, str>,
    /// Descending sort icon.
    pub sort_desc: Cow<'static, str>,
    /// Empty-state icon.
    pub empty: Cow<'static, str>,
}

impl Default for DataTableIcons {
    fn default() -> Self {
        Self {
            sort_default: Cow::Borrowed("/explorer-media/chevrons-up-down.svg"),
            sort_asc: Cow::Borrowed("/explorer-media/chevron-up.svg"),
            sort_desc: Cow::Borrowed("/explorer-media/chevron-down.svg"),
            empty: Cow::Borrowed("/explorer-media/inbox.svg"),
        }
    }
}

/// Rendered cell payload for one `(row, column)` coordinate.
#[derive(Clone, Debug)]
pub struct DataTableCellContent {
    /// Inner cell element.
    pub content: Html,
    /// Extra utility classes applied to the cell box.
    pub cell_class: Cow<'static, str>,
}

impl DataTableCellContent {
    /// Wrap a cell element without extra background classes.
    #[must_use]
    pub const fn new(content: Html) -> Self {
        Self {
            content,
            cell_class: Cow::Borrowed(""),
        }
    }

    /// Attach extra utility classes to the cell box.
    #[must_use]
    pub fn with_cell_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.cell_class = class.into();
        self
    }
}

struct HeaderBandSpec {
    band: Range<usize>,
    leaf_cols: Range<usize>,
    skip_leading: usize,
    class: &'static str,
    width: Option<u32>,
    height: u32,
    draw_trailing_border: bool,
}

#[derive(Clone, Copy, Debug)]
struct GridFlags(u16);

impl GridFlags {
    const STRIPED: u16 = 1 << 0;
    const BORDERED: u16 = 1 << 1;
    const ROW_HEADER: u16 = 1 << 2;
    const LOADING: u16 = 1 << 3;
    const FIXED_COLUMNS: u16 = 1 << 4;
    const SORTABLE: u16 = 1 << 5;
    const CELL_SELECTABLE: u16 = 1 << 6;
    const ROW_SELECTABLE: u16 = 1 << 7;
    const COL_SELECTABLE: u16 = 1 << 8;
    const ATTACH_STATE: u16 = 1 << 9;

    const DEFAULT: Self = Self(
        Self::BORDERED
            | Self::FIXED_COLUMNS
            | Self::SORTABLE
            | Self::ROW_SELECTABLE
            | Self::COL_SELECTABLE,
    );

    const fn has(self, mask: u16) -> bool {
        (self.0 & mask) != 0
    }

    const fn set(&mut self, mask: u16, enabled: bool) {
        if enabled {
            self.0 |= mask;
        } else {
            self.0 &= !mask;
        }
    }
}

/// Render a virtualized `DataTableGrid` with fixed columns, group headers, and sorting.
#[derive(Clone, Debug)]
pub struct DataTableGrid<'a> {
    id: Cow<'static, str>,
    viewport_id: Cow<'static, str>,
    action: Cow<'static, str>,
    viewport_action: Cow<'static, str>,
    columns: &'a [DataTableColumnSpec],
    group_headers: &'a [Vec<DataTableGroupCell>],
    rows_count: usize,
    size: DataTableSize,
    header_row_height: Option<NonZeroU32>,
    flags: GridFlags,
    first_scrollable_col: usize,
    scroll_start: usize,
    viewport_length: Option<NonZeroUsize>,
    visible_limit: NonZeroUsize,
    selection: DataTableSelection,
    icons: DataTableIcons,
}

impl<'a> DataTableGrid<'a> {
    /// Create a grid bound to `id`, columns, row count, and interaction action.
    #[must_use]
    pub fn new(
        id: impl Into<Cow<'static, str>>,
        columns: &'a [DataTableColumnSpec],
        rows_count: usize,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let id = id.into();
        let viewport_id = Cow::Owned(format!("{id}-viewport"));
        let action = action.into();
        Self {
            id,
            viewport_id,
            viewport_action: action.clone(),
            action,
            columns,
            group_headers: &[],
            rows_count,
            size: DataTableSize::Medium,
            header_row_height: None,
            flags: GridFlags::DEFAULT,
            first_scrollable_col: 0,
            scroll_start: 0,
            viewport_length: None,
            visible_limit: DEFAULT_VISIBLE_LIMIT,
            selection: DataTableSelection::None,
            icons: DataTableIcons::default(),
        }
    }

    /// Set the viewport element id and action reference.
    #[must_use]
    pub fn with_viewport(
        mut self,
        viewport_id: impl Into<Cow<'static, str>>,
        viewport_action: impl Into<Cow<'static, str>>,
        scroll_start: usize,
        viewport_length: Option<NonZeroUsize>,
    ) -> Self {
        self.viewport_id = viewport_id.into();
        self.viewport_action = viewport_action.into();
        self.scroll_start = scroll_start;
        self.viewport_length = viewport_length;
        self
    }

    /// Attach group header rows above the leaf headers.
    #[must_use]
    pub const fn with_group_headers(mut self, groups: &'a [Vec<DataTableGroupCell>]) -> Self {
        self.group_headers = groups;
        self
    }

    /// Set row density preset.
    #[must_use]
    pub const fn with_size(mut self, size: DataTableSize) -> Self {
        self.size = size;
        self
    }

    /// Override header row height in logical pixels.
    #[must_use]
    pub const fn with_header_row_height(mut self, height: Option<NonZeroU32>) -> Self {
        self.header_row_height = height;
        self
    }

    /// Enable alternating row background shading.
    #[must_use]
    pub const fn with_striped(mut self, striped: bool) -> Self {
        self.flags.set(GridFlags::STRIPED, striped);
        self
    }

    /// Toggle outer border framing.
    #[must_use]
    pub const fn with_bordered(mut self, bordered: bool) -> Self {
        self.flags.set(GridFlags::BORDERED, bordered);
        self
    }

    /// Toggle leading row-header selector column.
    #[must_use]
    pub const fn with_row_header(mut self, row_header: bool) -> Self {
        self.flags.set(GridFlags::ROW_HEADER, row_header);
        self
    }

    /// Toggle loading skeleton view.
    #[must_use]
    pub const fn with_loading(mut self, loading: bool) -> Self {
        self.flags.set(GridFlags::LOADING, loading);
        self
    }

    /// Enable or disable fixed column pinning.
    #[must_use]
    pub const fn with_fixed_columns(mut self, fixed: bool) -> Self {
        self.flags.set(GridFlags::FIXED_COLUMNS, fixed);
        self
    }

    /// Enable or disable column sorting controls.
    #[must_use]
    pub const fn with_sortable(mut self, sortable: bool) -> Self {
        self.flags.set(GridFlags::SORTABLE, sortable);
        self
    }

    /// Configure row, column, and cell selection flags.
    #[must_use]
    pub const fn with_selection_modes(
        mut self,
        row_selectable: bool,
        col_selectable: bool,
        cell_selectable: bool,
    ) -> Self {
        self.flags.set(GridFlags::ROW_SELECTABLE, row_selectable);
        self.flags.set(GridFlags::COL_SELECTABLE, col_selectable);
        self.flags.set(GridFlags::CELL_SELECTABLE, cell_selectable);
        self
    }

    /// Set the active selection state.
    #[must_use]
    pub const fn with_selection(mut self, selection: DataTableSelection) -> Self {
        self.selection = selection;
        self
    }

    /// Set the first visible column index inside the scrollable middle band.
    #[must_use]
    pub const fn with_first_scrollable_col(mut self, offset: usize) -> Self {
        self.first_scrollable_col = offset;
        self
    }

    /// Attach signed state markers for stateless server sessions.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.flags.set(GridFlags::ATTACH_STATE, true);
        self
    }

    /// Set custom icon asset paths.
    #[must_use]
    pub fn with_icons(mut self, icons: DataTableIcons) -> Self {
        self.icons = icons;
        self
    }

    fn split_bands(&self) -> (Range<usize>, Range<usize>, Range<usize>) {
        let total = self.columns.len();
        if !self.flags.has(GridFlags::FIXED_COLUMNS) {
            return (0..0, 0..total, total..total);
        }
        let left_end = self
            .columns
            .iter()
            .take_while(|col| col.fixed == Some(DataTableColumnFixed::Left))
            .count();
        let right_start = total
            - self.columns[left_end..]
                .iter()
                .rev()
                .take_while(|col| col.fixed == Some(DataTableColumnFixed::Right))
                .count();
        (0..left_end, left_end..right_start, right_start..total)
    }

    fn header_height(&self) -> NonZeroU32 {
        self.header_row_height
            .unwrap_or_else(|| self.size.row_height())
    }

    fn cols_width(&self, cols: Range<usize>) -> u32 {
        self.columns[cols].iter().map(|col| col.width.get()).sum()
    }

    fn render_group_band(
        &self,
        group_row: &[DataTableGroupCell],
        band: Range<usize>,
        skip_leading: usize,
        height: u32,
        draw_trailing_border: bool,
    ) -> Vec<Html> {
        let mut items = Vec::new();
        let visible_start = band.start.saturating_add(skip_leading).min(band.end);
        let mut cursor = 0usize;
        for cell in group_row {
            let group_end = cursor.saturating_add(cell.span);
            let start = cursor.max(visible_start);
            let end = group_end.min(band.end);
            cursor = group_end;
            if start >= end {
                continue;
            }
            let width = self.cols_width(start..end);
            let is_last_in_band = end == band.end;
            let border_class = if !draw_trailing_border && is_last_in_band {
                ""
            } else {
                "kit-dt-group-divider"
            };
            let mut label_el = text(HtmlText::from(cell.label.clone()));
            label_el
                .attributes
                .push(("class".into(), "kit-dt-header-text".into()));
            let mut box_el = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("width".into(), width.to_string().into()),
                    ("height".into(), height.to_string().into()),
                    (
                        "class".into(),
                        format!(
                            "kit-dt-group-cell kit-dt-justify-center {} {border_class}",
                            self.size.text_class()
                        )
                        .into(),
                    ),
                ],
                false,
            );
            box_el.children.push(label_el);
            items.push(box_el);
        }
        items
    }

    fn render_leaf_th_label(&self, col: &DataTableColumnSpec, col_ix: usize) -> Html {
        let justify_class = match col.align {
            DataTableAlign::Left => "kit-dt-justify-start",
            DataTableAlign::Center => "kit-dt-justify-center",
            DataTableAlign::Right => "kit-dt-justify-end",
        };
        let mut label = text(HtmlText::from(col.title.clone()));
        let label_class = match col.align {
            DataTableAlign::Right => "kit-dt-header-text kit-dt-align-right",
            DataTableAlign::Center => "kit-dt-header-text kit-dt-align-center",
            DataTableAlign::Left => "kit-dt-header-text",
        };
        label.attributes.push(("class".into(), label_class.into()));

        let inner_pad = if col.zero_padding {
            self.size.cell_class()
        } else {
            ""
        };
        let mut label_wrap = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                (
                    "class".into(),
                    format!("kit-dt-th-label {justify_class} {inner_pad}").into(),
                ),
            ],
            false,
        );
        label_wrap.children.push(label);

        if !(self.flags.has(GridFlags::COL_SELECTABLE) && col.selectable) {
            return label_wrap;
        }
        let mut trigger = Button::new(
            format!("{}-th-btn-{col_ix}", self.id),
            "",
            self.action.clone(),
        )
        .with_value(format!("col:{col_ix}"))
        .with_utility_classes("kit-dt-cell-btn kit-dt-th-label-wrap");
        if self.flags.has(GridFlags::ATTACH_STATE) {
            trigger = trigger.with_action_state();
        }
        let mut btn = trigger.render_with_content(label_wrap, true);
        if let Some((_, classes)) = btn
            .attributes
            .iter_mut()
            .find(|(attr, _)| attr.name() == Some("class"))
        {
            *classes =
                Cow::<'static, str>::Owned(format!("{} kit-dt-th-label-wrap", classes.as_ref()))
                    .into();
        }
        btn
    }

    fn render_leaf_th_sort_button(&self, col: &DataTableColumnSpec, col_ix: usize) -> Html {
        let (icon_src, active) = match col.sort {
            DataTableColumnSort::Ascending => (self.icons.sort_asc.clone(), true),
            DataTableColumnSort::Descending => (self.icons.sort_desc.clone(), true),
            DataTableColumnSort::Default | DataTableColumnSort::None => {
                (self.icons.sort_default.clone(), false)
            }
        };
        let icon_class = if active {
            "icon-tint kit-dt-sort-icon-active"
        } else {
            "icon-tint kit-dt-sort-icon-idle"
        };
        let sort_glyph = Icon::new(format!("{}-sort-glyph-{col_ix}", self.id), "")
            .with_size(12)
            .with_utility_classes(icon_class)
            .render(icon_src);
        let mut sort_face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                (
                    "class".into(),
                    "kit-dt-sort-face kit-dt-justify-center".into(),
                ),
            ],
            false,
        );
        sort_face.children.push(sort_glyph);
        let mut sort_btn = Button::new(
            format!("{}-sort-{col_ix}", self.id),
            "",
            self.action.clone(),
        )
        .with_value(format!("sort:{col_ix}"))
        .with_utility_classes("kit-dt-sort-btn");
        if self.flags.has(GridFlags::ATTACH_STATE) {
            sort_btn = sort_btn.with_action_state();
        }
        sort_btn.render_with_content(sort_face, true)
    }

    fn render_leaf_th(&self, col_ix: usize, height: u32) -> Html {
        let col = &self.columns[col_ix];
        let is_selected = self.flags.has(GridFlags::COL_SELECTABLE)
            && col.selectable
            && self.selection == DataTableSelection::Column(col_ix);
        let mut cell_classes = format!(
            "kit-dt-th {} {}",
            self.size.text_class(),
            if col.zero_padding {
                "kit-dt-cell-zero"
            } else {
                self.size.cell_class()
            }
        );
        if !col.zero_padding && col.width.get() <= 60 {
            cell_classes.push_str(" kit-dt-th-compact");
        }
        if is_selected {
            cell_classes.push_str(" kit-dt-selected");
        }
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-th-{col_ix}", self.id).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("width".into(), col.width.to_string().into()),
                ("height".into(), height.to_string().into()),
                ("class".into(), cell_classes.into()),
            ],
            false,
        );
        row.children.push(self.render_leaf_th_label(col, col_ix));
        if self.flags.has(GridFlags::SORTABLE) && col.sort != DataTableColumnSort::None {
            row.children
                .push(self.render_leaf_th_sort_button(col, col_ix));
        }
        if col.resizable {
            let hairline = Html::view_element(
                "Stack",
                vec![("class".into(), "kit-dt-resize-hairline".into())],
                false,
            );
            row.children.push(hairline);
        }
        row
    }

    fn render_header_band(&self, spec: HeaderBandSpec) -> Html {
        let mut attrs = Vec::new();
        if let Some(w) = spec.width {
            attrs.push(("width".into(), w.to_string().into()));
        }
        attrs.push(("class".into(), spec.class.into()));
        let mut col_stack = Html::view_element("Stack", attrs, false);

        for group_row in self.group_headers {
            let mut grow = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("height".into(), spec.height.to_string().into()),
                    ("class".into(), "kit-dt-header-row".into()),
                ],
                false,
            );
            grow.children.extend(self.render_group_band(
                group_row,
                spec.band.clone(),
                spec.skip_leading,
                spec.height,
                spec.draw_trailing_border,
            ));
            col_stack.children.push(grow);
        }

        let mut leaf = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("height".into(), spec.height.to_string().into()),
                ("class".into(), "kit-dt-header-row".into()),
            ],
            false,
        );
        leaf.children.extend(
            spec.leaf_cols
                .map(|ix| self.render_leaf_th(ix, spec.height)),
        );
        col_stack.children.push(leaf);
        col_stack
    }

    fn render_header(&self) -> Html {
        let (left_band, scroll_band, right_band) = self.split_bands();
        let h = self.header_height().get();
        let scroll_start = scroll_band
            .start
            .saturating_add(self.first_scrollable_col)
            .min(scroll_band.end);
        // Render a bounded window of scrollable columns so wide rows overflow cleanly.
        let max_scroll_cols = scroll_start.saturating_add(10).min(scroll_band.end);
        let has_row_header =
            self.flags.has(GridFlags::CELL_SELECTABLE) && self.flags.has(GridFlags::ROW_HEADER);

        let mut header = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-header", self.id).into()),
                ("axis".into(), "horizontal".into()),
                ("class".into(), "kit-dt-header".into()),
            ],
            false,
        );

        if has_row_header {
            let row_count = 1 + self.group_headers.len();
            let total_h = h * u32::try_from(row_count).unwrap_or(1);
            let rh = Html::view_element(
                "Stack",
                vec![
                    ("height".into(), total_h.to_string().into()),
                    ("class".into(), "kit-dt-row-header kit-dt-header-row".into()),
                ],
                false,
            );
            header.children.push(rh);
        }

        if !left_band.is_empty() {
            let left_w = self.cols_width(left_band.clone());
            header
                .children
                .push(self.render_header_band(HeaderBandSpec {
                    band: left_band.clone(),
                    leaf_cols: left_band,
                    skip_leading: 0,
                    class: "kit-dt-fixed-left",
                    width: Some(left_w),
                    height: h,
                    draw_trailing_border: false,
                }));
        }

        header
            .children
            .push(self.render_header_band(HeaderBandSpec {
                band: scroll_band,
                leaf_cols: scroll_start..max_scroll_cols,
                skip_leading: self.first_scrollable_col,
                class: "kit-dt-scroll-band",
                width: None,
                height: h,
                draw_trailing_border: true,
            }));

        if !right_band.is_empty() {
            let right_w = self.cols_width(right_band.clone());
            header
                .children
                .push(self.render_header_band(HeaderBandSpec {
                    band: right_band.clone(),
                    leaf_cols: right_band,
                    skip_leading: 0,
                    class: "kit-dt-fixed-right",
                    width: Some(right_w),
                    height: h,
                    draw_trailing_border: false,
                }));
        }

        header
    }

    fn render_body_cell(
        &self,
        row_ix: usize,
        col_ix: usize,
        row_h: u32,
        cell_fn: &impl Fn(usize, usize) -> DataTableCellContent,
    ) -> Html {
        let col = &self.columns[col_ix];
        let payload = cell_fn(row_ix, col_ix);
        let is_col_selected = self.flags.has(GridFlags::COL_SELECTABLE)
            && col.selectable
            && self.selection == DataTableSelection::Column(col_ix);
        let is_cell_selected = self.flags.has(GridFlags::CELL_SELECTABLE)
            && col.selectable
            && self.selection == DataTableSelection::Cell(row_ix, col_ix);

        let pad_class = if col.zero_padding {
            "kit-dt-cell-zero"
        } else {
            self.size.cell_class()
        };
        let mut classes = format!(
            "kit-dt-td {} {pad_class} {}",
            self.size.text_class(),
            payload.cell_class
        );
        if is_col_selected {
            classes.push_str(" kit-dt-selected");
        }
        if is_cell_selected {
            classes.push_str(" kit-dt-cell-selected");
        }

        let justify_class = match col.align {
            DataTableAlign::Left => "kit-dt-justify-start",
            DataTableAlign::Center => "kit-dt-justify-center",
            DataTableAlign::Right => "kit-dt-justify-end",
        };
        let mut content_wrap = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("width".into(), col.width.to_string().into()),
                ("height".into(), row_h.to_string().into()),
                ("class".into(), format!("{classes} {justify_class}").into()),
            ],
            false,
        );
        content_wrap.children.push(payload.content);

        if self.flags.has(GridFlags::CELL_SELECTABLE) && col.selectable {
            let mut btn = Button::new(
                format!("{}-cell-{row_ix}-{col_ix}", self.id),
                "",
                self.action.clone(),
            )
            .with_value(format!("cell:{row_ix}:{col_ix}"))
            .with_utility_classes("kit-dt-cell-btn");
            if self.flags.has(GridFlags::ATTACH_STATE) {
                btn = btn.with_action_state();
            }
            let mut el = btn.render_with_content(content_wrap, true);
            el.attributes
                .push(("width".into(), col.width.to_string().into()));
            el.attributes
                .push(("height".into(), row_h.to_string().into()));
            return el;
        }

        content_wrap
    }

    fn render_body_row(
        &self,
        row_ix: usize,
        row_h: u32,
        cell_fn: &impl Fn(usize, usize) -> DataTableCellContent,
    ) -> Html {
        let (left_band, scroll_band, right_band) = self.split_bands();
        let scroll_start = scroll_band
            .start
            .saturating_add(self.first_scrollable_col)
            .min(scroll_band.end);
        let max_scroll_cols = scroll_start.saturating_add(10).min(scroll_band.end);
        let has_row_header =
            self.flags.has(GridFlags::CELL_SELECTABLE) && self.flags.has(GridFlags::ROW_HEADER);
        let is_row_selected = self.flags.has(GridFlags::ROW_SELECTABLE)
            && self.selection == DataTableSelection::Row(row_ix);
        let is_striped = self.flags.has(GridFlags::STRIPED) && row_ix % 2 == 1;

        let mut row_classes = String::from("kit-dt-row");
        if is_striped {
            row_classes.push_str(" kit-dt-row-striped");
        }
        if is_row_selected {
            row_classes.push_str(" kit-dt-selected");
        }

        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-row-{row_ix}", self.id).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("height".into(), row_h.to_string().into()),
                ("class".into(), row_classes.into()),
            ],
            false,
        );

        if has_row_header {
            let mut rh_btn =
                Button::new(format!("{}-rh-{row_ix}", self.id), "", self.action.clone())
                    .with_value(format!("row:{row_ix}"))
                    .with_utility_classes("kit-dt-row-header kit-dt-cell-btn");
            if self.flags.has(GridFlags::ATTACH_STATE) {
                rh_btn = rh_btn.with_action_state();
            }
            let mut rh = rh_btn.render(self.flags.has(GridFlags::ROW_SELECTABLE));
            rh.attributes
                .push(("height".into(), row_h.to_string().into()));
            row.children.push(rh);
        }

        if !left_band.is_empty() {
            let left_w = self.cols_width(left_band.clone());
            let mut left = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("width".into(), left_w.to_string().into()),
                    ("height".into(), row_h.to_string().into()),
                    ("class".into(), "kit-dt-fixed-left".into()),
                ],
                false,
            );
            left.children.extend(
                left_band.map(|col_ix| self.render_body_cell(row_ix, col_ix, row_h, cell_fn)),
            );
            row.children.push(left);
        }

        let mut mid = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("height".into(), row_h.to_string().into()),
                ("class".into(), "kit-dt-scroll-band".into()),
            ],
            false,
        );
        mid.children.extend(
            (scroll_start..max_scroll_cols)
                .map(|col_ix| self.render_body_cell(row_ix, col_ix, row_h, cell_fn)),
        );
        row.children.push(mid);

        if !right_band.is_empty() {
            let right_w = self.cols_width(right_band.clone());
            let mut right = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("width".into(), right_w.to_string().into()),
                    ("height".into(), row_h.to_string().into()),
                    ("class".into(), "kit-dt-fixed-right".into()),
                ],
                false,
            );
            right.children.extend(
                right_band.map(|col_ix| self.render_body_cell(row_ix, col_ix, row_h, cell_fn)),
            );
            row.children.push(right);
        }

        row
    }

    fn render_loading_view(&self, row_h: u32) -> Html {
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-loading", self.id).into()),
                ("class".into(), "kit-dt-loading".into()),
            ],
            false,
        );
        for ix in 0..8 {
            let mut row = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("height".into(), row_h.to_string().into()),
                    ("class".into(), "kit-dt-loading-row".into()),
                ],
                false,
            );
            for col_ix in 0..6 {
                let bar = crate::components::overlays::Skeleton::new(
                    format!("{}-skeleton-{ix}-{col_ix}", self.id),
                    "",
                )
                .with_variant(crate::components::overlays::SkeletonVariant::Text)
                .with_height("14")
                .with_utility_classes("kit-dt-skeleton-bar")
                .render(None);
                row.children.push(bar);
            }
            container.children.push(row);
        }
        container
    }

    fn render_empty_view(&self) -> Html {
        let icon = Icon::new(format!("{}-empty-icon", self.id), "")
            .with_size(48)
            .with_utility_classes("icon-tint kit-dt-empty-icon")
            .render(self.icons.empty.clone());
        let mut box_el = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-empty", self.id).into()),
                ("align".into(), "center".into()),
                ("class".into(), "kit-dt-empty kit-dt-justify-center".into()),
            ],
            false,
        );
        box_el.children.push(icon);
        box_el
    }

    /// Render the complete `DataTableGrid` frame, header, and body.
    #[must_use]
    pub fn render(&self, cell_fn: impl Fn(usize, usize) -> DataTableCellContent) -> Html {
        let row_h = self.size.row_height();
        let frame_class = if self.flags.has(GridFlags::BORDERED) {
            "kit-dt-frame kit-dt-frame-bordered"
        } else {
            "kit-dt-frame"
        };
        let mut frame = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.id.clone().into()),
                ("class".into(), frame_class.into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );

        frame.children.push(self.render_header());

        if self.flags.has(GridFlags::LOADING) {
            frame.children.push(self.render_loading_view(row_h.get()));
        } else if self.rows_count == 0 {
            frame.children.push(self.render_empty_view());
        } else {
            let mut list = VirtualList::new(
                self.viewport_id.clone(),
                self.visible_limit,
                self.action.clone(),
            )
            .with_viewport(row_h, self.viewport_action.clone())
            .with_axis(ScrollbarAxis::Vertical)
            .with_auto_hide_scrollbars(true)
            .with_utility_classes("kit-dt-vscroll");
            if self.flags.has(GridFlags::ATTACH_STATE) {
                list = list.with_action_state();
            }
            if let Some(len) = self.viewport_length {
                let end = self
                    .scroll_start
                    .saturating_add(len.get())
                    .min(self.rows_count);
                if let Some(range) = VirtualListViewport::new(self.scroll_start, end) {
                    list.update_range(self.rows_count, range);
                }
            } else if self.scroll_start > 0 {
                list.jump_to_row(self.rows_count, self.scroll_start);
            }
            frame
                .children
                .push(list.render_range(self.rows_count, |row_ix| {
                    self.render_body_row(row_ix, row_h.get(), &cell_fn)
                }));
        }

        frame
    }
}
