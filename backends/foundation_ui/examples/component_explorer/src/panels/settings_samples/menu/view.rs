//! Use the same public controls for local and signed menu choices.
use super::{items, sample_actions, Commands, Gallery, Html, Row, Side};
use foundation_ui::components::{visuals::Icon, Button};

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
fn symbol(name: &str, asset: &str, side: u8, ink: &str) -> Html {
    let mut icon = Icon::new(name.to_owned(), "")
        .with_utility_classes(format!("icon-tint {ink}"))
        .render(format!("/explorer-media/{asset}.svg"));
    for key in ["width", "height"] {
        icon.attributes.push((key.into(), side.to_string().into()));
    }
    icon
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
        foundation_ui_runtime::html! {<Stack align="center" spacing="4">{title}{hint}</Stack>};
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
                "menu-trigger kit-menu-button kit-menu-{key} {}",
                if key == "edit" { "menu-shortcuts" } else { "" }
            ),
        )
        .render(true)
    };
    let left = trigger(a);
    let right = trigger(b);
    foundation_ui_runtime::html! {<Stack spacing="16" axis="horizontal" align="center" class="kit-menu-pair">{left}{right}{report}</Stack>}
}
impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let report = text("menu-result", &self.report, "kit-menu-result");
        let top=section("popup","Popup Menu","Supports actions, links, checks, icons, destructive items, custom rows, and nested menus.", pair::<SERVER>(("edit","Edit"),("destructive","Destructive Actions"),Some(report)));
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
        let mut ordinal = 0;
        let entries = items(parent)
            .into_iter()
            .map(|row| {
                if row.key.is_empty() {
                    let id = format!("menu-separator-{level}-{ordinal}");
                    ordinal += 1;
                    foundation_ui_runtime::html! {<Stack id={id} class="kit-menu-rule"/>}
                } else {
                    row.render::<SERVER>(parent, self.side)
                }
            })
            .collect::<Vec<_>>();
        let contents = if parent == "long" {
            foundation_ui_runtime::html! {<Scroll id="menu-scroll" class="kit-menu-scroll choice-fixed-results preserve-viewport reveal-tab-focus"><Stack id="menu-scroll-entries" spacing="0" class="kit-combo-section">{entries}</Stack></Scroll>}
        } else {
            foundation_ui_runtime::html! {<Stack spacing="0" class="kit-combo-section">{entries}</Stack>}
        };
        let id = if level == 0 {
            "menu-popup".to_string()
        } else {
            format!("menu-popup-{level}")
        };
        let placement = if level > 0 {
            format!("menu-branch popup-anchor-menu-item-{parent} kit-menu-subpanel")
        } else {
            let kind = match parent {
                "edit" => "kit-menu-edit-panel",
                "destructive" => "kit-menu-danger-panel",
                "short" | "long" => "popup-top-right kit-menu-list",
                _ => "menu-context-popup kit-menu-context-panel",
            };
            format!("menu-root popup-anchor-menu-{parent} {kind}")
        };
        let class = format!("menu-entries kit-menu-popup {placement}");
        foundation_ui_runtime::html! {<Stack id={id} class={class} spacing="0">{contents}</Stack>}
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
    fn class(&self) -> &'static str {
        if self.branch() {
            "menu-submenu"
        } else if self.link() {
            "external-link"
        } else if self.key == "custom-subtitle" {
            "kit-menu-tall"
        } else {
            ""
        }
    }
    fn ink(&self) -> &'static str {
        if !self.enabled() {
            "kit-menu-muted"
        } else if matches!(self.key.as_str(), "close" | "delete") {
            "kit-menu-danger"
        } else {
            "kit-menu-ink"
        }
    }
    fn caption(&self, id: &str, side: Side) -> Html {
        let (main, detail) = match self.key.as_str() {
            "custom-subtitle" => ("Custom Element", "This is sub-title"),
            "custom-checked" => ("Custom Element", "checked"),
            "custom-info" => ("Custom", "element"),
            "check-side" => {
                return text(
                    &format!("{id}-label"),
                    &format!("Check Side {}", side.label()),
                    self.ink(),
                )
            }
            _ => return text(&format!("{id}-label"), &self.label, self.ink()),
        };
        let title = text(&format!("{id}-label"), main, self.ink());
        let detail = text(
            &format!("{id}-detail"),
            detail,
            "kit-menu-muted kit-menu-small",
        );
        if self.key == "custom-subtitle" {
            foundation_ui_runtime::html! {<Stack spacing="0">{title}{detail}</Stack>}
        } else {
            foundation_ui_runtime::html! {<Stack axis="horizontal" align="center" spacing="4">{title}{detail}</Stack>}
        }
    }
    fn render<const SERVER: bool>(&self, parent: &str, side: Side) -> Html {
        let command = format!("item-{}", self.key);
        let id = format!("menu-{command}");
        if matches!(self.key.as_str(), "this-is-a-label" | "total-100-items") {
            let label = text(
                &format!("{id}-label"),
                &self.label,
                "kit-menu-muted kit-menu-small",
            );
            return foundation_ui_runtime::html! {<Stack id={id} class="kit-menu-caption">{label}</Stack>};
        }
        let mut children = Vec::new();
        let checked = matches!(self.key.as_str(), "check-side" | "custom-checked");
        let check = || symbol(&format!("{id}-check"), "check", 14, "kit-menu-ink");
        if checked && side == Side::Left {
            children.push(check());
        }
        if let Some((asset, size)) = self.icon(parent) {
            children.push(symbol(&format!("{id}-icon"), asset, size, self.ink()));
        }
        children.push(self.caption(&id, side));
        children.push(foundation_ui_runtime::html! {<Stack class="kit-combo-fill"/>});
        if checked && side == Side::Right {
            children.push(check());
        }
        if self.link() && parent != "context-1" {
            children.push(symbol(
                &format!("{id}-external"),
                "external-link",
                12,
                "kit-menu-muted",
            ));
        }
        if self.branch() {
            children.push(symbol(
                &format!("{id}-arrow"),
                "chevron-right",
                14,
                "kit-menu-muted",
            ));
        }
        if let Some(shortcut) = self.shortcut() {
            children.push(text(
                &format!("{id}-shortcut"),
                shortcut,
                "kit-menu-muted kit-menu-small",
            ));
        }
        let face = foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="6" align="center" class="kit-combo-face">{children}</Stack>};
        let class = format!("menu-item center-face kit-menu-row {}", self.class());
        button::<SERVER>(&command, &self.label, &class).render_with_content(face, self.enabled())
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
