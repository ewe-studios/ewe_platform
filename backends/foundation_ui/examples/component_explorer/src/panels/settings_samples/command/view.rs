//! Render named command targets and the actions for each open palette.
mod rows;

use super::{
    change_action, data::SECTIONS, disabled, entries, group, Gallery, Html, Palette, STOCKS,
};
use crate::panels::sample_actions::with_class;
use foundation_ui::components::{visuals::Icon, Button, Dialog};
use std::fmt::Write;

fn text(name: &str, value: &str, style: &str) -> Html {
    let id = name.to_owned();
    let label = value.to_owned();
    let class = style.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
}
fn icon(name: &str, asset: &str, size: u8) -> Html {
    let mut item = Icon::new(name.to_owned(), "")
        .with_utility_classes("icon-tint command-icon")
        .render(format!("/explorer-media/{asset}.svg"));
    for property in ["width", "height"] {
        item.attributes
            .push((property.into(), size.to_string().into()));
    }
    item
}
fn button<const SERVER: bool>(name: &str, label: &str, class: &str) -> Button {
    let control = Button::new(name.to_owned(), label.to_owned(), change_action::<SERVER>())
        .with_value(name.to_owned())
        .with_utility_classes(class.to_owned());
    if SERVER {
        control.with_action_state()
    } else {
        control
    }
}

fn section(key: &str, title: &str, description: &str, content: Html) -> Html {
    let heading = text(
        &format!("command-{key}-heading"),
        title,
        "kit-combo-heading",
    );
    let desc = text(
        &format!("command-{key}-description"),
        description,
        "kit-combo-description",
    );
    let frame = format!("command-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">{heading}{desc}
          <Stack id={frame} class="kit-combo-frame" spacing="0" align="center">{content}</Stack>
        </Stack>
    }
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let mut sections = Vec::new();
        for &(key, title, description) in SECTIONS {
            let content = if matches!(key, "dialog" | "stock") {
                let (label, style) = if key == "stock" {
                    (
                        "Search Stocks",
                        "command-stocks input-down-command-stock-trigger",
                    )
                } else {
                    ("Open Menu", "command-open")
                };
                let focus = if self.dialog.is_none() && self.focus == Some(key) {
                    "focus-on-update"
                } else {
                    ""
                };
                button::<SERVER>(
                    &format!("command-{key}-trigger"),
                    label,
                    &format!("center-face command-trigger {style} {focus}"),
                )
                .render(true)
            } else {
                self.palette::<SERVER>(key)
            };
            sections.push(section(key, title, description, content));
        }
        if let Some(value) = &self.confirmed {
            sections.push(section(
                "last",
                "Last confirmed",
                "The value reported by the last on_confirm callback.",
                text("command-last-confirmed", value, "kit-combo-label"),
            ));
        }
        let dialog = self.dialog.map(|key| {
            let title = if key == "dialog" {
                "Commands"
            } else {
                "Search Stocks"
            };
            with_class(
                Dialog::new(format!("command-{key}-modal"), title)
                    .render(self.palette::<SERVER>(key)),
                "kit-confirm-modal kit-confirm-flush command-dialog",
            )
        });
        foundation_ui_runtime::html! {
            <Stack class="kit-combo-section" spacing="0">
                <Stack class="kit-combo-section" spacing="48">{sections}</Stack>{dialog}
            </Stack>
        }
    }

    fn palette<const SERVER: bool>(&self, key: &str) -> Html {
        let empty = Palette::default();
        let state = self.palettes.get(key).unwrap_or(&empty);
        let id = format!("command-{key}-palette");
        let active = self.focus == Some(key);
        let mut items = Vec::new();
        if key == "dialog" {
            let count = text(
                "command-dialog-count",
                &format!("{} matches", state.matches(key).len()),
                "command-muted",
            );
            let title = text("command-dialog-title", "Commands", "kit-combo-label");
            items.push(foundation_ui_runtime::html!{<Stack axis="horizontal" class="command-caption" align="center">{title}<Stack class="kit-combo-fill"/>{count}</Stack>});
        }
        if key != "quick" {
            items.push(state.search::<SERVER>(key, active));
        }
        items.push(state.results::<SERVER>(key, active));
        if key == "dialog" {
            let hints = if cfg!(target_os = "macos") {
                "↑ ↓ Navigate    ⏎ Select    ⎋ Close"
            } else {
                "Up Down Navigate    Enter Select    Esc Close"
            };
            items.push(text(
                "command-dialog-hints",
                hints,
                "command-muted command-caption",
            ));
        }
        let commands = bindings::<SERVER>(key, state.pending);
        let content = if key == "stock" {
            foundation_ui_runtime::html! {<Stack id="command-stock-results" spacing="0" class="command-stock">{items}{commands}</Stack>}
        } else {
            foundation_ui_runtime::html! {<Stack class="kit-combo-section" spacing="0">{items}{commands}</Stack>}
        };
        let class = if self.dialog == Some(key) {
            "kit-combo-section"
        } else {
            "command-palette"
        };
        foundation_ui_runtime::html! {<Stack id={id} class={class} spacing="0">{content}</Stack>}
    }
}

