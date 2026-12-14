//! Keep a tab selected when the host moves it into an overflow menu.

/// Mark a scroll region that keeps the keyboard focus in view.
pub const REVEAL_TAB_FOCUS_CLASS: &str = "reveal-tab-focus";

/// Marks a named view that remembers its desktop focus and viewport.
pub const REMEMBERED_VIEW_CLASS: &str = "remembered-view";

/// Marks a tab strip that adapts its overflow to the desktop viewport.
pub const RESPONSIVE_TABS_CLASS: &str = "tabs-responsive";

/// The active tab key in application state.
#[derive(Clone, Debug)]
pub struct TabState<T> {
    selected: T,
}

impl<T: Eq + Copy> TabState<T> {
    /// Start with one active tab.
    #[must_use]
    pub const fn new(selected: T) -> Self {
        Self { selected }
    }

    /// The selected tab key. Its position can change with the available space.
    #[must_use]
    pub const fn selected(&self) -> T {
        self.selected
    }

    /// Select an open tab. Return whether the selection changed.
    pub fn select(&mut self, open_tabs: &[T], requested: T) -> bool {
        if requested == self.selected || !open_tabs.contains(&requested) {
            return false;
        }
        self.selected = requested;
        true
    }

    /// Split the display order at the host's visible tab limit.
    /// The selected key stays valid in either part.
    #[must_use]
    pub fn layout(open_tabs: &[T], visible: usize) -> (&[T], &[T]) {
        open_tabs.split_at(visible.min(open_tabs.len()))
    }
}
