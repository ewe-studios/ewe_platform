//! Showcase `NativeMenu` with Kit builder, reusable menu items, and dropdown examples.

use crate::components::{
    menus::{
        Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement, MenuSurface,
        NativeMenu,
    },
    Button,
};

use super::{change_action, input_error, ActionResult, Context, Document, Html, Interaction, Site};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TriggerKind {
    Builder,
    MenuItems,
    Dropdown,
}

#[derive(Debug, Clone)]
enum SpecEntry {
    Command {
        slug: &'static str,
        label: &'static str,
        icon: Option<&'static str>,
        enabled: bool,
        link: bool,
        checked: bool,
    },
    Separator,
    Submenu {
        slug: &'static str,
        label: &'static str,
        children: &'static [Self],
    },
}

const MORE_ITEMS: &[SpecEntry] = &[
    SpecEntry::Command {
        slug: "project-c",
        label: "project-c",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
    SpecEntry::Command {
        slug: "project-d",
        label: "project-d",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
];

const OPEN_RECENT_ITEMS: &[SpecEntry] = &[
    SpecEntry::Command {
        slug: "project-a",
        label: "project-a",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
    SpecEntry::Command {
        slug: "project-b",
        label: "project-b",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
    SpecEntry::Separator,
    SpecEntry::Submenu {
        slug: "more",
        label: "More",
        children: MORE_ITEMS,
    },
];

const SHARE_ITEMS: &[SpecEntry] = &[
    SpecEntry::Command {
        slug: "email",
        label: "Email",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
    SpecEntry::Command {
        slug: "message",
        label: "Message",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
];

const EDIT_ITEMS: &[SpecEntry] = &[
    SpecEntry::Command {
        slug: "copy",
        label: "Copy",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
    SpecEntry::Command {
        slug: "paste",
        label: "Paste",
        icon: None,
        enabled: true,
        link: false,
        checked: false,
    },
    SpecEntry::Separator,
    SpecEntry::Submenu {
        slug: "share",
        label: "Share",
        children: SHARE_ITEMS,
    },
];

fn builder_entries(word_wrap: bool) -> Vec<SpecEntry> {
    vec![
        SpecEntry::Command {
            slug: "cut",
            label: "Cut",
            icon: None,
            enabled: true,
            link: false,
            checked: false,
        },
        SpecEntry::Command {
            slug: "copy",
            label: "Copy",
            icon: None,
            enabled: true,
            link: false,
            checked: false,
        },
        SpecEntry::Command {
            slug: "paste",
            label: "Paste",
            icon: None,
            enabled: true,
            link: false,
            checked: false,
        },
        SpecEntry::Separator,
        SpecEntry::Command {
            slug: "github",
            label: "Github",
            icon: Some("github"),
            enabled: true,
            link: true,
            checked: false,
        },
        SpecEntry::Command {
            slug: "inbox",
            label: "Inbox",
            icon: Some("inbox"),
            enabled: true,
            link: false,
            checked: false,
        },
        SpecEntry::Command {
            slug: "search",
            label: "Search (SVG bytes)",
            icon: Some("search"),
            enabled: true,
            link: false,
            checked: false,
        },
        SpecEntry::Separator,
        SpecEntry::Command {
            slug: "disabled-item",
            label: "Disabled item",
            icon: None,
            enabled: false,
            link: false,
            checked: false,
        },
        SpecEntry::Command {
            slug: "word-wrap",
            label: "Word Wrap",
            icon: None,
            enabled: true,
            link: false,
            checked: word_wrap,
        },
        SpecEntry::Separator,
        SpecEntry::Submenu {
            slug: "open-recent",
            label: "Open Recent",
            children: OPEN_RECENT_ITEMS,
        },
        SpecEntry::Separator,
        SpecEntry::Command {
            slug: "select-all",
            label: "Select All",
            icon: None,
            enabled: true,
            link: false,
            checked: false,
        },
    ]
}

fn find_branch(entries: &[SpecEntry], slug: &str) -> Option<&'static [SpecEntry]> {
    for entry in entries {
        if let SpecEntry::Submenu {
            slug: branch_slug,
            children,
            ..
        } = entry
        {
            if *branch_slug == slug {
                return Some(*children);
            }
            if let Some(found) = find_branch(children, slug) {
                return Some(found);
            }
        }
    }
    None
}

fn find_entry_recursive(
    entries: &[SpecEntry],
    slug: &str,
    depth: usize,
) -> Option<(usize, SpecEntry)> {
    for entry in entries {
        match entry {
            SpecEntry::Command { slug: item, .. } if *item == slug => {
                return Some((depth, entry.clone()));
            }
            SpecEntry::Submenu {
                slug: item,
                children,
                ..
            } => {
                if *item == slug {
                    return Some((depth, entry.clone()));
                }
                if let Some(found) = find_entry_recursive(children, slug, depth + 1) {
                    return Some(found);
                }
            }
            SpecEntry::Command { .. } | SpecEntry::Separator => {}
        }
    }
    None
}

fn strip_item_prefix(input: &str) -> Option<&str> {
    input
        .strip_prefix("nm-item-")
        .or_else(|| input.strip_prefix("nm-native-"))
}

fn command_button<const SERVER: bool>(id: &str, label: &str, classes: &str) -> Button {
    let button = Button::new(id.to_owned(), label.to_owned(), change_action::<SERVER>())
        .with_value(id.to_owned())
        .with_utility_classes(classes.to_owned());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn text_node(id: &str, label: &str, classes: &str) -> Html {
    let id = id.to_owned();
    let label = label.to_owned();
    let classes = classes.to_owned();
    foundation_ui_runtime::html! { <Text id={id} class={classes}>{label}</Text> }
}

fn section(key: &str, heading: &str, description: &str, body: Html) -> Html {
    let title = text_node(&format!("nm-{key}-heading"), heading, "kit-combo-heading");
    let copy = text_node(
        &format!("nm-{key}-description"),
        description,
        "kit-combo-description",
    );
    let frame = format!("nm-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            {title}
            {copy}
            <Stack id={frame} class="kit-combo-frame" align="center" spacing="0">
                {body}
            </Stack>
        </Stack>
    }
}

fn context_area<const SERVER: bool>(id: &str, label_id: &str, surface: MenuSurface) -> Html {
    let prompt = surface.context_trigger_prompt();
    let trigger = command_button::<SERVER>(id, prompt, "menu-region center-face kit-nm-area");
    let area = NativeMenu::render_context_trigger(trigger, label_id, surface, "kit-nm-muted");
    foundation_ui_runtime::html! {
        <Stack class="kit-menu-column" spacing="0">{area}</Stack>
    }
}

fn native_submenu_entries<const SERVER: bool>(entries: &[SpecEntry]) -> Vec<MenuEntry> {
    entries
        .iter()
        .map(|entry| match entry {
            SpecEntry::Separator => MenuEntry::Separator,
            SpecEntry::Command {
                slug,
                label,
                enabled,
                link,
                checked,
                ..
            } => {
                let id = format!("nm-native-{slug}");
                let mut cmd = MenuCommand::new(id.clone(), *label, change_action::<SERVER>(), id)
                    .with_enabled(*enabled)
                    .with_link(*link)
                    .with_checked(*checked);
                if SERVER {
                    cmd = cmd.with_action_state();
                }
                MenuEntry::Command(cmd)
            }
            SpecEntry::Submenu {
                slug,
                label,
                children,
            } => {
                let trigger =
                    command_button::<SERVER>(&format!("nm-native-{slug}"), label, "menu-item");
                MenuEntry::Submenu(
                    Menu::new(
                        format!("nm-menu-{slug}"),
                        *label,
                        trigger,
                        native_submenu_entries::<SERVER>(children),
                    ),
                    false,
                )
            }
        })
        .collect()
}

/// Hold shared state for the Kit `NativeMenu` gallery panel.
#[derive(Debug)]
pub(super) struct Gallery {
    word_wrap: bool,
    open: Option<TriggerKind>,
    submenus: Vec<&'static str>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            word_wrap: true,
            open: None,
            submenus: Vec::new(),
        }
    }
}

impl Gallery {
    fn root_entries(&self, kind: TriggerKind) -> Vec<SpecEntry> {
        match kind {
            TriggerKind::Builder | TriggerKind::Dropdown => builder_entries(self.word_wrap),
            TriggerKind::MenuItems => EDIT_ITEMS.to_vec(),
        }
    }

    fn level_entries(&self, kind: TriggerKind, level: usize) -> Vec<SpecEntry> {
        let root = self.root_entries(kind);
        if level == 0 {
            return root;
        }
        let Some(&slug) = self.submenus.get(level - 1) else {
            return Vec::new();
        };
        find_branch(&root, slug).map_or_default(<[SpecEntry]>::to_vec)
    }

    fn to_menu_entries<const SERVER: bool>(entries: &[SpecEntry]) -> Vec<MenuEntry> {
        entries
            .iter()
            .map(|entry| match entry {
                SpecEntry::Separator => MenuEntry::Separator,
                SpecEntry::Command {
                    slug,
                    label,
                    icon,
                    enabled,
                    link,
                    checked,
                } => {
                    let id = format!("nm-item-{slug}");
                    let mut cmd =
                        MenuCommand::new(id.clone(), *label, change_action::<SERVER>(), id)
                            .with_enabled(*enabled)
                            .with_link(*link);
                    if *checked {
                        cmd = cmd.with_checked(true);
                    }
                    if let Some(asset) = icon {
                        cmd = cmd.with_icon(format!("/explorer-media/{asset}.svg"), 14);
                    }
                    if SERVER {
                        cmd = cmd.with_action_state();
                    }
                    MenuEntry::Command(cmd)
                }
                SpecEntry::Submenu {
                    slug,
                    label,
                    children,
                } => {
                    let trigger = command_button::<SERVER>(&format!("nm-item-{slug}"), label, "");
                    MenuEntry::Submenu(
                        Menu::new(
                            format!("nm-menu-{slug}"),
                            *label,
                            trigger,
                            native_submenu_entries::<SERVER>(children),
                        ),
                        false,
                    )
                }
            })
            .collect()
    }

    fn render_popup<const SERVER: bool>(
        &self,
        kind: TriggerKind,
        level: usize,
        surface: MenuSurface,
    ) -> Html {
        let spec_entries = self.level_entries(kind, level);
        let entries = Self::to_menu_entries::<SERVER>(&spec_entries);
        let id = if level == 0 {
            "nm-popup".to_owned()
        } else {
            format!("nm-popup-{level}")
        };
        let (anchor, placement, classes) = if level == 0 {
            let trigger = match kind {
                TriggerKind::Builder => "nm-builder-trigger",
                TriggerKind::MenuItems => "nm-items-trigger",
                TriggerKind::Dropdown => "nm-dropdown-trigger",
            };
            let placement = if matches!(kind, TriggerKind::Builder | TriggerKind::MenuItems) {
                surface.context_popup_placement()
            } else {
                MenuPopupPlacement::Default
            };
            (
                trigger.to_owned(),
                placement,
                "kit-menu-popup menu-root kit-menu-edit-panel",
            )
        } else {
            let parent = self.submenus[level - 1];
            (
                format!("nm-item-{parent}"),
                MenuPopupPlacement::Branch,
                "kit-menu-popup kit-menu-subpanel",
            )
        };
        let anchored_classes = surface.anchored_popup_classes(level > 0);
        let classes = if anchored_classes.is_empty() {
            classes.to_owned()
        } else {
            format!("{classes} {anchored_classes}")
        };
        let mut popup = Menu::popup(id, entries)
            .with_rich_items(true)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_separator_prefix(format!("nm-separator-{level}"))
            .with_popup_anchor(anchor)
            .with_popup_placement(placement)
            .with_popup_classes(classes);
        if kind != TriggerKind::MenuItems {
            popup = popup.with_check_side(MenuCheckSide::Left);
        }
        if level == 0 {
            NativeMenu::new(popup).render_popup_for_surface(surface)
        } else {
            popup.render_popup()
        }
    }

    /// Render the three Kit `NativeMenu` sections and any active popup levels.
    pub(super) fn render<const SERVER: bool>(&self, surface: MenuSurface) -> Html {
        let builder = section(
            "builder",
            "Builder API",
            "Supports disabled items, checked states, and submenus.",
            context_area::<SERVER>("nm-builder-trigger", "nm-builder-label", surface),
        );
        let items = section(
            "items",
            "Menu Items",
            "Existing GPUI menu definitions can be reused directly.",
            context_area::<SERVER>("nm-items-trigger", "nm-items-label", surface),
        );
        let dropdown_button = command_button::<SERVER>(
            "nm-dropdown-trigger",
            "Open Menu",
            "menu-trigger menu-shortcuts kit-confirm-button kit-nm-dropdown-btn",
        )
        .render(true);
        let dropdown = section(
            "dropdown",
            "Dropdown",
            "A native menu can open from any anchored control.",
            dropdown_button,
        );

        let mut popups = Vec::new();
        if let Some(kind) = self.open {
            popups.push(self.render_popup::<SERVER>(kind, 0, surface));
            for level in 1..=self.submenus.len() {
                popups.push(self.render_popup::<SERVER>(kind, level, surface));
            }
        }

        foundation_ui_runtime::html! {
            <Stack id="nm-gallery" spacing="48" class="kit-combo-section">
                {builder}
                {items}
                {dropdown}
                {popups}
            </Stack>
        }
    }

    fn apply(
        &mut self,
        input: &str,
    ) -> Result<(), foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>>
    {
        match input {
            "nm-builder-trigger" => {
                let close = self.open == Some(TriggerKind::Builder);
                self.submenus.clear();
                self.open = (!close).then_some(TriggerKind::Builder);
            }
            "nm-items-trigger" => {
                let close = self.open == Some(TriggerKind::MenuItems);
                self.submenus.clear();
                self.open = (!close).then_some(TriggerKind::MenuItems);
            }
            "nm-dropdown-trigger" => {
                let close = self.open == Some(TriggerKind::Dropdown);
                self.submenus.clear();
                self.open = (!close).then_some(TriggerKind::Dropdown);
            }
            "nm-builder-trigger:escape"
            | "nm-items-trigger:escape"
            | "nm-dropdown-trigger:escape" => {
                if self.submenus.pop().is_none() {
                    self.open = None;
                }
            }
            "nm-builder-trigger:outside"
            | "nm-items-trigger:outside"
            | "nm-dropdown-trigger:outside" => {
                self.open = None;
                self.submenus.clear();
            }
            _ => {
                let Some(slug) = strip_item_prefix(input) else {
                    return Err(input_error("Choose a native menu item"));
                };
                let Some(kind) = self.open else {
                    return Err(input_error("Open a native menu first"));
                };
                let root = self.root_entries(kind);
                let Some((depth, entry)) = find_entry_recursive(&root, slug, 0) else {
                    return Err(input_error("Choose an enabled native menu item"));
                };
                match entry {
                    SpecEntry::Submenu { slug: branch, .. } => {
                        self.submenus.truncate(depth);
                        self.submenus.push(branch);
                    }
                    SpecEntry::Command { enabled, .. } => {
                        if !enabled {
                            return Err(input_error("Choose an enabled native menu item"));
                        }
                        if slug == "word-wrap" {
                            self.word_wrap = !self.word_wrap;
                        }
                        self.open = None;
                        self.submenus.clear();
                    }
                    SpecEntry::Separator => {
                        return Err(input_error("Choose an enabled native menu item"));
                    }
                }
            }
        }
        Ok(())
    }
}

/// Dispatch Explorer events for the `NativeMenu` gallery panel.
pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let Ok(site) = Site::for_panel(document, "NativeMenu") else {
        return None;
    };
    if !matches!(site, Site::Detail) {
        return None;
    }
    let input = event.input_value.as_str();
    let owner = if let Some(trigger) = input
        .strip_suffix(":escape")
        .or_else(|| input.strip_suffix(":outside"))
        .filter(|prefix| {
            matches!(
                *prefix,
                "nm-builder-trigger" | "nm-items-trigger" | "nm-dropdown-trigger"
            )
        }) {
        trigger
    } else if input.starts_with("nm-") {
        input
    } else {
        return None;
    };
    if !matches!(event.event_name.as_str(), "tap" | "click") || !site.owns(document, owner, event) {
        return None;
    }
    if let Err(err) = document
        .panel_state
        .settings_samples
        .native_menu
        .apply(input)
    {
        return Some(Err(err));
    }
    Some(site.replace::<SERVER>(ctx, document, "NativeMenu"))
}
