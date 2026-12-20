//! Keep the two Accordion examples independent while sharing the option controls.

use super::{
    button, gesture_action, input_error, toggle, ActionError, ErrorTrace, Html, MountSurface,
};
use foundation_ui::{
    components::{navigation::Accordion, visuals::Icon, Checkbox},
    shared::ui_base::CheckState,
};

struct Row {
    key: &'static str,
    title: &'static str,
    answer: &'static str,
    icon: &'static str,
}
const QUESTIONS: &[Row] = &[
    Row {
        key: "accessible",
        title: "Is it accessible?",
        answer: "Yes. Each item is a button with an aria-expanded state, so screen readers announce whether the section is open, and the whole group can be reached with the keyboard.",
        icon: "info",
    },
    Row {
        key: "content",
        title: "Can it hold any content?",
        answer: "An item takes any element as its content, not just text. The height animation measures whatever you put in it.",
        icon: "inbox",
    },
    Row {
        key: "animated",
        title: "Is it animated?",
        answer: "Yes. Expanding and collapsing animates the height of the content, and the chevron rotates to follow. Items below move along with it.",
        icon: "moon",
    },
    Row {
        key: "disabled-item",
        title: "Disabled item",
        answer: "This item cannot be expanded.",
        icon: "",
    },
];
const SETTINGS: &[Row] = &[
    Row {
        key: "account",
        title: "Account Settings",
        answer: "Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here.",
        icon: "settings",
    },
    Row {
        key: "privacy",
        title: "Privacy & Security",
        answer: "Control who can see your profile and how your data is used.",
        icon: "eye",
    },
    Row {
        key: "help",
        title: "Help & Support",
        answer: "Browse the documentation, or get in touch with the support team.",
        icon: "info",
    },
];

const SIZES: [&str; 4] = ["XSmall", "Small", "Medium", "Large"];
const OPTIONS: [&str; 4] = ["Multiple", "Icons", "Disabled", "Bordered"];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Size,
    Options,
}

#[derive(Debug)]
pub(super) struct Gallery {
    questions: Accordion,
    settings: Accordion,
    size: &'static str,
    menu: Option<Menu>,
    options: std::collections::BTreeSet<&'static str>,
}

impl Default for Gallery {
    fn default() -> Self {
        let mut questions = Accordion::new("accordion-default", false);
        questions.toggle_key("accessible");
        let mut settings = Accordion::new("accordion-custom", false);
        settings.toggle_key("account");
        Self {
            questions,
            settings,
            size: "Medium",
            menu: None,
            options: std::collections::BTreeSet::new(),
        }
    }
}

impl Gallery {
    pub(super) fn change(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        let menu = self.menu.take();
        match command {
            "size" | "options" => {
                let requested = if command == "size" {
                    Menu::Size
                } else {
                    Menu::Options
                };
                self.menu = (menu != Some(requested)).then_some(requested);
            }
            _ if command.starts_with("size-") => {
                self.size = SIZES
                    .into_iter()
                    .find(|v| v.eq_ignore_ascii_case(&command[5..]))
                    .ok_or_else(|| input_error("Choose an accordion size"))?;
            }
            _ if command.starts_with("option-") => {
                let key = OPTIONS
                    .into_iter()
                    .find(|v| v.eq_ignore_ascii_case(&command[7..]))
                    .ok_or_else(|| input_error("Choose an accordion option"))?;
                if !self.options.remove(key) {
                    self.options.insert(key);
                }
                let multiple = self.options.contains("Multiple");
                self.questions.set_multiple(multiple);
                self.settings.set_multiple(multiple);
            }
            _ if self.options.contains("Disabled") || command == "disabled-item" => {}
            _ => {
                for (rows, group) in [
                    (QUESTIONS, &mut self.questions),
                    (SETTINGS, &mut self.settings),
                ] {
                    if let Some(row) = rows.iter().find(|row| row.key == command) {
                        group.toggle_key(row.key);
                        return Ok(());
                    }
                }
                return Err(input_error("Choose an accordion header"));
            }
        }
        Ok(())
    }

