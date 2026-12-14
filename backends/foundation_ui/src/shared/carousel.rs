//! Keep the current item when image loading fails.

/// The selected position in an ordered set of media items.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CarouselState {
    index: usize,
}

impl CarouselState {
    /// Return the current position if the collection contains that item.
    #[must_use]
    pub const fn current(self, length: usize) -> Option<usize> {
        if self.index < length {
            Some(self.index)
        } else {
            None
        }
    }

    /// Move one position back and report a change.
    pub fn previous(&mut self) -> bool {
        let Some(index) = self.index.checked_sub(1) else {
            return false;
        };
        self.index = index;
        true
    }

    /// Move one position forward if the next item exists.
    pub fn next(&mut self, length: usize) -> bool {
        let index = self.index.saturating_add(1);
        if index >= length {
            return false;
        }
        self.index = index;
        true
    }
}
