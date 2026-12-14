//! Controlled desktop selection and command controls.

use alloc::{
    borrow::{Cow, ToOwned},
    format, vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{Button, Radio};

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

    /// Render the trigger and, when open, the current query and matching choices.
    /// Application state keeps the accepted choice and decides when to close.
    #[must_use]
    pub fn render(&self, selected: Option<&str>, open: bool, query: &str, enabled: bool) -> Html {
        let open = open && enabled;
        let kind = match self.kind {
            Kind::Select => "Select",
            Kind::Combobox => "Combobox",
            Kind::Command => "Command",
        };
        let selected_option = self
            .options
            .iter()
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
        if !open {
            return control;
        }
        control.children.push(Html::view_element(
            "SearchInput",
            vec![
                ("id".into(), format!("{}-query", self.name).into()),
                ("a11y_label".into(), self.label.clone()),
                ("value".into(), HtmlText::from(query.to_owned())),
                ("ewe:on:change".into(), self.actions.query.clone().into()),
            ],
            false,
        ));
        let query = query.to_lowercase();
        for option in self
            .options
            .iter()
            .filter(|option| option.label.as_ref().to_lowercase().contains(&query))
        {
            let name = format!("{}-{}", self.name, option.value);
            let choice = if matches!(self.kind, Kind::Command) {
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
            };
            control.children.push(choice);
        }
        control
    }
}
