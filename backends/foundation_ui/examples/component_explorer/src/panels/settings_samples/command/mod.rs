//! Keep each palette's search and cursor separate from its confirmed value.
mod data;
mod view;

use super::{change_action, input_error, ActionResult, Context, Document, Html, Interaction, Site};
use data::{entries, group, SECTIONS, STOCKS};
use std::collections::BTreeMap;

#[derive(Default, Debug)]
struct Palette {
    query: String,
    cursor: usize,
    pending: bool,
}

#[derive(Debug, Default)]
pub(super) struct Gallery {
    palettes: BTreeMap<&'static str, Palette>,
    dialog: Option<&'static str>,
    confirmed: Option<String>,
    focus: Option<&'static str>,
}

fn disabled(key: &str, index: usize) -> bool {
    matches!(key, "inline" | "dialog") && index == 2
}

impl Palette {
    fn matches(&self, key: &str) -> Vec<usize> {
        let query = self.query.trim().to_lowercase();
        if key == "stock" {
            if self.pending {
                return Vec::new();
            }
            if query.is_empty() {
                return (0..5).collect();
            }
            return STOCKS
                .iter()
                .enumerate()
                .filter_map(|(i, (symbol, name, _, _))| {
                    (symbol.to_lowercase().contains(&query) || name.to_lowercase().contains(&query))
                        .then_some(i)
                })
                .collect();
        }
        entries(key)
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| {
                (entry.label.to_lowercase().contains(&query)
                    || entry.aliases.iter().any(|word| word.contains(&query)))
                .then_some(i)
            })
            .collect()
    }

    fn reset_cursor(&mut self, key: &str) {
        self.cursor = self
            .matches(key)
            .into_iter()
            .find(|i| !disabled(key, *i))
            .unwrap_or_default();
    }

    fn navigate(&mut self, key: &str, forward: bool) {
        let mut rows = self.matches(key);
        rows.retain(|&i| !disabled(key, i));
        if !forward {
            rows.reverse();
        }
        if let Some(index) = rows.iter().position(|i| *i == self.cursor) {
            self.cursor = rows[(index + 1) % rows.len()];
        }
    }
}

impl Gallery {
    fn apply(&mut self, key: &'static str, action: &str, query: &str) -> bool {
        self.focus = Some(key);
        let palette = self.palettes.entry(key).or_default();
        if action == "trigger" && matches!(key, "dialog" | "stock") {
            self.dialog = Some(key);
            *palette = Palette::default();
            return true;
        }
        match action {
            "query" => {
                query.clone_into(&mut palette.query);
                palette.pending = key == "stock" && !query.trim().is_empty();
                palette.reset_cursor(key);
            }
            "resolve" if palette.pending => {
                palette.pending = false;
                palette.reset_cursor(key);
            }
            "dismiss" if self.dialog == Some(key) => {
                self.dialog = None;
                *palette = Palette::default();
            }
            "up" | "down" => palette.navigate(key, action == "down"),
            _ => {
                let index = if action == "confirm" {
                    palette.cursor
                } else if let Some(index) = action
                    .strip_prefix("row-")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    index
                } else {
                    return false;
                };
                if disabled(key, index) || !palette.matches(key).contains(&index) {
                    return true;
                }
                palette.cursor = index;
                self.confirmed = Some(if key == "stock" {
                    STOCKS[index].0.to_owned()
                } else {
                    let (section, start, _) = group(key, index);
                    format!("section {section}, row {}", index - start)
                });
                if self.dialog == Some(key) {
                    self.dialog = None;
                    *palette = Palette::default();
                }
            }
        }
        true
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
            && gallery.palettes.get(key).is_some_and(|p| p.pending)
        {
            return Some(Ok(()));
        }
        if !gallery.apply(key, action, input) {
            return Some(Err(input_error("Choose a visible command")));
        }
        return Some(Site::Detail.replace::<SERVER>(ctx, document, "Command"));
    }
    None
}
