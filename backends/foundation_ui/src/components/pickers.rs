//! Controlled desktop selection and command controls.

pub mod combobox;
pub mod command;
pub mod native_picker;
pub mod select;

pub use combobox::{
    Combobox, ComboboxFooterAction, ComboboxGroup, ComboboxIcons, ComboboxOption,
    ComboboxSelectionMode, ComboboxState, ComboboxTriggerMode,
};
pub use command::{
    CommandEventResult, CommandGroup, CommandIcons, CommandItem, CommandItemLayout, CommandPalette,
    CommandQuote, CommandScroll, CommandState,
};
pub use native_picker::{
    NATIVE_DROPDOWN_CLASS, NATIVE_PICKER_CLASS, NATIVE_PICKER_COLOR_CLASS,
    NATIVE_PICKER_FONT_CLASS, NATIVE_PICKER_OPEN_FILE_CLASS, NATIVE_PICKER_OPEN_FILES_CLASS,
    NATIVE_PICKER_OPEN_FOLDER_CLASS, NATIVE_PICKER_OPEN_IMAGE_CLASS, NATIVE_PICKER_SAVE_FILE_CLASS,
    NativePicker, NativePickerKind,
};
pub use select::{
    Select, SelectActions, SelectClearButton, SelectDismissButton, SelectGroup, SelectOption,
    SelectSize, SelectState,
};

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::ToString,
    vec,
    vec::Vec,
};

use core::num::NonZeroU32;

use foundation_ui_traits::{Html, HtmlText};

use super::{Button, Radio, TextInput, visuals::Icon};

/// Presentation mode for a dropdown or picker control.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PickerPresentation {
    /// Render the custom built-in popup surface.
    #[default]
    BuiltIn,
    /// Mark the control for native operating system picker or menu binding.
    Native,
}

/// Alias for [`PickerPresentation`] used by dropdown controls.
pub type DropdownMode = PickerPresentation;

pub(super) fn named_text(
    id: impl Into<HtmlText>,
    value: impl Into<HtmlText>,
    class: impl Into<HtmlText>,
) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![("id".into(), id.into()), ("class".into(), class.into())],
        false,
    );
    node.children.push(Html {
        text: Some(value.into()),
        ..Html::new()
    });
    node
}

pub(super) fn sized_icon(
    id: impl Into<Cow<'static, str>>,
    classes: impl Into<Cow<'static, str>>,
    asset: impl Into<HtmlText>,
    size: u8,
) -> Html {
    let mut item = Icon::new(id, "")
        .with_utility_classes(classes)
        .render(asset);
    let dimension = size.to_string();
    for key in ["width", "height"] {
        item.attributes.push((key.into(), dimension.clone().into()));
    }
    item
}

pub(super) fn with_class(mut node: Html, classes: &str) -> Html {
    if let Some((_, current)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        *current = format!("{} {classes}", current.as_ref()).into();
    } else {
        node.attributes
            .push(("class".into(), classes.to_owned().into()));
    }
    node
}

pub(super) fn picker_button(
    id: impl Into<Cow<'static, str>>,
    label: impl Into<HtmlText>,
    action: impl Into<Cow<'static, str>>,
    class: impl Into<Cow<'static, str>>,
    attach_state: bool,
) -> Button {
    let id = id.into();
    let button = Button::new(id.clone(), label, action)
        .with_value(id)
        .with_utility_classes(class);
    if attach_state {
        button.with_action_state()
    } else {
        button
    }
}

pub(super) fn fill_spacer() -> Html {
    Html::view_element(
        "Stack",
        vec![("class".into(), "kit-combo-fill".into())],
        false,
    )
}

pub(super) fn horizontal_row(
    items: Vec<Html>,
    class: impl Into<HtmlText>,
    spacing: &'static str,
) -> Html {
    let mut row = Html::view_element(
        "Stack",
        vec![
            ("axis".into(), "horizontal".into()),
            ("class".into(), class.into()),
            ("spacing".into(), spacing.into()),
            ("align".into(), "center".into()),
        ],
        false,
    );
    row.children = items;
    row
}

/// The named actions used by a choice control.
#[derive(Clone, Debug)]
pub struct ChoiceActions {
    toggle: Cow<'static, str>,
    query: Cow<'static, str>,
    select: Cow<'static, str>,
}

impl ChoiceActions {
    /// Bind opening and closing, query changes, and accepted choices separately.
    #[must_use]
    pub fn new(
        toggle: impl Into<Cow<'static, str>>,
        query: impl Into<Cow<'static, str>>,
        select: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            toggle: toggle.into(),
            query: query.into(),
            select: select.into(),
        }
    }
}

/// A choice with a stable application value and a readable label.
#[derive(Clone, Debug)]
pub struct ChoiceOption {
    value: Cow<'static, str>,
    label: HtmlText,
    enabled: bool,
}

impl ChoiceOption {
    /// Set the value, label and availability of one choice.
    #[must_use]
    pub fn new(
        value: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        enabled: bool,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            enabled,
        }
    }
}

/// A named set of choices with a visible and accessible heading.
#[derive(Clone, Debug)]
pub struct ChoiceGroup {
    name: Cow<'static, str>,
    label: HtmlText,
    options: Vec<ChoiceOption>,
}

impl ChoiceGroup {
    /// Set the group name and label.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        options: Vec<ChoiceOption>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            options,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Select,
    Combobox,
    Command,
}

