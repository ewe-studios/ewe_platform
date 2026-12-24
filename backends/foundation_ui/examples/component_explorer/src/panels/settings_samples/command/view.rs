//! Render named command targets and the actions for each open palette.
mod rows;

use super::{change_action, data::SECTIONS, Gallery, Html};
use foundation_ui::components::pickers::{CommandPalette, CommandScroll, CommandState};

fn text(name: &str, value: &str, style: &str) -> Html {
    let id = name.to_owned();
    let label = value.to_owned();
    let class = style.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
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

pub(super) fn palette<const SERVER: bool>(key: &str) -> CommandPalette {
    let mut control = CommandPalette::new(
        format!("command-{key}"),
        change_action::<SERVER>(),
        rows::items(key),
    )
    .with_action_state(SERVER)
    .with_groups(rows::groups(key));

    match key {
        "dialog" => {
            control = control
                .with_dialog_header("Commands")
                .with_modal_title("Commands")
                .with_hints(true)
                .with_dismissible(true);
        }
        "quick" => {
            control = control.with_search(false);
        }
        "scrollable" => {
            control = control.with_scroll(CommandScroll::new(
                "choice-fixed-results reveal-tab-focus command-list command-scroll follow-selected-row",
            ));
        }
        "stock" => {
            control = control
                .with_search_prompt("Search stocks...")
                .with_empty_label("No stock found.")
                .with_empty_icon(true)
                .with_groups_when_querying(false)
                .with_empty_query_limit(Some(5))
                .with_async_search(true)
                .with_dismissible(true)
                .with_modal_title("Search Stocks")
                .with_results_wrapper("command-stock-results", "command-stock")
                .with_scroll(
                    CommandScroll::new(
                        "choice-fixed-results reveal-tab-focus command-list command-quotes follow-selected-row",
                    )
                    .with_id("command-stock-list"),
                );
        }
        _ => {}
    }
    control
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        static EMPTY: CommandState = CommandState::new();
        let mut sections = Vec::new();
        for &(key, title, description) in SECTIONS {
            let control = palette::<SERVER>(key);
            let content = if matches!(key, "dialog" | "stock") {
                let (label, style) = if key == "stock" {
                    (
                        "Search Stocks",
                        "command-stocks input-down-command-stock-trigger",
                    )
                } else {
                    ("Open Menu", "command-open")
                };
                let focus = self.dialog.is_none() && self.focus == Some(key);
                control.render_trigger(label, style, focus)
            } else {
                let state = self.palettes.get(key).unwrap_or(&EMPTY);
                control.render_palette(state, false, self.focus == Some(key))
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
            let state = self.palettes.get(key).unwrap_or(&EMPTY);
            palette::<SERVER>(key).render_modal(state, self.focus == Some(key))
        });
        foundation_ui_runtime::html! {
            <Stack class="kit-combo-section" spacing="0">
                <Stack class="kit-combo-section" spacing="48">{sections}</Stack>{dialog}
            </Stack>
        }
    }
}