    fn toolbar<const SERVER: bool>(&self) -> Html {
        let size = self.menu::<SERVER>(Menu::Size);
        let options = self.menu::<SERVER>(Menu::Options);
        foundation_ui_runtime::html! {
            <Stack class="accordion-end" axis="horizontal" spacing="0">{size}{options}</Stack>
        }
    }

    fn menu<const SERVER: bool>(&self, which: Menu) -> Html {
        let (key, caption, prefix, labels) = match which {
            Menu::Size => ("size", format!("Size: {}", self.size), "size", SIZES),
            Menu::Options => ("options", "Options".to_owned(), "option", OPTIONS),
        };
        let menu_id = format!("accordion-{key}-menu");
        let expanded = self.menu == Some(which);
        let trigger = button::<SERVER>("Accordion", key, caption)
            .with_selected(expanded)
            .with_utility_classes(if expanded {
                "accordion-tool accordion-tool-open menu-trigger"
            } else {
                "accordion-tool menu-trigger"
            })
            .render(true);
        let menu = expanded.then(|| {
            let choices = labels
                .into_iter()
                .map(|label| {
                    let checked = match which {
                        Menu::Size => label == self.size,
                        Menu::Options => self.options.contains(label),
                    };
                    let command = format!("{prefix}-{}", label.to_lowercase());
                    let item =
                        button::<SERVER>("Accordion", &command, label).with_selected(checked);
                    let label_id = format!("accordion-{command}-label");
                    let mark = checked.then(|| {
                        let mark_id = format!("accordion-{command}-check");
                        foundation_ui_runtime::html! {<Text id={mark_id} class="accordion-heading">{"✓"}</Text>}
                    });
                    let face = foundation_ui_runtime::html! {
                        <Stack class="accordion-face" axis="horizontal" spacing="8">
                            <Text id={label_id} class="accordion-heading">{label}</Text>
                            <Stack class="accordion-grow"/>
                            {mark}
                        </Stack>
                    };
                    item.with_utility_classes(if checked {
                        "menu-item accordion-option accordion-selected"
                    } else {
                        "menu-item accordion-option"
                    })
                        .render_with_content(face, true)
                })
                .collect::<Vec<_>>();
            let popup_id = format!("accordion-{key}-choices");
            let class =
                format!("menu-entries accordion-menu popup-anchor-accordion-{key} popup-top-right");
            foundation_ui_runtime::html! {<Stack id={popup_id} class={class}>{choices}</Stack>}
        });
        foundation_ui_runtime::html! {
            <Stack id={menu_id} class="menu" spacing="0">{trigger}{menu}</Stack>
        }
    }

