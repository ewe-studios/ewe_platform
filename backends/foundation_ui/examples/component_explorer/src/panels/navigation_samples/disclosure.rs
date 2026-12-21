//! The desktop examples keep their own disclosure and notification choices.
use super::{
    button, gesture_action, input_error, sample_actions, ActionError, Button, ErrorTrace, Html,
};
use foundation_ui::{
    components::{visuals::Icon, Checkbox},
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
        .find(|k| *k == command) else {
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

    fn trigger<const SERVER: bool>(
        &self,
        id: &str,
        label: &'static str,
        class: &str,
        face: Html,
    ) -> Html {
        let mut control = button::<SERVER>("Collapsible", id, label)
            .with_utility_classes(format!("co-action center-face {class}"))
            .render_with_content(face, true);
        control.children[0]
            .attributes
            .push(("expanded".into(), self.open.contains(id).to_string().into()));
        control
    }

    fn arrow(&self, id: &str) -> Html {
        icon(
            &format!("{id}-icon"),
            if self.open.contains(id) {
                "chevron-down"
            } else {
                "chevron-right"
            },
        )
    }

    fn order<const SERVER: bool>(&self) -> Html {
        let glyph = icon("order-icon", "chevrons-up-down");
        let trigger = hint(
            self.trigger::<SERVER>("order", "Toggle details", "co-square", glyph),
            "Toggle details",
        );
        let details = self.open.contains("order").then(|| {
            foundation_ui_runtime::html! {
                <Stack class="co-wide" spacing="8">
                    <Text id="collapsible-shipping" class="co-muted">{"Shipping address"}</Text>
                    <Text id="collapsible-address">{"100 Market St, San Francisco"}</Text>
                    <Text id="collapsible-items" class="co-muted">{"Items"}</Text>
                    <Text id="collapsible-quantity">{"2x Studio Headphones"}</Text>
                </Stack>
            }
        });
        foundation_ui_runtime::html! {<Stack class="co-wide" spacing="8">
            <Stack axis="horizontal" class="co-line co-order">
                <Text id="collapsible-order-title" class="co-bold">{"Order #4189"}</Text>
                <Stack class="co-grow"/>{trigger}
            </Stack>
            <Stack axis="horizontal" id="collapsible-status-row" class="co-line co-border co-status">
                <Text id="collapsible-status" class="co-muted">{"Status"}</Text>
                <Stack class="co-grow"/><Text id="collapsible-shipped" class="co-ok">{"Shipped"}</Text>
            </Stack>{details}
        </Stack>}
    }

    fn faq<const SERVER: bool>(&self) -> Html {
        let arrow = self.arrow("faq");
        let question = "How do I reset my password?";
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" class="co-line">
                <Text id="collapsible-question">{question}</Text>
                <Stack class="co-grow"/>
                {arrow}
            </Stack>
        };
        let class = if self.open.contains("faq") {
            "co-wide co-expanded"
        } else {
            "co-wide co-closed"
        };
        let trigger = self.trigger::<SERVER>("faq", question, class, face);
        let answer = self.open.contains("faq").then(|| {
            let instructions = "Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one.";
            foundation_ui_runtime::html! {
                <Text id="collapsible-answer" class="co-wide co-muted co-answer">{instructions}</Text>
            }
        });
        foundation_ui_runtime::html! {<Stack class="co-wide co-border" spacing="12">{trigger}{answer}</Stack>}
    }

    fn usage<const SERVER: bool>(&self) -> Html {
        let open = self.open.contains("toggle-usage");
        let arrow = icon(
            "usage-icon",
            if open { "chevron-up" } else { "chevron-down" },
        );
        let trigger = hint(
            self.trigger::<SERVER>("toggle-usage", "Toggle details", "co-circle", arrow),
            "Toggle details",
        );
        let billing = Button::passive("collapsible-billing", "Billing")
            .with_utility_classes("co-action co-billing")
            .render(true);
        let details = open.then(|| {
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
                        <Text id={name}>{label}</Text>
                        <Stack class="co-grow"/>
                        <Text id={cost}>{price}</Text>
                    </Stack>
                }
            })
            .to_vec();
            foundation_ui_runtime::html! {<Stack class="co-wide" spacing="8">{rows}</Stack>}
        });
        foundation_ui_runtime::html! {<Stack class="co-wide" spacing="12">
            <Stack class="co-line co-cycle" axis="horizontal">
                <Text id="collapsible-cycle" class="co-muted">{"3 days remaining in cycle"}</Text>
                <Stack class="co-grow"/>
                {billing}
            </Stack>
            <Stack class="co-wide co-border co-inset" id="collapsible-usage-card" spacing="12">
                <Stack class="co-wide co-border co-cost" spacing="8">
                    <Stack class="co-line co-question" axis="horizontal">
                        <Text id="collapsible-spent">{"$18.08 / $20"}</Text>
                        <Stack class="co-grow"/>
                        <Text id="collapsible-amount">{"$200"}</Text>
                    </Stack>
                    <Stack id="collapsible-track" class="co-wide co-track"><Stack id="collapsible-fill" class="co-fill"/></Stack>
                </Stack>
                {details}<Stack class="co-bottom">{trigger}</Stack>
            </Stack>
        </Stack>}
    }

    fn settings<const SERVER: bool>(&self) -> Html {
        let arrow = self.arrow("settings");
        let face = foundation_ui_runtime::html! {
            <Stack class="co-line co-center" axis="horizontal" spacing="8">
                {arrow}<Text id="collapsible-settings-label">{"Notification settings"}</Text>
            </Stack>
        };
        let header = self.trigger::<SERVER>(
            "settings",
            "Notification settings",
            "co-wide co-options",
            face,
        );
        let group = self.open.contains("settings").then(|| {
            let mut rows = Vec::new();
            for ((id, label), checked) in NOTICES.into_iter().zip(self.notifications) {
                if !rows.is_empty() {
                    rows.push(foundation_ui_runtime::html! {<Stack class="co-line-rule"/>});
                }
                let control = Checkbox::new(id, label, gesture_action::<SERVER>());
                let control = if SERVER { control.with_action_state() } else { control };
                let state = if checked { CheckState::Checked } else { CheckState::Unchecked };
                let option = sample_actions::with_class(control.render(state, true), "checkbox-show-label");
                rows.push(foundation_ui_runtime::html! {<Stack class="co-option">{option}</Stack>});
            }
            foundation_ui_runtime::html! {
                <Stack id="collapsible-settings-group" class="co-border co-wide" spacing="0">{rows}</Stack>
            }
        });
        foundation_ui_runtime::html! {<Stack class="co-wide" spacing="8">{header}{group}</Stack>}
    }

    fn keys<const SERVER: bool>(&self) -> Html {
        let arrow = self.arrow("api-keys");
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" class="co-line" spacing="8">
                {arrow}<Text id="collapsible-api-label">{"API Keys"}</Text>
            </Stack>
        };
        let header = self.trigger::<SERVER>("api-keys", "API Keys", "co-grow co-question", face);
        let add = passive("add-key", "Add key", "plus");
        let keys=self.open.contains("api-keys").then(|| {
            let rows = [
("production","Production","PRDK230454*242SDIFPPL"),
("development","Development","DUILO30454*242SDIFUIP"),
("staging","Staging","IPPODAS230454*242SDI"),
].map(|(id,label,mask)|{
                let star=sample_actions::with_class(icon(&format!("{id}-star"),"asterisk"),"co-green");
                let tile=format!("collapsible-{id}-tile");
                let name=format!("collapsible-{id}");
                let value=format!("{name}-mask");
                let more=passive(&format!("{id}-more"),"More","ellipsis");
                foundation_ui_runtime::html!{<Stack class="co-line co-question" axis="horizontal" spacing="8">
                    <Stack id={tile} class="co-tile">{star}</Stack><Text id={name} class="co-name">{label}</Text>
                    <Text id={value} class="co-mask co-grow">{mask}</Text>{more}
                </Stack>}
            }).to_vec();
            foundation_ui_runtime::html!{<Stack class="co-wide" spacing="8">{rows}</Stack>}
        });
        foundation_ui_runtime::html! {<Stack id="collapsible-keys-group" class="co-wide co-border co-inset" spacing="12">
            <Stack class="co-line co-question" axis="horizontal">{header}{add}</Stack>{keys}
        </Stack>}
    }

    fn tree<const SERVER: bool>(&self) -> Html {
        let mut rows = Vec::new();
        for (key, label, depth, folder) in [
            ("components", "components", 0, true),
            ("ui", "ui", 1, true),
            ("button", "button.rs", 2, false),
            ("card", "card.rs", 2, false),
            ("dialog", "dialog.rs", 2, false),
            ("login", "login_form.rs", 1, false),
            ("main", "main.rs", 0, false),
        ] {
            if depth > 0 && !self.open.contains("components")
                || depth == 2 && !self.open.contains("ui")
            {
                continue;
            }
            let arrow = if folder {
                self.arrow(key)
            } else {
                foundation_ui_runtime::html! {<Stack class="co-spacer"/>}
            };
            let symbol = icon(
                &format!("{key}-symbol"),
                match (folder, self.open.contains(key)) {
                    (false, _) => "file",
                    (true, true) => "folder-open",
                    (true, false) => "folder",
                },
            );
            let id = format!("collapsible-{key}-label");
            let face = foundation_ui_runtime::html! {
                <Stack class="co-line" axis="horizontal" spacing="8">
                    {arrow}{symbol}<Text id={id}>{label}</Text>
                </Stack>
            };
            let control = if folder {
                self.trigger::<SERVER>(key, label, "co-tree", face)
            } else {
                Button::passive(format!("collapsible-{key}"), label)
                    .with_utility_classes("co-action center-face skip-tab co-tree")
                    .render_with_content(face, true)
            };
            let class = match depth {
                1 => "co-wide co-depth-1",
                2 => "co-wide co-depth-2",
                _ => "co-wide",
            };
            rows.push(foundation_ui_runtime::html! {<Stack class={class}>{control}</Stack>});
        }
        foundation_ui_runtime::html! {<Stack class="co-wide co-border co-tree-box" spacing="0">{rows}</Stack>}
    }

    fn profile<const SERVER: bool>(&self) -> Html {
        let arrow = self.arrow("profile");
        let face = foundation_ui_runtime::html! {
            <Stack class="co-line" axis="horizontal" spacing="8">
                <Text id="collapsible-avatar" class="co-avatar">{"JL"}</Text>
                <Text id="collapsible-handle">{"@huacnlee"}</Text>
                <Stack class="co-grow"/>
                {arrow}
            </Stack>
        };
        let header = self.trigger::<SERVER>("profile", "Jason Lee", "co-wide co-question", face);
        let mut fields = Vec::new();
        if self.open.contains("profile") {
            for (id, key, label, value) in [
                ("activity", "inbox", "Last activity", "2 hours ago"),
                ("online", "calendar", "Online since", "Today, 9:00 AM"),
                ("location", "globe", "Location", "Hong Kong"),
            ] {
                let glyph = icon(&format!("{id}-icon"), key);
                let name = format!("collapsible-{id}");
                let detail = format!("{name}-value");
                fields.push(foundation_ui_runtime::html! {
                    <Stack class="co-line" axis="horizontal" spacing="8">
                        {glyph}<Text id={name} class="co-muted co-small">{label}</Text>
                        <Text id={detail} class="co-small">{value}</Text>
                    </Stack>
                });
            }
        }
        foundation_ui_runtime::html! {<Stack class="co-wide co-border co-inset" spacing="8">{header}{fields}</Stack>}
    }
}

