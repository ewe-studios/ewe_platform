//! The four pagers keep independent positions and share a display size.

use std::num::NonZeroUsize;

use super::super::inputs::section;
use super::{row_action, Button, Html, Pagination};
use crate::components::{
    collections::{
        PaginationCommandResult, PaginationOptions, PaginationSize, PaginationWindow,
    },
    menus::{Menu as DropdownMenu, MenuCommand, MenuEntry, MenuPopupPlacement},
    overlays::{Popover, PopoverPlacement},
};

const GROUPS: [(&str, &str, usize); 4] = [
    ("pagination-default", "Default", 10),
    ("pagination", "Visible Pages", 50),
    ("pagination-compact", "Compact Style", 10),
    ("pagination-locked", "Disabled", 10),
];

const SIZES: [(&str, PaginationSize); 4] = [
    ("pagination-size-xsmall", PaginationSize::XSmall),
    ("pagination-size-small", PaginationSize::Small),
    ("pagination-size-medium", PaginationSize::Medium),
    ("pagination-size-large", PaginationSize::Large),
];

fn window_for(total: usize) -> PaginationWindow {
    if total == 50 {
        PaginationWindow::Adaptive {
            edge: NonZeroUsize::new(5).expect("Non-zero edge span"),
            middle: NonZeroUsize::new(7).expect("Non-zero middle span"),
        }
    } else {
        PaginationWindow::Fixed(NonZeroUsize::new(3).expect("Non-zero fixed span"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Sizes,
    Gap(usize, usize, usize),
}

#[derive(Debug)]
pub(super) struct Pages {
    menu: Option<Menu>,
    pagers: [Pagination; 4],
    changes: usize,
    size: usize,
}

impl Default for Pages {
    fn default() -> Self {
        let initial = [5, 1, 3, 4];
        Self {
            menu: None,
            pagers: std::array::from_fn(|i| {
                Pagination::new(initial[i] - 1, GROUPS[i].2)
                    .expect("Each example starts within its range")
            }),
            changes: 0,
            size: 2,
        }
    }
}

impl Pages {
    pub(super) fn change(&mut self, target: &str) -> bool {
        if target == "pagination-size" {
            self.menu = (self.menu != Some(Menu::Sizes)).then_some(Menu::Sizes);
            return true;
        }
        if let Some(size) = SIZES.iter().position(|(id, _)| *id == target) {
            if self.menu != Some(Menu::Sizes) {
                return false;
            }
            self.menu = None;
            self.size = size;
            return true;
        }
        for (i, (prefix, _, total)) in GROUPS[..3].iter().enumerate() {
            let Some(suffix) = target
                .strip_prefix(prefix)
                .and_then(|s| s.strip_prefix('-'))
            else {
                continue;
            };
            let open_gap = match self.menu {
                Some(Menu::Gap(row, start, end)) if row == i => Some(start..end),
                _ => None,
            };
            let result = self.pagers[i].apply_command(window_for(*total), i == 2, suffix, open_gap);
            match result {
                Some(PaginationCommandResult::EllipsisToggled(gap)) => {
                    let next = Menu::Gap(i, gap.start, gap.end);
                    self.menu = (self.menu != Some(next)).then_some(next);
                    return true;
                }
                Some(PaginationCommandResult::PageChanged(_)) => {
                    self.menu = None;
                    self.changes = self.changes.saturating_add(1);
                    return true;
                }
                None => {
                    if suffix.starts_with("ellipsis-")
                        || suffix.starts_with("hidden-")
                        || suffix == "previous"
                        || suffix == "next"
                        || (i != 2 && suffix.starts_with("page-"))
                    {
                        return false;
                    }
                }
            }
        }
        false
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let active_size = SIZES[self.size].1;
        let size_trigger = Button::new(
            "pagination-size",
            format!("Size: {}", active_size.label()),
            row_action::<SERVER>(),
        )
        .with_value("pagination-size")
        .with_utility_classes("kit-alert-trigger");
        let size_entries = SIZES
            .iter()
            .enumerate()
            .map(|(index, (id, size))| {
                MenuEntry::Command(
                    MenuCommand::new(*id, size.label(), row_action::<SERVER>(), *id)
                        .with_checked(index == self.size)
                        .with_utility_classes("kit-alert-choice"),
                )
            })
            .collect();
        let size_menu = DropdownMenu::new(
            "pagination-size-menu",
            "Size",
            size_trigger,
            size_entries,
        )
        .with_popup_id("pagination-size-choices")
        .with_popup_anchor("pagination-size")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(self.menu == Some(Menu::Sizes));
        let groups = GROUPS
            .iter()
            .enumerate()
            .map(|(i, &(prefix, title, total))| {
                let pager = self.pagers[i];
                let compact = prefix == "pagination-compact";
                let enabled = prefix != "pagination-locked";
                let options = PaginationOptions {
                    size: active_size,
                    window: window_for(total),
                    compact,
                    enabled,
                    ..PaginationOptions::default()
                };
                let mut row = pager.render_controls(prefix, row_action::<SERVER>(), &options);
                style_pagination_row(&mut row, compact, !enabled);
                let summary = format!("Page {} of {total}", pager.current_page());
                let id = format!("{prefix}-current");
                let gap = match self.menu {
                    Some(Menu::Gap(row_index, start, end)) if row_index == i => {
                        let gap_scroll = Pagination::render_gap_menu(
                            prefix,
                            start..end,
                            row_action::<SERVER>(),
                        );
                        let mut popover = Popover::new(
                            format!("{prefix}-gap-menu"),
                            "More pages",
                        )
                        .with_anchor(format!("{prefix}-ellipsis-{start}-{end}"))
                        .with_placement(PopoverPlacement::BottomLeft)
                        .with_utility_classes("popup-dropdown popup-gap-4");
                        let _ = popover.open();
                        popover.render(gap_scroll)
                    }
                    _ => None,
                };
                let body = foundation_ui_runtime::html! {
                    <Stack align="center" spacing="0">
                        {row}
                        {gap}
                        <Text id={id} class="input-gallery-status">{summary}</Text>
                    </Stack>
                };
                let caption = if total == 50 {
                    "Control how many page links remain visible in a larger result set."
                } else {
                    ""
                };
                section(prefix, title, caption, body)
            })
            .collect::<Vec<_>>();
        let changes = format!("Page changes: {}", self.changes);
        foundation_ui_runtime::html! {
            <Stack spacing="24">
                <Stack class="input-gallery-toolbar" align="end">{size_menu}</Stack>
                <Stack spacing="48">{groups}</Stack>
                <Text id="pagination-changes" class="input-gallery-status">{changes}</Text>
            </Stack>
        }
    }
}

fn style_pagination_row(node: &mut Html, compact: bool, row_disabled: bool) {
    let is_nav = !compact
        && node
            .attributes
            .iter()
            .any(|(key, val)| {
                key.name() == Some("id")
                    && (val.ends_with("-previous") || val.ends_with("-next"))
            });
    let is_ellipsis = node
        .attributes
        .iter()
        .any(|(key, val)| key.name() == Some("id") && val.contains("-ellipsis-"));
    let is_compact_nav = compact
        && node.attributes.iter().any(|(key, val)| {
            key.name() == Some("id")
                && (val.ends_with("-previous") || val.ends_with("-next"))
        });
    let is_disabled = node
        .attributes
        .iter()
        .any(|(key, val)| key.name() == Some("enabled") && val.as_ref() == "false");
    if let Some((_, classes)) = node
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("class"))
    {
        let is_page = classes
            .split_ascii_whitespace()
            .any(|class| class == "pagination-page");
        let is_current = classes
            .split_ascii_whitespace()
            .any(|class| class == "input-gallery-current");
        let mut updated = classes.to_string();
        if is_current {
            updated.push_str(" selected-face");
        }
        if is_nav {
            updated.push_str(" kit-pagination-nav");
        }
        if is_ellipsis {
            updated.push_str(" kit-pagination-ellipsis-btn");
        }
        if is_compact_nav {
            updated.push_str(" kit-pagination-compact-btn");
        }
        if is_page && (row_disabled || (is_disabled && !is_current)) {
            updated.push_str(" kit-pagination-disabled");
        }
        *classes = updated.into();
    }
    for child in &mut node.children {
        style_pagination_row(child, compact, row_disabled);
    }
}
