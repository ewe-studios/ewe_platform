//! Keep the menu, current choice and reports in one gallery state.
use super::super::inputs::section;
use super::{
    change_action, countries::COUNTRIES, input_error, replace_sample_target, ActionResult, Context,
    Document, Html, Interaction, Site,
};
use foundation_ui::components::{overlays::Popover, visuals::Icon};
use foundation_ui::components::{
    Button, ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, TextInput,
};
use std::num::NonZeroU32;

type Rows = &'static [(&'static str, &'static str)];
const FRUITS: Rows = &[
    ("apple", "Apple"),
    ("orange", "Orange"),
    ("banana", "Banana"),
    ("grape", "Grape"),
    ("pineapple", "Pineapple"),
    (
        "watermelon",
        "Watermelon & This is a long long long long long long long long long title",
    ),
    ("avocado", "Avocado"),
];
const FRAMEWORKS: Rows = &[
    ("gpui", "GPUI"),
    ("iced", "Iced"),
    ("egui", "egui"),
    ("makepad", "Makepad"),
    ("slint", "Slint"),
    ("qt", "QT"),
    ("imgui", "ImGui"),
    ("cocoa", "Cocoa"),
    ("winui", "WinUI"),
];
const LANGUAGES: Rows = &[
    ("rust", "Rust"),
    ("go", "Go"),
    ("cpp", "C++"),
    ("javascript", "JavaScript"),
];
const REGIONS: Rows = &[
    ("cn", "CN"),
    ("us", "US"),
    ("hk", "HK"),
    ("jp", "JP"),
    ("kr", "KR"),
];
const FIELDS: [(&str, &str, &str, Rows); 8] = [
    (
        "select-country",
        "Search and clear",
        "Search options and clear the value.",
        COUNTRIES,
    ),
    (
        "select-fruit",
        "Menu width",
        "Set trigger and menu widths independently.",
        FRUITS,
    ),
    (
        "select-locked",
        "Disabled",
        "Keep the selected value visible.",
        FRUITS,
    ),
    (
        "select-interface",
        "Title prefix",
        "Prefix the selected value.",
        FRAMEWORKS,
    ),
    (
        "select-compact",
        "Menu height",
        "Limit the popup height.",
        FRAMEWORKS,
    ),
    (
        "select-language",
        "Search",
        "Filter options from the popup.",
        LANGUAGES,
    ),
    ("select-empty", "Empty", "Render a custom empty state.", &[]),
    (
        "select-region",
        "Custom appearance",
        "Compose an appearance-free select with another control.",
        REGIONS,
    ),
];
const SIZES: [(&str, &str, &str); 4] = [
    ("select-size-extra-small", "XSmall", "24"),
    ("select-size-small", "Small", "28"),
    ("select-size-medium", "Medium", "32"),
    ("select-size-large", "Large", "44"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Popup {
    Field(usize),
    Size,
    Options,
}

#[derive(Debug)]
pub(super) struct Gallery {
    selected: [Option<&'static str>; 8],
    open: Option<Popup>,
    query: String,
    phone: String,
    disabled: bool,
    size: usize,
    sent: Option<String>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            selected: [
                Some("AR"),
                None,
                None,
                Some("gpui"),
                Some("gpui"),
                None,
                None,
                Some("cn"),
            ],
            open: None,
            query: String::new(),
            phone: String::new(),
            disabled: false,
            size: 2,
            sent: None,
        }
    }
}

fn command<const SERVER: bool>(
    name: &'static str,
    label: impl Into<String>,
    enabled: bool,
) -> Html {
    let button = Button::new(name, label.into(), change_action::<SERVER>())
        .with_value(name)
        .with_utility_classes(match name {
            "select-size" => "input-gallery-size",
            "select-options" => "input-gallery-size input-gallery-options",
            "select-send" => "input-gallery-send",
            _ => "input-gallery-choice",
        });
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    button.render(enabled)
}

fn choice(&(key, label): &(&'static str, &'static str)) -> ChoiceOption {
    ChoiceOption::new(key.to_ascii_lowercase(), label, true)
}

fn picker<const SERVER: bool>(index: usize) -> ChoicePicker {
    let (name, _, _, rows) = FIELDS[index];
    let actions = ChoiceActions::new(
        change_action::<SERVER>(),
        change_action::<SERVER>(),
        change_action::<SERVER>(),
    );
    let label = if index == 5 {
        "Language"
    } else {
        "Please select"
    };
    let mut picker = if index == 0 {
        let mut picker = ChoicePicker::select(name, label, actions, vec![]);
        for group in rows.chunk_by(|a, b| a.1.chars().next() == b.1.chars().next()) {
            let initial = group[0]
                .1
                .chars()
                .next()
                .expect("Country names have initials")
                .to_string();
            picker = picker.with_group(ChoiceGroup::new(
                format!("group-{initial}"),
                initial,
                group.iter().map(choice).collect(),
            ));
        }
        picker
    } else {
        ChoicePicker::select(name, label, actions, rows.iter().map(choice).collect())
    };
    let height = if index == 4 { 96 } else { 240 };
    picker = picker.with_results_panel(
        NonZeroU32::new(height).expect("Menu height is positive"),
        "No Data",
    );
    picker
}

fn symbol(name: &str, asset: &str, label: &'static str) -> Html {
    let mut icon = Icon::new(format!("{name}-icon"), label)
        .with_utility_classes("icon-tint input-gallery-description")
        .render(format!("/explorer-media/{asset}.svg"));
    for key in ["width", "height"] {
        icon.attributes.push((key.into(), "14".into()));
    }
    icon
}

fn menu<const SERVER: bool>(name: &str, items: Vec<Html>) -> Html {
    let mut popup =
        Popover::new(format!("{name}-menu"), "Options").with_anchor(format!("{name}-trigger"));
    popup.open();
    let mut cancel = Html::view_element(
        "CancelButton",
        vec![
            ("id".into(), "select-dismiss".into()),
            ("value".into(), "select-dismiss".into()),
            ("a11y_label".into(), "Close".into()),
            ("ewe:on:tap".into(), change_action::<SERVER>().into()),
        ],
        SERVER,
    );
    cancel.children.push(Html::text("Close"));
    let width = if name == "select-fruit" { "420" } else { "280" };
    let content = foundation_ui_runtime::html! {
        <Stack width={width} spacing="6">{items}{cancel}</Stack>
    };
    popup.render(content).expect("The menu is open")
}

impl Gallery {
    fn enabled(&self, index: usize) -> bool {
        index == 7 || (index != 2 && !self.disabled)
    }
    fn label(&self, index: usize) -> Option<&'static str> {
        FIELDS[index]
            .3
            .iter()
            .find(|(key, _)| Some(*key) == self.selected[index])
            .map(|&(_, label)| label)
    }

    fn title(&self, index: usize) -> String {
        let Some(label) = self.label(index) else {
            return if index == 5 {
                "Language"
            } else {
                "Please select"
            }
            .to_owned();
        };
        match index {
            0 => format!(
                "{label} ({})",
                self.selected[0].expect("A country label has a code")
            ),
            3 | 4 => format!("UI: {label}"),
            5 => format!("Language: {label}"),
            _ => label.to_owned(),
        }
    }

    fn trigger(&self, index: usize, button: &Button, enabled: bool) -> Html {
        let name = FIELDS[index].0;
        let clear = index == 0 && self.selected[0].is_some();
        let width = if index == 7 {
            "102"
        } else if clear {
            "248"
        } else {
            "280"
        };
        let dimensions = |view: &mut Html| {
            view.attributes.push(("width".into(), width.into()));
            view.attributes
                .push(("height".into(), SIZES[self.size].2.into()));
        };
        if clear {
            let mut view = button.render(enabled);
            dimensions(&mut view);
            return view;
        }
        let icon = if index == 1 {
            symbol(name, "select-search", "Search")
        } else {
            symbol(name, "chevron-down", "ChevronDown")
        };
        let title = self.title(index);
        let label = if title.chars().count() > 34 {
            format!("{}…", title.chars().take(31).collect::<String>())
        } else {
            title
        };
        let space = if index == 7 { "56" } else { "234" };
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="4"><Text width={space}>{label}</Text>{icon}</Stack>
        };
        let mut layout = button.render_with_content(face, enabled);
        dimensions(&mut layout.children[0]);
        layout
    }

    fn field<const SERVER: bool>(&self, index: usize) -> Html {
        let (name, _, _, _) = FIELDS[index];
        let open = self.open == Some(Popup::Field(index));
        let enabled = self.enabled(index);
        let key = self.selected[index].map(str::to_ascii_lowercase);
        let mut control =
            picker::<SERVER>(index).render(key.as_deref(), open, &self.query, enabled);
        let button = Button::new(
            format!("{name}-trigger"),
            self.title(index),
            change_action::<SERVER>(),
        )
        .with_value(if open { "close" } else { "open" })
        .with_utility_classes(if enabled {
            "input-gallery-choice"
        } else {
            "input-gallery-choice input-gallery-muted"
        });
        let button = if SERVER {
            button.with_action_state()
        } else {
            button
        };
        control.children[0] = self.trigger(index, &button, enabled);
        if open {
            if !matches!(index, 0 | 1 | 5) {
                control.children.remove(1);
            }
            let results = control
                .children
                .last_mut()
                .expect("The open picker has results");
            for child in &mut results.children {
                if index == 0 {
                    let id = child
                        .attributes
                        .iter()
                        .find(|(k, _)| k.name() == Some("id"))
                        .filter(|(_, v)| v.as_ref().contains("-group-"))
                        .map(|(_, v)| format!("{}-heading", v.as_ref()));
                    if let (Some(id), Some(heading)) = (id, child.children.first_mut()) {
                        heading.attributes.push(("id".into(), id.into()));
                    }
                }
                if index == 1 {
                    child.attributes.push(("width".into(), "400".into()));
                }
            }
            let items = control.children.split_off(1);
            control.children.push(menu::<SERVER>(name, items));
        }
        control
    }

    fn example<const SERVER: bool>(&self, index: usize) -> Html {
        let (prefix, title, caption, _) = FIELDS[index];
        let control = self.field::<SERVER>(index);
        let body = match index {
            0 => {
                let clear = self.selected[0].map(|_| {
                    let command =
                        Button::new("select-clear-country", "Clear", change_action::<SERVER>())
                            .with_value("select-clear-country")
                            .with_utility_classes("input-gallery-clear");
                    let command = if SERVER {
                        command.with_action_state()
                    } else {
                        command
                    };
                    let mut button = command.render_with_content(
                        symbol("select-clear-country", "close", "Close"),
                        !self.disabled,
                    );
                    button.children[0]
                        .attributes
                        .push(("height".into(), SIZES[self.size].2.into()));
                    button
                });
                foundation_ui_runtime::html! {<Stack axis="horizontal">{control}{clear}</Stack>}
            }
            7 => {
                let mut phone = TextInput::new("select-phone", "Your phone number")
                    .with_placeholder("Your phone number")
                    .with_change(change_action::<SERVER>())
                    .render(self.phone.clone());
                phone
                    .attributes
                    .push(("class".into(), "input-gallery-phone".into()));
                let send = command::<SERVER>("select-send", "Send", true);
                let receipt = self.sent.clone().map(
                    |text| foundation_ui_runtime::html! {<Text id="select-sent">{text}</Text>},
                );
                foundation_ui_runtime::html! {<Stack><Stack axis="horizontal" align="center" class="input-gallery-region">{control}{phone}{send}</Stack>{receipt}</Stack>}
            }
            _ => control,
        };
        section(prefix, title, caption, body)
    }

    fn reports(&self) -> Html {
        let country = format!("Country: {:?}", self.selected[0]);
        let fruit = format!("fruit: {:?}", self.label(1));
        let interface = format!("UI: {:?}", self.label(3));
        let language = format!("Language: {:?}", self.label(5));
        let body = foundation_ui_runtime::html! {
            <Stack class="input-gallery-lines">
                <Text id="select-country-summary">{country}</Text>
                <Text id="select-fruit-summary">{fruit}</Text>
                <Text id="select-interface-summary">{interface}</Text>
                <Text id="select-language-summary">{language}</Text>
                <Text id="select-other-text">{"This is other text."}</Text>
            </Stack>
        };
        section(
            "select-values",
            "Values",
            "Read selected values from state.",
            body,
        )
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let size = command::<SERVER>("select-size", format!("Size: {}", SIZES[self.size].1), true);
        let options = command::<SERVER>("select-options", "Options", true);
        let menu = match self.open {
            Some(Popup::Size) => SIZES
                .map(|(id, label, _)| command::<SERVER>(id, label, true))
                .to_vec(),
            Some(Popup::Options) => vec![command::<SERVER>(
                "select-disabled",
                if self.disabled {
                    "✓ Disabled"
                } else {
                    "Disabled"
                },
                true,
            )],
            _ => vec![],
        };
        let fields = (0..FIELDS.len())
            .map(|i| self.example::<SERVER>(i))
            .collect::<Vec<_>>();
        let reports = self.reports();
        foundation_ui_runtime::html! {<Stack spacing="16">
            <Stack align="end" class="input-gallery-toolbar"><Stack axis="horizontal">{size}{options}</Stack>{menu}</Stack>
            <Stack spacing="40">{fields}{reports}</Stack>
        </Stack>}
    }

    fn activate(&mut self, target: &str) -> bool {
        let previous = self.open;
        let mut next = None;
        match target {
            "select-dismiss" if matches!(previous, Some(Popup::Field(_))) => {}
            "select-size" => next = (previous != Some(Popup::Size)).then_some(Popup::Size),
            "select-options" => next = (previous != Some(Popup::Options)).then_some(Popup::Options),
            "select-disabled" if previous == Some(Popup::Options) => self.disabled = !self.disabled,
            "select-clear-country" if !self.disabled => self.selected[0] = None,
            "select-send" => self.sent = Some(format!("{} {}", self.title(7), self.phone)),
            _ if previous == Some(Popup::Size) => {
                let Some(size) = SIZES.iter().position(|(id, _, _)| *id == target) else {
                    return false;
                };
                self.size = size;
            }
            _ => return false,
        }
        self.open = next;
        self.query.clear();
        true
    }
}

pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> ActionResult {
    let site = Site::for_panel(document, "Select")?;
    let owns = |id: &str| site.owns(document, id, event);
    let input = event.input_value.as_str();
    if event.event_name == "change" && owns("select-phone") {
        input.clone_into(&mut document.panel_state.settings_samples.select.phone);
        return Ok(());
    }
    for (index, (name, _, _, rows)) in FIELDS.iter().enumerate() {
        let current = &document.panel_state.settings_samples.select;
        if !current.enabled(index) {
            continue;
        }
        let open = current.open == Some(Popup::Field(index));
        if event.event_name == "tap" && owns(&format!("{name}-trigger")) {
            let state = &mut document.panel_state.settings_samples.select;
            state.open = (!open).then_some(Popup::Field(index));
            state.query.clear();
            return site.replace::<SERVER>(ctx, document, "Select");
        }
        if !open {
            continue;
        }
        if event.event_name == "change" && owns(&format!("{name}-query")) {
            input.clone_into(&mut document.panel_state.settings_samples.select.query);
            return replace_sample_target::<SERVER>(
                ctx,
                document,
                "Select",
                site,
                &format!("{name}-results"),
            );
        }
        if matches!(event.event_name.as_str(), "tap" | "change") && owns(&format!("{name}-{input}"))
        {
            let &(key, _) = rows
                .iter()
                .find(|(key, label)| {
                    key.eq_ignore_ascii_case(input)
                        && label.to_lowercase().contains(&current.query.to_lowercase())
                })
                .ok_or_else(|| input_error("Choose a visible option"))?;
            let state = &mut document.panel_state.settings_samples.select;
            state.selected[index] = Some(key);
            state.open = None;
            state.query.clear();
            return site.replace::<SERVER>(ctx, document, "Select");
        }
    }
    if event.event_name == "tap"
        && owns(input)
        && document.panel_state.settings_samples.select.activate(input)
    {
        return site.replace::<SERVER>(ctx, document, "Select");
    }
    Err(input_error("Activate an enabled Select control"))
}

pub(super) fn owns<T>(document: &Document, event: &Interaction<T>) -> bool {
    let Ok(site) = Site::for_panel(document, "Select") else {
        return false;
    };
    let named = |id: &str| site.owns(document, id, event);
    named("select-phone")
        || (event.input_value.starts_with("select-") && named(event.input_value.as_str()))
        || FIELDS.iter().any(|(base, _, _, _)| {
            named(&format!("{base}-trigger"))
                || named(&format!("{base}-query"))
                || named(&format!("{base}-{}", event.input_value))
        })
}