    pub(super) fn render<const SERVER: bool>(&self, detail: bool, surface: MountSurface) -> Html {
        let rows = self.rows::<SERVER>(false, surface);
        let class = if self.options.contains("Bordered") {
            "accordion-group accordion-border"
        } else {
            "accordion-group"
        };
        let group = foundation_ui_runtime::html! {<Stack id="accordion-default" class={class} spacing="0">{rows}</Stack>};
        if !detail {
            return group;
        }
        let toolbar = self.toolbar::<SERVER>();
        let custom = self.rows::<SERVER>(true, surface);
        foundation_ui_runtime::html! {
            <Stack id="accordion-demo" class="accordion-wide" spacing="24">
                {toolbar}
                <Stack class="accordion-wide" spacing="48">
                    <Stack class="kit-section">
                        <Text id="accordion-default-heading" class="accordion-section-title">Default</Text>
                        <Text id="accordion-default-description" class="accordion-caption">Expand one item at a time by default.</Text>
                        <Stack id="accordion-default-section" class="example-frame" align="center">{group}</Stack>
                    </Stack>
                    <Stack class="kit-section">
                        <Text id="accordion-custom-heading" class="accordion-section-title">Custom style</Text>
                        <Stack id="accordion-custom-section" class="example-frame" align="center">
                            <Stack id="accordion-custom" class="accordion-group accordion-rim" spacing="0">
                                <Stack class="accordion-wide accordion-border" spacing="0">{custom}</Stack>
                            </Stack>
                        </Stack>
                    </Stack>
                </Stack>
            </Stack>
        }
    }
    fn rows<const SERVER: bool>(&self, custom: bool, surface: MountSurface) -> Vec<Html> {
        let (rows, group) = if custom {
            (SETTINGS, &self.settings)
        } else {
            (QUESTIONS, &self.questions)
        };
        let mut items = Vec::new();
        for row in rows {
            if !items.is_empty() {
                items.push(foundation_ui_runtime::html! {<Stack class="accordion-divider"/>});
            }
            let open = group.is_open(row.key);
            let enabled = row.key != "disabled-item" && !self.options.contains("Disabled");
            let size = if custom { "Custom" } else { self.size };
            let id = format!("accordion-{}", row.key);
            let show_icon = !row.icon.is_empty() && (custom || self.options.contains("Icons"));
            let leading = show_icon.then(|| {
                let icon = glyph(format!("{id}-icon"), row.icon, surface);
                if custom {
                    let tile = format!("{id}-tile");
                    foundation_ui_runtime::html! {
                        <Stack id={tile} class="accordion-tile" align="center">{icon}</Stack>
                    }
                } else {
                    icon
                }
            });
            let trailing = enabled.then(|| {
                glyph(
                    format!("{id}-chevron"),
                    if open { "chevron-up" } else { "chevron-down" },
                    surface,
                )
            });
            let tag = (row.key == "account")
                .then(|| foundation_ui_runtime::html! {<Text id="accordion-new" class="accordion-tag">New</Text>});
            let title_id = format!("{id}-title");
            let title = row.title;
            let title_class = if !enabled {
                "accordion-heading accordion-muted"
            } else if custom {
                "accordion-heading accordion-bold"
            } else {
                "accordion-heading"
            };
            let face = foundation_ui_runtime::html! {
                <Stack class="accordion-face" axis="horizontal" spacing="8">
                    {leading}<Text id={title_id} class={title_class}>{title}</Text>{tag}
                    <Stack class="accordion-grow"/>{trailing}
                </Stack>
            };
            let mut header = button::<SERVER>("Accordion", row.key, title)
                .with_utility_classes(format!("accordion-header accordion-header-{size}"))
                .render_with_content(face, enabled);
            header.children[0]
                .attributes
                .push(("expanded".into(), open.to_string().into()));
            items.push(header);
            let body_id = format!("{id}-body");
            if open {
                let answer_id = format!("{id}-answer");
                let class =
                    format!("accordion-slide accordion-open accordion-wide accordion-body-{size}");
                let text = row.answer;
                let controls = (row.key == "content").then(controls::<SERVER>);
                let color = if custom {
                    "accordion-answer accordion-muted"
                } else {
                    "accordion-answer"
                };
                items.push(foundation_ui_runtime::html! {
                    <Stack id={body_id} class={class} spacing="12">
                        <Text id={answer_id} class={color}>{text}</Text>
                        {controls}
                    </Stack>
                });
            } else {
                items.push(foundation_ui_runtime::html!{<Stack id={body_id} class="accordion-slide accordion-closed" spacing="0"/>});
            }
        }
        items
    }
}

fn glyph(id: String, key: &'static str, surface: MountSurface) -> Html {
    let path = if surface == MountSurface::Native {
        key.to_owned()
    } else {
        format!("/explorer-media/{key}.svg")
    };
    let class = if key.starts_with("chevron-") {
        "icon-tint accordion-glyph accordion-muted accordion-chevron"
    } else {
        "icon-tint accordion-glyph accordion-muted"
    };
    let mut icon = Icon::new(id, "").with_utility_classes(class).render(path);
    for dimension in ["width", "height"] {
        icon.attributes.push((dimension.into(), "16".into()));
    }
    icon
}

fn controls<const SERVER: bool>() -> Html {
    let switch = toggle::<SERVER>("accordion-switch", "Switch", false);
    let checkbox = Checkbox::new(
        "accordion-checkbox",
        "Or a Checkbox",
        gesture_action::<SERVER>(),
    );
    let checkbox = if SERVER {
        checkbox.with_action_state()
    } else {
        checkbox
    }
    .render(CheckState::Unchecked, true);
    let checkbox = super::sample_actions::with_class(checkbox, "checkbox-show-label");
    foundation_ui_runtime::html! {<Stack axis="horizontal" class="accordion-controls" spacing="16">{switch}{checkbox}</Stack>}
}
