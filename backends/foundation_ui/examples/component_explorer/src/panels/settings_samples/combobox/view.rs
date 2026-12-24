//! Render the fourteen independent search lists and their four reports.
use super::{Gallery, Html};

pub(super) const PICKERS: &[(&str, &str, &str, &str)] = &[
    (
        "default",
        "Default",
        "Search and choose one option.",
        "Select framework...",
    ),
    (
        "multiple",
        "Multiple",
        "Select more than one option.",
        "Select frameworks...",
    ),
    (
        "groups",
        "Groups",
        "Organize results into groups.",
        "Select food...",
    ),
    (
        "disabled",
        "Disabled items",
        "Keep unavailable options visible.",
        "Select item...",
    ),
    (
        "icons",
        "Icons",
        "Show icons in options and the trigger.",
        "Select industry category",
    ),
    (
        "check",
        "Check icon",
        "Replace the default selection mark.",
        "Select framework...",
    ),
    (
        "footer",
        "Footer",
        "Add an action below the option list.",
        "Select university",
    ),
    (
        "custom",
        "Custom trigger",
        "Render custom trigger content.",
        "Select framework",
    ),
    (
        "badges",
        "Badges",
        "Show removable selected badges.",
        "Select frameworks...",
    ),
    (
        "maximum",
        "Maximum selections",
        "Limit how many items can be selected.",
        "Select up to 2 frameworks",
    ),
    (
        "pinned",
        "Pinned items",
        "Keep required items selected.",
        "Select framework...",
    ),
    (
        "rich",
        "Rich items",
        "Render supporting content in option rows.",
        "Select framework...",
    ),
    (
        "overflow",
        "Overflow",
        "Collapse selections after a visible limit.",
        "Select frameworks...",
    ),
    (
        "count",
        "Count",
        "Summarize selections as a count.",
        "Select frameworks...",
    ),
];

fn text(name: &str, label: &str, class: &str) -> Html {
    let id = name.to_owned();
    let label = label.to_owned();
    let class = class.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
}

fn section(key: &str, title: &str, description: &str, content: Html) -> Html {
    let base = format!("combobox-{key}");
    let head = text(&format!("{base}-title"), title, "kit-combo-heading");
    let desc = text(
        &format!("{base}-description"),
        description,
        "kit-combo-description",
    );
    let frame = format!("{base}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            {head}{desc}
            <Stack id={frame} class="kit-combo-frame" align="center" spacing="0">{content}</Stack>
        </Stack>
    }
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let mut sections = Vec::new();
        for &(key, title, description, _) in PICKERS {
            let control = self.combobox::<SERVER>(key).render(self.state(key));
            sections.push(section(key, title, description, control));
        }
        let lines = [
            ("basic", "default"),
            ("grouped", "groups"),
            ("multi_badges", "badges"),
            ("multi_count", "count"),
        ]
        .map(|(id, key)| {
            let control = self.combobox::<SERVER>(key);
            let labels = control.selected_labels(self.state(key));
            text(
                &format!("combobox-values-{id}"),
                &format!("{id}: {labels:?}"),
                "kit-combo-report",
            )
        })
        .into_iter()
        .collect::<Vec<_>>();
        let values = foundation_ui_runtime::html! {<Stack spacing="8">{lines}</Stack>};
        sections.push(section(
            "values",
            "Values",
            "Read selected values from each delegate.",
            values,
        ));
        foundation_ui_runtime::html! {<Stack id="combobox-gallery" class="kit-combo-section" spacing="40">{sections}</Stack>}
    }
}
