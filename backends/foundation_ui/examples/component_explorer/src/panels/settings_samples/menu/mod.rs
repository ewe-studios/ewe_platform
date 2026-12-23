//! The desktop gallery keeps check placement separate from the editable preview.
mod entries;
mod view;

use super::{input_error, sample_actions, Commands, Html, Update};
use entries::{items, Row};
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::action::ActionError;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Side {
    #[default]
    None,
    Left,
    Right,
}
impl Side {
    fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Left => "Some(Left)",
            Self::Right => "Some(Right)",
        }
    }
}
#[derive(Debug, Default)]
pub(super) struct Gallery {
    path: Vec<String>,
    side: Side,
    report: String,
}
impl Gallery {
    fn advance(&mut self) {
        self.side = match self.side {
            Side::None => Side::Left,
            Side::Left => Side::Right,
            Side::Right => Side::None,
        };
        self.report = format!("You have used check at side: {}", self.side.label());
    }
    fn choose(&mut self, key: &str) -> Result<(), ErrorTrace<ActionError>> {
        let (depth, row) = self
            .path
            .iter()
            .enumerate()
            .find_map(|(depth, parent)| {
                items(parent)
                    .into_iter()
                    .find(|r| r.key == key && r.enabled())
                    .map(|r| (depth, r))
            })
            .ok_or_else(|| input_error("Choose an enabled menu entry"))?;
        if row.branch() {
            self.path.truncate(depth + 1);
            self.path.push(row.key);
            return Ok(());
        }
        self.path.clear();
        match key {
            "check-side" | "custom-checked" => self.advance(),
            "custom-subtitle" => self.report = "You have clicked on custom element".into(),
            "custom-info" => self.report = "You have clicked info: 0".into(),
            "search" | "search-all" | "search-medium" => {
                self.report = "You have clicked search all".into();
            }
            "copy" | "cut" | "paste" => self.report = format!("You have clicked {key}"),
            _ if row.link() => (),
            _ => self.report = row.report(),
        }
        Ok(())
    }
    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match command {
            "edit" | "destructive" | "short" | "long" | "context-1" | "context-2" | "context-3" => {
                let close = self.path.first().is_some_and(|p| p == command)
                    && !command.starts_with("context-");
                self.path.clear();
                if !close {
                    self.path.push(command.to_owned());
                }
            }
            "edit:escape" => {
                self.path.pop();
            }
            "edit:outside" => self.path.clear(),
            "edit:copy" | "edit:cut" | "edit:paste" | "edit:search" | "edit:check" => {
                self.path.clear();
                match &command[5..] {
                    "check" => self.advance(),
                    "search" => self.report = "You have clicked search all".into(),
                    other => self.report = format!("You have clicked {other}"),
                }
            }
            _ => self.choose(
                command
                    .strip_prefix("item-")
                    .ok_or_else(|| input_error("Choose a menu command"))?,
            )?,
        }
        Ok(Update::Replace)
    }
}
