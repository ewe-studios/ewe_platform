//! The desktop examples keep their own disclosure and notification choices.

use super::{
    button, gesture_action, input_error, sample_actions, ActionError, Button, ErrorTrace, Html,
};
use crate::{
    components::{
        navigation::{Collapsible, CollapsibleTriggerPlacement},
        visuals::Icon,
        Checkbox,
    },
    shared::ui_base::CheckState,
};
use std::collections::BTreeSet;

const NOTICES: [(&str, &str); 3] = [
    ("collapsible-push", "Push notifications"),
    ("collapsible-email", "Email notifications"),
    ("collapsible-sms", "SMS notifications"),
];

#[derive(Debug)]
pub(super) struct Gallery {
    open: BTreeSet<&'static str>,
    notifications: [bool; 3],
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            open: BTreeSet::from(["settings", "api-keys", "components", "profile"]),
            notifications: [true, false, false],
        }
    }
}

impl Gallery {
    pub(super) fn toggle(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        let Some(key) = [
            "order",
            "faq",
            "toggle-usage",
            "settings",
            "api-keys",
            "components",
            "ui",
            "profile",
        ]
        .into_iter()
        .find(|k| *k == command)
        else {
            return Err(input_error("Choose a disclosure on the visible example"));
        };
        if !self.open.remove(key) {
            self.open.insert(key);
        }
        Ok(())
    }

    pub(super) fn set(
        &mut self,
        source: &str,
        checked: bool,
    ) -> Result<(), ErrorTrace<ActionError>> {
        let Some(index) = NOTICES.iter().position(|(key, _)| *key == source) else {
            return Err(input_error("Choose a notification option"));
        };
        self.notifications[index] = checked;
        Ok(())
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let sections = vec![
            section(
                "basic",
                "Basic",
                "A trigger beside the title, with a summary that stays visible.",
                self.order::<SERVER>(),
            ),
            section(
                "row-trigger",
                "Row trigger",
                "The whole row is the trigger, as used by FAQ entries.",
                self.faq::<SERVER>(),
            ),
            section(
                "bottom-trigger",
                "Bottom trigger",
                "The trigger sits on the bottom edge of the card it opens.",
                self.usage::<SERVER>(),
            ),
            section(
                "settings",
                "Settings",
                "Holds optional controls, keeping the default view short.",
                self.settings::<SERVER>(),
            ),
            section(
                "row-actions",
                "Row actions",
                "Actions live beside the trigger, in the header and in every row.",
                self.keys::<SERVER>(),
            ),
            section(
                "nested",
                "Nested",
                "Panels nest to any depth, here as a file tree.",
                self.tree::<SERVER>(),
            ),
            section(
                "profile",
                "Profile",
                "Shows who someone is, and their details only on request.",
                self.profile::<SERVER>(),
            ),
        ];
        foundation_ui_runtime::html! {<Stack class="co-wide" spacing="48">{sections}</Stack>}
    }

    fn order<const SERVER: bool>(&self) -> Html {
        let disclosure = Collapsible::new(
            "",
            "",
            button::<SERVER>("Collapsible", "order", "Toggle details"),
        )
        .with_container_class("co-wide")
        .with_spacing("8")
        .with_trigger_class("co-action center-face co-square")
        .with_trigger_tooltip("Toggle details");
        let status = foundation_ui_runtime::html! {
            <Stack axis="horizontal" id="collapsible-status-row" class="co-line co-border co-radius-lg co-status">
                <Text id="collapsible-status" class="co-muted">{"Status"}</Text>
                <Stack class="co-grow"/><Text id="collapsible-shipped" class="co-ok">{"Shipped"}</Text>
            </Stack>
        };
        let details = foundation_ui_runtime::html! {
            <Stack class="co-wide" spacing="8">
                <Stack class="co-wide co-border co-radius-lg co-detail-row" spacing="0">
                    <Text id="collapsible-shipping" class="co-medium">{"Shipping address"}</Text>
                    <Text id="collapsible-address" class="co-muted">{"100 Market St, San Francisco"}</Text>
                </Stack>
                <Stack class="co-wide co-border co-radius-lg co-detail-row" spacing="0">
                    <Text id="collapsible-items" class="co-medium">{"Items"}</Text>
                    <Text id="collapsible-quantity" class="co-muted">{"2x Studio Headphones"}</Text>
                </Stack>
            </Stack>
        };
        disclosure.render_custom(
            self.open.contains("order"),
            true,
            icon_ink("order-icon", "chevrons-up-down"),
            |trigger| {
                foundation_ui_runtime::html! {
                    <Stack axis="horizontal" class="co-line co-order">
                        <Text id="collapsible-order-title" class="co-bold">{"Order #4189"}</Text>
                        <Stack class="co-grow"/>{trigger}
                    </Stack>
                }
            },
            Some(status),
            vec![details],
        )
    }

