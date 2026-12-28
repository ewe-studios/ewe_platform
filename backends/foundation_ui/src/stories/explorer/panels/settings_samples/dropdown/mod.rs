//! Keep each split action independent from its menu trigger.
mod view;

use super::{change_action, input_error, ActionResult, Context, Document, Html, Interaction, Site};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum Scale {
    Tiny,
    Small,
    #[default]
    Medium,
    Large,
}

const SIZES: [(Scale, &str, &str); 4] = [
    (Scale::Tiny, "dropdown-size-xs", "XSmall"),
    (Scale::Small, "dropdown-size-small", "Small"),
    (Scale::Medium, "dropdown-size-medium", "Medium"),
    (Scale::Large, "dropdown-size-large", "Large"),
];
const DISABLED: u8 = 1;
const LOADING: u8 = 2;
const SELECTED: u8 = 4;
const COMPACT: u8 = 8;
const SHADOW: u8 = 16;
const OPTIONS: [(u8, &str, &str); 5] = [
    (DISABLED, "dropdown-option-disabled", "Disabled"),
    (LOADING, "dropdown-option-loading", "Loading"),
    (SELECTED, "dropdown-option-selected", "Selected"),
    (COMPACT, "dropdown-option-compact", "Compact"),
    (SHADOW, "dropdown-option-shadow", "Shadow"),
];
struct Split {
    key: &'static str,
    title: &'static str,
    primary: &'static str,
    action: &'static str,
    choices: [(&'static str, &'static str); 2],
}
const SPLITS: [Split; 3] = [
    Split {
        key: "export",
        title: "Basic split",
        primary: "Export",
        action: "Exported current view",
        choices: [
            ("Export all rows (.csv)", "Exported as CSV"),
            ("Download report (.pdf)", "Exported as PDF"),
        ],
    },
    Split {
        key: "save",
        title: "Inner button options",
        primary: "Save",
        action: "Saved document",
        choices: [
            ("Save as new file…", "Saved as a new file"),
            ("Save as template…", "Saved as a template"),
        ],
    },
    Split {
        key: "recent",
        title: "Inherited styling",
        primary: "Open latest",
        action: "Opened latest file",
        choices: [
            ("Quarterly Report.gpui", "Opened Quarterly Report.gpui"),
            ("Watchlist Layout.gpui", "Opened Watchlist Layout.gpui"),
        ],
    },
];

#[derive(Debug)]
pub(super) struct Gallery {
    size: Scale,
    flags: u8,
    open: Option<&'static str>,
    last: &'static str,
    restore: Option<&'static str>,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            size: Scale::default(),
            flags: SHADOW,
            open: None,
            last: "Nothing yet",
            restore: None,
        }
    }
}
impl Gallery {
    fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }
    fn toggle(&mut self, key: &'static str) {
        self.open = (self.open != Some(key)).then_some(key);
        self.restore = Some(key);
    }
    fn apply(&mut self, id: &str) -> bool {
        match id {
            "dropdown-size" => self.toggle("size"),
            "dropdown-options" => self.toggle("options"),
            _ if id.starts_with("dropdown-size-") && self.open == Some("size") => {
                let Some(&(scale, _, _)) = SIZES.iter().find(|(_, key, _)| *key == id) else {
                    return false;
                };
                self.size = scale;
                self.open = None;
            }
            _ if id.starts_with("dropdown-option-") && self.open == Some("options") => {
                let Some(&(flag, _, _)) = OPTIONS.iter().find(|(_, key, _)| *key == id) else {
                    return false;
                };
                self.flags ^= flag;
                self.open = None;
            }
            _ if self.has(DISABLED) => return false,
            _ => return self.activate(id),
        }
        true
    }
    fn activate(&mut self, id: &str) -> bool {
        for split in &SPLITS {
            let Some(part) = id.strip_prefix(&format!("dropdown-{}-", split.key)) else {
                continue;
            };
            match part {
                "arrow" => self.toggle(split.key),
                "primary" if split.key != "save" || !self.has(LOADING) => {
                    self.last = split.action;
                    self.open = None;
                    self.restore = None;
                }
                "item-0" | "item-1" if self.open == Some(split.key) => {
                    self.last = split.choices[usize::from(part == "item-1")].1;
                    self.open = None;
                }
                _ => return false,
            }
            return true;
        }
        false
    }
}

pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let id = event.input_value.as_str();
    if !matches!(event.event_name.as_str(), "tap" | "click")
        || !id.starts_with("dropdown-")
        || !matches!(
            Site::for_panel(document, "DropdownButton"),
            Ok(Site::Detail)
        )
        || !Site::Detail.owns(document, id, event)
    {
        return None;
    }
    if !document.panel_state.settings_samples.dropdown.apply(id) {
        return Some(Err(input_error("Choose an available split action")));
    }
    Some(Site::Detail.replace::<SERVER>(ctx, document, "DropdownButton"))
}
