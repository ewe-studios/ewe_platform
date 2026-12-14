//! Keep the current item when image loading fails.

/// Mark a carousel with a horizontal item order.
pub const CAROUSEL_HORIZONTAL_CLASS: &str = "carousel-horizontal";
/// Mark a carousel with a vertical item order.
pub const CAROUSEL_VERTICAL_CLASS: &str = "carousel-vertical";
/// Mark the group with the two adjacent-item controls.
pub const CAROUSEL_NAVIGATION_CLASS: &str = "carousel-navigation";
/// Mark the command that selects the previous item.
pub const CAROUSEL_PREVIOUS_CLASS: &str = "carousel-previous";
/// Mark the command that selects the next item.
pub const CAROUSEL_NEXT_CLASS: &str = "carousel-next";

/// The direction of movement in the collection's logical order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CarouselDirection {
    /// Move to the previous item.
    Previous,
    /// Move to the next item.
    Next,
}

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

    /// Select an item in the collection and report whether the selection changes.
    pub fn select(&mut self, index: usize, length: usize) -> bool {
        if index >= length || self.index == index {
            return false;
        }
        self.index = index;
        true
    }

    /// Find a different item in the requested direction without changing the selection.
    #[must_use]
    pub fn destination(
        self,
        length: usize,
        direction: CarouselDirection,
        looping: bool,
    ) -> Option<usize> {
        let current = self.current(length)?;
        let next = match direction {
            CarouselDirection::Previous => current
                .checked_sub(1)
                .or_else(|| looping.then_some(length - 1)),
            CarouselDirection::Next => {
                if current + 1 < length {
                    Some(current + 1)
                } else {
                    looping.then_some(0)
                }
            }
        };
        next.filter(|&index| index != current)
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
        self.select(self.index.saturating_add(1), length)
    }
}