/// A controlled Select, Combobox or command picker.
#[derive(Clone, Debug)]
pub struct ChoicePicker {
    name: Cow<'static, str>,
    label: HtmlText,
    kind: Kind,
    actions: ChoiceActions,
    options: Vec<ChoiceOption>,
    groups: Vec<ChoiceGroup>,
    results: Option<(NonZeroU32, HtmlText)>,
}

impl ChoicePicker {
    /// Make a Select with a stable trigger and named options.
    #[must_use]
    pub fn select(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        actions: ChoiceActions,
        options: Vec<ChoiceOption>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            kind: Kind::Select,
            actions,
            options,
            groups: Vec::new(),
            results: None,
        }
    }

    /// Make a Combobox with a search field and named options.
    #[must_use]
    pub fn combobox(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        actions: ChoiceActions,
        options: Vec<ChoiceOption>,
    ) -> Self {
        Self {
            kind: Kind::Combobox,
            ..Self::select(name, label, actions, options)
        }
    }

    /// Make a command picker that sends a command value for each activation.
    #[must_use]
    pub fn command(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        actions: ChoiceActions,
        options: Vec<ChoiceOption>,
    ) -> Self {
        Self {
            kind: Kind::Command,
            ..Self::select(name, label, actions, options)
        }
    }

    /// Add choices under a named heading.
    #[must_use]
    pub fn with_group(mut self, group: ChoiceGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Keep the result viewport at the given height in pixels.
    #[must_use]
    pub fn with_results_panel(
        mut self,
        height: NonZeroU32,
        empty_label: impl Into<HtmlText>,
    ) -> Self {
        self.results = Some((height, empty_label.into()));
        self
    }

    fn trigger(&self, selected: Option<&str>, open: bool, enabled: bool) -> Html {
        let kind = match self.kind {
            Kind::Select => "Select",
            Kind::Combobox => "Combobox",
            Kind::Command => "Command",
        };
        let selected_option = self
            .options
            .iter()
            .chain(self.groups.iter().flat_map(|group| &group.options))
            .find(|option| Some(option.value.as_ref()) == selected);
        let trigger_label =
            selected_option.map_or_else(|| self.label.clone(), |option| option.label.clone());
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "expanded".into(),
                if open { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if let Some(option) = selected_option {
            props.push(("value".into(), option.value.clone().into()));
        }
        let mut control = Html::view_element(kind, props, false);
        control.children.push(
            Button::new(
                format!("{}-trigger", self.name),
                trigger_label,
                self.actions.toggle.clone(),
            )
            .with_value(if open { "close" } else { "open" })
            .render(enabled),
        );
        control
    }

    /// Render the trigger and, when open, the current query and matching choices.
    /// Application state keeps the accepted choice and decides when to close.
    #[must_use]
    pub fn render(&self, selected: Option<&str>, open: bool, query: &str, enabled: bool) -> Html {
        let open = open && enabled;
        let mut control = self.trigger(selected, open, enabled);
        if !open {
            return control;
        }
        control.children.push(
            TextInput::search(format!("{}-query", self.name), self.label.clone())
                .with_change(self.actions.query.clone())
                .render(query.to_owned()),
        );
        let query = query.to_lowercase();
        let mut matches = self.matching_options(&self.options, &query, selected);
        for group in &self.groups {
            let options = self.matching_options(&group.options, &query, selected);
            if options.is_empty() {
                continue;
            }
            let mut heading = Html::view_element("Text", vec![], false);
            heading.children.push(Html {
                text: Some(group.label.clone()),
                ..Html::new()
            });
            let mut section = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{}-{}", self.name, group.name).into()),
                    ("a11y_label".into(), group.label.clone()),
                ],
                false,
            );
            section.children.push(heading);
            section.children.extend(options);
            matches.push(section);
        }
        if let Some((height, empty_label)) = &self.results {
            if matches.is_empty() {
                let mut empty = Html::view_element(
                    "Text",
                    vec![("id".into(), format!("{}-empty", self.name).into())],
                    false,
                );
                empty.children.push(Html {
                    text: Some(empty_label.clone()),
                    ..Html::new()
                });
                matches.push(empty);
            }
            let mut results = Html::view_element(
                "Scroll",
                vec![
                    ("id".into(), format!("{}-results", self.name).into()),
                    ("class".into(), "choice-fixed-results".into()),
                    ("height".into(), format!("{height}").into()),
                ],
                false,
            );
            results.children = matches;
            control.children.push(results);
        } else {
            control.children.extend(matches);
        }
        control
    }

    fn matching_options(
        &self,
        options: &[ChoiceOption],
        query: &str,
        selected: Option<&str>,
    ) -> Vec<Html> {
        options
            .iter()
            .filter(|option| option.label.as_ref().to_lowercase().contains(query))
            .map(|option| {
                let name = format!("{}-{}", self.name, option.value);
                if matches!(self.kind, Kind::Command) {
                    Button::new(name, option.label.clone(), self.actions.select.clone())
                        .with_value(option.value.clone())
                        .render(option.enabled)
                } else {
                    Radio::new(
                        name,
                        option.label.clone(),
                        option.value.clone(),
                        self.actions.select.clone(),
                    )
                    .render(Some(option.value.as_ref()) == selected, option.enabled)
                }
            })
            .collect()
    }
}
