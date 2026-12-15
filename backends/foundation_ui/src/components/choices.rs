//! Named controls for committing an application choice.

use alloc::{borrow::Cow, format, string::ToString, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::ui_base::RADIO_GROUP_CLASS;

use super::Button;

/// One radio option with a stable application value.
#[derive(Clone, Debug)]
pub struct Radio {
    name: Cow<'static, str>,
    label: HtmlText,
    value: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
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
        }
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
        let accepts_selection = enabled && !selected;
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
        if accepts_selection {
            attributes.push(("ewe:on:tap".into(), self.action.clone().into()));
        }
        Html::view_element("Radio", attributes, self.attach_state && accepts_selection)
    }
}

/// A command with a persistent pressed state.
#[derive(Clone, Debug)]
pub struct Toggle {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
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
        }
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
        let mut group = choice_group(&self.name, &self.label, false);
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
        let mut group = choice_group(&self.name, &self.label, vertical);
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

fn choice_group(name: &Cow<'static, str>, label: &HtmlText, vertical: bool) -> Html {
    Html::view_element(
        "Stack",
        vec![
            ("id".into(), name.clone().into()),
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
        let mut group = choice_group(&self.name, &self.label, vertical);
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
