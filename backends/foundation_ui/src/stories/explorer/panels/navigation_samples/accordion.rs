//! Keep the two Accordion examples independent while sharing the option controls.

use super::{
    button, gesture_action, input_error, toggle, ActionError, ErrorTrace, Html, MountSurface,
};
use crate::{
    components::{
        menus::{MenuCommand, MenuEntry, MenuPopupPlacement, ToolbarMenu, ToolbarMenuState},
        navigation::{
            Accordion, AccordionIconAssets, AccordionItem, AccordionSize, AccordionStyle,
        },
        Checkbox,
    },
    shared::ui_base::CheckState,
    stories::explorer::panels::sample_actions,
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

const SIZES: [AccordionSize; 4] = [
    AccordionSize::XSmall,
    AccordionSize::Small,
    AccordionSize::Medium,
    AccordionSize::Large,
];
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
    size: AccordionSize,
    menu: ToolbarMenuState<Menu>,
    options: std::collections::BTreeSet<&'static str>,
    switch_on: bool,
    checkbox_checked: bool,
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
            size: AccordionSize::Medium,
            menu: ToolbarMenuState::new(),
            options: std::collections::BTreeSet::new(),
            switch_on: false,
            checkbox_checked: false,
        }
    }
}

impl Gallery {
    pub(super) fn set_control(
        &mut self,
        name: &str,
        checked: bool,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match name {
            "accordion-switch" => self.switch_on = checked,
            "accordion-checkbox" => self.checkbox_checked = checked,
            _ => return Err(input_error("Use an accordion content control")),
        }
        Ok(())
    }
    pub(super) fn change(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "size" | "options" => {
                let requested = if command == "size" {
                    Menu::Size
                } else {
                    Menu::Options
                };
                self.menu.toggle(requested);
            }
            _ => {
                self.menu.close();
                self.apply_command(command)?;
            }
        }
        Ok(())
    }

    fn apply_command(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            _ if command.starts_with("size-") => {
                self.size = AccordionSize::from_label(&command[5..])
                    .filter(|size| SIZES.contains(size))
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
        let (key, caption, prefix, labels): (&str, String, &str, [&str; 4]) = match which {
            Menu::Size => (
                "size",
                format!("Size: {}", self.size.as_str()),
                "size",
                SIZES.map(AccordionSize::as_str),
            ),
            Menu::Options => ("options", "Options".to_owned(), "option", OPTIONS),
        };
        let menu_id = format!("accordion-{key}-menu");
        let expanded = self.menu.is_open(which);
        let trigger =
            button::<SERVER>("Accordion", key, caption.clone()).with_utility_classes(if expanded {
                "accordion-tool accordion-tool-open"
            } else {
                "accordion-tool"
            });
        let action = sample_actions::action::<SERVER, super::Navigation>();
        let entries = labels
            .into_iter()
            .map(|label| {
                let checked = match which {
                    Menu::Size => label == self.size.as_str(),
                    Menu::Options => self.options.contains(label),
                };
                let command = format!("{prefix}-{}", label.to_lowercase());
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
                let cmd = MenuCommand::new(
                    sample_actions::name("Accordion", &command),
                    label,
                    action.clone(),
                    sample_actions::value("Accordion", &command),
                )
                .with_checked(checked)
                .with_utility_classes(if checked {
                    "accordion-option accordion-selected"
                } else {
                    "accordion-option"
                })
                .with_content(face);
                MenuEntry::Command(if SERVER { cmd.with_action_state() } else { cmd })
            })
            .collect();
        ToolbarMenu::new(menu_id, caption, trigger, entries)
            .with_container_spacing("0")
            .with_popup_id(format!("accordion-{key}-choices"))
            .with_popup_placement(MenuPopupPlacement::TopRight)
            .with_popup_classes("accordion-menu")
            .render(expanded)
    }

    pub(super) fn render<const SERVER: bool>(&self, detail: bool, surface: MountSurface) -> Html {
        let disabled = self.options.contains("Disabled");
        let icon_assets = AccordionIconAssets::for_web_assets(
            surface != MountSurface::Native,
            "/explorer-media/",
            ".svg",
        );
        let default_items = build_items::<SERVER>(QUESTIONS, self.switch_on, self.checkbox_checked);
        let group = self
            .questions
            .clone()
            .with_size(self.size)
            .with_style(if self.options.contains("Bordered") {
                AccordionStyle::Bordered
            } else {
                AccordionStyle::Plain
            })
            .with_disabled(disabled)
            .with_icons(self.options.contains("Icons"))
            .with_icon_asset_mode(icon_assets.clone())
            .render(&default_items);
        if !detail {
            return group;
        }
        let toolbar = self.toolbar::<SERVER>();
        let custom_items = build_items::<SERVER>(SETTINGS, self.switch_on, self.checkbox_checked);
        let custom = self
            .settings
            .clone()
            .with_size(AccordionSize::Custom)
            .with_style(AccordionStyle::Framed)
            .with_disabled(disabled)
            .with_icons(true)
            .with_icon_tiles(true)
            .with_bold_titles(true)
            .with_muted_answers(true)
            .with_icon_asset_mode(icon_assets)
            .render(&custom_items);
        foundation_ui_runtime::html! {
            <Stack id="accordion-demo" class="accordion-wide" spacing="23">
                {toolbar}
                <Stack class="accordion-wide" spacing="54">
                    <Stack class="kit-section">
                        <Text id="accordion-default-heading" class="accordion-section-title">Default</Text>
                        <Text id="accordion-default-description" class="accordion-caption">Expand one item at a time by default.</Text>
                        <Stack id="accordion-default-section" class="example-frame" align="center">{group}</Stack>
                    </Stack>
                    <Stack class="kit-section">
                        <Text id="accordion-custom-heading" class="accordion-section-title">Custom style</Text>
                        <Stack id="accordion-custom-section" class="example-frame" align="center">{custom}</Stack>
                    </Stack>
                </Stack>
            </Stack>
        }
    }
}

fn build_items<const SERVER: bool>(
    rows: &[Row],
    switch_on: bool,
    checkbox_checked: bool,
) -> Vec<AccordionItem> {
    rows.iter()
        .map(|row| {
            let mut item = AccordionItem::section(
                row.key,
                button::<SERVER>("Accordion", row.key, row.title),
                row.title,
            )
            .with_enabled(row.key != "disabled-item")
            .with_icon(row.icon)
            .with_answer(row.answer);
            if row.key == "account" {
                item = item.with_badge(
                    foundation_ui_runtime::html! {<Text id="accordion-new" class="accordion-tag">New</Text>},
                );
            }
            if row.key == "content" {
                item = item.with_content(controls::<SERVER>(switch_on, checkbox_checked));
            }
            item
        })
        .collect()
}

fn controls<const SERVER: bool>(switch_on: bool, checkbox_checked: bool) -> Html {
    let switch = toggle::<SERVER>("accordion-switch", "Switch", switch_on);
    let checkbox = Checkbox::new(
        "accordion-checkbox",
        "Or a Checkbox",
        gesture_action::<SERVER>(),
    );
    let check_state = if checkbox_checked {
        CheckState::Checked
    } else {
        CheckState::Unchecked
    };
    let checkbox = if SERVER {
        checkbox.with_action_state()
    } else {
        checkbox
    }
    .render(check_state, true);
    let checkbox = super::sample_actions::with_class(checkbox, "checkbox-show-label");
    foundation_ui_runtime::html! {<Stack axis="horizontal" class="accordion-controls" spacing="16">{switch}{checkbox}</Stack>}
}