    fn faq<const SERVER: bool>(&self) -> Html {
        let open = self.open.contains("faq");
        let question = "How do I reset my password?";
        let disclosure = Collapsible::new("", "", button::<SERVER>("Collapsible", "faq", question))
            .with_container_class("co-wide co-border")
            .with_spacing("12")
            .with_trigger_classes(
                "co-action center-face co-wide co-expanded",
                "co-action center-face co-wide co-closed",
            );
        let arrow = Collapsible::chevron("collapsible-faq-icon", open);
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" class="co-line">
                <Text id="collapsible-question">{question}</Text>
                <Stack class="co-grow"/>
                {arrow}
            </Stack>
        };
        let instructions = "Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one.";
        let answer = foundation_ui_runtime::html! {
            <Text id="collapsible-answer" class="co-wide co-muted co-answer">{instructions}</Text>
        };
        disclosure.render_with_face(open, true, face, vec![answer])
    }

    fn usage<const SERVER: bool>(&self) -> Html {
        let open = self.open.contains("toggle-usage");
        let disclosure = Collapsible::new(
            "",
            "",
            button::<SERVER>("Collapsible", "toggle-usage", "Toggle details"),
        )
        .with_container_class("co-wide")
        .with_spacing("12")
        .with_trigger_placement(CollapsibleTriggerPlacement::Bottom)
        .with_trigger_wrapper_class("co-bottom")
        .with_trigger_class("co-action center-face co-circle")
        .with_trigger_tooltip("Toggle details");
        let billing = Button::passive("collapsible-billing", "Billing")
            .with_utility_classes("co-action co-billing")
            .render(true);
        let summary = foundation_ui_runtime::html! {
            <Stack class="co-wide co-border co-radius-lg co-cost" spacing="8">
                <Stack class="co-line co-question" axis="horizontal">
                    <Text id="collapsible-spent" class="co-medium">{"$18.08 / $20"}</Text>
                    <Stack class="co-grow"/>
                    <Text id="collapsible-amount" class="co-medium">{"$200"}</Text>
                </Stack>
                <Stack id="collapsible-track" class="co-wide co-track"><Stack id="collapsible-fill" class="co-fill"/></Stack>
            </Stack>
        };
        let rows = [
            ("requests", "Requests", "$210.84"),
            ("cpu", "Active CPU", "$21.95"),
            ("events", "Events", "$21.20"),
            ("storage", "Storage", "$20.45"),
        ]
        .map(|(key, label, price)| {
            let name = format!("collapsible-{key}");
            let cost = format!("{name}-cost");
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" class="co-line">
                    <Text id={name} class="co-small co-medium co-muted">{label}</Text>
                    <Stack class="co-grow"/>
                    <Text id={cost} class="co-small co-medium">{price}</Text>
                </Stack>
            }
        })
        .to_vec();
        let details = foundation_ui_runtime::html! {<Stack class="co-wide" spacing="8">{rows}</Stack>};
        let trigger_icon = sample_actions::with_class(
            Collapsible::vertical_chevron("collapsible-usage-icon", open),
            "co-ink",
        );
        let card = disclosure.render_bottom_card(
            open,
            true,
            "collapsible-usage-card",
            "co-wide co-border co-inset",
            trigger_icon,
            summary,
            vec![details],
        );
        foundation_ui_runtime::html! {
            <Stack class="co-wide" spacing="12">
                <Stack class="co-line co-cycle" axis="horizontal">
                    <Text id="collapsible-cycle" class="co-muted co-cycle-text">{"3 days remaining in cycle"}</Text>
                    <Stack class="co-grow"/>
                    {billing}
                </Stack>
                {card}
            </Stack>
        }
    }

    fn settings<const SERVER: bool>(&self) -> Html {
        let open = self.open.contains("settings");
        let disclosure = Collapsible::new(
            "",
            "",
            button::<SERVER>("Collapsible", "settings", "Notification settings"),
        )
        .with_container_class("co-wide")
        .with_spacing("8")
        .with_trigger_class("co-action center-face co-wide co-options");
        let arrow = Collapsible::chevron("collapsible-settings-icon", open);
        let face = foundation_ui_runtime::html! {
            <Stack class="co-line co-center" axis="horizontal" spacing="8">
                {arrow}<Text id="collapsible-settings-label">{"Notification settings"}</Text>
            </Stack>
        };
        let mut rows = Vec::new();
        for ((id, label), checked) in NOTICES.into_iter().zip(self.notifications) {
            if !rows.is_empty() {
                rows.push(foundation_ui_runtime::html! {<Stack class="co-line-rule"/>});
            }
            let control = Checkbox::new(id, label, gesture_action::<SERVER>());
            let control = if SERVER {
                control.with_action_state()
            } else {
                control
            };
            let state = if checked {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
            let option =
                sample_actions::with_class(control.render(state, true), "checkbox-show-label");
            rows.push(foundation_ui_runtime::html! {<Stack class="co-option">{option}</Stack>});
        }
        let group = foundation_ui_runtime::html! {
            <Stack id="collapsible-settings-group" class="co-border co-radius-lg co-wide" spacing="0">{rows}</Stack>
        };
        disclosure.render_with_face(open, true, face, vec![group])
    }

    fn keys<const SERVER: bool>(&self) -> Html {
        let open = self.open.contains("api-keys");
        let disclosure = Collapsible::new(
            "collapsible-keys-group",
            "",
            button::<SERVER>("Collapsible", "api-keys", "API Keys"),
        )
        .with_container_class("co-wide co-border co-inset")
        .with_spacing("12")
        .with_trigger_class("co-action center-face co-grow co-question");
        let arrow = Collapsible::chevron("collapsible-api-keys-icon", open);
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" class="co-line" spacing="8">
                {arrow}<Text id="collapsible-api-label" class="co-medium">{"API Keys"}</Text>
            </Stack>
        };
        let add = passive("add-key", "Add key", "plus");
        let rows = [
            ("production", "Production", "PRDK230454*242SDIFPPL"),
            ("development", "Development", "DUILO30454*242SDIFUIP"),
            ("staging", "Staging", "IPPODAS230454*242SDI"),
        ]
        .map(|(id, label, mask)| {
            let star =
                sample_actions::with_class(icon(&format!("{id}-star"), "asterisk"), "co-green");
            let tile = format!("collapsible-{id}-tile");
            let name = format!("collapsible-{id}");
            let value = format!("{name}-mask");
            let more = passive(&format!("{id}-more"), "More", "ellipsis");
            foundation_ui_runtime::html! {
                <Stack class="co-line co-question" axis="horizontal" spacing="8">
                    <Stack id={tile} class="co-tile">{star}</Stack>
                    <Text id={name} class="co-name">{label}</Text>
                    <Text id={value} class="co-mask co-grow">{mask}</Text>
                    {more}
                </Stack>
            }
        })
        .to_vec();
        let list = foundation_ui_runtime::html! {<Stack class="co-wide" spacing="8">{rows}</Stack>};
        disclosure.render_custom(
            open,
            true,
            face,
            |header| {
                foundation_ui_runtime::html! {
                    <Stack class="co-line co-question" axis="horizontal" spacing="8">{header}{add}</Stack>
                }
            },
            None,
            vec![list],
        )
    }

    fn tree<const SERVER: bool>(&self) -> Html {
        let ui_open = self.open.contains("ui");
        let ui_folder = Collapsible::new("", "", button::<SERVER>("Collapsible", "ui", "ui"))
            .with_container_class("co-wide")
            .with_spacing("0")
            .with_trigger_wrapper_class("co-wide co-depth-1")
            .with_trigger_class("co-action center-face co-tree")
            .render_with_face(
                ui_open,
                true,
                folder_face("ui", "ui", ui_open),
                vec![
                    tree_file("button", "button.rs", "co-wide co-depth-2"),
                    tree_file("card", "card.rs", "co-wide co-depth-2"),
                    tree_file("dialog", "dialog.rs", "co-wide co-depth-2"),
                ],
            );

        let components_open = self.open.contains("components");
        let components_folder = Collapsible::new(
            "",
            "",
            button::<SERVER>("Collapsible", "components", "components"),
        )
        .with_container_class("co-wide")
        .with_spacing("0")
        .with_trigger_wrapper_class("co-wide")
        .with_trigger_class("co-action center-face co-tree")
        .render_with_face(
            components_open,
            true,
            folder_face("components", "components", components_open),
            vec![
                ui_folder,
                tree_file("login", "login_form.rs", "co-wide co-depth-1"),
            ],
        );

        let main_file = tree_file("main", "main.rs", "co-wide");
        foundation_ui_runtime::html! {
            <Stack class="co-wide co-border co-tree-box" spacing="0">
                {components_folder}
                {main_file}
            </Stack>
        }
    }

    fn profile<const SERVER: bool>(&self) -> Html {
        let open = self.open.contains("profile");
        let disclosure = Collapsible::new(
            "",
            "",
            button::<SERVER>("Collapsible", "profile", "Jason Lee"),
        )
        .with_container_class("co-wide co-border co-inset")
        .with_spacing("12")
        .with_trigger_class("co-action center-face co-wide co-question");
        let arrow = Collapsible::chevron("collapsible-profile-icon", open);
        let face = foundation_ui_runtime::html! {
            <Stack class="co-line" axis="horizontal" spacing="8">
                <Text id="collapsible-avatar" class="co-avatar">{"JL"}</Text>
                <Text id="collapsible-handle" class="co-medium">{"@huacnlee"}</Text>
                <Stack class="co-grow"/>
                {arrow}
            </Stack>
        };
        let fields = [
            ("activity", "inbox", "Last activity", "2 hours ago"),
            ("online", "calendar", "Online since", "Today, 9:00 AM"),
            ("location", "globe", "Location", "Hong Kong"),
        ]
        .map(|(id, key, label, value)| {
            let glyph = icon(&format!("{id}-icon"), key);
            let name = format!("collapsible-{id}");
            let detail = format!("{name}-value");
            foundation_ui_runtime::html! {
                <Stack class="co-line" axis="horizontal" spacing="8">
                    {glyph}<Text id={name} class="co-muted co-small">{label}</Text>
                    <Text id={detail} class="co-small co-medium">{value}</Text>
                </Stack>
            }
        })
        .to_vec();
        let list = foundation_ui_runtime::html! {<Stack class="co-wide" spacing="8">{fields}</Stack>};
        disclosure.render_with_face(open, true, face, vec![list])
    }
}

