//! Keep the gallery selection for each picker independent of the vegetable preview.
mod view;

use super::{change_action, input_error, ActionResult, Context, Document, Html, Interaction, Site};
use foundation_ui::components::pickers::{
    Combobox, ComboboxFooterAction, ComboboxGroup, ComboboxOption, ComboboxSelectionMode,
    ComboboxState, ComboboxTriggerMode,
};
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
const INDUSTRY_ICONS: &[&str] = &["cpu", "heart", "globe", "book-open", "star"];

#[derive(Debug)]
pub(super) struct Gallery {
    states: BTreeMap<&'static str, ComboboxState>,
    university: Option<String>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            states: BTreeMap::from([
                ("groups", ComboboxState::with_selected([0])),
                ("footer", ComboboxState::with_selected([0])),
                ("badges", ComboboxState::with_selected([0, 2])),
                ("overflow", ComboboxState::with_selected([0, 2, 5, 8, 9])),
                ("count", ComboboxState::with_selected(0..6)),
            ]),
            university: None,
        }
    }
}

impl Gallery {
    fn state(&self, key: &str) -> &ComboboxState {
        static EMPTY: ComboboxState = ComboboxState::new();
        self.states.get(key).unwrap_or(&EMPTY)
    }

    fn options(&self, key: &str) -> Vec<ComboboxOption> {
        match key {
            "footer" => UNIVERSITIES
                .iter()
                .copied()
                .map(ComboboxOption::new)
                .chain(
                    self.university
                        .as_ref()
                        .map(|name| ComboboxOption::new(name.clone())),
                )
                .collect(),
            "groups" => FOOD
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    ComboboxOption::new(*label)
                        .with_group(index / 3)
                        .with_enabled(!matches!(index, 4 | 7))
                })
                .collect(),
            "disabled" => FOOD[..5]
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    ComboboxOption::new(*label).with_enabled(!matches!(index, 1 | 4))
                })
                .collect(),
            "icons" => INDUSTRIES
                .iter()
                .zip(INDUSTRY_ICONS)
                .map(|(label, asset)| {
                    ComboboxOption::new(*label).with_icon(format!("/explorer-media/{asset}.svg"))
                })
                .collect(),
            "badges" | "maximum" | "overflow" | "count" => {
                FRAMEWORK_CHOICES.iter().copied().map(ComboboxOption::new).collect()
            }
            "pinned" => FRAMEWORKS
                .iter()
                .enumerate()
                .map(|(index, label)| ComboboxOption::new(*label).with_pinned(index < 2))
                .collect(),
            "rich" => FRAMEWORKS
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let option = ComboboxOption::new(*label);
                    if index == 0 {
                        option.with_badge("Featured")
                    } else {
                        option
                    }
                })
                .collect(),
            _ => FRAMEWORKS.iter().copied().map(ComboboxOption::new).collect(),
        }
    }

    fn combobox<const SERVER: bool>(&self, key: &'static str) -> Combobox {
        let (_, title, _, prompt) = view::PICKERS
            .iter()
            .find(|&&(item, _, _, _)| item == key)
            .copied()
            .unwrap_or((key, key, "", "Select..."));
        let mut control = Combobox::new(
            format!("combobox-{key}"),
            title,
            prompt,
            change_action::<SERVER>(),
            self.options(key),
        )
        .with_action_state(SERVER);

        match key {
            "groups" => {
                control = control.with_groups(
                    GROUPS.iter().copied().map(ComboboxGroup::new).collect(),
                );
            }
            "multiple" => {
                control = control.with_selection_mode(ComboboxSelectionMode::Multiple {
                    max_selections: None,
                });
            }
            "icons" => {
                control = control
                    .with_option_icons(true)
                    .with_selected_option_icon(true);
            }
            "check" => {
                control = control.with_check_icon("/explorer-media/circle-check.svg");
            }
            "footer" => {
                control = control.with_footer(
                    ComboboxFooterAction::new("add", "New university")
                        .with_icon("/explorer-media/plus.svg"),
                );
            }
            "custom" => {
                control = control
                    .with_trigger_icon("/explorer-media/palette.svg")
                    .with_pill_trigger(true);
            }
            "badges" => {
                control = control
                    .with_selection_mode(ComboboxSelectionMode::Multiple {
                        max_selections: None,
                    })
                    .with_trigger_mode(ComboboxTriggerMode::Badges);
            }
            "maximum" => {
                control = control
                    .with_selection_mode(ComboboxSelectionMode::Multiple {
                        max_selections: Some(2),
                    })
                    .with_filter_options(false);
            }
            "pinned" | "rich" => {
                control = control.with_filter_options(false);
            }
            "overflow" => {
                control = control
                    .with_selection_mode(ComboboxSelectionMode::Multiple {
                        max_selections: None,
                    })
                    .with_trigger_mode(ComboboxTriggerMode::Overflow { max_visible: 2 });
            }
            "count" => {
                control = control
                    .with_selection_mode(ComboboxSelectionMode::Multiple {
                        max_selections: None,
                    })
                    .with_trigger_mode(ComboboxTriggerMode::Count {
                        noun: "frameworks selected".into(),
                    });
            }
            _ => {}
        }
        control
    }

    fn apply<const SERVER: bool>(&mut self, key: &'static str, action: &str) -> bool {
        let control = self.combobox::<SERVER>(key);
        if action == "trigger" {
            for (&other_key, other_state) in &mut self.states {
                if other_key != key {
                    other_state.dismiss_silently();
                }
            }
            let state = self.states.entry(key).or_default();
            return control.apply(state, action);
        }
        if key == "footer" && action == "add" {
            let state = self.states.entry(key).or_default();
            if !state.is_open() {
                return false;
            }
            if !state.query().is_empty() {
                self.university = Some(state.query().to_owned());
                state.clear_selection();
            }
            return true;
        }
        let state = self.states.entry(key).or_default();
        control.apply(state, action)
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
            let state = document
                .panel_state
                .settings_samples
                .combobox
                .states
                .entry(key)
                .or_default();
            if !state.is_open() {
                return Some(Err(input_error("Open the search field before editing it")));
            }
            state.set_query(input);
        } else if event.event_name == "tap"
            && input.starts_with(&base)
            && Site::Detail.owns(document, input, event)
        {
            if !document
                .panel_state
                .settings_samples
                .combobox
                .apply::<SERVER>(key, &input[base.len()..])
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
