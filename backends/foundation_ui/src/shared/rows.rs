//! Keep collection selection by row key while bounded pages move.

use core::num::NonZeroUsize;

/// Keep the current named row at its viewport position across desktop frame updates.
pub const PRESERVE_VIEWPORT_CLASS: &str = "preserve-viewport";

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
