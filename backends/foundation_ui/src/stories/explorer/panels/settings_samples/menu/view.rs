//! Use the same public controls for local and signed menu choices.
use super::{items, sample_actions, Commands, Gallery, Html, Row, Side};
use crate::components::{
    menus::{
        Menu, MenuCheckSide, MenuCommand, MenuDetailLayout, MenuEntry, MenuIcons,
        MenuPopupPlacement,
    },
    Button,
};

fn button<const SERVER: bool>(id: &str, label: &str, class: &str) -> Button {
    sample_actions::button::<SERVER, Commands>("Menu", id, label.to_owned())
        .with_utility_classes(class.to_owned())
}

fn text(name: &str, label: &str, class: &str) -> Html {
    let id = name.to_owned();
    let label = label.to_owned();
    let class = class.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
}

fn section(key: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = text(&format!("menu-{key}-heading"), title, "kit-combo-heading");
    let description = text(
        &format!("menu-{key}-description"),
        description,
        "kit-combo-description",
    );
    let frame = format!("menu-{key}-frame");
    foundation_ui_runtime::html! {<Stack class="kit-combo-section" spacing="0">{heading}{description}<Stack id={frame} class="kit-combo-frame" align="center" spacing="0">{body}</Stack></Stack>}
}

fn region<const SERVER: bool>(index: usize, label: &str) -> Html {
    let key = format!("context-{index}");
    let title = text(&format!("menu-{key}-label"), label, "kit-menu-title");
    let hint = (index == 1).then(|| {
        text(
            "menu-context-1-hint",
            "You can right click anywhere in this area to open the context menu.",
            "kit-menu-hint",
        )
    });
    let body =
        foundation_ui_runtime::html! {<Stack align="center" spacing="5">{title}{hint}</Stack>};
    let class = if index == 1 {
        "context-trigger menu-region center-face kit-menu-area kit-menu-first"
    } else {
        "context-trigger menu-region center-face kit-menu-area"
    };
    button::<SERVER>(&key, label, class).render_with_content(body, true)
}

fn pair<const SERVER: bool>(a: (&str, &str), b: (&str, &str), report: Option<Html>) -> Html {
    let trigger = |(key, label)| {
        button::<SERVER>(
            key,
            label,
            &format!(
                "menu-trigger center-face kit-menu-button kit-menu-{key} {}",
                match key {
                    "edit" => "menu-shortcuts",
                    "long" => "kit-menu-scroll-long",
                    "short" => "kit-menu-scroll-short",
                    _ => "",
                }
            ),
        )
        .render(true)
    };
    let left = trigger(a);
    let right = trigger(b);
    foundation_ui_runtime::html! {<Stack spacing="16" axis="horizontal" align="center" class="kit-menu-pair">{left}{right}{report}</Stack>}
}

impl Side {
    const fn check_side(self) -> MenuCheckSide {
        match self {
            Self::None => MenuCheckSide::None,
            Self::Left => MenuCheckSide::Left,
            Self::Right => MenuCheckSide::Right,
        }
    }
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let report = text("menu-result", &self.report, "kit-menu-result");
        let top = section(
            "popup",
            "Popup Menu",
            "Supports actions, links, checks, icons, destructive items, custom rows, and nested menus.",
            pair::<SERVER>(
                ("edit", "Edit"),
                ("destructive", "Destructive Actions"),
                Some(report),
            ),
        );
        let first = region::<SERVER>(1, "Right click to open ContextMenu");
        let second = region::<SERVER>(2, "Here is another area with context menu.");
        let third = region::<SERVER>(3, "ContextMenu area 1");
        let areas = foundation_ui_runtime::html! {<Stack spacing="16" class="kit-menu-regions">{first}{second}{third}</Stack>};
        let context = section(
            "context",
            "Context Menu",
            "Different regions can provide their own right-click actions.",
            areas,
        );
        let bottom = section(
            "scrollable",
            "Scrollable",
            "Long menus constrain their height while short menus stay compact.",
            pair::<SERVER>(
                ("long", "Scrollable Menu (100 items)"),
                ("short", "Scrollable Menu (5 items)"),
                None,
            ),
        );
        let popups = self
            .path
            .iter()
            .enumerate()
            .map(|(level, parent)| self.popup::<SERVER>(level, parent))
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {<Stack id="menu-gallery" spacing="48" class="kit-combo-section">{top}{context}{bottom}{popups}</Stack>}
    }

    fn popup<const SERVER: bool>(&self, level: usize, parent: &str) -> Html {
        let entries = items(parent)
            .into_iter()
            .map(|row| row.into_entry::<SERVER>(parent, self.side))
            .collect();
        let id = if level == 0 {
            "menu-popup".to_string()
        } else {
            format!("menu-popup-{level}")
        };
        let (anchor, placement, classes) = if level > 0 {
            (
                format!("menu-item-{parent}"),
                MenuPopupPlacement::Branch,
                "kit-menu-popup kit-menu-subpanel",
            )
        } else {
            let (placement, kind) = match parent {
                "edit" => (MenuPopupPlacement::Default, "kit-menu-edit-panel"),
                "destructive" => (MenuPopupPlacement::Default, "kit-menu-danger-panel"),
                "short" | "long" => (MenuPopupPlacement::TopRight, "kit-menu-list"),
                _ => (MenuPopupPlacement::Context, "kit-menu-context-panel"),
            };
            (
                format!("menu-{parent}"),
                placement,
                match kind {
                    "kit-menu-edit-panel" => {
                        "kit-menu-popup menu-root kit-menu-edit-panel popup-dropdown popup-gap-4"
                    }
                    "kit-menu-danger-panel" => {
                        "kit-menu-popup menu-root kit-menu-danger-panel popup-dropdown popup-gap-4"
                    }
                    "kit-menu-list" => {
                        "kit-menu-popup menu-root kit-menu-list popup-dropdown popup-gap-4"
                    }
                    _ => "kit-menu-popup menu-root kit-menu-context-panel",
                },
            )
        };
        let mut menu = Menu::popup(id, entries)
            .with_rich_items(true)
            .with_check_side(self.side.check_side())
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_separator_prefix(format!("menu-separator-{level}"))
            .with_popup_anchor(anchor)
            .with_popup_placement(placement)
            .with_popup_classes(classes);
        if parent == "long" {
            menu = menu.with_scrollable("menu-scroll");
        }
        menu.render_popup()
    }
}

