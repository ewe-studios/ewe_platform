//! Named controls for committing an application choice.

use alloc::{borrow::Cow, format, string::ToString, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::ui_base::RADIO_GROUP_CLASS;

use super::Button;

/// Set the indicator and label size for a radio option.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

/// One radio option with a stable application value.
#[derive(Clone, Debug)]
pub struct Radio {
    name: Cow<'static, str>,
    label: HtmlText,
    value: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
    size: Option<RadioSize>,
    description: Option<HtmlText>,
    property_updates: bool,
}

impl Radio {
    /// Set the option name, accessible label, value and selection action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        value: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            value: value.into(),
            action: action.into(),
            attach_state: false,
            size: None,
            description: None,
            property_updates: false,
        }
    }

    /// Set the indicator and label size. Omit this to keep the host default.
    #[must_use]
    pub fn with_size(mut self, size: RadioSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Show details below the label and expose them to assistive technology.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Keep the tap binding when the host updates only the checked property.
    /// Use this on hosts that suppress taps while the option is checked.
    #[must_use]
    pub fn with_property_updates(mut self) -> Self {
        self.property_updates = true;
        self
    }

    /// Attach the receiving view state to selection requests.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Expose the committed selection and offer an action for an enabled new choice.
    #[must_use]
    pub fn render(&self, selected: bool, enabled: bool) -> Html {
        let bind_selection = enabled && (!selected || self.property_updates);
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            ("value".into(), self.value.clone()),
            (
                "checked".into(),
                if selected { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if bind_selection {
            attributes.push(("ewe:on:tap".into(), self.action.clone().into()));
        }
        if let Some(size) = self.size {
            let class = match size {
                RadioSize::XSmall => "radio-size-xsmall",
                RadioSize::Small => "radio-size-small",
                RadioSize::Medium => "radio-size-medium",
                RadioSize::Large => "radio-size-large",
            };
            attributes.push(("class".into(), class.into()));
        }
        let mut option =
            Html::view_element("Radio", attributes, self.attach_state && bind_selection);
        if let Some(description) = &self.description {
            let mut details = Html::view_element(
                "Text",
                vec![("id".into(), format!("{}-description", self.name).into())],
                false,
            );
            let mut text = Html::new();
            text.text = Some(description.clone());
            details.children.push(text);
            option.children.push(details);
        }
        option
    }
}

/// Set the size for a toggle command. Medium keeps the default host size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToggleSize {
    /// The smallest toggle size.
    XSmall,
    /// One step below medium.
    Small,
    /// The default toggle size.
    #[default]
    Medium,
    /// One step above medium.
    Large,
}

impl ToggleSize {
    const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "toggle-xsmall",
            Self::Small => "toggle-small",
            Self::Medium => "toggle-medium",
            Self::Large => "toggle-large",
        }
    }
}

/// Set the visual treatment for a toggle command.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToggleVariant {
    /// The standard toggle appearance.
    #[default]
    Default,
    /// A minimal toggle with no resting border.
    Ghost,
    /// A toggle with an explicit border outline.
    Outline,
}

impl ToggleVariant {
    const fn class(self) -> &'static str {
        match self {
            Self::Default => "toggle-default",
            Self::Ghost => "toggle-ghost",
            Self::Outline => "toggle-outline",
        }
    }
}

/// A command with a persistent pressed state.
#[derive(Clone, Debug)]
pub struct Toggle {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    size: Option<ToggleSize>,
    variant: Option<ToggleVariant>,
    utility_classes: Option<Cow<'static, str>>,
}