fn icon(name: &str, asset: &'static str) -> Html {
    let mut node = Icon::new(format!("collapsible-{name}"), "")
        .with_utility_classes("icon-tint co-muted")
        .render(asset);
    for key in ["width", "height"] {
        node.attributes.push((key.into(), "12".into()));
    }
    node
}

fn passive(name: &str, label: &'static str, key: &'static str) -> Html {
    let face = icon(&format!("{name}-icon"), key);
    let action = Button::passive(format!("collapsible-{name}"), label)
        .with_utility_classes("co-action center-face co-square")
        .render_with_content(face, true);
    hint(action, label)
}

fn hint(button: Html, label: &'static str) -> Html {
    foundation_ui_runtime::html! {<Stack class="hover-group">{button}<Text class="hover-tooltip att-tooltip">{label}</Text></Stack>}
}

fn section(id: &str, title: &'static str, caption: &'static str, body: Html) -> Html {
    let heading = format!("collapsible-{id}-heading");
    let description = format!("collapsible-{id}-description");
    let frame = format!("collapsible-{id}-frame");
    let example = format!("collapsible-{id}-example");
    foundation_ui_runtime::html! {<Stack class="co-wide" spacing="12">
        <Stack class="co-wide" spacing="3">
            <Text id={heading} class="co-heading co-muted">{title}</Text>
            <Text id={description} class="co-small co-muted">{caption}</Text>
        </Stack>
        <Stack id={frame} class="co-wide co-border co-frame"><Stack id={example} class="co-example">{body}</Stack></Stack>
    </Stack>}
}