fn folder_face(key: &str, label: &'static str, open: bool) -> Html {
    let arrow = Collapsible::chevron(format!("collapsible-{key}-icon"), open);
    let symbol = icon(
        &format!("{key}-symbol"),
        if open { "folder-open" } else { "folder" },
    );
    let id = format!("collapsible-{key}-label");
    foundation_ui_runtime::html! {
        <Stack class="co-line" axis="horizontal" spacing="8">
            {arrow}{symbol}<Text id={id}>{label}</Text>
        </Stack>
    }
}

fn tree_file(key: &str, label: &'static str, row_class: &'static str) -> Html {
    let symbol = icon(&format!("{key}-symbol"), "file");
    let id = format!("collapsible-{key}-label");
    let face = foundation_ui_runtime::html! {
        <Stack class="co-line" axis="horizontal" spacing="8">
            <Stack class="co-spacer"/>{symbol}<Text id={id}>{label}</Text>
        </Stack>
    };
    let control = Button::passive(format!("collapsible-{key}"), label)
        .with_utility_classes("co-action center-face skip-tab co-tree")
        .render_with_content(face, true);
    foundation_ui_runtime::html! {<Stack class={row_class}>{control}</Stack>}
}

fn icon(name: &str, asset: &'static str) -> Html {
    icon_with_class(name, asset, "icon-tint co-muted")
}