fn bindings<const SERVER: bool>(key: &str, pending: bool) -> Html {
    let mut controls = vec![];
    for name in ["up", "down", "confirm", "dismiss"] {
        let id = format!("command-{key}-{name}");
        controls.push(button::<SERVER>(&id, name, "skip-tab").render(true));
    }
    if pending {
        let resolve = button::<SERVER>(
            "command-stock-resolve",
            "Finish search",
            "progress-step skip-tab",
        )
        .render(true);
        controls.push(foundation_ui_runtime::html!{<Stack id="command-stock-delay" class="progress-interval-ms-400">{resolve}</Stack>});
    }
    foundation_ui_runtime::html! {<Stack class="kit-combo-commands">{controls}</Stack>}
}

impl Palette {
    fn keys(&self, key: &str) -> String {
        let base = format!("command-{key}");
        let mut classes = format!("input-up-{base}-up input-down-{base}-down");
        if matches!(key, "stock" | "dialog") {
            write!(classes, " editor-dismiss-{base}-dismiss").expect("Write dismiss key");
        }
        let matches = self.matches(key);
        for (i, entry) in entries(key).iter().enumerate() {
            if entry.key.is_empty() || !matches.contains(&i) {
                continue;
            }
            if entry.key == "backspace" {
                if self.query.is_empty() {
                    write!(classes, " shortcut-backspace-{base}-row-{i}")
                        .expect("Write delete key");
                }
            } else {
                write!(classes, " shortcut-mod-{}-{base}-row-{i}", entry.key)
                    .expect("Write shortcut");
            }
        }
        classes
    }
    fn search<const SERVER: bool>(&self, key: &str, active: bool) -> Html {
        let base = format!("command-{key}");
        let prompt = if key == "stock" {
            "Search stocks..."
        } else {
            "Type a command or search..."
        };
        let focus = if active { "focus-on-update" } else { "" };
        let class = format!(
            "kit-combo-search command-query selectable-input {focus} editor-accept-{base}-confirm {}",
            self.keys(key)
        );
        let field = Html::view_element(
            "SearchInput",
            vec![
                ("id".into(), format!("{base}-query").into()),
                ("class".into(), class.into()),
                ("a11y_label".into(), prompt.into()),
                ("placeholder".into(), prompt.into()),
                ("value".into(), self.query.clone().into()),
                ("ewe:on:change".into(), change_action::<SERVER>().into()),
            ],
            false,
        );
        let search = if self.pending {
            with_class(
                icon("command-stock-loading", "loader-circle", 16),
                "spinner-ring",
            )
        } else {
            icon(&format!("{base}-search"), "search", 16)
        };
        foundation_ui_runtime::html! {
          <Stack spacing="0" class="kit-combo-section">
            <Stack axis="horizontal" spacing="4" align="center" class="command-field">{search}{field}</Stack>
            <Stack class="command-rule"/>
          </Stack>
        }
    }
}