impl Row {
    fn icon(&self, parent: &str) -> Option<(&'static str, u8)> {
        match self.key.as_str() {
            "copy" if parent == "destructive" => Some(("copy", 14)),
            "search" => Some(("button-search", 14)),
            "search-medium" => Some(("button-search", 16)),
            "custom-info" => Some(("info", 14)),
            "gpui-component" => Some(("github", 14)),
            "close" => Some(("close", 14)),
            "delete" | "delete-permanently" => Some(("delete", 14)),
            _ => None,
        }
    }

    fn into_entry<const SERVER: bool>(self, parent: &str, side: Side) -> MenuEntry {
        if self.key.is_empty() {
            return MenuEntry::Separator;
        }
        let command_key = format!("item-{}", self.key);
        let id = format!("menu-{command_key}");
        if matches!(self.key.as_str(), "this-is-a-label" | "total-100-items") {
            return MenuEntry::Label {
                id: id.into(),
                text: self.label.into(),
            };
        }
        let mut command = MenuCommand::new(
            id,
            self.label.clone(),
            sample_actions::action::<SERVER, Commands>(),
            sample_actions::value("Menu", &command_key),
        )
        .with_enabled(self.enabled())
        .with_destructive(matches!(self.key.as_str(), "close" | "delete"))
        .with_link(self.link())
        .with_external_indicator(self.link() && parent != "context-1")
        .with_submenu_indicator(self.branch());
        if SERVER {
            command = command.with_action_state();
        }
        if matches!(self.key.as_str(), "check-side" | "custom-checked") {
            command = command
                .with_checked(true)
                .with_utility_classes("menu-checkbox");
        }
        if let Some((asset, size)) = self.icon(parent) {
            command = command.with_icon(format!("/explorer-media/{asset}.svg"), size);
        }
        match self.key.as_str() {
            "custom-subtitle" => {
                command = command
                    .with_display_label("Custom Element")
                    .with_detail("This is sub-title", MenuDetailLayout::Subtitle);
            }
            "custom-checked" => {
                command = command
                    .with_display_label("Custom Element")
                    .with_detail("checked", MenuDetailLayout::Inline);
            }
            "custom-info" => {
                command = command
                    .with_display_label("Custom")
                    .with_detail("element", MenuDetailLayout::Inline);
            }
            "check-side" => {
                command = command.with_display_label(format!("Check Side {}", side.label()));
            }
            _ => {}
        }
        if let Some(shortcut) = self.shortcut() {
            command = command.with_shortcut_hint(shortcut);
        }
        MenuEntry::Command(command)
    }

    fn shortcut(&self) -> Option<&'static str> {
        let mac = cfg!(target_os = "macos");
        Some(match self.key.as_str() {
            "copy" => {
                if mac {
                    "⌘C"
                } else {
                    "Ctrl+C"
                }
            }
            "cut" => {
                if mac {
                    "⌘X"
                } else {
                    "Ctrl+X"
                }
            }
            "paste" => {
                if mac {
                    "⌘V"
                } else {
                    "Ctrl+V"
                }
            }
            "search" | "search-medium" | "search-all" => {
                if mac {
                    "⇧⌘F"
                } else {
                    "Ctrl+Shift+F"
                }
            }
            "check-side" => {
                if mac {
                    "⌃⇧⌥T"
                } else {
                    "Ctrl+Shift+Alt+T"
                }
            }
            _ => return None,
        })
    }
}
