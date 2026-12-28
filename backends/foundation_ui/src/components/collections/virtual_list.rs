//! Bounded virtualized collection viewport and jump controls.

use alloc::{borrow::Cow, format, string::String};
use core::{
    fmt::Write,
    num::{NonZeroU32, NonZeroUsize},
    ops::Range,
};

use foundation_ui_traits::{Html, HtmlText, Part};

use super::{
    scroll_rows,
    scrollbar::{Scrollbar, ScrollbarAxis, ScrollbarPlacement},
};
use crate::{
    components::Button,
    shared::rows::{
        VirtualListViewport, PRESERVE_VIEWPORT_CLASS, VIRTUAL_BOTTOM_CLASS, VIRTUAL_CENTER_CLASS,
        VIRTUAL_JUMP_CLASS, VIRTUAL_VIEWPORT_CLASS,
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum JumpMode {
    Legacy(usize),
    Row(usize, u64),
    Center(usize, u64),
    Bottom(u64),
}

/// A bounded named collection. The caller supplies unique row keys in display order.
#[derive(Clone, Debug)]
pub struct VirtualList {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    pub(super) length: NonZeroUsize,
    pub(super) start: usize,
    selected: Option<String>,
    viewport: Option<VirtualViewport>,
    pub(super) viewport_length: Option<NonZeroUsize>,
    pub(super) jump: Option<usize>,
    jump_mode: Option<JumpMode>,
    jump_generation: u64,
    enabled: bool,
    axis: ScrollbarAxis,
    placement: ScrollbarPlacement,
    auto_hide_scrollbars: bool,
    utility_classes: Cow<'static, str>,
    attach_state: bool,
}

#[derive(Clone, Debug)]
struct VirtualViewport {
    row_height: NonZeroU32,
    action: Cow<'static, str>,
}

impl VirtualList {
    /// Set the maximum number of rendered items and their selection action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        length: NonZeroUsize,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            action: action.into(),
            length,
            start: 0,
            selected: None,
            viewport: None,
            viewport_length: None,
            jump: None,
            jump_mode: None,
            jump_generation: 0,
            enabled: true,
            axis: ScrollbarAxis::Vertical,
            placement: ScrollbarPlacement::BottomRight,
            auto_hide_scrollbars: false,
            utility_classes: Cow::Borrowed(""),
            attach_state: false,
        }
    }

    /// Use fixed-height rows and a named action to load the desktop viewport range.
    #[must_use]
    pub fn with_viewport(
        mut self,
        row_height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.viewport = Some(VirtualViewport {
            row_height,
            action: action.into(),
        });
        self
    }

    /// Configure which scroll axes expose scrollbars.
    #[must_use]
    pub const fn with_axis(mut self, axis: ScrollbarAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Configure where scrollbars sit on the viewport edges.
    #[must_use]
    pub const fn with_placement(mut self, placement: ScrollbarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Hide scrollbars when idle and show them during hover, scroll, or drag.
    #[must_use]
    pub const fn with_auto_hide_scrollbars(mut self, auto_hide: bool) -> Self {
        self.auto_hide_scrollbars = auto_hide;
        self
    }

    /// Append caller-owned utility classes to the scroll container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = classes.into();
        self
    }

    /// Attach signed state to viewport actions when running on a stateless server.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Update the row and viewport action references while keeping the viewport state and jumps.
    pub fn set_actions(
        &mut self,
        action: impl Into<Cow<'static, str>>,
        viewport_action: impl Into<Cow<'static, str>>,
    ) {
        self.action = action.into();
        if let Some(viewport) = &mut self.viewport {
            viewport.action = viewport_action.into();
        }
    }

    /// Allow or refuse row selection and viewport requests.
    pub const fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Return the current row key even when its row is outside the visible range.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return true once the host has reported a measured viewport range.
    #[must_use]
    pub const fn has_layout(&self) -> bool {
        self.viewport_length.is_some()
    }

    /// Return the reported visible range, or `0..0` before layout.
    #[must_use]
    pub fn reported_range(&self, total: usize) -> Range<usize> {
        if self.viewport_length.is_none() {
            0..0
        } else {
            self.visible_range(total)
        }
    }

    /// Accept the viewport range, clamped to the available rows and configured limit.
    pub fn update_viewport(&mut self, keys: &[String], viewport: VirtualListViewport) -> bool {
        self.update_range(keys.len(), viewport)
    }

    /// Accept a measured viewport range against a caller-managed total item count.
    pub fn update_range(&mut self, count: usize, viewport: VirtualListViewport) -> bool {
        if !self.enabled || viewport.first() >= count {
            return false;
        }
        let first = viewport.first();
        let end = viewport
            .end()
            .min(count)
            .min(first.saturating_add(self.length.get()));
        let length = end - first;
        let changed = self.viewport_length.is_none()
            || self.start != first
            || self.visible_range(count).len() != length;
        self.start = first;
        self.viewport_length = NonZeroUsize::new(length);
        self.jump = None;
        self.jump_mode = None;
        changed
    }

    /// Show the first group of rows without changing the selection.
    pub const fn first_page(&mut self) {
        if self.enabled {
            self.start = 0;
            self.viewport_length = None;
            self.jump = None;
            self.jump_mode = Some(JumpMode::Legacy(0));
        }
    }

    /// Jump to row 0 at the top of the viewport.
    pub const fn jump_to_top(&mut self) {
        if self.enabled {
            self.start = 0;
            self.jump_generation = self.jump_generation.saturating_add(1);
            self.jump = None;
            self.jump_mode = Some(JumpMode::Row(0, self.jump_generation));
        }
    }

    /// Jump so the given row aligns with the top of the viewport.
    pub fn jump_to_row(&mut self, total: usize, row: usize) -> bool {
        if !self.enabled || row >= total {
            return false;
        }
        self.start = row.min(total.saturating_sub(1));
        self.jump_generation = self.jump_generation.saturating_add(1);
        self.jump = None;
        self.jump_mode = Some(JumpMode::Row(row, self.jump_generation));
        true
    }

    /// Jump so the given row sits in the vertical center of the viewport.
    pub fn center_row(&mut self, total: usize, row: usize) -> bool {
        if !self.enabled || row >= total {
            return false;
        }
        let half = self
            .viewport_length
            .map_or(self.length.get(), NonZeroUsize::get)
            / 2;
        self.start = row.saturating_sub(half);
        self.jump_generation = self.jump_generation.saturating_add(1);
        self.jump = None;
        self.jump_mode = Some(JumpMode::Center(row, self.jump_generation));
        true
    }

    /// Jump to the last row at the bottom of the viewport.
    pub fn jump_to_bottom(&mut self, total: usize) -> bool {
        if !self.enabled || total == 0 {
            return false;
        }
        let span = self
            .viewport_length
            .map_or(self.length.get(), NonZeroUsize::get);
        self.start = total.saturating_sub(span);
        self.jump_generation = self.jump_generation.saturating_add(1);
        self.jump = None;
        self.jump_mode = Some(JumpMode::Bottom(self.jump_generation));
        true
    }

    /// Show the group that contains the requested row, if the key exists.
    pub fn reveal(&mut self, keys: &[String], key: &str) -> bool {
        let Some(index) = keys.iter().position(|candidate| candidate == key) else {
            return false;
        };
        self.reveal_index(index)
    }

    pub(super) fn reveal_index(&mut self, index: usize) -> bool {
        if !self.enabled {
            return false;
        }
        self.start = index - index % self.length;
        self.viewport_length = None;
        self.jump = None;
        self.jump_mode = Some(JumpMode::Legacy(self.start));
        true
    }

    /// Select a key only while it belongs to the current group.
    pub fn select(&mut self, keys: &[String], key: &str) -> bool {
        if !self.enabled
            || self.selected.as_deref() == Some(key)
            || !self.visible(keys).iter().any(|candidate| candidate == key)
        {
            return false;
        }
        self.selected = Some(String::from(key));
        true
    }

    /// Render the bounded rows in a viewport that preserves their named position.
    #[must_use]
    pub fn render(&self, keys: &[String], label: impl Fn(&str) -> HtmlText) -> Html {
        self.render_window(keys.len(), |index| {
            let key = &keys[index];
            Button::new(key.clone(), label(key), self.action.clone())
                .with_selected(self.selected() == Some(key))
                .render(self.enabled)
        })
    }

    /// Render the currently visible range using the caller's row builder.
    #[must_use]
    pub fn render_range(&self, count: usize, row: impl Fn(usize) -> Html) -> Html {
        self.render_window(count, row)
    }

    pub(super) fn render_window(&self, count: usize, row: impl Fn(usize) -> Html) -> Html {
        let range = self.visible_range(count);
        let mut list = scroll_rows(self.name.clone(), range.clone().map(row));
        if self.enabled {
            if let Some(viewport) = &self.viewport {
                let start = range.start;
                let end = range.end;
                let mut classes = format!(
                    "{PRESERVE_VIEWPORT_CLASS} {VIRTUAL_VIEWPORT_CLASS}{}-{}-{start}-{end}-{}",
                    viewport.row_height, count, self.length,
                );
                match self.jump_mode {
                    Some(JumpMode::Legacy(row)) => {
                        write!(classes, " {VIRTUAL_JUMP_CLASS}{row}").expect("Write to a string");
                    }
                    Some(JumpMode::Row(row, generation)) => {
                        write!(classes, " {VIRTUAL_JUMP_CLASS}{row}-{generation}")
                            .expect("Write to a string");
                    }
                    Some(JumpMode::Center(row, generation)) => {
                        write!(classes, " {VIRTUAL_CENTER_CLASS}{row}-{generation}")
                            .expect("Write to a string");
                    }
                    Some(JumpMode::Bottom(generation)) => {
                        write!(classes, " {VIRTUAL_BOTTOM_CLASS}{generation}")
                            .expect("Write to a string");
                    }
                    None => {
                        if let Some(row) = self.jump {
                            write!(classes, " {VIRTUAL_JUMP_CLASS}{row}")
                                .expect("Write to a string");
                        }
                    }
                }
                if !self.utility_classes.is_empty() {
                    classes.push(' ');
                    classes.push_str(&self.utility_classes);
                }
                list.attributes
                    .retain(|(name, _)| name.name() != Some("class"));
                list.attributes.push(("class".into(), classes.into()));
                list.attributes
                    .push(("ewe:on:viewport".into(), viewport.action.clone().into()));
                if self.attach_state && !list.parts.iter().any(|part| part.marks_state_on(0)) {
                    list.parts.push(Part::state_marker(0));
                }
            }
        } else {
            list.attributes.push(("enabled".into(), "false".into()));
        }
        Scrollbar::apply_to(
            &mut list,
            self.axis,
            self.placement,
            self.auto_hide_scrollbars,
        );
        list
    }

    fn visible<'a>(&self, keys: &'a [String]) -> &'a [String] {
        &keys[self.visible_range(keys.len())]
    }

    /// Return the current half-open visible row range for the total row count.
    #[must_use]
    pub fn visible_range(&self, total: usize) -> Range<usize> {
        let start = self.start.min(total);
        let count = self.viewport_length.unwrap_or(self.length).get();
        let end = start.saturating_add(count).min(total);
        start..end
    }
}
