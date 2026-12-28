//! Keep collection selection by row key while bounded pages move.

use core::{fmt, num::NonZeroUsize, str::FromStr};

/// Marks a measured viewport with a vertical scrollbar.
pub const SCROLLBAR_VERTICAL_CLASS: &str = "scrollbar-vertical";
/// Marks a measured viewport with a horizontal scrollbar.
pub const SCROLLBAR_HORIZONTAL_CLASS: &str = "scrollbar-horizontal";
/// Marks a measured viewport with scrollbars on both axes.
pub const SCROLLBAR_BOTH_CLASS: &str = "scrollbar-both";
/// Place the horizontal scrollbar above the content.
pub const SCROLLBAR_TOP_CLASS: &str = "scrollbar-top";
/// Place the vertical scrollbar to the left of the content.
pub const SCROLLBAR_LEFT_CLASS: &str = "scrollbar-left";
/// Hide scrollbars at rest and show them during hover, scroll, or drag.
pub const SCROLLBAR_AUTO_HIDE_CLASS: &str = "scrollbar-auto-hide";

/// Keep the current named row at its viewport position across desktop frame updates.
pub const PRESERVE_VIEWPORT_CLASS: &str = "preserve-viewport";

/// Render a bounded range against a larger desktop scroll region.
pub const VIRTUAL_VIEWPORT_CLASS: &str = "virtual-viewport-";

/// Move a named desktop scroll region to an application-selected row.
pub const VIRTUAL_JUMP_CLASS: &str = "virtual-jump-";

/// Center a row vertically inside a virtual scroll region.
pub const VIRTUAL_CENTER_CLASS: &str = "virtual-jump-center-";

/// Scroll a virtual scroll region to its bottom edge.
pub const VIRTUAL_BOTTOM_CLASS: &str = "virtual-jump-bottom-";

/// Mark a list viewport that handles list keyboard shortcuts.
pub const LIST_VIEWPORT_CLASS: &str = "list-viewport";

/// Mark a list row that participates in keyboard navigation and context menus.
pub const LIST_RECORD_CLASS: &str = "list-record";

/// Mark a draggable list row and drop target.
pub const LIST_DRAGGABLE_CLASS: &str = "list-row-draggable";

/// A nonempty half-open range of rows requested by a list viewport.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VirtualListViewport {
    first: usize,
    end: usize,
}

impl VirtualListViewport {
    /// Create a range from its first row and exclusive end.
    #[must_use]
    pub const fn new(first: usize, end: usize) -> Option<Self> {
        if first < end {
            Some(Self { first, end })
        } else {
            None
        }
    }

    /// Return the first row in the range.
    #[must_use]
    pub const fn first(self) -> usize {
        self.first
    }

    /// Return the exclusive end of the range.
    #[must_use]
    pub const fn end(self) -> usize {
        self.end
    }
}

/// The desktop action did not contain a valid viewport range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidVirtualListViewport;

impl fmt::Display for InvalidVirtualListViewport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Expected a nonempty virtual list viewport range")
    }
}

impl core::error::Error for InvalidVirtualListViewport {}

impl fmt::Display for VirtualListViewport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.first, self.end)
    }
}

impl FromStr for VirtualListViewport {
    type Err = InvalidVirtualListViewport;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (first, end) = value.split_once(':').ok_or(InvalidVirtualListViewport)?;
        if !first.bytes().all(|byte| byte.is_ascii_digit())
            || !end.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(InvalidVirtualListViewport);
        }
        let first = first.parse().map_err(|_| InvalidVirtualListViewport)?;
        let end = end.parse().map_err(|_| InvalidVirtualListViewport)?;
        Self::new(first, end).ok_or(InvalidVirtualListViewport)
    }
}

/// Selection and presentation state for one collection.
#[derive(Clone, Copy, Debug)]
pub struct Rows<K> {
    page_size: NonZeroUsize,
    start: usize,
    selected: Option<K>,
}

impl<K: Copy + Eq> Rows<K> {
    /// Start at the first page with no selected row.
    #[must_use]
    pub const fn new(page_size: NonZeroUsize) -> Self {
        Self {
            page_size,
            start: 0,
            selected: None,
        }
    }

    /// Return the bounded page in the current order.
    #[must_use]
    pub fn visible<'a>(&self, items: &'a [K]) -> &'a [K] {
        let start = self.start.min(items.len());
        let end = start.saturating_add(self.page_size.get()).min(items.len());
        &items[start..end]
    }

    /// The selected row key, even when it is outside the visible page.
    #[must_use]
    pub const fn selected(&self) -> Option<K> {
        self.selected
    }

    /// Select an existing visible row and report whether the key changed.
    pub fn select(&mut self, items: &[K], key: K) -> bool {
        if self.selected == Some(key) || !self.visible(items).contains(&key) {
            return false;
        }
        self.selected = Some(key);
        true
    }

    /// Show the first page without changing the selection.
    pub const fn first_page(&mut self) {
        self.start = 0;
    }

    /// Show the next page if it exists, without changing the selection.
    pub fn next_page(&mut self, items: &[K]) {
        let next = self.start.saturating_add(self.page_size.get());
        if next < items.len() {
            self.start = next;
        }
    }

    /// Show the previous page without changing the selection.
    pub const fn previous_page(&mut self) {
        self.start = self.start.saturating_sub(self.page_size.get());
    }

    /// Show the page that contains an item without changing the selection.
    pub fn reveal(&mut self, items: &[K], key: K) {
        if let Some(index) = items.iter().position(|item| *item == key) {
            self.start = index / self.page_size * self.page_size.get();
        }
    }

    /// Show the selected row in its current position if it still exists.
    pub fn reveal_selection(&mut self, items: &[K]) {
        if let Some(selected) = self.selected {
            self.reveal(items, selected);
        }
    }

    /// Move to the next row in the current order and reveal it.
    pub fn select_next(&mut self, items: &[K]) {
        if let Some(next) = self
            .selection_index(items)
            .and_then(|index| items.get(index + 1))
        {
            self.selected = Some(*next);
            self.reveal_selection(items);
        }
    }

    fn selection_index(&self, items: &[K]) -> Option<usize> {
        self.selected
            .and_then(|selected| items.iter().position(|item| *item == selected))
    }
}
