//! Render the fourteen independent search lists and their four reports.
use super::{change_action, Gallery, Html, GROUPS};
use crate::panels::sample_actions::with_class;
use foundation_ui::components::{overlays::Popover, visuals::Icon, Button};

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
const INDUSTRY_ICONS: &[&str] = &["cpu", "heart", "globe", "book-open", "star"];

fn text(name: &str, label: &str, class: &str) -> Html {
    let id = name.to_owned();
    let label = label.to_owned();
    let class = class.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
}
fn icon(id: &str, asset: &str, side: u8) -> Html {
    let mut glyph = Icon::new(id.to_owned(), "")
        .with_utility_classes("icon-tint kit-combo-icon")
        .render(format!("/explorer-media/{asset}.svg"));
    for key in ["width", "height"] {
        glyph.attributes.push((key.into(), side.to_string().into()));
    }
    glyph
}
fn button<const SERVER: bool>(id: &str, label: &str, class: &str) -> Button {
    let b = Button::new(id.to_owned(), label.to_owned(), change_action::<SERVER>())
        .with_value(id.to_owned())
        .with_utility_classes(format!("{class} center-face"));
    if SERVER {
        b.with_action_state()
    } else {
        b
    }
}
fn row(items: Vec<Html>, class: &str) -> Html {
    let class = class.to_owned();
    foundation_ui_runtime::html! {<Stack axis="horizontal" class={class} spacing="8" align="center">{items}</Stack>}
}
fn fill() -> Html {
    foundation_ui_runtime::html! {<Stack class="kit-combo-fill"/>}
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
        for &(key, title, description, prompt) in PICKERS {
            let base = format!("combobox-{key}");
            let trigger = self.trigger::<SERVER>(key, prompt, &base);
            let popup = (self.open == Some(key)).then(|| self.popup::<SERVER>(key, &base));
            let expanded = if self.open == Some(key) {
                "true"
            } else {
                "false"
            };
            let mut control = Html::view_element(
                "Combobox",
                vec![
                    ("id".into(), base.into()),
                    ("a11y_label".into(), title.into()),
                    ("expanded".into(), expanded.into()),
                    ("enabled".into(), "true".into()),
                    ("class".into(), "kit-combo-control".into()),
                ],
                false,
            );
            control.children.push(trigger);
            control.children.extend(popup);
            sections.push(section(key, title, description, control));
        }
        let lines = [
            ("basic", "default"),
            ("grouped", "groups"),
            ("multi_badges", "badges"),
            ("multi_count", "count"),
        ]
        .map(|(id, key)| {
            text(
                &format!("combobox-values-{id}"),
                &format!("{id}: {:?}", self.labels(key)),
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

    fn trigger<const SERVER: bool>(&self, key: &str, prompt: &str, base: &str) -> Html {
        let labels = self.labels(key);
        let empty = labels.is_empty();
        let selected = if empty {
            prompt.to_string()
        } else {
            labels.join(", ")
        };
        let mut items = Vec::new();
        match key {
            "count" => {
                let num = text(
                    &format!("{base}-number"),
                    &labels.len().to_string(),
                    "kit-combo-number",
                );
                let circle = format!("{base}-circle");
                items.push(foundation_ui_runtime::html!{<Stack id={circle} class="kit-combo-circle" align="center" spacing="0">{num}</Stack>});
                items.push(text(
                    &format!("{base}-label"),
                    "frameworks selected",
                    "kit-combo-label",
                ));
            }
            "overflow" if !empty => {
                for (part, label) in ["first", "second"].into_iter().zip(&labels) {
                    items.push(text(&format!("{base}-{part}"), label, "kit-combo-chip"));
                }
                if labels.len() > 2 {
                    items.push(text(
                        &format!("{base}-more"),
                        &format!("+{} more", labels.len() - 2),
                        "kit-combo-chip kit-combo-muted",
                    ));
                }
            }
            "badges" if !empty => {
                items.push(text(&format!("{base}-label"), labels[0], "kit-combo-chip"));
                let close = format!("{base}-close");
                items.push(
                    button::<SERVER>(&close, "Remove selection", "kit-combo-small-action")
                        .render_with_content(icon(&format!("{close}-icon"), "close", 12), true),
                );
                if labels.len() > 1 {
                    items.push(text(
                        &format!("{base}-more"),
                        &format!("+{}", labels.len() - 1),
                        "kit-combo-chip",
                    ));
                }
            }
            _ => {
                if key == "custom" {
                    items.push(icon(&format!("{base}-icon"), "palette", 16));
                }
                if key == "icons" && !empty {
                    items.push(icon(
                        &format!("{base}-icon"),
                        INDUSTRY_ICONS[self.selection(key)[0]],
                        16,
                    ));
                }
                let class = if key == "custom" && !empty {
                    "kit-combo-pill"
                } else if empty {
                    "kit-combo-label kit-combo-muted"
                } else {
                    "kit-combo-label"
                };
                items.push(text(&format!("{base}-label"), &selected, class));
            }
        }
        items.push(fill());
        if !matches!(key, "count" | "overflow") {
            items.push(icon(&format!("{base}-caret"), "chevron-down", 16));
        }
        let class = if self.focus == Some(key) {
            "kit-combo-trigger focus-on-update"
        } else {
            "kit-combo-trigger"
        };
        button::<SERVER>(&format!("{base}-trigger"), &selected, class)
            .render_with_content(row(items, "kit-combo-face"), true)
    }

    fn popup<const SERVER: bool>(&self, key: &str, base: &str) -> Html {
        let mut items = vec![self.search::<SERVER>(base)];
        let choices = self.choices(key);
        let matches = self.matches(key);
        if matches.is_empty() {
            let inbox = icon(&format!("{base}-empty-icon"), "inbox", 28);
            items.push(foundation_ui_runtime::html!{<Stack class="kit-combo-empty" align="center">{inbox}</Stack>});
        }
        let mut group = None;
        for (n, i) in matches.into_iter().enumerate() {
            if key == "groups" && group != Some(i / 3) {
                group = Some(i / 3);
                items.push(text(
                    &format!("{base}-heading-{}", i / 3),
                    GROUPS[i / 3],
                    "kit-combo-group",
                ));
            }
            let id = format!("{base}-row-{n}");
            let checked = self.selection(key).contains(&i) || (key == "pinned" && i < 2);
            let enabled = !self.disabled(key, i);
            let mut parts = Vec::new();
            if key == "icons" {
                parts.push(icon(&format!("{id}-icon"), INDUSTRY_ICONS[i], 16));
            }
            parts.push(text(&format!("{id}-label"), choices[i], "kit-combo-label"));
            parts.push(fill());
            if checked {
                parts.push(icon(
                    &format!("{id}-mark"),
                    if key == "check" {
                        "circle-check"
                    } else {
                        "check"
                    },
                    14,
                ));
            }
            if key == "rich" && i == 0 {
                parts.push(text(&format!("{id}-badge"), "Featured", "kit-combo-chip"));
            }
            let class = if n == self.cursor {
                "kit-combo-row kit-combo-highlight"
            } else {
                "kit-combo-row"
            };
            let entry = button::<SERVER>(&id, choices[i], class)
                .with_selected(checked)
                .render_with_content(row(parts, "kit-combo-face"), enabled);
            items.push(entry);
        }
        if key == "footer" {
            let parts = vec![
                icon(&format!("{base}-add-icon"), "plus", 16),
                text(
                    &format!("{base}-add-label"),
                    "New university",
                    "kit-combo-label",
                ),
                fill(),
            ];
            items.push(
                button::<SERVER>(&format!("{base}-add"), "New university", "kit-combo-row")
                    .render_with_content(row(parts, "kit-combo-face"), true),
            );
        }
        let bindings: Vec<_> = ["up", "down", "confirm", "dismiss"]
            .into_iter()
            .map(|action| {
                button::<SERVER>(&format!("{base}-{action}"), action, "skip-tab").render(true)
            })
            .collect();
        items.push(
            foundation_ui_runtime::html! {<Stack class="kit-combo-commands">{bindings}</Stack>},
        );
        let content = foundation_ui_runtime::html! {<Stack width="262" spacing="0">{items}</Stack>};
        let mut popup =
            Popover::new(format!("{base}-popup"), "Choices").with_anchor(format!("{base}-trigger"));
        popup.open();
        with_class(
            popup.render(content).expect("Open list"),
            "kit-combo-popup popup-dropdown",
        )
    }
    fn search<const SERVER: bool>(&self, base: &str) -> Html {
        let classes=format!("popup-initial-focus focus-on-update input-up-{base}-up input-down-{base}-down editor-accept-{base}-confirm editor-dismiss-{base}-dismiss kit-combo-search");
        let field = Html::view_element(
            "SearchInput",
            vec![
                ("id".into(), format!("{base}-query").into()),
                ("class".into(), classes.into()),
                ("a11y_label".into(), "Search choices".into()),
                ("placeholder".into(), "Search…".into()),
                ("value".into(), self.query.clone().into()),
                ("ewe:on:change".into(), change_action::<SERVER>().into()),
            ],
            false,
        );
        let mut items = vec![icon(&format!("{base}-magnifier"), "search", 16), field];
        if !self.query.is_empty() {
            items.push(
                button::<SERVER>(
                    &format!("{base}-query-clear"),
                    "Clear search",
                    "kit-combo-small-action",
                )
                .render_with_content(icon(&format!("{base}-query-clear-icon"), "close", 14), true),
            );
        }
        row(items, "kit-combo-face")
    }
}