impl Toggle {
    /// Set the command identity and its change action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            size: None,
            variant: None,
            utility_classes: None,
        }
    }

    /// Set the toggle size without changing its label or pressed state.
    #[must_use]
    pub const fn with_size(mut self, size: ToggleSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Set the toggle visual treatment.
    #[must_use]
    pub const fn with_variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Append caller-owned utility classes after the toggle classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Expose the current pressed value and the action that requests its inverse.
    #[must_use]
    pub fn render(&self, pressed: bool, enabled: bool) -> Html {
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "checked".into(),
                if pressed { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        let mut classes = Vec::new();
        if let Some(size) = self.size {
            classes.push(size.class());
        }
        if let Some(variant) = self.variant {
            classes.push(variant.class());
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(extra);
        }
        if !classes.is_empty() {
            props.push(("class".into(), classes.join(" ").into()));
        }
        if enabled {
            props.push(("ewe:on:change".into(), self.action.clone().into()));
        }
        Html::view_element("ToggleButton", props, false)
    }
}

/// A rating with one selectable option for each configured value.
#[derive(Clone, Debug)]
pub struct Rating {
    name: Cow<'static, str>,
    label: HtmlText,
    options: Vec<Radio>,
}

impl Rating {
    /// Set readable option labels in increasing value order, starting at one.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        option_labels: impl IntoIterator<Item = HtmlText>,
    ) -> Self {
        let name = name.into();
        let action = action.into();
        let options = option_labels
            .into_iter()
            .enumerate()
            .map(|(index, option)| {
                let value = index + 1;
                Radio::new(
                    format!("{name}-{value}"),
                    option,
                    value.to_string(),
                    action.clone(),
                )
            })
            .collect();
        Self {
            name,
            label: label.into(),
            options,
        }
    }

    /// Show the current rating. Zero represents an unselected rating.
    #[must_use]
    pub fn render(&self, value: usize, enabled: bool) -> Html {
        let mut group = choice_group(self.name.clone(), &self.label, false);
        group.children.extend(
            self.options
                .iter()
                .enumerate()
                .map(|(index, option)| option.render(index + 1 == value, enabled)),
        );
        group
    }
}

/// A named action that can become the current step.
#[derive(Clone, Debug)]
pub struct Step {
    name: Cow<'static, str>,
    label: HtmlText,
    enabled: bool,
}

impl Step {
    /// Set the step name, label and availability.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        enabled: bool,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            enabled,
        }
    }
}

/// A named sequence that keeps the current step when its layout changes.
#[derive(Clone, Debug)]
pub struct Stepper {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    steps: Vec<Step>,
}

impl Stepper {
    /// Define the sequence and the action that receives the named step.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        steps: Vec<Step>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            steps,
        }
    }

    /// Keep the current step selected in either layout axis.
    #[must_use]
    pub fn render(&self, current: &str, vertical: bool) -> Html {
        let mut group = choice_group(self.name.clone(), &self.label, vertical);
        group.children.extend(self.steps.iter().map(|step| {
            Radio::new(
                step.name.clone(),
                step.label.clone(),
                step.name.clone(),
                self.action.clone(),
            )
            .render(step.name == current, step.enabled)
        }));
        group
    }
}

fn choice_group(name: Cow<'static, str>, label: &HtmlText, vertical: bool) -> Html {
    Html::view_element(
        "Stack",
        vec![
            ("id".into(), name.into()),
            ("a11y_label".into(), label.clone()),
            ("class".into(), RADIO_GROUP_CLASS.into()),
            (
                "axis".into(),
                if vertical { "vertical" } else { "horizontal" }.into(),
            ),
        ],
        false,
    )
}

/// A named toolbar whose commands keep their own identities and enabled states.
#[derive(Clone, Debug)]
pub struct Toolbar {
    name: Cow<'static, str>,
    label: HtmlText,
    commands: Vec<(Button, bool)>,
}

impl Toolbar {
    /// Set the accessible name of the command group.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            commands: Vec::new(),
        }
    }

    /// Add a named command with its own availability.
    #[must_use]
    pub fn with_command(mut self, button: Button, enabled: bool) -> Self {
        self.commands.push((button, enabled));
        self
    }

    /// Render a toolbar and keep the caller's command order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut toolbar = Html::view_element(
            "Toolbar",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        toolbar.children.extend(
            self.commands
                .iter()
                .map(|(button, enabled)| button.render(*enabled)),
        );
        toolbar
    }
}

/// A controlled group of named radio options with one shared tab stop.
#[derive(Clone, Debug)]
pub struct RadioGroup {
    name: Cow<'static, str>,
    label: HtmlText,
    options: Vec<(Radio, bool)>,
}

impl RadioGroup {
    /// Set the accessible group name and its named identity.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            options: Vec::new(),
        }
    }

    /// Append an option. Its enabled state controls selection and navigation.
    #[must_use]
    pub fn with_option(mut self, option: Radio, enabled: bool) -> Self {
        self.options.push((option, enabled));
        self
    }

    /// Render the active value and the chosen layout axis.
    #[must_use]
    pub fn render(&self, selected: &str, vertical: bool) -> Html {
        let mut group = choice_group(self.name.clone(), &self.label, vertical);
        let selected = self
            .options
            .iter()
            .position(|(option, _)| option.value.as_ref() == selected);
        group.children.extend(
            self.options
                .iter()
                .enumerate()
                .map(|(index, (option, enabled))| option.render(selected == Some(index), *enabled)),
        );
        group
    }
}
