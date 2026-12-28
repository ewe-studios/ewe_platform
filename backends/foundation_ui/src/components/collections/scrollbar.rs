//! Scrollbar configuration and named scroll viewport builder.

use alloc::{borrow::Cow, format, string::String};
use core::ops::Range;

use foundation_ui_traits::Html;

use super::named;
use crate::shared::rows::{
    PRESERVE_VIEWPORT_CLASS, SCROLLBAR_AUTO_HIDE_CLASS, SCROLLBAR_BOTH_CLASS,
    SCROLLBAR_HORIZONTAL_CLASS, SCROLLBAR_LEFT_CLASS, SCROLLBAR_TOP_CLASS,
    SCROLLBAR_VERTICAL_CLASS,
};

/// The axes that the viewport can scroll.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ScrollbarAxis {
    /// Scroll from top to bottom.
    #[default]
    Vertical,
    /// Scroll from left to right.
    Horizontal,
    /// Scroll in both directions.
    Both,
}

impl ScrollbarAxis {
    /// Return the display label for this axis choice.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vertical => "Vertical",
            Self::Horizontal => "Horizontal",
            Self::Both => "Both",
        }
    }

    /// Return the utility marker class for this axis choice.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::Vertical => SCROLLBAR_VERTICAL_CLASS,
            Self::Horizontal => SCROLLBAR_HORIZONTAL_CLASS,
            Self::Both => SCROLLBAR_BOTH_CLASS,
        }
    }

    /// Return true when vertical scrolling is enabled.
    #[must_use]
    pub const fn has_vertical(self) -> bool {
        matches!(self, Self::Vertical | Self::Both)
    }

    /// Return true when horizontal scrolling is enabled.
    #[must_use]
    pub const fn has_horizontal(self) -> bool {
        matches!(self, Self::Horizontal | Self::Both)
    }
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

impl ScrollbarPlacement {
    /// Return the display label for this placement choice.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TopLeft => "TopLeft",
            Self::TopRight => "TopRight",
            Self::BottomLeft => "BottomLeft",
            Self::BottomRight => "BottomRight",
        }
    }

    /// Return true when the horizontal bar sits at the top edge.
    #[must_use]
    pub const fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }

    /// Return true when the vertical bar sits at the left edge.
    #[must_use]
    pub const fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }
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
    auto_hide: bool,
    utility_classes: &'a str,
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
            auto_hide: false,
            utility_classes: "",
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

    /// Hide scrollbars when idle and reveal them on hover, scroll, or drag.
    #[must_use]
    pub const fn with_auto_hide(mut self, auto_hide: bool) -> Self {
        self.auto_hide = auto_hide;
        self
    }

    /// Append caller-owned utility classes to the scroll region.
    #[must_use]
    pub const fn with_utility_classes(mut self, classes: &'a str) -> Self {
        self.utility_classes = classes;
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

    /// Build the class string for the configured axis, placement, and auto-hide policy.
    #[must_use]
    pub fn build_classes(self) -> String {
        let mut classes = format!("{PRESERVE_VIEWPORT_CLASS} {}", self.axis.class());
        if self.placement.is_top() {
            classes.push(' ');
            classes.push_str(SCROLLBAR_TOP_CLASS);
        }
        if self.placement.is_left() {
            classes.push(' ');
            classes.push_str(SCROLLBAR_LEFT_CLASS);
        }
        if self.auto_hide {
            classes.push(' ');
            classes.push_str(SCROLLBAR_AUTO_HIDE_CLASS);
        }
        if !self.utility_classes.is_empty() {
            classes.push(' ');
            classes.push_str(self.utility_classes);
        }
        classes
    }

    /// Append scrollbar placement classes onto an existing `Scroll` element.
    pub fn apply_to(
        element: &mut Html,
        axis: ScrollbarAxis,
        placement: ScrollbarPlacement,
        auto_hide: bool,
    ) {
        let mut next = String::new();
        if let Some((_, existing)) = element
            .attributes
            .iter()
            .find(|(attr, _)| attr.name() == Some("class"))
        {
            next.push_str(existing.as_ref());
        }
        for token in [
            Some(axis.class()),
            placement.is_top().then_some(SCROLLBAR_TOP_CLASS),
            placement.is_left().then_some(SCROLLBAR_LEFT_CLASS),
            auto_hide.then_some(SCROLLBAR_AUTO_HIDE_CLASS),
        ]
        .into_iter()
        .flatten()
        {
            if !next.is_empty() {
                next.push(' ');
            }
            next.push_str(token);
        }
        element
            .attributes
            .retain(|(attr, _)| attr.name() != Some("class"));
        element
            .attributes
            .push(("class".into(), Cow::<'static, str>::Owned(next).into()));
    }

    /// Render content in the host's named scroll region.
    #[must_use]
    pub fn render(self, content: Html) -> Html {
        self.render_rows([content])
    }

    /// Render named rows in the host viewport and keep their position across updates.
    #[must_use]
    pub fn render_rows(self, rows: impl IntoIterator<Item = Html>) -> Html {
        let mut region = named("Scroll", String::from(self.name), None);
        region
            .attributes
            .push(("class".into(), self.build_classes().into()));
        region.children.extend(rows);
        region
    }
}