fn icon_ink(name: &str, asset: &'static str) -> Html {
    icon_with_class(name, asset, "icon-tint co-ink")
}

fn icon_with_class(name: &str, asset: &'static str, classes: &'static str) -> Html {
    let mut node = Icon::new(format!("collapsible-{name}"), "")
        .with_utility_classes(classes)
        .render(asset);
    for key in ["width", "height"] {
        node.attributes.push((key.into(), "12".into()));
    }
    node
}

fn passive(name: &str, label: &'static str, key: &'static str) -> Html {
    let face = icon_ink(&format!("{name}-icon"), key);
    let action = Button::passive(format!("collapsible-{name}"), label)
        .with_utility_classes("co-action center-face co-square")
        .render_with_content(face, true);
    foundation_ui_runtime::html! {
        <Stack class="hover-group">{action}<Text class="hover-tooltip att-tooltip">{label}</Text></Stack>
    }
}

fn section(id: &str, title: &'static str, caption: &'static str, body: Html) -> Html {
    let heading = format!("collapsible-{id}-heading");
    let description = format!("collapsible-{id}-description");
    let frame = format!("collapsible-{id}-frame");
    let example = format!("collapsible-{id}-example");
    foundation_ui_runtime::html! {
        <Stack class="co-wide" spacing="12">
            <Stack class="co-wide" spacing="4">
                <Text id={heading} class="co-heading">{title}</Text>
                <Text id={description} class="co-desc">{caption}</Text>
            </Stack>
            <Stack id={frame} class="co-wide co-border co-frame">
                <Stack id={example} class="co-example">{body}</Stack>
            </Stack>
        </Stack>
    }
}
