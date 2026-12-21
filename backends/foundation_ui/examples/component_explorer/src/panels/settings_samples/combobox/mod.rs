//! Keep the gallery selection for each picker independent of the vegetable preview.
mod view;

use super::{change_action, input_error, ActionResult, Context, Document, Html, Interaction, Site};
use std::collections::BTreeMap;

const FRAMEWORKS: &[&str] = &["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
const FRAMEWORK_CHOICES: &[&str] = &[
    "React", "Nextjs", "Angular", "VueJS", "Django", "Astro", "Remix", "Svelte", "SolidJS", "Qwik",
];
const FOOD: &[&str] = &[
    "Apples", "Bananas", "Cherries", "Carrots", "Broccoli", "Spinach", "Tea", "Coffee", "Juice",
];
const GROUPS: &[&str] = &["Fruits", "Vegetables", "Beverages"];
const UNIVERSITIES: &[&str] = &["Harvard University", "MIT", "Stanford", "Cambridge"];
const INDUSTRIES: &[&str] = &[
    "Information Technology",
    "Healthcare",
    "Finance",
    "Education",
    "Entertainment",
];

#[derive(Debug)]
pub(super) struct Gallery {
    selected: BTreeMap<&'static str, Vec<usize>>,
    open: Option<&'static str>,
    focus: Option<&'static str>,
    query: String,
    cursor: usize,
    university: Option<String>,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            selected: BTreeMap::from([
                ("groups", vec![0]),
                ("footer", vec![0]),
                ("badges", vec![0, 2]),
                ("overflow", vec![0, 2, 5, 8, 9]),
                ("count", (0..6).collect()),
            ]),
            open: None,
            focus: None,
            query: String::new(),
            cursor: 0,
            university: None,
        }
    }
}
impl Gallery {
    fn choices(&self, key: &str) -> Vec<&str> {
        match key {
            "footer" => UNIVERSITIES
                .iter()
                .copied()
                .chain(self.university.as_deref())
                .collect(),
            "groups" => FOOD.to_vec(),
            "disabled" => FOOD[..5].to_vec(),
            "icons" => INDUSTRIES.to_vec(),
            "badges" | "maximum" | "overflow" | "count" => FRAMEWORK_CHOICES.to_vec(),
            _ => FRAMEWORKS.to_vec(),
        }
    }
    fn selection(&self, key: &str) -> &[usize] {
        self.selected.get(key).map_or(&[], Vec::as_slice)
    }
    fn labels(&self, key: &str) -> Vec<&str> {
        let options = self.choices(key);
        self.selection(key).iter().map(|i| options[*i]).collect()
    }
    fn matches(&self, key: &str) -> Vec<usize> {
        let query = self.query.to_lowercase();
        let labels = self.choices(key);
        let matched = |label: &&str| label.to_lowercase().contains(&query);
        if key == "groups" {
            let mut rows = Vec::new();
            let group_size = FOOD.len() / GROUPS.len();
            for (index, (group, choices)) in
                GROUPS.iter().zip(labels.chunks(group_size)).enumerate()
            {
                let start = index * group_size;
                let count = rows.len();
                rows.extend(
                    choices
                        .iter()
                        .enumerate()
                        .filter_map(|(i, label)| matched(label).then_some(start + i)),
                );
                if count == rows.len() && group.to_lowercase().contains(&query) {
                    rows.extend(start..start + choices.len());
                }
            }
            return rows;
        }
        if matches!(key, "maximum" | "pinned" | "rich") {
            return (0..labels.len()).collect();
        }
        labels
            .iter()
            .enumerate()
            .filter_map(|(i, label)| matched(label).then_some(i))
            .collect()
    }
    fn disabled(&self, key: &str, i: usize) -> bool {
        match key {
            "disabled" => matches!(i, 1 | 4),
            "groups" => matches!(i, 4 | 7),
            "pinned" => i < 2,
            "maximum" => self.selection(key).len() >= 2 && !self.selection(key).contains(&i),
            _ => false,
        }
    }
    fn close(&mut self, key: &'static str) {
        self.open = None;
        self.focus = Some(key);
        self.query.clear();
        self.cursor = 0;
    }
    fn choose(&mut self, key: &'static str, i: usize) {
        if self.disabled(key, i) {
            return;
        }
        let chosen = self.selected.entry(key).or_default();
        if matches!(
            key,
            "multiple" | "maximum" | "badges" | "count" | "overflow"
        ) {
            if chosen.contains(&i) {
                chosen.retain(|n| *n != i);
            } else {
                chosen.push(i);
            }
        } else {
            *chosen = vec![i];
            self.close(key);
        }
    }
    fn apply(&mut self, key: &'static str, action: &str) -> bool {
        if action == "trigger" {
            if self.open == Some(key) {
                self.close(key);
            } else {
                self.open = Some(key);
                self.focus = None;
                self.query.clear();
                self.cursor = self.selection(key).first().copied().unwrap_or(0);
            }
            return true;
        }
        if key == "badges" && action == "close" && !self.selection(key).is_empty() {
            self.choose(key, self.selection(key)[0]);
            return true;
        }
        if self.open != Some(key) {
            return false;
        }
        let rows = self.matches(key);
        match action {
            "dismiss" => self.close(key),
            "confirm" if rows.is_empty() => return true,
            "query-clear" => {
                self.query.clear();
                self.cursor = 0;
            }
            "up" => {
                self.cursor = self
                    .cursor
                    .checked_sub(1)
                    .unwrap_or(rows.len().saturating_sub(1));
            }
            "down" => self.cursor = (self.cursor + 1) % rows.len().max(1),
            "add" if key == "footer" => {
                if !self.query.is_empty() {
                    self.university = Some(self.query.clone());
                    self.selected.remove("footer");
                    self.cursor = 0;
                }
            }
            _ => {
                let index = if action == "confirm" {
                    Some(self.cursor)
                } else {
                    action.strip_prefix("row-").and_then(|n| n.parse().ok())
                };
                let Some(i) = index.and_then(|n| rows.get(n)).copied() else {
                    return false;
                };
                self.choose(key, i);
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
    if !matches!(Site::for_panel(document, "Combobox"), Ok(Site::Detail)) {
        return None;
    }
    let input = event.input_value.as_str();
    for &(key, _, _, _) in view::PICKERS {
        let base = format!("combobox-{key}-");
        if event.event_name == "change"
            && Site::Detail.owns(document, &format!("{base}query"), event)
        {
            let gallery = &mut document.panel_state.settings_samples.combobox;
            if gallery.open != Some(key) {
                return Some(Err(input_error("Open the search field before editing it")));
            }
            input.clone_into(&mut gallery.query);
            gallery.cursor = 0;
        } else if event.event_name == "tap"
            && input.starts_with(&base)
            && Site::Detail.owns(document, input, event)
        {
            if !document
                .panel_state
                .settings_samples
                .combobox
                .apply(key, &input[base.len()..])
            {
                return Some(Err(input_error("Choose an available Combobox action")));
            }
        } else {
            continue;
        }
        return Some(Site::Detail.replace::<SERVER>(ctx, document, "Combobox"));
    }
    None
}
