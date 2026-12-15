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

/// Visual treatment of a tab. The host keeps its normal selection and keyboard rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabStyle {
    /// A raised choice on the strip.
    Standard,
    /// A line under the active label.
    Underline,
    /// A solid rounded choice.
    Pill,
    /// A rounded border around each label.
    Outline,
    /// A choice on a shared background.
    Segmented,
    /// A document with rounded upper corners.
    Folder,
}

impl TabStyle {
    /// Return the class that identifies this style on the receiving host.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::Standard => "tab-standard",
            Self::Underline => "tab-underline",
            Self::Pill => "tab-pill",
            Self::Outline => "tab-outline",
            Self::Segmented => "tab-segmented",
            Self::Folder => "tab-folder",
        }
    }

    /// Read the style of a tab with an explicit presentation.
    #[must_use]
    pub fn from_classes(classes: &str) -> Option<Self> {
        [
            Self::Standard,
            Self::Underline,
            Self::Pill,
            Self::Outline,
            Self::Segmented,
            Self::Folder,
        ]
        .into_iter()
        .find(|style| {
            classes
                .split_ascii_whitespace()
                .any(|class| class == style.class())
        })
    }
}

/// The height of a choice in a strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabSize {
    /// Use the smallest spacing.
    XSmall,
    /// Use compact spacing.
    Small,
    /// Use regular spacing.
    #[default]
    Medium,
    /// Use extra spacing.
    Large,
}

/// A tab with a context menu and drag support.
pub const EDITABLE_TAB_CLASS: &str = "tab-editable";
/// Track the selected tab in a horizontally scrolling strip.
pub const TAB_SCROLL_CLASS: &str = "tab-scroll";
