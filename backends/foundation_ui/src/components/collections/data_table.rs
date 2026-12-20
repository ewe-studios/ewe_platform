//! Render only the visible portion of a table with named rows and cells.

use super::{
    named, Button, Html, NonZeroU32, NonZeroUsize, Range, ToString, VirtualList,
    VirtualListViewport,
};
use alloc::{borrow::Cow, string::String};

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
