//! Build command palette items and groups from the command gallery sample data.
use super::super::data::{entries, group, STOCKS};
use crate::components::pickers::{CommandGroup, CommandItem, CommandQuote};

pub(super) fn groups(key: &str) -> Vec<CommandGroup> {
    match key {
        "inline" | "dialog" => vec![
            CommandGroup::new("Suggestions"),
            CommandGroup::new("Settings"),
        ],
        "scrollable" => vec![
            CommandGroup::new("Navigation"),
            CommandGroup::new("Actions"),
            CommandGroup::new("Account"),
            CommandGroup::new("Tools"),
        ],
        "stock" => vec![CommandGroup::new("Popular")],
        _ => Vec::new(),
    }
}

pub(super) fn items(key: &str) -> Vec<CommandItem> {
    if key == "stock" {
        return STOCKS
            .iter()
            .map(|&(symbol, company, price, change)| {
                CommandItem::new(symbol)
                    .with_group(0)
                    .with_quote(CommandQuote::new(symbol, company, price, change))
            })
            .collect();
    }
    entries(key)
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let mut item = CommandItem::new(entry.label)
                .with_aliases(entry.aliases.iter().copied())
                .with_enabled(!(matches!(key, "inline" | "dialog") && index == 2));
            if !entry.icon.is_empty() {
                item = item.with_icon(format!("/explorer-media/{}.svg", entry.icon));
            }
            if !entry.key.is_empty() {
                item = item.with_shortcut(entry.key);
            }
            let (section, _, title) = group(key, index);
            if !title.is_empty() {
                item = item.with_group(section);
            }
            if matches!(key, "inline" | "dialog") && index == 1 {
                item = item.with_checked(true);
            }
            if key == "variable" {
                let detail = (index == 1)
                    .then(|| "Its extra detail gives this row a different height.".into());
                item = item.with_detail(detail).with_row_class(if index == 0 {
                    "command-compact"
                } else {
                    "command-expanded"
                });
            }
            item
        })
        .collect()
}
