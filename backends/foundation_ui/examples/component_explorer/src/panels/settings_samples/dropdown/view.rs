//! Render the toolbar and the three joined pairs with independent named actions.
use super::{
    change_action, Gallery, Html, Scale, Split, COMPACT, DISABLED, LOADING, OPTIONS, SELECTED,
    SIZES, SPLITS,
};
use foundation_ui::components::{visuals::Icon, Button};

fn action<const SERVER: bool>(name: &str, label: &str) -> Button {
    let button = Button::new(name.to_owned(), label.to_owned(), change_action::<SERVER>())
        .with_value(name.to_owned());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}
fn glyph(id: String, asset: &str, size: u8, classes: &str) -> Html {
    let mut image = Icon::new(id, "")
        .with_utility_classes(format!("icon-tint decorative-icon {classes}"))
        .render(format!("/explorer-media/{asset}.svg"));
    for dim in ["width", "height"] {
        image.attributes.push((dim.into(), size.to_string().into()));
    }
    image
}
fn popup(key: &str, anchor: &str, items: Vec<Html>) -> Html {
    let id = format!("dropdown-{key}-menu");
    let class=format!("menu-entries button-demo-menu popup-anchor-{anchor} popup-top-right popup-dropdown popup-gap-4");
    foundation_ui_runtime::html! {<Stack id={id} class={class} spacing="0">{items}</Stack>}
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let scale = SIZES
            .iter()
            .find(|(scale, _, _)| *scale == self.size)
            .expect("All sizes have labels")
            .2;
        let size = self.tool::<SERVER>(
            "size",
            &format!("Size: {scale}"),
            "joined-left dropdown-size-face",
        );
        let options =
            self.tool::<SERVER>("options", "Options", "joined-right dropdown-options-face");
        let last = self.last;
        let sections = SPLITS
            .iter()
            .map(|split| self.section::<SERVER>(split))
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {
            <Stack class="button-demo-gallery" spacing="24">
                <Stack axis="horizontal" class="button-demo-section" spacing="0">
                    <Stack class="kit-combo-fill"/>{size}{options}
                </Stack>
                <Stack axis="horizontal" spacing="4">
                    <Text id="dropdown-last-prefix" class="dropdown-report">{"Last action:"}</Text>
                    <Text id="dropdown-last" class="dropdown-report">{last}</Text>
                </Stack>
                <Stack class="button-demo-section" spacing="48">{sections}</Stack>
            </Stack>
        }
    }
    fn focus(&self, key: &str) -> &'static str {
        if self.restore == Some(key) {
            "focus-on-update"
        } else {
            ""
        }
    }
    fn tool<const SERVER: bool>(&self, key: &str, label: &str, classes: &str) -> Html {
        let name = format!("dropdown-{key}");
        let active = self.open == Some(key);
        let trigger = action::<SERVER>(&name, label)
            .with_selected(active)
            .with_utility_classes(format!(
                "accordion-tool button-tool center-face menu-trigger selected-face {classes} {}",
                self.focus(key)
            ))
            .render(true);
        let choices = active.then(|| {
            let entry = |id, label, checked| {
                action::<SERVER>(id, label)
                    .with_utility_classes("menu-item accordion-option avatar-choice selected-face")
                    .with_selected(checked)
                    .render(true)
            };
            let items = if key == "size" {
                SIZES
                    .into_iter()
                    .map(|(size, id, title)| entry(id, title, self.size == size))
                    .collect()
            } else {
                OPTIONS
                    .into_iter()
                    .map(|(flag, id, title)| entry(id, title, self.has(flag)))
                    .collect()
            };
            popup(key, &name, items)
        });
        foundation_ui_runtime::html! {<Stack class="menu" spacing="0">{trigger}{choices}</Stack>}
    }
    fn section<const SERVER: bool>(&self, split: &Split) -> Html {
        let key = split.key;
        let base = format!("dropdown-{key}");
        let frame = format!("{base}-frame");
        let heading = format!("{base}-heading");
        let title = split.title;
        let selected = self.has(SELECTED) && key != "save";
        let size = if key == "recent" {
            Scale::Small
        } else {
            self.size
        };
        let mut style = match key {
            "export" => "button-demo-primary",
            "save" => "button-demo-default",
            _ => "button-demo-ghost",
        };
        if selected {
            style = "button-demo-selected";
        }
        if self.has(DISABLED) {
            style = "button-demo-disabled";
        }
        let class = format!(
            "button-demo center-face selected-face {style} {}",
            size.face()
        );
        let primary = self.primary::<SERVER>(split, &class, size, selected);
        let arrow = self.arrow::<SERVER>(split, &class, size, selected);
        let pair = if key == "recent" && !self.has(DISABLED) && !selected {
            if self.open == Some(key) {
                "button-demo-joined dropdown-ghost-held"
            } else {
                "button-demo-joined hover-group dropdown-ghost"
            }
        } else {
            "button-demo-joined"
        };
        let name = format!("{base}-pair");
        foundation_ui_runtime::html! {
            <Stack class="button-demo-section" spacing="0">
              <Text id={heading} class="button-demo-heading">{title}</Text>
              <Stack id={frame} class="kit-combo-frame" align="center" spacing="0">
                <Stack id={name} class={pair} axis="horizontal" spacing="0" align="center">{primary}{arrow}</Stack>
              </Stack>
            </Stack>
        }
    }
    fn primary<const SERVER: bool>(
        &self,
        split: &Split,
        class: &str,
        size: Scale,
        selected: bool,
    ) -> Html {
        let id = format!("dropdown-{}-primary", split.key);
        let compact = if self.has(COMPACT) && split.key != "recent" {
            size.compact()
        } else {
            ""
        };
        let classes = format!("{class} joined-left {compact}");
        let enabled = !self.has(DISABLED);
        let control = if split.key == "save" && self.has(LOADING) {
            let loader = glyph(
                "dropdown-save-loader".to_owned(),
                "loader",
                size.icon(),
                "button-ghost-icon spinner-ring spinner-eased",
            );
            let label = split.primary;
            let face = foundation_ui_runtime::html! {<Stack axis="horizontal" class="button-demo-face" spacing="6">{loader}<Text>{label}</Text></Stack>};
            Button::passive(id, label)
                .with_utility_classes(format!("{classes} loading-face"))
                .with_selected(false)
                .render_with_content(face, enabled)
        } else {
            action::<SERVER>(&id, split.primary)
                .with_utility_classes(classes)
                .with_selected(selected)
                .render(enabled)
        };
        if split.key == "save" && enabled && !self.has(LOADING) {
            foundation_ui_runtime::html! {<Stack class="hover-group" spacing="0">{control}<Text id="dropdown-save-tip" class="hover-tooltip att-tooltip">{"Save the current document"}</Text></Stack>}
        } else {
            control
        }
    }
    fn arrow<const SERVER: bool>(
        &self,
        split: &Split,
        class: &str,
        size: Scale,
        selected: bool,
    ) -> Html {
        let key = split.key;
        let id = format!("dropdown-{key}-arrow");
        let expanded = self.open == Some(key);
        let open = if expanded { "split-expanded" } else { "" };
        let arrow = glyph(
            format!("dropdown-{key}-chevron"),
            "chevron-down",
            size.icon(),
            if key == "export" && !selected && !self.has(DISABLED) {
                "button-inverse-icon button-caret"
            } else {
                "button-ghost-icon button-caret"
            },
        );
        let classes = format!(
            "{class} joined-right menu-trigger split-trigger {open} {} {}",
            size.square(),
            self.focus(key)
        );
        let trigger = action::<SERVER>(&id, "More options")
            .with_utility_classes(classes)
            .with_selected(selected)
            .render_with_content(arrow, !self.has(DISABLED));
        let menu = expanded.then(|| {
            let items = split
                .choices
                .iter()
                .enumerate()
                .map(|(index, (title, _))| {
                    action::<SERVER>(&format!("dropdown-{key}-item-{index}"), title)
                        .with_utility_classes("menu-item accordion-option")
                        .render(true)
                })
                .collect();
            popup(key, &id, items)
        });
        foundation_ui_runtime::html! {<Stack class="menu split-menu" spacing="0">{trigger}{menu}</Stack>}
    }
}

impl Scale {
    fn face(self) -> &'static str {
        match self {
            Self::Tiny => "button-demo-xs",
            Self::Small => "button-demo-small",
            Self::Medium => "button-demo-medium",
            Self::Large => "button-demo-large",
        }
    }
    fn square(self) -> &'static str {
        match self {
            Self::Tiny => "button-square-xs",
            Self::Small => "button-square-small",
            _ => "button-square",
        }
    }
    fn compact(self) -> &'static str {
        match self {
            Self::Tiny => "",
            Self::Small => "button-compact-small",
            _ => "button-compact",
        }
    }
    fn icon(self) -> u8 {
        match self {
            Self::Tiny => 12,
            Self::Small => 14,
            _ => 16,
        }
    }
}
