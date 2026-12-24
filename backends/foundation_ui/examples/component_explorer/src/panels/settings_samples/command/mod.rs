//! Keep each palette's search and cursor separate from its confirmed value.
mod data;
mod view;

use super::{change_action, input_error, ActionResult, Context, Document, Html, Interaction, Site};
use data::{group, SECTIONS, STOCKS};
use foundation_ui::components::pickers::{CommandEventResult, CommandState};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(super) struct Gallery {
    palettes: BTreeMap<&'static str, CommandState>,
    dialog: Option<&'static str>,
    confirmed: Option<String>,
    focus: Option<&'static str>,
}

impl Gallery {
    fn apply<const SERVER: bool>(&mut self, key: &'static str, action: &str, query: &str) -> bool {
        self.focus = Some(key);
        if action == "trigger" && matches!(key, "dialog" | "stock") {
            self.dialog = Some(key);
            self.palettes.entry(key).or_default().reset();
            return true;
        }
        let palette = view::palette::<SERVER>(key);
        let state = self.palettes.entry(key).or_default();
        match palette.apply(state, action, query) {
            CommandEventResult::Ignored => false,
            CommandEventResult::Updated => true,
            CommandEventResult::Dismissed => {
                if self.dialog == Some(key) {
                    self.dialog = None;
                    state.reset();
                    true
                } else {
                    false
                }
            }
            CommandEventResult::Confirmed(index) => {
                self.confirmed = Some(if key == "stock" {
                    STOCKS[index].0.to_owned()
                } else {
                    let (section, start, _) = group(key, index);
                    format!("section {section}, row {}", index - start)
                });
                if self.dialog == Some(key) {
                    self.dialog = None;
                    state.reset();
                }
                true
            }
        }
    }
}

pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    if ctx.surface() != foundation_ui_wire::MountSurface::Native
        || ctx.platform() != foundation_ui_wire::Platform::Desktop
        || !matches!(Site::for_panel(document, "Command"), Ok(Site::Detail))
    {
        return None;
    }
    let input = event.input_value.as_str();
    for &(key, _, _) in SECTIONS {
        let prefix = format!("command-{key}-");
        let name = format!("{prefix}query");
        let action = match event.event_name.as_str() {
            "change" if Site::Detail.owns(document, &name, event) => "query",
            "tap" if input.starts_with(&prefix) && Site::Detail.owns(document, input, event) => {
                &input[prefix.len()..]
            }
            _ => continue,
        };
        let gallery = &mut document.panel_state.settings_samples.command;
        if matches!(action, "confirm" | "up" | "down")
            && gallery.palettes.get(key).is_some_and(CommandState::is_pending)
        {
            return Some(Ok(()));
        }
        if !gallery.apply::<SERVER>(key, action, input) {
            return Some(Err(input_error("Choose a visible command")));
        }
        return Some(Site::Detail.replace::<SERVER>(ctx, document, "Command"));
    }
    None
}
